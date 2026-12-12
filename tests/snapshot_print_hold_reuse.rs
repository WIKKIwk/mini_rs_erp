#![cfg(feature = "verification")]
//! Full wire hashes captured before the ownership changes on 24b51b0c with
//! the existing capacity changes. The old ba2e0ac schema predates stage holds,
//! automatic confirmation and the current interruption controls.
//! Store probes exercise the shipping evaluator, cache, retries and error paths.
use mini_rs_erp::core::{apparatus_standard::*, production_map::*};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};
use tokio::sync::Notify;

type Result<T> = std::result::Result<T, ProductionMapError>;
type States = BTreeMap<String, BTreeMap<String, String>>;
const MACHINE: &str = "apparatus:test:machine-0";

#[derive(Default)]
struct Gate {
    entered: Notify,
    resume: Notify,
}
#[derive(Default)]
struct FixtureStore {
    maps: Vec<ProductionMapDefinition>,
    holds: Mutex<Vec<PrintPreflightHold>>,
    hold_reads: AtomicUsize,
    material_reads: AtomicUsize,
    fail_holds: AtomicBool,
    fail_materials: AtomicBool,
    hold_gate: Mutex<Option<Arc<Gate>>>,
}
#[async_trait::async_trait]
impl ProductionMapStorePort for FixtureStore {
    async fn maps(&self) -> Result<Vec<ProductionMapDefinition>> {
        Ok(self.maps.clone())
    }
    async fn put_map(&self, _: ProductionMapDefinition) -> Result<()> {
        panic!("read-only projection wrote map")
    }
    async fn put_maps_batch(&self, _: &[ProductionMapDefinition]) -> Result<()> {
        panic!("read-only projection wrote maps")
    }
    async fn delete_map(&self, _: &str) -> Result<()> {
        panic!("read-only projection deleted map")
    }
    async fn apparatus_sequences(&self) -> Result<BTreeMap<String, Vec<String>>> {
        Ok(BTreeMap::new())
    }
    async fn put_apparatus_sequence(&self, _: &str, _: Vec<String>) -> Result<()> {
        panic!("read-only projection wrote sequence")
    }
    async fn apparatus_queue_states(&self) -> Result<States> {
        Ok(BTreeMap::new())
    }
    async fn put_apparatus_queue_states(&self, _: &str, _: BTreeMap<String, String>) -> Result<()> {
        panic!("read-only projection wrote state")
    }
    async fn raw_material_assignments(&self) -> Result<Vec<RawMaterialAssignment>> {
        self.material_reads.fetch_add(1, Ordering::SeqCst);
        if self.fail_materials.load(Ordering::SeqCst) {
            return Err(ProductionMapError::StoreFailed);
        }
        Ok(vec![])
    }
    async fn put_raw_material_assignment(&self, _: RawMaterialAssignment) -> Result<()> {
        panic!("read-only projection wrote material")
    }
    async fn delete_raw_material_assignment(
        &self,
        _: &str,
        _: &str,
    ) -> Result<Option<RawMaterialAssignment>> {
        panic!("read-only projection deleted material")
    }
    async fn production_order_lifecycles(
        &self,
        ids: &[String],
    ) -> Result<BTreeMap<String, ProductionOrderLifecycleRecord>> {
        Ok(ids
            .iter()
            .map(|id| (id.clone(), ProductionOrderLifecycleRecord::released(id)))
            .collect())
    }
    async fn active_print_preflight_holds(&self) -> Result<Vec<PrintPreflightHold>> {
        self.hold_reads.fetch_add(1, Ordering::SeqCst);
        if self.fail_holds.load(Ordering::SeqCst) {
            return Err(ProductionMapError::PrintPreflightNotReady);
        }
        let holds = self.holds.lock().unwrap().clone();
        let gate = self.hold_gate.lock().unwrap().take();
        if let Some(gate) = gate {
            gate.entered.notify_one();
            gate.resume.notified().await;
        }
        Ok(holds)
    }
}

