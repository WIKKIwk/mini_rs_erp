//! Cross-role regressions use the real queue service and an isolated memory store.
//! Durable receipts, concurrent writes and database triggers are tested separately.
use super::*;
use crate::core::production_map::{re_pause, store_port::StoreResult};
use queue_state::{ApparatusQueueAction as Action, ApparatusQueueOrderState as State};
use serde_json::{Value, json};

mod cancel;
mod finish;
mod resume;
mod start;
mod temporary;

const ORDER: &str = "zakaz-cross-cut";
const CUT: &str = REZKA_ID;
const PRESS: &str = PECHAT_7_ID;
const SESSION: &str = "cross-cut-session";

type Worker = (&'static str, &'static str);
const A1: Worker = ("aparatchi", "ap-1");
const A2: Worker = ("aparatchi", "ap-2");
const A3: Worker = ("aparatchi", "ap-3");
const R1: Worker = ("rezka_master", "rz-1");
const R2: Worker = ("rezka_master", "rz-2");
const R3: Worker = ("rezka_master", "rz-3");

fn actor((role, employee): Worker) -> QueueActionActor {
    QueueActionActor {
        role: role.into(),
        ref_: employee.into(),
        display_name: format!("Employee {employee}"),
    }
}

// MemoryProductionMapStore intentionally does not advertise durable Resume
// support. Turn it on only in this test adapter. Do not implement a second
// authorization, transition or retry policy here.
struct CheckpointStore {
    data: MemoryProductionMapStore,
    writes: std::sync::Mutex<Vec<QueueActionProgressWrite>>,
    re_pause_calls: AtomicUsize,
}

macro_rules! forward {
    ($($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty;)+) => {
        #[async_trait]
        impl ProductionMapStorePort for CheckpointStore {
            $(async fn $name(&self, $($arg: $ty),*) -> StoreResult<$ret> {
                self.data.$name($($arg),*).await
            })+

            fn supports_resume_pause(&self) -> bool { true }
            fn supports_temporary_pause(&self) -> bool { self.data.supports_temporary_pause() }

            async fn put_apparatus_queue_states_with_event_and_progress(
                &self, write: &QueueActionProgressWrite,
            ) -> StoreResult<QueueActionProgressWriteResult> {
                let result = self.data.put_apparatus_queue_states_with_event_and_progress(write).await?;
                self.writes.lock().unwrap().push(write.clone());
                Ok(result)
            }

            async fn re_pause_resumed_work(
                &self, apparatus: &str, order: &str, resume_id: &str,
                actor: &QueueActionActor, assigned: &[String],
            ) -> StoreResult<()> {
                self.re_pause_calls.fetch_add(1, Ordering::Relaxed);
                let current = self.active_order_run_session(apparatus, order).await?
                    .ok_or(ProductionMapError::QueueActionNotAllowed)?;
                let states = self.apparatus_queue_states().await?.remove(apparatus).unwrap();
                let policy = self.writes.lock().unwrap().last().unwrap().event.policy;
                let write = re_pause::cancellation_write(&current, resume_id, actor, assigned, states, policy)?;
                self.put_apparatus_queue_states_with_event_and_progress(&write).await?;
                Ok(())
            }
        }
    }
}

forward! {
    temporarily_pause_work(apparatus: &str, order: &str, session: &str, token: &str,
        actor: &QueueActionActor, assigned: &[String], policy: ApparatusQueuePolicy) -> ();
    maps() -> Vec<ProductionMapDefinition>;
    put_map(map: ProductionMapDefinition) -> ();
    put_maps_batch(maps: &[ProductionMapDefinition]) -> ();
    delete_map(id: &str) -> ();
    apparatus_sequences() -> ApparatusSequenceMap;
    put_apparatus_sequence(apparatus: &str, sequence: Vec<String>) -> ();
    apparatus_queue_states() -> ApparatusQueueStateMap;
    put_apparatus_queue_states(apparatus: &str, states: QueueStateMap) -> ();
    order_control_states() -> OrderControlMap;
    active_order_run_session(apparatus: &str, order: &str) -> Option<OrderRunSession>;
    order_run_sessions_for_orders(ids: &[String]) -> BTreeMap<String, Vec<OrderRunSession>>;
    progress_batches_for_order(order: &str) -> Vec<OrderProgressBatch>;
    progress_batch(id: &str) -> Option<OrderProgressBatch>;
    progress_batch_by_qr(qr: &str) -> Option<OrderProgressBatch>;
    raw_material_assignments() -> Vec<RawMaterialAssignment>;
    put_raw_material_assignment(a: RawMaterialAssignment) -> ();
    delete_raw_material_assignment(order: &str, barcode: &str) -> Option<RawMaterialAssignment>;
}

