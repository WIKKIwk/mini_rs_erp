use super::rezka::queue_action_json;
use super::*;
use crate::core::production_map::ProductionMapStorePort;
use serde_json::{Value, json};

mod completion;

const CUT: &str = "apparatus:default:asset-010";
const PRESS: &str = "apparatus:default:bosma_7";
const ORDER: &str = "zakaz-cut-cross-role";
const NEXT: &str = "zakaz-cut-cross-role-next";
type Person = (PrincipalRole, &'static str);
const A: Person = (PrincipalRole::Aparatchi, "cut-operator-1");
const A2: Person = (PrincipalRole::Aparatchi, "cut-operator-2");
const R: Person = (PrincipalRole::RezkaMaster, "cut-master-1");
const R2: Person = (PrincipalRole::RezkaMaster, "cut-master-2");
const D: Person = (PrincipalRole::Admin, "admin");
const G: Person = (PrincipalRole::Brigader, "shift-lead");

struct Line {
    state: AppState,
    app: axum::Router,
    store: Arc<MemoryProductionMapStore>,
    prints: Arc<Mutex<Vec<ScaleDriverPrintRequest>>>,
}

impl Line {
    async fn new() -> Self {
        let mut state = test_state();
        state.apparatus.bootstrap_factory_defaults().await.unwrap();
        let store = Arc::new(MemoryProductionMapStore::new());
        state.production_maps = production_map_service_with_store(&state, store.clone());
        let prints = Arc::new(Mutex::new(Vec::new()));
        state.gscale = GscaleService::new().with_driver(Arc::new(FakeProgressDriver {
            requests: prints.clone(),
            fail: false,
        }));
        let app = build_router(state.clone());
        let f = Self {
            state,
            app,
            store,
            prints,
        };
        for worker in [A, A2] {
            f.assign(worker, CUT).await;
        }
        f
    }

    async fn assign(&self, worker: Person, machine: &str) {
        self.state
            .admin
            .upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
                principal_role: worker.0,
                principal_ref: worker.1.into(),
                role_id: "aparatchi".into(),
                assigned_apparatus: vec![machine.into()],
                assigned_item_groups: vec![],
            })
            .await
            .unwrap();
    }

    async fn token(&self, worker: Person) -> String {
        session_for(&self.state, worker.0, worker.1).await
    }

    async fn plan(&self, by: Person, machine: &str, order: &str) {
        let body = pechat_order_map_json(
            order,
            order,
            if order == ORDER { "9641" } else { "9642" },
            machine,
        );
        let saved = self
            .app
            .clone()
            .oneshot(request_with_body(
                "PUT",
                "/v1/mobile/admin/production-maps",
                &self.token(by).await,
                &body,
            ))
            .await
            .unwrap();
        assert_eq!(
            saved.status(),
            StatusCode::OK,
            "plan by {by:?}: {:?}",
            json_body(saved).await
        );
        assert!(self.store.map_by_id(order).await.unwrap().is_some());
    }

    async fn snapshot(&self) -> Value {
        let orders = [ORDER.into(), NEXT.into()];
        json!({
            "states":self.store.apparatus_queue_states().await.unwrap(),
            "sequence":self.store.apparatus_sequences().await.unwrap(),
            "sessions":self.store.order_run_sessions_for_orders(&orders).await.unwrap(),
            "control":self.store.order_control_states().await.unwrap(),
            "output":self.store.progress_batches_for_order(ORDER).await.unwrap(),
            "next_output":self.store.progress_batches_for_order(NEXT).await.unwrap(),
            "inputs":self.store.raw_material_assignments().await.unwrap(),
            "print_count":self.prints.lock().await.len(),
        })
    }

    async fn denied(
        &self,
        id: &str,
        token: &str,
        request: Value,
        status: StatusCode,
        reason: &str,
    ) {
        let before = self.snapshot().await;
        let (actual, body) = queue_action_json(&self.app, token, request).await;
        assert_eq!(actual, status, "{id}: guard status, {body}");
        assert_eq!(body["error"], reason, "{id}: wrong guard");
        assert_eq!(
            self.snapshot().await,
            before,
            "{id}: rejected action wrote data"
        );
    }

    async fn ok(&self, id: &str, by: Person, request: Value) -> Value {
        let (status, body) = queue_action_json(&self.app, &self.token(by).await, request).await;
        assert_eq!(status, StatusCode::OK, "{id}: {by:?}, {body}");
        body
    }

    async fn start(&self, id: &str, by: Person, order: &str) -> Value {
        let reply = self.ok(id, by, start(CUT, order)).await;
        assert_eq!(reply["states"][order], "in_progress", "{id}");
        let s = &reply["session"];
        assert!(!s["session_id"].as_str().unwrap().is_empty(), "{id}");
        assert_eq!(s["status"], "active", "{id}");
        assert_eq!(s["worker_role"], json!(by.0), "{id}");
        assert_eq!(s["worker_ref"], by.1, "{id}");
        assert_eq!(s["apparatus"], CUT, "{id}");
        assert_eq!(s["order_id"], order, "{id}");
        let current = self
            .store
            .order_run_sessions_for_order(order)
            .await
            .unwrap();
        assert_eq!(current.len(), 1, "{id}");
        assert_eq!(current[0].session_id, s["session_id"], "{id}");
        s.clone()
    }
}