struct Resolver(Vec<Arc<RuntimeApparatusConfiguration>>);
#[async_trait::async_trait]
impl CanonicalApparatusResolver for Resolver {
    async fn resolve(
        &self,
        id: &ApparatusId,
    ) -> Result<Option<Arc<RuntimeApparatusConfiguration>>> {
        Ok(self
            .0
            .iter()
            .find(|c| &c.runtime.apparatus_id == id)
            .cloned())
    }
    async fn list(&self) -> Result<Vec<Arc<RuntimeApparatusConfiguration>>> {
        Ok(self.0.clone())
    }
}
fn service(store: Arc<FixtureStore>) -> ProductionMapService {
    let resolver = Resolver(
        (0..3)
            .map(|i| {
                let id = format!("apparatus:test:machine-{i}");
                let revision = mini_rs_apparatus_contract::isa95::test_support::revision_with(
                    &id,
                    &format!("physical-asset:machine-{i}"),
                    &format!("Machine {i}"),
                );
                Arc::new(
                    project_apparatus_revision(&revision, AasxSha256::digest(id.as_bytes())).into(),
                )
            })
            .collect(),
    );
    ProductionMapService::new(store, Arc::new(resolver))
}
fn map(id: &str) -> ProductionMapDefinition {
    serde_json::from_value(json!({"id":id,"title":"Order","product_code":"P",
        "nodes":[{"id":"start","kind":"start","title":"Start"},
            {"id":"node-0","kind":"apparatus","title":"Machine 0","apparatus_id":MACHINE},
            {"id":"node-1","kind":"apparatus","title":"Machine 1","apparatus_id":"apparatus:test:machine-1"},
            {"id":"end","kind":"end","title":"End"}],
        "edges":[{"from":"start","to":"node-0"},{"from":"node-0","to":"node-1"},{"from":"node-1","to":"end"}]})).unwrap()
}
fn hold(
    id: &str,
    apparatus: &str,
    order: &str,
    status: PrintPreflightStatus,
) -> PrintPreflightHold {
    PrintPreflightHold {
        hold_id: id.into(),
        idempotency_key: format!("key-{id}"),
        order_id: order.into(),
        apparatus: apparatus.into(),
        stage_node_id: "node-0".into(),
        status,
        revision: 0,
        actor: QueueActionActor {
            role: "aparatchi".into(),
            ref_: "fixture".into(),
            display_name: "Fixture".into(),
        },
        created_at_unix: 1,
        updated_at_unix: 2,
        previous_queue_state: Some("pending".into()),
        expires_at_unix: 0,
    }
}
fn fixture(count: usize, holds: Vec<PrintPreflightHold>) -> Arc<FixtureStore> {
    Arc::new(FixtureStore {
        maps: (0..count).map(|i| map(&format!("order-{i}"))).collect(),
        holds: Mutex::new(holds),
        ..Default::default()
    })
}
fn cases() -> Vec<(&'static str, Arc<FixtureStore>)> {
    use PrintPreflightStatus::*;
    let mut rows = vec![
        ("zero", fixture(0, vec![])),
        ("one", fixture(1, vec![])),
        ("many", fixture(285, vec![])),
    ];
    for (name, status) in [
        ("held", Held),
        ("running", Running),
        ("passed", Passed),
        ("failed", Failed),
        ("cancelled", Cancelled),
        ("consumed", Consumed),
    ] {
        rows.push((
            name,
            fixture(3, vec![hold(name, MACHINE, "order-0", status)]),
        ));
    }
    rows.push((
        "mixed",
        fixture(
            3,
            vec![
                hold("running", MACHINE, "order-0", Running),
                hold("passed", "apparatus:test:machine-1", "order-1", Passed),
                hold("failed", "apparatus:test:machine-2", "order-2", Failed),
            ],
        ),
    ));
    rows.push((
        "duplicates",
        fixture(
            3,
            vec![
                hold("first", MACHINE, "order-0", Held),
                hold("last-live", MACHINE, "order-1", Passed),
                hold("last-dead", MACHINE, "order-2", Cancelled),
            ],
        ),
    ));
    rows.push((
        "raw",
        Arc::new(FixtureStore {
            maps: vec![
                map("order-0"),
                map(" order-1 "),
                map(""),
                map(" "),
                map("order-0"),
            ],
            holds: Mutex::new(vec![
                hold("exact", MACHINE, "order-0", Held),
                hold("trimmed", &format!(" {MACHINE} "), " order-0 ", Passed),
                hold("blank", " ", " ", Running),
                hold("unknown", "apparatus:test:unknown", "absent", Held),
            ]),
            ..Default::default()
        }),
    ));
    rows
}
fn digest(snapshot: &ProductionMapLiveSnapshot) -> String {
    format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(snapshot).unwrap())
    )
}
#[tokio::test]
async fn complete_snapshots_preserve_hold_selection_and_current_wire_contract() {
    for (name, store) in cases() {
        let svc = service(store.clone());
        let snapshot = svc.live_snapshot().await.unwrap();
        // Verify live owner, stage and revision independently of the wire hash.
        let expected_holds: &[(&str, &str, &str)] = match name {
            "held" | "running" | "passed" => &[(MACHINE, "order-0", name)],
            "mixed" => &[
                (MACHINE, "order-0", "running"),
                ("apparatus:test:machine-1", "order-1", "passed"),
            ],
            "duplicates" => &[(MACHINE, "order-1", "last-live")],
            "raw" => &[(MACHINE, "order-0", "trimmed")],
            _ => &[],
        };
        let holds = store.holds.lock().unwrap().clone();
        let mut projected = 0;
        for (machine, controls) in &snapshot.queue_action_controls {
            for (order, control) in controls {
                let expected = expected_holds
                    .iter()
                    .find(|(a, o, _)| a == machine && o == order)
                    .map(|(_, _, id)| holds.iter().find(|h| h.hold_id == *id).unwrap());
                assert_eq!(
                    control.print_preflight.as_ref(),
                    expected,
                    "{name} {machine} {order}"
                );
                projected += usize::from(control.print_preflight.is_some());
            }
        }
        assert_eq!(projected, expected_holds.len(), "{name}");
        let expected = match name {
            "zero" => "9dc9cc61f56d2bc808014cb48c45d38b6e420dd36e7884fcf5917f16ee50cba9",
            "one" => "7310f3a13afb4c57eb1553b1c9e2994ef2522890b80290220ce314dedc6ee0b0",
            "many" => "58b270578245ef633b31bc4cab8a61bfdecc0e6b74f7642ed6c1cf136f7261c5",
            "held" => "3c7e16985ae9bdee143c0acafd17b5b45ce342c44536925387a0900b5e497ce0",
            "running" => "311fe2a6ecec9d64205a79b0627b2324f5c3736a5a9be40100477210d7fd9fcc",
            "passed" => "e721ef39cb35db588e2757fb4e8bc9a8bee66a0dac6384c38fa87704e99764c9",
            "failed" => "4d52cb5766d6f141f178211bccbb2358ff38e1255f6d625a25ae7d4f4480ad06",
            "cancelled" => "4d52cb5766d6f141f178211bccbb2358ff38e1255f6d625a25ae7d4f4480ad06",
            "consumed" => "4d52cb5766d6f141f178211bccbb2358ff38e1255f6d625a25ae7d4f4480ad06",
            "mixed" => "50d31714523078a5d0d340eb973c952a387fe7fdc2acc88b5f283aefe729cda2",
            "duplicates" => "cd82aca0f2d117fdaca31670ca9b25da64ec966204028805a65a670483fbd289",
            "raw" => "2e9893dca9c2c311041b593a563046fda86a767f7d63fcb2e3fda24bb307dbcb",
            _ => unreachable!(),
        };
        assert_eq!(digest(&snapshot), expected, "complete snapshot: {name}");
        assert_eq!(
            store.hold_reads.load(Ordering::SeqCst),
            1,
            "hold reads: {name}"
        );
    }
}

