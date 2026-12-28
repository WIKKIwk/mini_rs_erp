use super::*;
use crate::core::apparatus_standard::{ApparatusId, ExecutionOperation};
use crate::core::production_map::pechat;
use crate::core::returned_paint::{
    ReturnedPaintError, ReturnedPaintItem, ReturnedPaintRequestCreate, ReturnedPaintStatus,
    returned_paint_astatka_total, returned_paint_report_can_close,
};

#[path = "resume_request.rs"]
mod resume_request;
use resume_request::ResumeRequest;
#[path = "roll_output.rs"]
mod roll_output;
use roll_output::RollRequest;
include!("queue_action_request.rs");

#[derive(Debug, Clone)]
pub(super) struct QueueApparatusMetadata {
    pub(super) id: ApparatusId,
    pub(super) display_name: String,
    operation: ExecutionOperation,
    qolip_scan_required: bool,
}

impl QueueApparatusMetadata {
    pub(super) fn is_pechat(&self) -> bool {
        self.operation == ExecutionOperation::Print
    }

    pub(super) fn is_rezka(&self) -> bool {
        self.operation == ExecutionOperation::Cut
    }

    pub(super) fn requires_qolip_scan(&self) -> bool {
        self.qolip_scan_required
    }
}

include!("queue_action_command.rs");
include!("queue_action_plan.rs");

pub(super) async fn resolve_queue_apparatus(
    state: &AppState,
    requested: &str,
) -> Result<QueueApparatusMetadata, AdminError> {
    let requested_id = parse_canonical_queue_apparatus_id(requested)?;
    let canonical = state
        .production_maps
        .resolve_canonical_apparatus(&requested_id)
        .await
        .map_err(production_map_error)?;
    Ok(queue_apparatus_metadata(&canonical))
}

fn queue_apparatus_metadata(canonical: &crate::core::apparatus_standard::RuntimeApparatusConfiguration) -> QueueApparatusMetadata {
    QueueApparatusMetadata {
        id: canonical.runtime.apparatus_id.clone(),
        display_name: canonical.runtime.display.display_name.clone(),
        operation: canonical.runtime.execution_profile.operation,
        qolip_scan_required: pechat::requires_qolip_scan(canonical),
    }
}

fn parse_canonical_queue_apparatus_id(requested: &str) -> Result<ApparatusId, AdminError> {
    ApparatusId::new(requested.trim().to_string())
        .map_err(|_| bad_request("canonical_apparatus_id_required"))
}