fn start(machine: &str, order: &str) -> Value {
    json!({"action":"start","apparatus":machine,"order_id":order})
}

fn measured(action: &str) -> Value {
    let frames: Vec<_> = (0..4)
        .map(|n| {
            json!({
                "produced_qty":90.0-n as f64,"gross_qty":11.0,"finished_goods_kg":10.5,
                "finished_goods_meter":90.0-n as f64,"bobina_kg":0.5,"diameter":45.5+n as f64,
            })
        })
        .collect();
    json!({"action":action,"apparatus":CUT,"order_id":ORDER,"worker_handoff":false,
        "remove_roll_from_apparatus":false,"printer":"zebra","print_mode":"rfid","print_transport":"offline",
        "rezka_frames":frames,"rezka_bosma_waste":1.25,"total_waste":1.25})
}

#[tokio::test]
async fn running_cut_rejects_restart_by_same_peer_or_other_role() {
    for (owner, attempts) in [
        (
            A,
            [
                ("CR-START-005", A),
                ("CR-START-006", A2),
                ("CR-START-007", R),
            ],
        ),
        (
            R,
            [
                ("CR-START-008", A),
                ("CR-START-009", R),
                ("CR-START-010", R2),
            ],
        ),
    ] {
        let f = Line::new().await;
        f.plan(D, CUT, ORDER).await;
        let original = f.start(attempts[0].0, owner, ORDER).await;
        // Exercise the state rule as well as the HTTP path. An independent
        // occupancy check can otherwise mask an invalid transition.
        use crate::core::production_map::{
            ProductionMapError,
            queue_state::{ApparatusQueueAction, ApparatusQueueOrderState, next_queue_state},
        };
        let state = f.store.apparatus_queue_states().await.unwrap();
        let current = ApparatusQueueOrderState::parse(&state[CUT][ORDER]).unwrap();
        assert_eq!(
            next_queue_state(current, ApparatusQueueAction::Start),
            Err(ProductionMapError::QueueActionNotAllowed),
            "{}: running order cannot start twice",
            attempts[0].0
        );
        for (id, worker) in attempts {
            f.denied(
                id,
                &f.token(worker).await,
                start(CUT, ORDER),
                StatusCode::BAD_REQUEST,
                "queue_action_not_allowed",
            )
            .await;
            let runs = f.store.order_run_sessions_for_order(ORDER).await.unwrap();
            assert_eq!(runs.len(), 1, "{id}");
            assert_eq!(runs[0].session_id, original["session_id"], "{id}");
            assert_eq!(runs[0].worker_ref, owner.1, "{id}");
        }
    }
}

#[tokio::test]
async fn saved_plan_does_not_restore_revoked_assignment_or_grant_print_to_cut_master() {
    for (planner, revoked, wrong) in [
        (D, "CR-START-011", "CR-START-012"),
        (G, "CR-START-013", "CR-START-014"),
    ] {
        let f = Line::new().await;
        f.plan(planner, CUT, ORDER).await;
        f.plan(planner, PRESS, NEXT).await;
        let token = f.token(A).await;
        f.assign(A, PRESS).await;
        f.denied(
            revoked,
            &token,
            start(CUT, ORDER),
            StatusCode::BAD_REQUEST,
            "apparatus_not_assigned",
        )
        .await;
        f.denied(
            wrong,
            &f.token(R).await,
            start(PRESS, NEXT),
            StatusCode::FORBIDDEN,
            "forbidden",
        )
        .await;
        f.assign(A, CUT).await;
        f.start(revoked, A, ORDER).await;
        let other = Line::new().await;
        other.plan(planner, CUT, ORDER).await;
        other.start(wrong, R, ORDER).await;
    }
}