#[tokio::test]
async fn cached_snapshot_shares_arc_without_reloading_holds() {
    let store = fixture(
        1,
        vec![hold(
            "first",
            MACHINE,
            "order-0",
            PrintPreflightStatus::Held,
        )],
    );
    let svc = service(store.clone());
    let (first, revision) = svc.live_snapshot_shared_with_revision().await.unwrap();
    store.fail_holds.store(true, Ordering::SeqCst);
    let (cached, cached_revision) = svc.live_snapshot_shared_with_revision().await.unwrap();
    assert!(Arc::ptr_eq(&first, &cached));
    assert_eq!(cached_revision, revision);
    assert_eq!(store.hold_reads.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn standalone_and_scoped_controls_read_fresh_holds_despite_cached_snapshot() {
    let store = fixture(2, vec![]);
    let svc = service(store.clone());
    let cached = svc.live_snapshot_shared().await.unwrap();
    assert!(
        cached.queue_action_controls[MACHINE]["order-0"]
            .print_preflight
            .is_none()
    );
    let held = hold("new", MACHINE, "order-0", PrintPreflightStatus::Held);
    *store.holds.lock().unwrap() = vec![held.clone()];
    let controls = svc.queue_action_controls().await.unwrap();
    assert_eq!(controls[MACHINE]["order-0"].print_preflight, Some(held));
    let passed = hold("new", MACHINE, "order-0", PrintPreflightStatus::Passed);
    *store.holds.lock().unwrap() = vec![passed.clone()];
    let scoped = verification_stage_work::scoped_queue_controls(&svc, MACHINE)
        .await
        .unwrap();
    assert_eq!(scoped.as_object().unwrap().len(), 1);
    assert_eq!(scoped[MACHINE]["order-0"]["print_preflight"], json!(passed));
    assert_eq!(store.hold_reads.load(Ordering::SeqCst), 3);
    assert!(Arc::ptr_eq(
        &cached,
        &svc.live_snapshot_shared().await.unwrap()
    ));
}

#[tokio::test]
async fn invalidation_after_hold_capture_retries_with_fresh_holds() {
    let store = fixture(
        2,
        vec![hold("old", MACHINE, "order-0", PrintPreflightStatus::Held)],
    );
    let svc = service(store.clone());
    let gate = Arc::new(Gate::default());
    *store.hold_gate.lock().unwrap() = Some(gate.clone());
    let build = tokio::spawn({
        let svc = svc.clone();
        async move { svc.live_snapshot_shared_with_revision().await }
    });
    gate.entered.notified().await;
    let latest = hold("latest", MACHINE, "order-1", PrintPreflightStatus::Passed);
    *store.holds.lock().unwrap() = vec![latest.clone()];
    svc.notify_live();
    gate.resume.notify_one();
    let (snapshot, revision) = build.await.unwrap().unwrap();
    assert_eq!(revision, 1);
    assert_eq!(
        snapshot.queue_action_controls[MACHINE]["order-1"].print_preflight,
        Some(latest.clone())
    );
    assert!(
        snapshot.queue_action_controls[MACHINE]["order-0"]
            .print_preflight
            .is_none()
    );
    let expected = service(fixture(2, vec![latest]))
        .live_snapshot()
        .await
        .unwrap();
    assert_eq!(json!(snapshot.as_ref()), json!(expected));
    assert_eq!(
        store.hold_reads.load(Ordering::SeqCst),
        2,
        "one hold read in each attempted rebuild"
    );
    assert_eq!(
        store.material_reads.load(Ordering::SeqCst),
        2,
        "first revision was discarded"
    );
    let cached = svc.live_snapshot_shared().await.unwrap();
    assert!(Arc::ptr_eq(&snapshot, &cached));
    assert_eq!(store.hold_reads.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn concurrent_cold_readers_share_one_rebuild() {
    let store = fixture(3, vec![]);
    let svc = service(store.clone());
    let gate = Arc::new(Gate::default());
    *store.hold_gate.lock().unwrap() = Some(gate.clone());
    let mut requests = vec![];
    for _ in 0..8 {
        let svc = svc.clone();
        requests.push(tokio::spawn(async move {
            svc.live_snapshot_shared().await.unwrap()
        }));
    }
    gate.entered.notified().await;
    // Let all other requests reach the held rebuild lock before release.
    tokio::task::yield_now().await;
    assert_eq!(store.hold_reads.load(Ordering::SeqCst), 1);
    gate.resume.notify_one();
    let mut snapshots = vec![];
    for request in requests {
        snapshots.push(request.await.unwrap());
    }
    assert!(
        snapshots
            .iter()
            .all(|snapshot| Arc::ptr_eq(&snapshots[0], snapshot))
    );
    assert_eq!(store.hold_reads.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn first_hold_error_propagates_and_failed_build_is_not_cached() {
    let store = fixture(1, vec![]);
    let svc = service(store.clone());
    store.fail_holds.store(true, Ordering::SeqCst);
    assert!(matches!(
        svc.live_snapshot().await,
        Err(ProductionMapError::PrintPreflightNotReady)
    ));
    assert_eq!(store.material_reads.load(Ordering::SeqCst), 0);
    store.fail_holds.store(false, Ordering::SeqCst);
    let first = svc.live_snapshot_shared().await.unwrap();
    assert_eq!(store.hold_reads.load(Ordering::SeqCst), 2);
    svc.notify_live();
    store.fail_holds.store(true, Ordering::SeqCst);
    assert!(matches!(
        svc.live_snapshot().await,
        Err(ProductionMapError::PrintPreflightNotReady)
    ));
    store.fail_holds.store(false, Ordering::SeqCst);
    let (second, revision) = svc.live_snapshot_shared_with_revision().await.unwrap();
    assert_eq!(revision, 1);
    assert!(!Arc::ptr_eq(&first, &second));
    assert_eq!(json!(first.as_ref()), json!(second.as_ref()));
    assert_eq!(store.hold_reads.load(Ordering::SeqCst), 4);
}

#[tokio::test]
async fn controls_keep_error_precedence_and_retry_after_presentation_failure() {
    let store = fixture(1, vec![]);
    let svc = service(store.clone());
    store.fail_holds.store(true, Ordering::SeqCst);
    store.fail_materials.store(true, Ordering::SeqCst);
    assert!(matches!(
        svc.queue_action_controls().await,
        Err(ProductionMapError::StoreFailed)
    ));
    assert!(matches!(
        verification_stage_work::scoped_queue_controls(&svc, MACHINE).await,
        Err(ProductionMapError::StoreFailed)
    ));
    store.fail_materials.store(false, Ordering::SeqCst);
    assert!(matches!(
        svc.queue_action_controls().await,
        Err(ProductionMapError::PrintPreflightNotReady)
    ));
    assert!(matches!(
        verification_stage_work::scoped_queue_controls(&svc, MACHINE).await,
        Err(ProductionMapError::PrintPreflightNotReady)
    ));
    assert_eq!(store.hold_reads.load(Ordering::SeqCst), 4);
    store.fail_holds.store(false, Ordering::SeqCst);
    store.fail_materials.store(true, Ordering::SeqCst);
    assert!(matches!(
        svc.live_snapshot().await,
        Err(ProductionMapError::StoreFailed)
    ));
    store.fail_materials.store(false, Ordering::SeqCst);
    svc.live_snapshot().await.unwrap();
    assert_eq!(store.hold_reads.load(Ordering::SeqCst), 6);
}
