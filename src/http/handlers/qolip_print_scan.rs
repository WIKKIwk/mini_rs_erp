pub async fn scan(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    Query(query): Query<QolipCellQrLookupQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<QolipErrorResponse>)> {
    if method != Method::GET {
        return Err(method_not_allowed());
    }
    let principal = authenticated_principal(&state, &headers).await?;
    ensure_qolip_access(&state, &principal).await?;
    let qr = crate::core::qolip::qolip_scan_code_from_qr(query.qr.as_deref().unwrap_or(""));
    let qr = qr.as_str();
    if qr.is_empty() {
        return Err(bad_request("qr_required"));
    }

    if let Some(cell_qr) = state
        .qolip
        .resolve_cell_qr(qr, &principal)
        .await
        .map_err(qolip_error)?
    {
        let _ = accessible_qolip_block(&state, &principal, &cell_qr.block).await?;
        return Ok(Json(serde_json::json!({
            "ok": true,
            "kind": "cell",
            "cell_qr": cell_qr,
        })));
    }

    let spec = state
        .qolip
        .active_product_spec_by_qolip_code(qr)
        .await
        .map_err(qolip_error)?
        .ok_or_else(|| bad_request("qolip_code_not_found"))?;
    ensure_qolip_owner_access(&state, &principal, &spec).await?;
    let mut location = state
        .qolip
        .location_by_qolip_code(qr)
        .await
        .map_err(qolip_error)?;
    let unavailable = state.qolip
        .unavailable_molds(std::slice::from_ref(&spec.qolip_code))
        .await.map_err(qolip_error)?;
    match unavailable.get(&spec.qolip_code.trim().to_lowercase()).map(String::as_str) {
        Some("qolip_archived") => return Err(conflict("qolip_archived")),
        Some("qolip_in_paddon") => return Err(conflict("qolip_in_paddon")),
        Some("qolip_in_rework") => return Err(conflict("qolip_in_rework")),
        Some("qolip_in_transfer") => return Err(conflict("qolip_in_transfer")),
        Some("qolip_in_use") => return Err(conflict("qolip_in_use")),
        _ => {}
    }
    if let Some(existing) = &location {
        match accessible_qolip_block(&state, &principal, &existing.block).await {
            Ok(_) => {},
            Err((StatusCode::FORBIDDEN, _)) => {
                // An old incorrect placement must not hide an owned mold's QR.
                location = None;
            },
            Err(error) => return Err(error),
        }
    }

    let molds = state.qolip.mold_context(&[spec.qolip_code.clone()]).await.map_err(qolip_error)?;
    Ok(Json(serde_json::json!({
        "ok": true,
        "kind": "qolip",
        "product": {
            "mold": molds.get(&spec.qolip_code.trim().to_lowercase()),
            "qolip_set_id": spec.set_id(),
            "code": spec.item_code,
            "name": spec.item_name,
            "item_group": spec.item_group,
            "qolip_code": spec.qolip_code,
            "warehouse": spec.warehouse,
            "size": spec.size,
            "color": spec.color,
            "has_qolip_spec": true,
        },
        "location": location,
    })))
}

pub async fn cell_qr(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    Query(query): Query<QolipCellQrLookupQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<QolipErrorResponse>)> {
    if method != Method::GET {
        return Err(method_not_allowed());
    }
    let principal = authenticated_principal(&state, &headers).await?;
    ensure_qolip_access(&state, &principal).await?;
    let qr = crate::core::qolip::qolip_scan_code_from_qr(query.qr.as_deref().unwrap_or(""));
    let qr = qr.as_str();
    if qr.is_empty() {
        return Err(bad_request("qr_required"));
    }
    let is_admin = state
        .admin
        .principal_has_admin_workspace_access(&principal)
        .await;
    if !is_admin
        && state
            .qolip
            .assigned_blocks(&principal)
            .await
            .map_err(qolip_error)?
            .is_empty()
    {
        return Err(forbidden());
    }
    let cell_qr = state
        .qolip
        .resolve_cell_qr(qr, &principal)
        .await
        .map_err(qolip_error)?
        .ok_or_else(|| bad_request("cell_qr_not_found"))?;
    let _ = accessible_qolip_block(&state, &principal, &cell_qr.block).await?;
    Ok(Json(serde_json::json!({
        "ok": true,
        "cell_qr": cell_qr,
    })))
}

