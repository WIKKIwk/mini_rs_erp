use super::*;
use crate::core::apparatus_standard::{
    ApparatusCapacity, ApparatusId, ApparatusOperationalPolicies, CanonicalApparatusPatch,
    QueueDiscipline,
};
use crate::core::auth::models::{Principal, PrincipalRole};
use crate::core::calculate_orders::{
    CalculateOrderError, CalculateOrderTemplate, owner_key, validate_template,
};
use crate::core::formula::{CalculateRequest, calculate_with_material_catalog};
use crate::core::gscale::models::{
    ProgressLabelPrintRequest, RawMaterialStockDeleteInput, RawMaterialStockEntry,
    RawMaterialStockUpdateInput,
};
use crate::core::production_map::{
    ApparatusDowntime, ApparatusScheduleCancelRequest, ApparatusScheduleRequest,
    CompletionRequestDecision, MaterialScanProgressAction, OpeningWipBatchStatus,
    OpeningWipCreateInput, OpeningWipQuery, OrderProgressBatchWipStatus,
    ProductionMapApparatusTransferRequest, ProductionMapBatchMoveRequest, ProductionMapDefinition,
    ProductionMapError, ProductionMapMoveRequest, ProductionMapNodeKind, ProductionMapRunRequest,
    QueueActionActor, QueueProgressInput, RawMaterialAssignment, RawMaterialAssignmentDeleteInput,
    RawMaterialAssignmentInput, RawMaterialStockTransition, RawMaterialStockTransitionKind,
    RezkaFrameProgressInput, TrustedQolipStartValidation, WipProgressBatchQuery, automatic,
    queue_state,
};
use crate::google_sheets::is_sheet_order_map;

mod astatka;
mod layer_remainders;
pub use layer_remainders::{production_map_layer_remainders, production_map_layer_remainder_reprint};
mod lamination_settings;
pub use lamination_settings::production_map_lamination_settings;
mod rezka_net_settings;
pub use rezka_net_settings::production_map_rezka_net_settings;
mod qolip_start;
pub use qolip_start::production_map_qolip_start_settings;
mod completion;
pub(crate) mod order_page;
pub use order_page::{production_map_order_page, production_map_closed_order_detail};
mod supply_tasks;
pub use supply_tasks::{production_tasks_window, production_tasks_live};
pub(crate) use supply_tasks::SupplyTasksHub;
mod page_live;
pub(crate) use page_live::{PageLiveHub, diff as diff_page_fields, MAX_DELTA_BYTES};
mod live_delta;
pub(crate) mod split_live;
mod live_feed;
mod live_hub;
pub(crate) mod sequence_delta;
pub(crate) use live_hub::StateLiveHub;
mod worker_snapshot;
mod helpers;
pub(super) use helpers::production_map_error;
mod move_run;
mod opening_wip;
mod output_stats;
mod report;
pub use report::report_routes;
pub use output_stats::production_map_output_stats;
mod order_control;
mod order_scan_bootstrap;
mod participants;
pub use participants::production_map_stage_participants;
mod rezka_output_report;
mod order_alerts;
pub use order_alerts::production_map_order_alert;
mod order_image;
mod paddons;
mod paddon_print_lock;
mod paddon_management;
mod paddon_transfer;
pub use paddon_transfer::production_map_paddon_items_transfer;
mod print_preflight;
mod progress_qr;
mod qolip_validation;
mod queue_actions;
mod re_pause;
mod temporary_pause;
mod cancel_start;
mod scanned_wip;
pub use scanned_wip::{production_map_move_wip_output, production_map_scanned_wips, production_map_return_scanned_wip};
pub use cancel_start::production_map_cancel_start;
pub use temporary_pause::production_map_temporary_pause;
mod reactivation;
pub use reactivation::{pending_material_returns, accept_material_return, production_map_reactivation, production_map_reactivation_preview, production_map_reactivation_reclose};
pub use re_pause::production_map_re_pause;
mod raw_material_details;
mod material_link_requests;
pub use material_link_requests::material_link_requests;
mod layer_roll_readings;
pub use layer_roll_readings::layer_roll_readings;
mod worker_material_use;
pub use worker_material_use::worker_material_use;
pub(crate) use raw_materials::validate_receipt_order_assignment;
mod raw_material_reprint;
mod raw_materials;
mod raw_material_start_receipt;
pub use raw_material_start_receipt::raw_material_start_receipt;
mod wip;
mod warehouse_qr;
pub use warehouse_qr::{werka_qr_preview, werka_wip_receive};

pub use self::astatka::{
    production_map_bosma_astatka, production_map_laminatsiya_astatka, production_map_rezka_astatka,
};
pub use self::completion::{
    production_map_closed_orders, production_map_completed_orders,
    production_map_completion_request_decision, production_map_completion_request_decisions,
    production_map_completion_requests, production_map_live,
};
use self::helpers::*;
pub use self::move_run::{
    production_map_apparatus_transfer, production_map_move, production_map_move_batch,
    production_map_run,
};
pub use self::opening_wip::{
    opening_wip_audit,
    production_map_opening_wip, production_map_opening_wip_lookup,
    production_map_opening_wip_print, production_map_opening_wip_qr_report,
};
pub use self::order_control::production_map_order_control;
pub use self::order_image::production_map_order_image_view;
pub use self::order_scan_bootstrap::production_map_order_scan_bootstrap;
pub use self::rezka_output_report::production_map_rezka_output_report;
pub use self::paddon_print_lock::{production_map_paddon_print_confirm, production_map_paddon_next, production_map_paddon_unlock};
pub use self::paddon_management::production_map_paddon_management_settings;
pub use self::paddons::{
    production_map_paddon_delete,
    production_map_active_paddon,
    production_map_paddon_create, production_map_paddon_detail, production_map_paddon_item_add,
    production_map_paddon_item_remove, production_map_paddon_items_add,
    production_map_paddon_items_remove, production_map_paddon_qr_print,
    production_map_paddon_qr_report, production_map_paddons,
};
pub use self::progress_qr::{
    production_map_progress_batch_correct, production_map_progress_qr_history,
    production_map_progress_qr_lookup, production_map_progress_qr_report,
    production_map_progress_qr_reprint,
};
pub use self::qolip_validation::production_map_qolip_validate;
pub use self::queue_actions::production_map_queue_action;
pub use self::print_preflight::production_map_print_preflight;
pub use self::raw_material_reprint::{
    raw_material_stock_reprint_confirm, raw_material_stock_reprint_prepare,
};
pub use self::raw_materials::{
    raw_material_assignment_candidate_orders, raw_material_assignment_candidates,
    raw_material_assignment_diagnostics, raw_material_assignment_lookup,
    raw_material_assignment_orders, raw_material_assignments, raw_material_history,
    raw_material_intake, raw_material_intake_candidates, raw_material_rules,
    raw_material_start_requirements, raw_material_stock,
};
pub use self::wip::{production_map_finished_goods_receive, production_map_wip_batches};
pub use self::wip::{werka_paddon_preview, werka_paddon_receive};

include!("production_maps_parts/part_01.rs");
include!("production_maps_parts/part_02.rs");