#[tokio::test]
async fn management_can_plan_after_cut_completion_but_not_execute_without_assignment() {
    for (owner, attempts) in [
        (A, [("CR-START-017", G), ("CR-START-018", D)]),
        (R, [("CR-START-019", G), ("CR-START-020", D)]),
    ] {
        let f = Line::new().await;
        f.plan(D, CUT, ORDER).await;
        f.start(attempts[0].0, owner, ORDER).await;
        let closed = f.ok(attempts[0].0, owner, measured("complete")).await;
        assert_eq!(closed["states"][ORDER], "completed");
        let previous = f.store.progress_batches_for_order(ORDER).await.unwrap();
        assert_eq!(previous.len(), 4);
        for (id, planner) in attempts {
            f.plan(planner, CUT, NEXT).await;
            f.denied(
                id,
                &f.token(planner).await,
                start(CUT, NEXT),
                StatusCode::BAD_REQUEST,
                "apparatus_not_assigned",
            )
            .await;
        }
        f.start(attempts[1].0, owner, NEXT).await;
        assert_eq!(
            f.store.progress_batches_for_order(ORDER).await.unwrap(),
            previous
        );
    }
}

#[tokio::test]
async fn ordinary_worker_pause_detaches_measured_frames_and_keeps_their_history() {
    for (id, owner) in [("CR-PAUSE-001", A), ("CR-PAUSE-002", R)] {
        let f = Line::new().await;
        f.plan(D, CUT, ORDER).await;
        let initial = f.start(id, owner, ORDER).await;
        if owner == A {
            f.denied(
                "CR-PAUSE-007",
                &f.token(A).await,
                json!({"action":"pause","apparatus":CUT,"order_id":ORDER,
                "worker_handoff":false,"remove_roll_from_apparatus":false}),
                StatusCode::BAD_REQUEST,
                "rezka_progress_metrics_required",
            )
            .await;
        }
        let mut request = measured("pause");
        bind_test_roll(&f.state.production_maps, &mut request).await;
        let paused = f.ok(id, owner, request).await;
        assert_eq!(paused["states"][ORDER], "paused", "{id}");
        assert_eq!(paused["session"]["status"], "roll_detached", "{id}");
        assert_eq!(
            paused["session"]["session_id"], initial["session_id"],
            "{id}"
        );
        let event = &paused["progress_event"];
        assert_eq!(event["action"], "detach_roll", "{id}: ordinary event");
        assert_eq!(event["worker_role"], json!(owner.0), "{id}");
        assert_eq!(event["worker_ref"], owner.1, "{id}");
        assert_eq!(event["session_id"], initial["session_id"], "{id}");
        let frames = paused["progress_batches"].as_array().unwrap();
        assert_eq!(frames.len(), 4, "{id}");
        let history = f.store.progress_batches_for_order(ORDER).await.unwrap();
        assert_eq!(history.len(), 4, "{id}");
        let mut qrs = std::collections::BTreeSet::new();
        for (n, batch) in frames.iter().enumerate() {
            assert_eq!(batch["action"], "detach_roll", "{id}");
            assert_eq!(batch["status"], "roll_detached", "{id}");
            assert_eq!(batch["order_id"], ORDER, "{id}");
            assert_eq!(batch["apparatus"], CUT, "{id}");
            assert_eq!(batch["session_id"], initial["session_id"], "{id}");
            assert_eq!(batch["worker_role"], json!(owner.0), "{id}");
            assert_eq!(batch["worker_ref"], owner.1, "{id}");
            assert_eq!(batch["diameter"], 45.5 + n as f64, "{id}");
            assert_eq!(batch["produced_qty"], 90.0 - n as f64, "{id}");
            assert_eq!(batch["finished_goods_kg"], 10.5, "{id}");
            let qr = batch["qr_payload"].as_str().unwrap();
            assert!(!qr.is_empty() && qrs.insert(qr), "{id}: duplicate frame QR");
            assert!(
                history.iter().any(|b| b.batch_id == batch["batch_id"]
                    && b.qr_payload == qr
                    && b.worker_ref == owner.1),
                "{id}: missing output"
            );
        }
        let jobs = paused["prints"].as_array().unwrap();
        assert_eq!(jobs.len(), 4, "{id}: label count");
        for job in jobs {
            assert_eq!(job["ok"], true, "{id}: label {job}");
            assert_eq!(job["status"], "prepared", "{id}: offline handoff");
            assert!(
                qrs.remove(job["qr_payload"].as_str().unwrap()),
                "{id}: missing or duplicate label QR"
            );
        }
        assert!(qrs.is_empty(), "{id}: unmatched frames");
        assert!(
            f.prints.lock().await.is_empty(),
            "{id}: offline job reached driver"
        );
        let resumed = f
            .ok(
                id,
                owner,
                resume_request_body(&f.state.production_maps, json!({"action":"resume","apparatus":CUT,"order_id":ORDER})).await,
            )
            .await;
        assert_eq!(resumed["states"][ORDER], "in_progress", "{id}");
        assert_eq!(
            f.store.progress_batches_for_order(ORDER).await.unwrap(),
            history,
            "{id}: resume changed history"
        );
    }
}
