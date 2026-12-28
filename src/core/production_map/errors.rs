use thiserror::Error;

#[derive(Debug, Clone, Error, PartialEq, Eq)]
pub enum ProductionMapError {
    #[error("final roll counter required")]
    LayerRollCounterOpen,
    #[error("reactivation denied: {0}")]
    ReactivationDenied(String),
    #[error("template identity belongs to another SKU or owner")]
    TemplateIdentityConflict,
    #[error("print side changed since the order was opened")]
    PrintSideChanged,
    #[error("map id is required")]
    MissingId,
    #[error("product code is required")]
    MissingProductCode,
    #[error("map title is required")]
    MissingTitle,
    #[error("map needs one start node")]
    MissingStart,
    #[error("map needs one end node")]
    MissingEnd,
    #[error("duplicate node id: {0}")]
    DuplicateNode(String),
    #[error("order number already belongs to another zakaz")]
    DuplicateOrderNumber,
    #[error("order number cannot be changed")]
    OrderNumberImmutable,
    #[error("order number sequence is exhausted")]
    OrderNumberExhausted,
    #[error("edge references missing node: {0}")]
    MissingEdgeNode(String),
    #[error("map has a cycle")]
    Cycle,
    #[error("formula target is required")]
    MissingFormulaTarget,
    #[error("formula expression is required")]
    MissingFormulaExpression,
    #[error("invalid formula target: {0}")]
    InvalidFormulaTarget(String),
    #[error("invalid formula expression: {0}")]
    InvalidFormulaExpression(String),
    #[error("map not found")]
    MapNotFound,
    #[error("order quantity must be positive")]
    InvalidOrderQty,
    #[error("invalid print val size")]
    InvalidPrintValSize,
    #[error("Flexo lak ulanishi ishlab chiqarish mapiga mos kelmadi")]
    InvalidFlexoLakRoute,
    #[error("node quantity must be positive: {0}")]
    InvalidNodeQty(String),
    #[error("invalid location: {0}")]
    InvalidLocation(String),
    #[error("unknown formula variable: {0}")]
    UnknownFormulaVariable(String),
    #[error("formula division by zero")]
    FormulaDivisionByZero,
    #[error("condition needs true and false branches")]
    MissingConditionBranch,
    #[error("order is not allowed on the target apparatus")]
    MoveNotAllowed,
    #[error("started order requires an apparatus transfer")]
    StartedOrderMoveRequiresTransfer,
    #[error("started production map stages cannot be changed")]
    StartedProductionMapStageLocked,
    #[error("production map changed since it was opened for editing")]
    MapEditConflict,
    #[error("Buyurtma Calculate qiymatlarini faqat Buyurtmani tahrirlash orqali o‘zgartirish mumkin")]
    OpenedOrderCalculationLocked,
    #[error("apparatus transfer reason is required")]
    ApparatusTransferReasonRequired,
    #[error("apparatus transfer requires a stable idempotency key")]
    ApparatusTransferIdempotencyRequired,
    #[error("apparatus transfer idempotency key belongs to another request")]
    ApparatusTransferIdempotencyConflict,
    #[error("apparatus transfer is allowed only for a paused order")]
    ApparatusTransferOrderNotPaused,
    #[error("apparatus transfer session was not found")]
    ApparatusTransferSessionNotFound,
    #[error("apparatus transfer progress batch was not found")]
    ApparatusTransferProgressNotFound,
    #[error("apparatus transfer session does not match the paused order")]
    ApparatusTransferSessionMismatch,
    #[error("apparatus transfer progress batch does not match the paused session")]
    ApparatusTransferProgressMismatch,
    #[error("apparatus transfer target already contains the order")]
    ApparatusTransferTargetConflict,
    #[error("store failed")]
    StoreFailed,
    #[error("queue action is not allowed")]
    QueueActionNotAllowed,
    #[error("queue reorder input is invalid")]
    QueueReorderInvalid,
    #[error("queue changed; reload before reordering")]
    QueueReorderConflict,
    #[error("frozen orders cannot be reordered")]
    QueueReorderFrozen,
    #[error("active order prevents this reorder")]
    QueueReorderBlocked,
    #[error("queue reorder key belongs to another request")]
    QueueReorderIdempotencyConflict,
    #[error("print preflight is active on the apparatus")]
    PrintPreflightActive,
    #[error("print preflight was not found")]
    PrintPreflightNotFound,
    #[error("print preflight is not ready for this action")]
    PrintPreflightNotReady,
    #[error("print preflight action is not allowed")]
    PrintPreflightActionNotAllowed,
    #[error("queue sequence order was not found: {0}")]
    QueueSequenceOrderNotFound(String),
    #[error("queue sequence order is not assigned to the apparatus: {0}")]
    QueueSequenceApparatusMismatch(String),
    #[error("order has not started")]
    OrderNotStarted,
    #[error("order is already completed")]
    OrderAlreadyCompleted,
    #[error("order freeze acknowledgement is pending")]
    OrderFreezeRequested,
    #[error("order is frozen")]
    OrderFrozen,
    #[error("order control action is not allowed")]
    OrderControlActionNotAllowed,
    #[error("active worker session for freeze request was not found")]
    OrderFreezeTargetNotFound,
    #[error("multiple active worker sessions exist for freeze request")]
    OrderFreezeTargetAmbiguous,
    #[error("freeze request does not belong to this worker session")]
    OrderFreezeRequestMismatch,
    #[error("order cannot be deleted")]
    OrderDeleteBlocked(Vec<super::types::OrderDeleteBlocker>),
    #[error("previous production stage is not completed")]
    PreviousStageNotCompleted,
    #[error("apparatus is not assigned to this operator")]
    ApparatusNotAssigned,
    #[error("order width exceeds the canonical apparatus capability")]
    ApparatusWidthExceedsCapability,
    #[error("order width is below the canonical apparatus capability")]
    ApparatusWidthBelowCapability,
    #[error("order roll count exceeds the canonical apparatus capability")]
    ApparatusRollCountExceedsCapability,
    #[error("apparatus queue policy is locked")]
    ApparatusQueuePolicyLocked,
    #[error("raw material input is invalid")]
    RawMaterialInvalidInput,
    #[error("raw material group is not allowed for this order")]
    RawMaterialGroupNotAllowed,
    #[error("raw material group matches multiple apparatus")]
    RawMaterialGroupAmbiguous(Vec<String>),
    #[error("raw material is already assigned")]
    RawMaterialAlreadyAssigned,
    #[error("raw material is already assigned to this order")]
    RawMaterialAlreadyAssignedToOrder,
    #[error("raw material assignment is required")]
    RawMaterialAssignmentNotFound,
    #[error("raw material assignment cannot be unlinked after stock is used")]
    RawMaterialAssignmentLocked,
    #[error("raw material stock is unavailable")]
    RawMaterialStockUnavailable,
    #[error("raw material can only be received while the order is active")]
    RawMaterialOrderNotActive,
    #[error("qolip location not found")]
    QolipLocationNotFound,
    #[error("qolip does not match order product")]
    QolipCodeMismatch,
    #[error("qolip is already in use by another apparatus")]
    QolipAlreadyInUse,
    #[error("an order mold is in peredelka")]
    QolipInRework,
    #[error("an order mold is in transfer")]
    QolipInTransfer,
    #[error("automatic mold confirmation is disabled")]
    QolipAutomaticConfirmationDisabled,
    #[error("mold confirmation policy changed")]
    QolipPolicyChanged,
    #[error("mold set changed since automatic confirmation")]
    QolipSetChanged,
    #[error("qolip stock is insufficient")]
    QolipInsufficientStock,
    #[error("qolip location identity does not match")]
    QolipLocationIdentityMismatch,
    #[error("raw material scan is required")]
    RawMaterialScanRequired,
    #[error("raw material scan does not match assigned material")]
    RawMaterialMismatch,
    #[error("raw material has not been staged at the apparatus state")]
    RawMaterialStateNotReady,
    #[error("all raw materials staged at the apparatus state must be scanned")]
    RawMaterialScanIncomplete,
    #[error("raw material group requirements are not met")]
    RawMaterialRequirementNotMet,
    #[error("raw material roll size is missing")]
    RawMaterialRollSizeMissing,
    #[error("raw material roll size does not match order width")]
    RawMaterialRollSizeMismatch,
    #[error("progress input is invalid")]
    ProgressInputInvalid,
    #[error("bobina weight cannot exceed measured gross weight")]
    BobinaExceedsGross,
    #[error("previous stage progress qr is required")]
    ProgressQrRequired,
    #[error("merge input qr is required")]
    MergeInputRequired,
    #[error("merge input is already the active input")]
    MergeInputSame,
    #[error("merge input has already been used")]
    MergeInputAlreadyUsed,
    #[error("merge input does not match this order and production stage")]
    MergeInputNotAccepted,
    #[error(
        "merge input kadr count {scanned_kadr_count} does not match active input kadr count {active_kadr_count}"
    )]
    MergeInputFrameCountMismatch {
        active_kadr_count: usize,
        scanned_kadr_count: usize,
    },
    #[error("bosma completion metrics are required")]
    BosmaCompletionMetricsRequired,
    #[error("laminatsiya completion metrics are required")]
    LaminatsiyaCompletionMetricsRequired,
    #[error("laminatsiya astatka metrics are required")]
    LaminatsiyaAstatkaMetricsRequired,
    #[error("lamination remainder source or its weight/length basis is missing")]
    LaminationRemainderSourceMissing,
    #[error("more than one mounted roll matches a lamination remainder")]
    LaminationRemainderSourceAmbiguous,
    #[error("rezka astatka metrics are required")]
    RezkaAstatkaMetricsRequired,
    #[error("rezka progress metrics are required")]
    RezkaProgressMetricsRequired,
    #[error("rezka kadr count is required")]
    RezkaKadrCountRequired,
    #[error("rezka frame groups must be positive and match kadr count")]
    InvalidRezkaFrameGroups,
    #[error("rezka frame input count does not match kadr count")]
    RezkaFrameCountMismatch,
    #[error("Rezka output cycle changed or a recorded roll was edited")]
    RezkaOutputCycleConflict,
    #[error("output exceeds scanned WIP capacity")]
    WipOutputLimit { meters: bool, input: i128, used: i128, requested: i128 },
    #[error("Rezka output exceeds the scanned net weight and requires confirmation")]
    RezkaNetConfirmationRequired(serde_json::Value),
    #[error("output cannot be moved to this input")]
    WipMoveDenied,
    #[error("Rezka bobina mode changed or the current mode requires a bobina weight")]
    RezkaBobinaModeChanged(bool),
    #[error("rezka final roll is required")]
    RezkaFinalRollRequired,
    #[error("QR matches more than one production item")]
    WarehouseQrAmbiguous,
    #[error("warehouse WIP changed; scan again")]
    WarehouseWipConflict,
    #[error("progress batch not found")]
    ProgressBatchNotFound,
    #[error("progress batch does not match previous stage")]
    ProgressBatchNotAccepted,
    #[error("the WIP producer occurrence cannot be resolved")]
    WipRouteSourceUnresolved,
    #[error("the WIP destination occurrence cannot be resolved")]
    WipRouteDestinationUnresolved,
    #[error("the WIP route has more than one possible stage occurrence")]
    WipRouteAmbiguous,
    #[error("the WIP route changed; scan the unchanged QR again")]
    WipRouteChanged,
    #[error("progress batch was already used at {apparatus_name}")]
    ProgressBatchAlreadyUsed { apparatus_name: String },
    #[error("progress batch is in use at {apparatus_name}")]
    ProgressBatchInUse { apparatus_name: String },
    #[error("progress batch cannot resume")]
    ProgressBatchNotResumable,
    #[error("progress batch correction reason is required")]
    ProgressBatchCorrectionReasonRequired,
    #[error("progress batch correction is forbidden")]
    ProgressBatchCorrectionForbidden,
    #[error("progress batch can no longer be corrected")]
    ProgressBatchCorrectionLocked,
    #[error("progress batch correction revision conflicts")]
    ProgressBatchCorrectionConflict,
    #[error("progress batch correction has no changes")]
    ProgressBatchCorrectionUnchanged,
    #[error("opening WIP input is invalid")]
    OpeningWipInvalidInput,
    #[error("opening WIP entry apparatus is not the first production-map apparatus")]
    OpeningWipEntryMismatch,
    #[error("opening WIP current location is not a production-map apparatus")]
    OpeningWipLocationMismatch,
    #[error("opening WIP source apparatus is not the selected production-map stage")]
    OpeningWipSourceMismatch,
    #[error("opening WIP source apparatus has no next production-map stage")]
    OpeningWipSourceFinalStage,
    #[error("opening WIP target production-map stage is already completed")]
    OpeningWipTargetStageAlreadyCompleted,
    #[error("opening WIP cannot be added after the order has started")]
    OpeningWipOrderAlreadyStarted,
    #[error("opening WIP idempotency key belongs to another request")]
    OpeningWipIdempotencyConflict,
    #[error("opening WIP batch cannot be deleted after it has been used")]
    OpeningWipDeleteLocked,
    #[error("opening WIP batch deletion is forbidden")]
    OpeningWipDeleteForbidden,
    #[error("paddon input is invalid")]
    PaddonInvalidInput,
    #[error("a paddon cannot mix peremotka and normal rolls")]
    PaddonRollKindConflict,
    #[error("paddon is locked after QR printing")]
    PaddonLocked,
    #[error("another worker's paddon cannot be unlocked without free movement permission")]
    PaddonUnlockForbidden,
    #[error("moving another worker's paddon requires free movement permission")]
    PaddonTransferForbidden,
    #[error("select an active paddon before recording a cutting output")]
    ActivePaddonRequired,
    #[error("paddon changed; scan again")]
    PaddonReceiptConflict,
    #[error("paddon already received")]
    PaddonAlreadyReceived,
    #[error("paddon code sequence is exhausted")]
    PaddonCodeExhausted,
    #[error("paddon was not found")]
    PaddonNotFound,
    #[error("paddon is not empty or has activity history")]
    PaddonDeleteLocked,
    #[error("progress batch is already assigned to another paddon")]
    PaddonItemAlreadyAssigned,
    #[error("progress batch is not assigned to this paddon")]
    PaddonItemNotAssigned,
    #[error("capacity profile is invalid")]
    CapacityProfileInvalid,
    #[error("capacity profile was not found")]
    CapacityProfileNotFound,
    #[error("apparatus does not support the requested capability")]
    CapabilityNotSupported,
    #[error("apparatus capability level is insufficient")]
    CapabilityLevelInsufficient,
    #[error("apparatus capacity is fully reserved")]
    CapacityConflict,
    #[error("apparatus has no working window for the requested duration")]
    CapacityNoWorkingWindow,
    #[error("apparatus is unavailable during the requested time")]
    CapacityUnavailable,
    #[error("schedule reservation input is invalid")]
    ScheduleInputInvalid,
    #[error("schedule reservation idempotency key conflicts with another order")]
    ScheduleIdempotencyConflict,
    #[error("schedule reservation was not found")]
    ScheduleReservationNotFound,
    #[error("schedule reservation cannot be cancelled")]
    ScheduleReservationLocked,
}