pub async fn cell_qr_print(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<QolipErrorResponse>)> {
    if method != Method::POST {
        return Err(method_not_allowed());
    }
    let principal = authenticated_principal(&state, &headers).await?;
    ensure_qolip_access(&state, &principal).await?;
    let input: QolipCellQrPrintRequest =
        serde_json::from_slice(&body).map_err(|_| bad_request("invalid_json"))?;
    let mut cell_input = QolipCellQrInput {
        block: input.block.clone(),
        warehouse: input.warehouse.clone(),
        row_letter: input.row_letter.clone(),
        column_number: input.column_number,
    };
    if let Some(block) = accessible_qolip_block(&state, &principal, &input.block).await? {
        cell_input.block = block.name;
        cell_input.warehouse = block.warehouse;
    }
    let cell_qr = state
        .qolip
        .cell_qr(cell_input, &principal)
        .await
        .map_err(qolip_error)?;
    let client_print = input.print_transport.trim().eq_ignore_ascii_case("offline");
    let print_request = ProgressLabelPrintRequest {
        driver_url: input.driver_url,
        qr_payload: cell_qr.qr_payload.clone(),
        item_code: cell_qr.qr_payload.clone(),
        item_name: cell_qr.location_label.clone(),
        apparatus: String::new(),
        apparatus_display_name: String::new(),
        customer_name: String::new(),
        executor_name: principal.display_name.trim().to_string(),
        printer: input.printer,
        print_mode: input.print_mode,
        label_kind: "qolip_cell".to_string(),
        gross_qty: 1.0,
        tare_enabled: false,
        tare_kg: 0.0,
        include_bobina_in_net: false,
        progress_qty: 1.0,
        unit: "dona".to_string(),
        progress_unit: "dona".to_string(),
        print_count: input.print_count,
    };
    let print = if client_print {
        state
            .gscale
            .prepare_progress_label(print_request)
            .map_err(gscale_print_error)?
    } else {
        state
            .gscale
            .print_progress_label(print_request)
            .await
            .map_err(gscale_print_error)?
    };
    Ok(Json(serde_json::json!({
        "ok": true,
        "cell_qr": cell_qr,
        "print": print,
    })))
}

pub async fn code_qr_print(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<QolipErrorResponse>)> {
    if method != Method::POST {
        return Err(method_not_allowed());
    }
    let principal = authenticated_principal(&state, &headers).await?;
    if principal.role == crate::core::auth::models::PrincipalRole::MaterialTaminotchi {
        return Err(forbidden());
    }
    ensure_qolip_access(&state, &principal).await?;
    let input: QolipCodeQrPrintRequest =
        serde_json::from_slice(&body).map_err(|_| bad_request("invalid_json"))?;
    let qolip_code = input.qolip_code.trim();
    if qolip_code.is_empty() {
        return Err(bad_request("qolip_code_required"));
    }
    let spec = state
        .qolip
        .active_product_spec_by_qolip_code(qolip_code)
        .await
        .map_err(qolip_error)?
        .ok_or_else(|| bad_request("qolip_code_not_found"))?;
    ensure_qolip_owner_access(&state, &principal, &spec).await?;
    let client_print = input.print_transport.trim().eq_ignore_ascii_case("offline");
    let molds = state.qolip.mold_context(&[spec.qolip_code.clone()]).await.map_err(qolip_error)?;
    let label = molds.get(&spec.qolip_code.trim().to_lowercase())
        .and_then(|m| m["set_name"].as_str().filter(|v| !v.is_empty())
            .or_else(|| m["set_id"].as_str().filter(|v| !v.is_empty())))
        .unwrap_or(&spec.item_name);
    let print_request = ProgressLabelPrintRequest {
        driver_url: input.driver_url,
        qr_payload: spec.qolip_code.clone(),
        item_code: spec.qolip_code.clone(),
        item_name: label.to_owned(),
        apparatus: String::new(),
        apparatus_display_name: String::new(),
        customer_name: String::new(),
        executor_name: principal.display_name.trim().to_string(),
        printer: input.printer,
        print_mode: input.print_mode,
        label_kind: "qolip_code".to_string(),
        gross_qty: 1.0,
        tare_enabled: false,
        tare_kg: 0.0,
        include_bobina_in_net: false,
        progress_qty: 1.0,
        unit: "dona".to_string(),
        progress_unit: "dona".to_string(),
        print_count: input.print_count,
    };
    let print = if client_print {
        state
            .gscale
            .prepare_progress_label(print_request)
            .map_err(gscale_print_error)?
    } else {
        state
            .gscale
            .print_progress_label(print_request)
            .await
            .map_err(gscale_print_error)?
    };
    Ok(Json(serde_json::json!({
        "ok": true,
        "qolip_qr": {
            "qolip_code": spec.qolip_code,
            "qr_payload": spec.qolip_code,
            "item_code": spec.item_code,
            "item_name": spec.item_name,
            "item_group": spec.item_group,
            "size": spec.size,
        },
        "print": print,
    })))
}
