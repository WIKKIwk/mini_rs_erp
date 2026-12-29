#[path = "queue/apparatus.rs"]
mod apparatus;
mod apparatus_resolver;
pub mod automatic;
pub(crate) mod flexo_lak;
mod capacity;
pub mod chain;
mod compiler;
mod errors;
mod layout;
#[path = "compiler/formula.rs"]
mod formula;
#[path = "compiler/formula_parser.rs"]
mod formula_parser;
#[path = "materials/implementation.rs"]
pub mod materials;
#[path = "materials/support.rs"]
mod materials_support;
#[cfg(any(test, feature = "verification"))]
mod memory_store;
mod opening_wip;
mod opening_wip_audit;
pub use opening_wip_audit::{OpeningWipAudit, OpeningWipCancellation};
mod participants;
pub use participants::StageParticipant;
pub mod output_stats;
pub(crate) mod layer_remainder;
pub use layer_remainder::{LaminationSettings, LaminationLabelSettingsPatch, LaminationRemainderWeights, LaminationRemainderSourceRevision, LayerRemainderInput, LayerRemainderSource, LayerRemainderRecord, LayerRemainderRawStock};
#[path = "pechat/implementation.rs"]
pub mod pechat;
pub(crate) mod resume_guard;
pub(crate) mod roll_output;
mod waste_split;
pub use waste_split::WasteSplit;
mod prepared_queue_action;
pub(crate) mod re_pause;
pub use re_pause::ResumePauseControl;
pub(crate) mod temporary_pause;
pub use temporary_pause::TemporaryPauseControl;
pub(crate) mod cancel_start;
pub use cancel_start::CancelStartControl;
pub(crate) mod scanned_wip;
mod wip_usage;
pub(crate) use wip_usage::WipUsage;
pub use scanned_wip::{ScannedWipInput, ScannedWipReturn};
pub(crate) mod reactivation;
pub use reactivation::{ReactivationSelector, ReactivationTarget, ReactivationPreview, ReactivationRecloseControl, ReactivationRecloseTarget, MaterialReturnConfirmation, PendingMaterialReturn};
mod print_preflight;
mod qolip_start;
pub use qolip_start::{AutomaticQolipConfirmation, QolipStartSettings, automatic_qolip_set_fingerprint};
#[path = "progress_session/mod.rs"]
mod progress;
mod queue;
pub mod queue_state;
mod service;
mod sequence_move;
pub use sequence_move::{SequenceMove, SequenceMoveResult, SequenceMoveState};
#[path = "astatka/service.rs"]
mod service_astatka;
#[path = "astatka/lamination_shift.rs"]
mod service_lamination_astatka_shift;
pub use service_lamination_astatka_shift::{
    LaminatsiyaAstatkaCommitResult, LaminatsiyaAstatkaLayerInput,
    LaminatsiyaAstatkaShiftInput, LaminatsiyaAstatkaSnapshot,
};
#[path = "astatka/bosma.rs"]
mod service_bosma_astatka;
pub use service_bosma_astatka::BosmaAstatkaReport;
mod service_audit;
#[cfg(test)]
pub(crate) use service_audit::full_duplicate_qr_audit;
#[path = "progress_session/service_completion.rs"]
mod service_completion;
#[path = "capacity/service.rs"]
mod service_capacity;
#[path = "capacity/scheduler.rs"]
mod service_capacity_scheduler;
#[path = "catalog/service.rs"]
mod service_maps;
mod service_opening_wip;
#[path = "order_control/service.rs"]
mod service_order_control;
#[path = "progress_session/service_progress.rs"]
mod service_progress;
pub use service_progress::MoveWipWrite;
#[path = "progress_session/service_progress_correction.rs"]
mod service_progress_correction;
pub(crate) use service_progress_correction::{correct_recorded_rezka_frame, rezka_reference_frame_index};
#[path = "progress_session/service_progress_metrics.rs"]
mod service_progress_metrics;
#[path = "progress_session/service_progress_support.rs"]
mod service_progress_support;
#[path = "paddon/service.rs"]
mod service_paddon;
#[path = "paddon/weights.rs"]
pub(crate) mod paddon_weights;
pub(crate) mod rezka_weight;
#[path = "paddon/receive.rs"]
mod service_paddon_receive;
pub(crate) use service_paddon_receive::{validate_receipt_retry, paddon_snapshot_token};
#[path = "qolip/service.rs"]
mod service_qolip;
#[path = "queue/support.rs"]
mod service_queue_support;
pub(crate) use service_queue_support::nearest_allowed_sequence;
#[path = "transfer/service.rs"]
mod service_transfer;
#[path = "wip/service.rs"]
mod service_wip;
#[path = "wip/warehouse.rs"]
mod warehouse_wip;
pub use warehouse_wip::{WarehouseWipSnapshot, WarehouseWipReceiveWrite, WarehouseWipReceipt};
mod store_port;
pub(crate) mod stage_execution;
pub use stage_execution::{StageAstatkaReport, StageWorkControl, StageWorkReport, StageWorkStatus};
mod types;
pub(crate) mod map_edit;
pub(crate) mod wip_route;
pub use wip_route::WipInputRoute;

#[cfg(test)]
pub(crate) use apparatus_resolver::TestCanonicalApparatusResolver;
pub use apparatus_resolver::{CanonicalApparatusResolver, CanonicalServiceApparatusResolver};
pub use capacity::*;
pub use compiler::{compile_map, run_map_with_variables};
#[cfg(test)]
pub use materials::ApparatusMaterialRuleUpsert;
pub use materials::{
    ApparatusMaterialRequirementGroup, ApparatusMaterialRule, MaterialScanProgressAction,
    RawMaterialAssignment, RawMaterialAssignmentDeleteInput, RawMaterialAssignmentInput,
    RawMaterialStartPolicy, RawMaterialStartRequirements, TrustedQolipStartValidation,
};
pub(crate) use materials_support::parse_material_barcodes;
#[cfg(any(test, feature = "verification"))]
pub use memory_store::MemoryProductionMapStore;
pub use opening_wip::*;
pub(crate) use progress::progress_label_item_name;
pub(crate) use progress::{
    derive_production_order_lifecycle_with_stage_events, ProductionStageLifecycleEvent,
    derive_production_order_operational_status,
};
pub(crate) use progress::{progress_batch_id, progress_qr_payload};
pub(crate) use queue::{
    QueueActionPolicyInput, QueueActionPolicyProfile, allowed_actions_for_control,
};
pub use service::{
    PreparedApparatusQueueAction, ProductionMapLiveDelta, ProductionMapLiveEvent,
    ProductionMapLiveSnapshot, ProductionMapService,
};
pub use print_preflight::{PrintPreflightHold, PrintPreflightStatus};
pub(crate) use service_progress_metrics::{
    bosma_completion_metrics_are_complete, laminatsiya_completion_metrics_are_complete,
    reported_waste_kg,
};
pub(crate) use store_port::validate_queue_progress_write;
pub use store_port::{
    ProductionMapApparatusTransferWrite, ProductionMapStorePort, QueueActionProgressWrite, QueueClaimInputs, SnapshotQueues,
    QueueActionProgressWriteResult, RawMaterialStockTransition, RawMaterialStockTransitionKind,
};
pub use types::*;

#[cfg(test)]
mod tests;

#[cfg(feature = "verification")]
#[doc(hidden)]
pub mod verification_stage_work;
