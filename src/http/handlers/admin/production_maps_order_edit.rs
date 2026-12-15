#[derive(Deserialize)]
pub struct OpenedOrderEditQuery {
    id: String,
    #[serde(default)]
    flexo_lak: bool,
    #[serde(default)]
    roll_confirmation: bool,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct EnableFlexoLak {
    enabled: Option<bool>,
    confirmation_token: Option<String>,
    map_edit: Option<crate::core::production_map::flexo_lak::MapEdit>,
}

#[derive(Deserialize)]
struct UpdateOrderDocumentNumber {
    number: String,
    expected_revision: i64,
}

const ORDER_DOCUMENT_NUMBER_CAPABILITIES: &[Capability] = &[
    Capability::AdminAccess,
    Capability::ProductionMapManage,
    Capability::ProductionOrderEdit,
];

pub async fn production_map_order_document_number(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    Query(query): Query<OpenedOrderEditQuery>,
    body: Bytes,
) -> Result<Response, AdminError> {
    let principal = authorize_any_capability(
        &state,
        &headers,
        ORDER_DOCUMENT_NUMBER_CAPABILITIES,
    )
    .await?;
    let id = query.id.trim();
    let result = match method {
        Method::GET => state.production_orders.order_document_number(id).await,
        Method::PUT => {
            let input: UpdateOrderDocumentNumber = parse_json(&body)?;
            let number = crate::core::mini_orders::normalize_order_document_number(&input.number)
                .map_err(opened_order_edit_error)?;
            if number.is_empty() || input.expected_revision < 0 {
                return Err(bad_request("order_document_number_invalid"));
            }
            state
                .production_orders
                .update_order_document_number(id, number, input.expected_revision, &queue_action_actor(&principal))
                .await
        }
        _ => return Err(method_not_allowed()),
    };
    result.map(json_response).map_err(opened_order_edit_error)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OpenedOrderEditRequest {
    original: crate::core::order_edit::OrderEditSource,
    template: CalculateOrderTemplate,
}

pub async fn production_map_order_summary(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<OpenedOrderEditQuery>,
) -> Result<Response, AdminError> {
    authorize_any_capability(
        &state,
        &headers,
        &[
            Capability::AdminAccess,
            Capability::ProductionMapManage,
            Capability::ProductionMapRead,
        ],
    )
    .await?;
    let template = state
        .production_orders
        .order_calculation(query.id.trim())
        .await
        .map_err(opened_order_edit_error)?;
    Ok(json_response(serde_json::json!({ "template": template })))
}

fn opened_order_edit_error(error: crate::core::order_edit::OrderEditError) -> AdminError {
    use crate::core::order_edit::OrderEditError;
    match error {
        OrderEditError::NotFound => not_found(error.to_string()),
        OrderEditError::Locked(_) | OrderEditError::Conflict => conflict(error.to_string()),
        OrderEditError::Invalid(_) => bad_request(error.to_string()),
        OrderEditError::Storage { code, message } => {
            let mut response = AdminErrorResponse::new(code);
            response.message = Some(message);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(response))
        }
        OrderEditError::Store => {
            let mut response = AdminErrorResponse::new("order_edit_storage_failed");
            response.message = Some(error.to_string());
            (StatusCode::INTERNAL_SERVER_ERROR, Json(response))
        }
    }
}

pub async fn production_map_order_edit(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    Query(query): Query<OpenedOrderEditQuery>,
    body: Bytes,
) -> Result<Response, AdminError> {
    if method != Method::GET && method != Method::PUT {
        return Err(method_not_allowed());
    }
    if query.flexo_lak {
        let save = method == Method::PUT;
        let input: EnableFlexoLak = if save && !body.is_empty() {
            parse_json(&body)?
        } else {
            EnableFlexoLak::default()
        };
        let capabilities = if input.map_edit.is_some() {
            &[
                Capability::AdminAccess,
                Capability::ProductionMapManage,
                Capability::ProductionMapEdit,
                Capability::ProductionOrderEdit,
            ][..]
        } else {
            ORDER_DOCUMENT_NUMBER_CAPABILITIES
        };
        let principal = authorize_any_capability(&state, &headers, capabilities).await?;
        let _guard = state.production_maps.queue_action_guard().await;
        let catalog = state.apparatus.list_runtime_configurations().await
            .map_err(canonical_apparatus_error)?;
        let actor = queue_action_actor(&principal);
        let status = state.production_orders.edit_flexo_lak_on_map(
            query.id.trim(), &catalog, input.enabled.unwrap_or(true),
            input.confirmation_token.as_deref(), save.then_some(&actor), input.map_edit.as_ref(),
        ).await.map_err(opened_order_edit_error)?;
        if status.confirmation_token.is_some() && !query.roll_confirmation {
            return Err(conflict("Keyingi bosqich boshlangan. Qolgan rulonlarni tasdiqlash uchun ilovani yangilang."));
        }
        if save && status.source.is_some() {
            state.production_maps.notify_live();
        }
        let revision = status.source.as_ref().map(|source|
            crate::core::production_map::wip_route::production_map_fingerprint(&source.map));
        let mut response = serde_json::to_value(status)
            .map_err(|_| server_error("Flexo lak natijasi tayyorlanmadi"))?;
        if let Some(revision) = revision {
            response["map_revision"] = serde_json::json!(revision);
        }
        return Ok(json_response(response));
    }

    let principal = authorize_any_capability(
        &state,
        &headers,
        &[
            Capability::AdminAccess,
            Capability::ProductionMapManage,
            Capability::ProductionOrderEdit,
        ],
    )
    .await?;
    let _guard = state.production_maps.queue_action_guard().await;
    let current = state
        .production_orders
        .order_edit_source(query.id.trim())
        .await
        .map_err(opened_order_edit_error)?;
    let materials = state
        .calculate_materials
        .list()
        .await
        .map_err(|_| server_error("Calculate materiallari yuklanmadi"))?;
    let mut baseline = current.map.clone();
    apply_authoritative_calculation(&mut baseline, &current.template, &materials)?;
    let same_quantity = |left: Option<f64>, right: Option<f64>| match (left, right) {
        (Some(left), Some(right)) => (left - right).abs() < 0.001,
        (None, None) => true,
        _ => false,
    };
    if baseline.products != current.map.products
        || !same_quantity(baseline.width_mm, current.map.width_mm)
        || !same_quantity(baseline.base_length, current.map.base_length)
        || baseline.roll_count != current.map.roll_count
        || baseline.print_val_size_mm != current.map.print_val_size_mm
    {
        return Err(conflict(
            "Buyurtmaning saqlangan Calculate hisob-kitobi hozirgi production mapdagi en, uzunlik, rang soni yoki val o‘lchamiga mos kelmaydi. Xato qiymatlar bilan tahrirlamaslik uchun amal bloklandi. Mas’ul administrator hisob-kitob va mapni tekshirishi kerak",
        ));
    }
    if method == Method::GET {
        return Ok(json_response(current));
    }
    let mut input: OpenedOrderEditRequest = parse_json(&body)?;
    if input.original.map.duplicate_rezka_labels.is_none() {
        input.original.map.duplicate_rezka_labels = current.map.duplicate_rezka_labels;
    }
    if input.original.map.include_bobina_in_net.is_none() {
        input.original.map.include_bobina_in_net = current.map.include_bobina_in_net;
    }
    if input.original.map.standard_print_side.is_none() {
        input.original.map.standard_print_side = current.map.standard_print_side;
    }
    if input.original.map != current.map
        || input.original.revision != current.revision
        || input.original.template != current.template
    {
        return Err(opened_order_edit_error(
            crate::core::order_edit::OrderEditError::Conflict,
        ));
    }
    super::combos::validate_combo_template(&state, &input.template).await?;
    if current.template.combo.is_some() && input.template.combo.is_none() {
        return Err(conflict("combo_reference_required"));
    }
    let mut template = if input.template.products.is_empty() {
        crate::core::calculate_orders::hydrate_template_layers(input.template)
    } else {
        crate::core::calculate_orders::hydrate_template_dimensions(input.template)
    };
    validate_multi_product_customer(&state, &template).await?;
    // Identity belongs to the existing order, not to the submitted form.
    template.id = current.template.id.clone();
    template.code = current.map.code.clone();
    template.order_number = current.map.order_number.clone();
    template.source_map_id = current.map.id.clone();
    validate_template(&template).map_err(calculate_order_error)?;
    crate::core::order_edit::validate_material_edit(&current, &template)
        .map_err(opened_order_edit_error)?;
    let mut map = current.map.clone();
    apply_authoritative_calculation(&mut map, &template, &materials)?;
    template.width_mm = map.width_mm.unwrap_or(template.width_mm);
    map.customer_name = template.customer.trim().to_string();
    map.product_code = template.item_code.trim().to_string();
    map.title = template.product.trim().to_string();
    map.image_id = template.image_id.trim().to_string();
    // A custom split is immutable; incompatible frame groups fail validation.
    // Only recalculate cut counts that represented the original frame count.
    let apparatus = state
        .apparatus
        .list_runtime_configurations()
        .await
        .map_err(canonical_apparatus_error)?;
    let cut_ids = apparatus
        .iter()
        .filter(|a| {
            a.runtime.execution_profile.operation
                == crate::core::apparatus_standard::ExecutionOperation::Cut
        })
        .map(|a| a.runtime.apparatus_id.clone())
        .collect::<std::collections::BTreeSet<_>>();
    for node in &mut map.nodes {
        if node
            .canonical_apparatus_id()
            .is_some_and(|id| cut_ids.contains(&id))
        {
            if current.template.frame_count != template.frame_count
                && node
                    .rezka_kadr_count
                    .is_some_and(|n| n != current.template.frame_count as i64)
            {
                return Err(conflict(
                    "Kiritilgan kadr soni production mapdagi Rezka bo‘linishiga mos kelmaydi. Kadr sonini avvalgi qiymatiga qaytaring; mavjud bo‘linishni bu oynadan o‘zgartirib bo‘lmaydi",
                ));
            }
            if node.rezka_kadr_count.is_none()
                || node.rezka_kadr_count == Some(current.template.frame_count as i64)
            {
                node.rezka_kadr_count = Some(template.frame_count as i64);
            }
        }
    }
    crate::core::order_edit::prepare_route(&current.template, &template, &mut map, &apparatus)
        .map_err(opened_order_edit_error)?;
    let prepared = state
        .production_maps
        .prepare_map_for_order_edit(map)
        .await
        .map_err(production_map_error)?;
    let saved = state
        .production_orders
        .save_order_edit(
            &current,
            &prepared.map,
            &template,
            &queue_action_actor(&principal),
        )
        .await
        .map_err(opened_order_edit_error)?;
    state.production_maps.notify_live();
    Ok(json_response(saved))
}