struct CutRun {
    store: Arc<CheckpointStore>,
    service: ProductionMapService,
    original: OrderRunSession,
    input: OrderProgressBatch,
}

impl CutRun {
    async fn new(previous: Worker) -> Self {
        let store = Arc::new(CheckpointStore {
            data: MemoryProductionMapStore::new(),
            writes: Default::default(),
            re_pause_calls: AtomicUsize::new(0),
        });
        let catalog = apparatus_service_for(&[(FLOW_PECHAT_ID, "Flow pechat test")]).await;
        let service = ProductionMapService::new(
            store.clone(),
            Arc::new(CanonicalServiceApparatusResolver::new(catalog)),
        );
        service.upsert_map(serde_json::from_value(json!({
            "id":ORDER, "title":"Cut handoff", "product_code":"CR", "roll_count":7, "width_mm":650,
            "nodes":[{"id":"start","kind":"start","title":"Start"},
                {"id":"print","kind":"apparatus","title":"Print","apparatus_id":PRESS},
                {"id":"cut","kind":"apparatus","title":"Rezka","apparatus_id":CUT,"rezka_kadr_count":1},
                {"id":"end","kind":"end","title":"End"}],
            "edges":[{"from":"start","to":"print"},{"from":"print","to":"cut"},{"from":"cut","to":"end"}]
        })).unwrap()).await.unwrap();
        let mut input = test_progress_batch(
            "upstream",
            ORDER,
            PRESS,
            "qr-upstream",
            OrderProgressBatchWipStatus::InUse,
            "",
        );
        input.produced_qty = 12.5;
        input.worker_ref = "press-producer".into();
        input.worker_display_name = "Original producer".into();
        input.used_by_apparatus = CUT.into();
        input.used_by_session_id = SESSION.into();
        input.next_apparatus = CUT.into();
        input.current_apparatus = CUT.into();
        input.current_location = CUT.into();
        store
            .data
            .put_order_progress_batch(input.clone())
            .await
            .unwrap();
        let original = OrderRunSession {
            session_id: SESSION.into(),
            apparatus: CUT.into(),
            order_id: ORDER.into(),
            stage_node_id: "cut".into(),
            status: OrderRunStatus::RollDetached,
            worker_role: previous.0.into(),
            worker_ref: previous.1.into(),
            worker_display_name: actor(previous).display_name,
            started_at_unix: 100,
            updated_at_unix: 120,
            payload_json: json!({
                "input_progress_batch_id": input.batch_id, "input_progress_qr_payload":input.qr_payload,
                "stage_work_protocol":1, "last_action":"detach_roll", "pause_reason":"change bobbin",
                "rezka_recorded_output_closed":true, "rezka_output_revision":7, "rezka_output_report":[]
            }),
        };
        store
            .data
            .put_order_run_session(original.clone())
            .await
            .unwrap();
        store
            .put_apparatus_sequence(CUT, vec![ORDER.into()])
            .await
            .unwrap();
        store
            .put_apparatus_queue_states(CUT, [(ORDER.into(), "paused".into())].into())
            .await
            .unwrap();
        Self {
            store,
            service,
            original,
            input,
        }
    }

    async fn snapshot(&self) -> Value {
        let orders = [ORDER.to_string()];
        let states = self.store.apparatus_queue_states().await.unwrap();
        let sessions = self
            .store
            .order_run_sessions_for_orders(&orders)
            .await
            .unwrap();
        let batches = self.store.progress_batches_for_order(ORDER).await.unwrap();
        let materials = self.store.raw_material_assignments().await.unwrap();
        let writes = self.store.writes.lock().unwrap();
        let events: Vec<_> = writes
            .iter()
            .map(|w| (&w.event, &w.progress_event))
            .collect();
        json!([states, sessions, batches, materials, events])
    }

    async fn resume(
        &self,
        who: Worker,
        assigned: &[String],
    ) -> StoreResult<ApparatusQueueActionResult> {
        self.service
            .apply_apparatus_queue_action_with_progress(
                CUT,
                ORDER,
                Action::Resume,
                assigned,
                actor(who),
                Default::default(),
            )
            .await
    }

    async fn stop(&self, who: Worker, token: &str) -> StoreResult<()> {
        self.service
            .re_pause_resumed_work(CUT, ORDER, token, &[CUT.into()], actor(who))
            .await
    }

    async fn current(&self) -> OrderRunSession {
        self.store
            .active_order_run_session(CUT, ORDER)
            .await
            .unwrap()
            .unwrap()
    }
}