pub async fn production_map_queue_action(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AdminError> {
    let principal = authorize_any_capability(
        &state,
        &headers,
        &[
            Capability::AdminAccess,
            Capability::ProductionMapManage,
            Capability::ApparatusQueueManage,
        ],
    )
    .await?;
    if method != Method::POST {
        return Err(method_not_allowed());
    }
    let mut request: ApparatusQueueActionRequest = parse_json(&body)?;
    let pause = std::mem::take(&mut request.pause_id);
    let cycle = std::mem::take(&mut request.roll_cycle_id);
    let operation = std::mem::take(&mut request.operation_id);
    if request.apparatus.trim().is_empty() || request.order_id.trim().is_empty() {
        return Err(bad_request("apparatus and order_id are required"));
    }
    if !request.rezka_expected_epoch.is_empty()
        && request.rezka_expected_epoch != state.production_maps.snapshot_epoch()
    {
        return Err(conflict("rezka_output_cycle_conflict"));
    }
    let id = parse_canonical_queue_apparatus_id(&request.apparatus)?;
    let configuration = state.production_maps.resolve_order_apparatus(id.as_str(), &request.order_id)
        .await.map_err(production_map_error)?;
    if let Some(split) = request.waste_split {
        split.validate(&configuration, request.total_waste).map_err(production_map_error)?;
        if !(request.action == queue_state::ApparatusQueueAction::Complete || (request.action == queue_state::ApparatusQueueAction::Pause && request.worker_handoff)
            || request.action == queue_state::ApparatusQueueAction::Merge) || request.rezka_bosma_waste.is_some()
            || request.rezka_lamination_waste.is_some() || request.rezka_edge_waste.is_some()
        {
            return Err(bad_request("progress_input_invalid"));
        }
    }
    let apparatus = queue_apparatus_metadata(&configuration);
    if principal.role == PrincipalRole::RezkaMaster && (!apparatus.is_rezka()
        || !state.principal_assigned_apparatus(&principal).await.contains(&apparatus.id.to_string())
        || request.order_id.trim().starts_with("training-"))
    {
        return Err(forbidden());
    }
    let include_control = request.include_control;
    let input = QueueActionCommand::from_request(request, &apparatus, &principal)?;
    if let Some(training_result) = super::super::training::training_queue_action(
        &state,
        &principal,
        &input.apparatus,
        &input.order_id,
        input.action,
        &input.materials.legacy_barcode,
        &input.materials.barcodes,
        &input.progress.progress_batch_id,
        &input.progress.qr_payload,
        super::super::training::TrainingQueuePrintInput {
            driver_url: input.print.driver_url.clone(),
            printer: input.print.printer.clone(),
            print_mode: input.print.print_mode.clone(),
            print_transport: input.print.print_transport.clone(),
            progress_qty: input.progress.produced_qty,
            gross_qty: input.progress.gross_qty,
            finished_goods_kg: input.progress.finished_goods_kg,
            bobina_kg: input.progress.bobina_kg,
            return_ink_kg: input.progress.return_ink_kg,
            lamination_print_leftover_rolls: input.progress.lamination_print_leftover_rolls,
            lamination_film_leftover_rolls: input.progress.lamination_film_leftover_rolls,
            rezka_bosma_waste: input.progress.rezka_bosma_waste,
            rezka_lamination_waste: input.progress.rezka_lamination_waste,
            rezka_edge_waste: input.progress.rezka_edge_waste,
            waste_split: input.progress.waste_split,
            total_waste: input.progress.total_waste,
            finished_goods_meter: input.progress.finished_goods_meter,
            diameter: input.progress.diameter,
            returned_paint_items: input.completion.returned_paint_items.clone(),
            returned_paint_image_id: input.completion.returned_paint_image_id.clone(),
            description: input.progress.description.clone(),
            uom: input.print.submitted_uom.clone(),
            customer_name: input.print.customer_name.clone(),
            print_count: input.print.print_count,
        },
    )
    .await
    .map_err(super::super::training::training_workspace_error)?
    {
        return Ok(json_response(training_result));
    }
    let resume = if input.action == queue_state::ApparatusQueueAction::Resume
        && (!pause.is_empty() || !operation.is_empty())
    {
        let request = ResumeRequest::parse(&body, &input, &principal, pause, &operation)?;
        if let Some(reply) = request.check(&state, &principal, &headers, include_control).await? {
            return Ok(reply);
        }
        Some(request)
    } else {
        None
    };
    let result = queue_action_attempt(
        &state, &principal, &headers, &body, input, apparatus, include_control,
        resume.as_ref(), cycle, operation,
    ).await;
    // Another ERP instance can commit between the first lookup and any
    // preflight check (including mold and material validation).
    if result.is_err() && let Some(request) = resume
        && let Some(reply) = request.check(&state, &principal, &headers, include_control).await?
    {
        return Ok(reply);
    }
    result
}

async fn queue_action_attempt(
    state: &AppState,
    principal: &Principal,
    headers: &HeaderMap,
    body: &Bytes,
    mut input: QueueActionCommand,
    apparatus: QueueApparatusMetadata,
    include_control: bool,
    resume: Option<&ResumeRequest>,
    cycle: String,
    operation: String,
) -> Result<Response, AdminError> {
    if input.action == queue_state::ApparatusQueueAction::Start {
        state
            .production_maps
            .validate_print_preflight_start(
                &input.apparatus,
                &input.order_id,
                &input.print_preflight_hold_id,
            )
            .await
            .map_err(production_map_error)?;
    }
    let assigned_apparatus = state.principal_assigned_apparatus(principal).await;
    if let Some(confirmation) = &input.qolip_confirmation {
        let is_admin = state.admin.principal_has_admin_workspace_access(principal).await;
        if !is_admin && !queue_state::apparatus_matches_assigned(&input.apparatus, &assigned_apparatus) {
            return Err(bad_request("apparatus_not_assigned"));
        }
        if input.action == queue_state::ApparatusQueueAction::Resume
            && !state.production_maps.qolip_validation_required_for_action(
                &input.apparatus, &input.order_id, input.action,
            ).await.map_err(production_map_error)? {
            return Err(bad_request("qolip_confirmation_invalid"));
        }
        input.materials.qolip_codes = super::qolip_start::resolve_automatic_codes(
            state, principal, &apparatus, &input.order_id, confirmation,
        ).await?;
    }
    if input.action == queue_state::ApparatusQueueAction::Resume && resume.is_none() {
        return Err(conflict("resume_pause_required"));
    }
    let _queue_action_guard = state.production_maps.queue_progress_action_guard(
        &input.apparatus, input.action, &input.progress,
        &input.materials.scan_barcodes, &input.materials.qolip_codes,
    ).await.map_err(production_map_error)?;
    let assigned_apparatus = state.principal_assigned_apparatus(principal).await;
    let material_start_required = input.action == queue_state::ApparatusQueueAction::Start
        || state.production_maps.requires_material_reacquisition_for_action(
            &input.apparatus, &input.order_id, input.action,
        ).await.map_err(production_map_error)?;
    let (usable_material_barcodes, mut state_material_barcodes) = if material_start_required {
        let (usable, staged) = super::raw_materials::start_material_barcodes(
            state, &input.order_id, &input.apparatus,
        ).await?;
        for barcode in &input.materials.scan_barcodes {
            if !barcode.trim().is_empty() && !usable.iter().any(|candidate| candidate.eq_ignore_ascii_case(barcode.trim())) {
                return Err(production_map_error(ProductionMapError::RawMaterialStockUnavailable));
            }
        }
        (usable, staged)
    } else {
        (Vec::new(), Vec::new())
    };
    state_material_barcodes.retain(|barcode| usable_material_barcodes.iter()
        .any(|usable| usable.eq_ignore_ascii_case(barcode)));
    let preflight = validate_queue_action_preflight(&input, &apparatus)?;
    let returned_paint_report = prepare_returned_paint_report(
        state,
        principal,
        &input,
        preflight.returned_paint_requested,
    )
    .await?;
    let returned_paint_report_attached = returned_paint_report.is_some();
    let return_ink_kg = effective_return_ink_kg(&input, returned_paint_report.as_ref())?;
    match plan_queue_action(
        &mut input,
        &apparatus,
        return_ink_kg,
        returned_paint_report_attached,
        preflight.freeze_safe_stop_with_issue,
    )? {
        QueueActionDecision::RequestCompletion {
            note,
            zero_metric_codes,
        } => {
            let result = state
                .production_maps
                .request_completion_with_issue(
                    &input.apparatus,
                    &input.order_id,
                    &assigned_apparatus,
                    queue_action_actor(principal),
                    &note,
                    zero_metric_codes,
                    returned_paint_report,
                )
                .await
                .map_err(production_map_error)?;
            let mut response = serde_json::json!({
                "ok": true,
                "rev": state.production_maps.snapshot_revision(),
                "epoch": state.production_maps.snapshot_epoch(),
                "states": result.states,
                "session": null,
                "progress_event": null,
                "progress_batch": null,
                "print": null,
                "completion_request": result.completion_request,
            });
            if include_control {
                response["control_state"] = serde_json::json!(queue_action_response_control(
                    state, principal, headers, &input.apparatus, &input.order_id,
                ).await);
            }
            Ok(json_response(response))
        }
        QueueActionDecision::Execute => {
            let roll = RollRequest::parse(body, &input, &apparatus, principal, cycle, operation)?;
            if let Some(request) = &roll {
                if !queue_state::apparatus_matches_assigned(&input.apparatus, &assigned_apparatus) {
                    return Err(bad_request("apparatus_not_assigned"));
                }
                if let Some(reply) = request.replay(state, principal, headers, include_control).await? {
                    return Ok(reply);
                }
            }
            let result = execute_queue_action(
                resume,
                roll.as_ref(),
                state,
                principal,
                headers,
                include_control,
                input,
                &apparatus,
                assigned_apparatus,
                state_material_barcodes,
                material_start_required,
                returned_paint_report,
            )
            .await;
            // A second server can commit after the first lookup and before
            // this writer prepares or acquires PostgreSQL's order lock.
            if result.is_err() && let Some(request) = &roll
                && let Some(reply) = request.replay(state, principal, headers, include_control).await?
            {
                return Ok(reply);
            }
            result
        }
    }
}

include!("queue_action_execution.rs");
include!("queue_action_response_control.rs");
include!("queue_action_rules.rs");
include!("queue_action_completion_support.rs");
include!("queue_action_tests.rs");
