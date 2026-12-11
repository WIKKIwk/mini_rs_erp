use super::*;
use std::{collections::BTreeMap, sync::Arc, time::Duration};

use crate::core::apparatus_standard::{
    ApparatusId,
    service::CanonicalApparatusService,
    test_support::{TestApparatusSpec, canonical_draft, standard_revisions},
};
use crate::db::{
    postgres::{
        apply_foundation_migration, apply_postgres_migrations_through_version,
        postgres_test_database_options,
    },
    postgres_canonical_apparatus::PostgresCanonicalApparatusRepository,
    postgres_production_map::PostgresProductionMapStore,
};

const ORDER: &str = "zakaz-route-0004";
const LAM: &str = "apparatus:default:asset-007";
const CUT: &str = "apparatus:default:asset-010";
const CUT2: &str = "apparatus:test:route-cut2";
const QR: &str = "400118DA2F17C3617F59DDC6";

#[path = "wip_service_stress_tests.rs"]
mod service_stress;
#[path = "queue_page_read_tests.rs"]
mod queue_page_reads;
#[path = "printing_transfer_tests.rs"]
mod printing_transfer;

async fn fixture() -> (PgPool, Arc<PostgresProductionMapStore>, PgPool, String) {
    let admin_url = std::env::var("MINI_ERP_TEST_ADMIN_DATABASE_URL")
        .expect("an explicitly isolated PostgreSQL test URL is required");
    let db_name = format!("mini_rs_erp_test_wip_route_{:08x}", rand::random::<u32>());
    let admin = PgPool::connect(&admin_url).await.unwrap();
    sqlx::query(&format!("CREATE DATABASE \"{db_name}\""))
        .execute(&admin)
        .await
        .unwrap();
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(16)
        .acquire_timeout(Duration::from_millis(500))
        .connect_with(postgres_test_database_options(&admin_url, &db_name))
        .await
        .unwrap();
    apply_postgres_migrations_through_version(&pool, "0121")
        .await
        .unwrap();
    let canonical = CanonicalApparatusService::new(Arc::new(
        PostgresCanonicalApparatusRepository::new(pool.clone()),
    ));
    for revision in standard_revisions() {
        canonical
            .seed_for_test(revision.apparatus_id.clone(), revision.to_draft())
            .await
            .unwrap();
    }
    canonical
        .seed_for_test(
            ApparatusId::new(CUT2).unwrap(),
            canonical_draft(&TestApparatusSpec::cut(CUT2, "Rezka 2")),
        )
        .await
        .unwrap();
    apply_foundation_migration(&pool).await.unwrap();
    let store = Arc::new(PostgresProductionMapStore::new(pool.clone()));
    (pool, store, admin, db_name)
}

async fn cleanup(
    pool: PgPool,
    store: Arc<PostgresProductionMapStore>,
    admin: PgPool,
    name: String,
) {
    drop(store);
    pool.close().await;
    sqlx::query(&format!("DROP DATABASE \"{name}\" WITH (FORCE)"))
        .execute(&admin)
        .await
        .unwrap();
    admin.close().await;
}

fn old_map() -> ProductionMapDefinition {
    serde_json::from_value(serde_json::json!({
        "id":ORDER,"product_code":"P","title":"Lazer guruch uzun don 2 kg",
        "nodes":[
            {"id":"start","kind":"start","title":"Start"},
            {"id":"lamination_1","kind":"apparatus","title":"Laminatsiya 1","apparatus_id":LAM},
            {"id":"rezka_5","kind":"apparatus","title":"Rezka","apparatus_id":CUT,"rezka_kadr_count":1},
            {"id":"end","kind":"end","title":"End"}
        ],"edges":[
            {"from":"start","to":"lamination_1"},
            {"from":"lamination_1","to":"rezka_5"},
            {"from":"rezka_5","to":"end"}
        ]
    })).unwrap()
}

fn alternative_map() -> ProductionMapDefinition {
    let mut map = old_map();
    map.nodes[2].id = "apparatus_6".into();
    map.nodes[2].alternative_group_id = "alt_cut_6".into();
    let mut sibling = map.nodes[2].clone();
    sibling.id = "apparatus_7".into();
    sibling.apparatus_id = CUT2.into();
    sibling.title = "Rezka 2".into();
    map.nodes.insert(3, sibling);
    map.edges = serde_json::from_value(serde_json::json!([
        {"from":"start","to":"lamination_1"},
        {"from":"lamination_1","to":"apparatus_6"},
        {"from":"lamination_1","to":"apparatus_7"},
        {"from":"apparatus_6","to":"end"},
        {"from":"apparatus_7","to":"end"}
    ]))
    .unwrap();
    map
}

fn original_batch() -> OrderProgressBatch {
    let mut batch: OrderProgressBatch = serde_json::from_value(serde_json::json!({
        "batch_id":"reported-route-roll","session_id":"lamination-output-session",
        "started_at_unix":0,"completed_at_unix":0,"apparatus":LAM,"order_id":ORDER,
        "action":"detach_roll","status":"roll_detached","produced_qty":6170,"uom":"m",
        "qr_payload":QR,"label_item_code":"P","label_item_name":"Lazer guruch uzun don 2 kg",
        "executor_name":"Worker","worker_role":"aparatchi","worker_ref":"route-worker",
        "worker_display_name":"Worker","wip_status":"waiting","current_apparatus":LAM,
        "current_location":"lamination output","next_apparatus":CUT,
        "payload_json":{"stage_node_id":"lamination_1","next_stage_node_id":"rezka_5"}
    }))
    .unwrap();
    batch.refresh_status_detail();
    batch
}

fn claim_write(
    map: &ProductionMapDefinition,
    source: &OrderProgressBatch,
) -> QueueActionProgressWrite {
    let mut route = resolve_wip_input_route(map, &normalized_route_batch(source)).unwrap();
    route.stage_node_id = "apparatus_7".into();
    let mut claimed = normalized_route_batch(source);
    claimed.wip_status = OrderProgressBatchWipStatus::InUse;
    claimed.current_apparatus = CUT2.into();
    claimed.current_location = CUT2.into();
    claimed.used_by_apparatus = CUT2.into();
    claimed.used_by_session_id = "cut2-input-session".into();
    claimed.payload_json["wip_route_binding"] = serde_json::to_value(route).unwrap();
    claimed.payload_json["wip_in_use_at_unix"] = serde_json::json!(100);
    claimed.refresh_status_detail();
    QueueActionProgressWrite {
        apparatus: CUT2.into(),
        map_update: None,
        states: BTreeMap::from([(ORDER.into(), "in_progress".into())]),
        sequence_updates: BTreeMap::new(),
        event: ApparatusQueueActionEvent {
            event_id: "route-start-event".into(),
            apparatus: CUT2.into(),
            order_id: ORDER.into(),
            stage_node_id: "apparatus_7".into(),
            action: queue_state::ApparatusQueueAction::Start,
            from_state: queue_state::ApparatusQueueOrderState::Pending,
            to_state: queue_state::ApparatusQueueOrderState::InProgress,
            policy: ApparatusQueuePolicy::StrictSequence,
            actor: QueueActionActor {
                role: "aparatchi".into(),
                ref_: "route-worker".into(),
                display_name: "Worker".into(),
            },
            assigned_apparatus: vec![CUT2.into()],
            payload_json: serde_json::json!({
                "wip_input_map_fingerprint":production_map_fingerprint(map),
                "wip_input_expected_batch":source
            }),
        },
        session: Some(OrderRunSession {
            session_id: "cut2-input-session".into(),
            apparatus: CUT2.into(),
            order_id: ORDER.into(),
            stage_node_id: "apparatus_7".into(),
            status: OrderRunStatus::Active,
            worker_role: "aparatchi".into(),
            worker_ref: "route-worker".into(),
            worker_display_name: "Worker".into(),
            started_at_unix: 100,
            updated_at_unix: 100,
            payload_json: serde_json::json!({"input_progress_batch_id":source.batch_id,"input_progress_qr_payload":QR}),
        }),
        progress_event: None,
        progress_batch: None,
        progress_batches: vec![],
        progress_batch_updates: vec![claimed],
        opening_wip_batch_updates: vec![],
        raw_material_stock_transitions: vec![],
        qolip_checkouts: vec![],
        returned_paint_report: None,
        order_control_update: None,
        schedule_reservation_status: None,
        print_preflight_hold_id: None,
        print_preflight_cancel_hold_id: None,
    }
}

fn claim_for_apparatus(
    map: &ProductionMapDefinition,
    source: &OrderProgressBatch,
    apparatus: &str,
    stage_node: &str,
    session_id: &str,
    event_id: &str,
) -> QueueActionProgressWrite {
    let mut write = claim_write(map, source);
    write.apparatus = apparatus.into();
    write.states = BTreeMap::from([(map.id.clone(), "in_progress".into())]);
    write.event.event_id = event_id.into();
    write.event.apparatus = apparatus.into();
    write.event.order_id = map.id.clone();
    write.event.stage_node_id = stage_node.into();
    write.event.assigned_apparatus = vec![apparatus.into()];
    let session = write.session.as_mut().unwrap();
    session.session_id = session_id.into();
    session.apparatus = apparatus.into();
    session.order_id = map.id.clone();
    session.stage_node_id = stage_node.into();
    session.payload_json["input_progress_qr_payload"] = serde_json::json!(source.qr_payload);
    let update = &mut write.progress_batch_updates[0];
    update.current_apparatus = apparatus.into();
    update.current_location = apparatus.into();
    update.used_by_apparatus = apparatus.into();
    update.used_by_session_id = session_id.into();
    update.payload_json["wip_route_binding"]["stage_node_id"] = serde_json::json!(stage_node);
    update.refresh_status_detail();
    write
}

#[tokio::test]
#[ignore = "requires MINI_ERP_TEST_ADMIN_DATABASE_URL for an isolated database"]
async fn postgres_flexo_lak_confirms_only_current_rolls_once() {
    use crate::core::mini_orders::MiniOrderSink;
    use crate::core::production_map::flexo_lak::APPARATUS_ID;
    use crate::db::postgres_mini_order::PostgresMiniOrderSink;
    let (pool, store, admin, name) = fixture().await;
    let task_pool = pool.clone();
    let task_store = store.clone();
    let result = tokio::spawn(async move {
        let pool = task_pool;
        let store = task_store;
        let sink = PostgresMiniOrderSink::new(pool.clone());
        let canonical = CanonicalApparatusService::new(Arc::new(
            PostgresCanonicalApparatusRepository::new(pool.clone()),
        ));
        let flexo = TestApparatusSpec::print(
            APPARATUS_ID,
            "Flexo",
            crate::core::apparatus_standard::ProcessTechnology::Flexographic,
            None,
        );
        canonical
            .seed_for_test(
                ApparatusId::new(APPARATUS_ID).unwrap(),
                canonical_draft(&flexo),
            )
            .await
            .unwrap();
        let catalog = canonical.list_runtime_configurations().await.unwrap();
        let press = "apparatus:default:bosma_9";
        let mut map = alternative_map();
        map.width_mm = Some(650.0);
        map.order_number = "0004".into();
        map.nodes[1].apparatus_id = press.into();
        store.put_map(map.clone()).await.unwrap();
        sink.save_order(
            &map,
            &crate::core::calculate_orders::CalculateOrderTemplate {
                product: "Roll".into(),
                kg: 50.0,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        for index in 0..=4 {
            let mut batch = original_batch();
            batch.apparatus = press.into();
            batch.payload_json["next_stage_node_id"] = serde_json::json!("apparatus_6");
            batch.current_apparatus = press.into();
            batch.batch_id = format!("roll-{index}");
            batch.qr_payload = format!("roll-qr-{index}");
            store.put_order_progress_batch(batch).await.unwrap();
        }
        let read = |id: &'static str| store.progress_batch(id);
        let actor = QueueActionActor::default();
        // A mandatory stage can be removed before its first Start. Preserve
        // the concrete cutting alternative even after two route revisions.
        let full = sink.edit_flexo_lak(ORDER, &catalog, true, None, Some(&actor)).await.unwrap();
        let graph = full.source.unwrap().map;
        let mut facts = store.map_edit_facts(ORDER).await.unwrap();
        facts.batches[0].payload_json.as_object_mut().unwrap().remove("flexo_lak_return_route");
        assert!(crate::core::production_map::flexo_lak::plan_disable(
            &graph, &facts, &catalog, &Default::default(), None,
        ).is_err(), "a legacy QR with two possible cutting destinations needs an explicit route");
        let off = sink.edit_flexo_lak(ORDER, &catalog, false, None, Some(&actor)).await.unwrap();
        assert!(off.enabled && !off.history_retained);
        assert_eq!(off.partial_count, Some(5));
        let result = sink.edit_flexo_lak(ORDER, &catalog, false, off.confirmation_token.as_deref(), Some(&actor)).await.unwrap();
        assert!(!result.enabled && !result.history_retained);
        let direct = result.source.unwrap().map;
        assert!(!direct.nodes.iter().any(|n| n.flexo_lak));
        assert!(map.edges.iter().all(|e| direct.edges.contains(e)));
        assert!(super::super::cancel_start::map_matches_checkpoint(
            &serde_json::to_value(&direct).unwrap(), &serde_json::to_value(&graph).unwrap()));
        assert_eq!(read("roll-4").await.unwrap().unwrap().next_apparatus, CUT);
        let map = direct.clone();
        // The stage has begun. A preview must leave both graph and QRs intact.
        let original = read("roll-0").await.unwrap().unwrap();
        let first_claim = claim_for_apparatus(
            &map,
            &original,
            CUT,
            "apparatus_6",
            "first-session",
            "first-start",
        );
        store
            .put_apparatus_queue_states_with_event_and_progress(&first_claim)
            .await
            .unwrap();
        // Older cancelled sessions can leave only a progress-event receipt.
        let old_session = OrderRunSession {
            session_id: "returned-session".into(),
            ..first_claim.session.clone().unwrap()
        };
        let mut returned = crate::core::production_map::cancel_start::audit_event(
            &old_session, &first_claim.event.actor,
            serde_json::json!({"event":"cancel_start", "input_batch_id":"roll-4"}),
        );
        returned.event_id = "cancel-legacy-roll".into();
        store.put_order_progress_event(returned).await.unwrap();
        let preview = sink
            .edit_flexo_lak(ORDER, &catalog, true, None, Some(&actor))
            .await
            .unwrap();
        assert!(!preview.enabled);
        assert_eq!(preview.partial_count, Some(3));
        assert_eq!(read("roll-1").await.unwrap().unwrap().next_apparatus, CUT);
        let first = read("roll-1").await.unwrap().unwrap();
        let claim = claim_for_apparatus(
            &map,
            &first,
            CUT2,
            "apparatus_7",
            "cut-session",
            "cut-start",
        );
        store
            .put_apparatus_queue_states_with_event_and_progress(&claim)
            .await
            .unwrap();
        let owned = read("roll-1").await.unwrap().unwrap();
        let stale = sink
            .edit_flexo_lak(
                ORDER,
                &catalog,
                true,
                preview.confirmation_token.as_deref(),
                Some(&actor),
            )
            .await
            .unwrap();
        assert!(!stale.enabled);
        assert_eq!(stale.partial_count, Some(2));
        assert_ne!(stale.confirmation_token, preview.confirmation_token);
        let token = stale.confirmation_token.as_deref();
        let (one, two) = tokio::join!(
            sink.edit_flexo_lak(ORDER, &catalog, true, token, Some(&actor)),
            sink.edit_flexo_lak(ORDER, &catalog, true, token, Some(&actor))
        );
        for saved in [one.unwrap(), two.unwrap()] {
            assert!(saved.enabled);
            assert_eq!(saved.partial_count, Some(2));
            let graph = serde_json::to_value(saved.source.unwrap().map).unwrap();
            let before = serde_json::to_value(&map).unwrap();
            assert!(super::super::cancel_start::map_matches_checkpoint(
                &graph, &before
            ));
            let mut changed = graph.clone();
            changed["nodes"][1]["title"] = serde_json::json!("Changed original node");
            assert!(!super::super::cancel_start::map_matches_checkpoint(
                &changed, &before
            ));
        }
        assert_eq!(read("roll-1").await.unwrap().unwrap(), owned);
        assert_eq!(read("roll-4").await.unwrap().unwrap().next_apparatus, CUT);
        for id in ["roll-2", "roll-3"] {
            let batch = read(id).await.unwrap().unwrap();
            assert_eq!(batch.next_apparatus, APPARATUS_ID);
            assert_eq!(batch.revision, 4);
            assert_eq!(batch.qr_payload, id.replace("roll-", "roll-qr-"));
        }
        let entries: i32 = sqlx::query_scalar(
            "SELECT jsonb_array_length(calculation_edit_log)
            FROM mini_orders WHERE id=$1",
        )
        .bind(ORDER)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(entries, 3);
        assert_eq!(
            store.apparatus_sequences().await.unwrap()[APPARATUS_ID]
                .last()
                .unwrap(),
            ORDER
        );

        // Removing an unused lacquer stage also removes only its queue membership.
        let preview = sink.edit_flexo_lak(ORDER, &catalog, false, None, Some(&actor)).await.unwrap();
        assert!(preview.enabled && !preview.history_retained);
        assert_eq!(preview.partial_count, Some(2));
        let removed = sink.edit_flexo_lak(ORDER, &catalog, false, preview.confirmation_token.as_deref(), Some(&actor)).await.unwrap();
        assert!(!removed.enabled && !removed.history_retained);
        assert_eq!(removed.source.unwrap().map, direct);
        assert!(!store.apparatus_sequences().await.unwrap()[APPARATUS_ID].iter().any(|id| id == ORDER));
        assert_eq!(read("roll-1").await.unwrap().unwrap(), owned);
        assert_eq!(read("roll-2").await.unwrap().unwrap().next_apparatus, CUT);

        let enable = sink.edit_flexo_lak(ORDER, &catalog, true, None, Some(&actor)).await.unwrap();
        let active = sink.edit_flexo_lak(ORDER, &catalog, true, enable.confirmation_token.as_deref(), Some(&actor)).await.unwrap().source.unwrap().map;
        let lak = &active.nodes.iter().find(|n| n.flexo_lak).unwrap().id;
        let before_claim = sink.edit_flexo_lak(ORDER, &catalog, false, None, Some(&actor)).await.unwrap();
        let batch = read("roll-2").await.unwrap().unwrap();
        let claim = claim_for_apparatus(&active, &batch, APPARATUS_ID, lak, "lak-session", "lak-start");
        store.put_apparatus_queue_states_with_event_and_progress(&claim).await.unwrap();
        let mounted = read("roll-2").await.unwrap().unwrap();
        let changed = sink.edit_flexo_lak(ORDER, &catalog, false, before_claim.confirmation_token.as_deref(), Some(&actor)).await.unwrap();
        assert!(changed.enabled && changed.history_retained);
        assert_eq!(changed.partial_count, Some(1));
        assert_ne!(changed.confirmation_token, before_claim.confirmation_token);
        let saved = sink.edit_flexo_lak(ORDER, &catalog, false, changed.confirmation_token.as_deref(), Some(&actor)).await.unwrap();
        assert!(!saved.enabled && saved.history_retained);
        let retained = saved.source.unwrap();
        assert!(!retained.template.production_options.unwrap().flexo_lak);
        assert!(super::super::cancel_start::map_matches_checkpoint(
            &serde_json::to_value(&retained.map).unwrap(), &serde_json::to_value(&active).unwrap()));
        assert_eq!(read("roll-2").await.unwrap().unwrap(), mounted);
        let waiting = read("roll-3").await.unwrap().unwrap();
        assert_eq!(waiting.next_apparatus, CUT);
        assert_eq!(waiting.qr_payload, "roll-qr-3");
        assert_ne!(crate::core::production_map::chain::next_work_stage_for_node(&retained.map, "lamination_1").unwrap().node_id, *lak);
        assert!(store.apparatus_sequences().await.unwrap()[APPARATUS_ID].iter().any(|id| id == ORDER));
        let preview = sink.edit_flexo_lak(ORDER, &catalog, true, None, Some(&actor)).await.unwrap();
        assert_eq!(preview.partial_count, Some(1));
        let resumed = sink.edit_flexo_lak(ORDER, &catalog, true, preview.confirmation_token.as_deref(), Some(&actor)).await.unwrap();
        assert!(resumed.enabled);
        assert_eq!(read("roll-2").await.unwrap().unwrap(), mounted);
        assert_eq!(read("roll-3").await.unwrap().unwrap().next_apparatus, APPARATUS_ID);
    })
    .await;
    cleanup(pool, store, admin, name).await;
    result.unwrap();
}

#[tokio::test]
#[ignore = "requires MINI_ERP_TEST_ADMIN_DATABASE_URL for an isolated database"]
async fn postgres_flexo_lak_map_edit_moves_unused_stage_and_retains_claimed_roll() {
    use crate::core::mini_orders::MiniOrderSink;
    use crate::core::production_map::flexo_lak::{APPARATUS_ID, MapEdit};
    use crate::core::production_map::wip_route::production_map_fingerprint;
    use crate::db::postgres_mini_order::PostgresMiniOrderSink;

    let (pool, store, admin, name) = fixture().await;
    let task_pool = pool.clone();
    let task_store = store.clone();
    let result = tokio::spawn(async move {
        let sink = PostgresMiniOrderSink::new(task_pool.clone());
        let canonical = CanonicalApparatusService::new(Arc::new(
            PostgresCanonicalApparatusRepository::new(task_pool),
        ));
        let flexo = TestApparatusSpec::print(
            APPARATUS_ID, "Flexo",
            crate::core::apparatus_standard::ProcessTechnology::Flexographic, None,
        );
        canonical.seed_for_test(
            ApparatusId::new(APPARATUS_ID).unwrap(), canonical_draft(&flexo),
        ).await.unwrap();
        let catalog = canonical.list_runtime_configurations().await.unwrap();
        let mut map = old_map();
        map.width_mm = Some(650.0);
        map.order_number = "0004".into();
        let mut print = map.nodes[1].clone();
        print.id = "print".into();
        print.apparatus_id = "apparatus:default:bosma_9".into();
        map.nodes.insert(1, print);
        map.edges[0].to = "print".into();
        map.edges.push(ProductionMapEdge {
            from: "print".into(), to: "lamination_1".into(), branch: String::new(),
        });
        task_store.put_map(map.clone()).await.unwrap();
        sink.save_order(
            &map,
            &crate::core::calculate_orders::CalculateOrderTemplate {
                product: "Roll".into(), kg: 50.0, ..Default::default()
            },
        ).await.unwrap();
        let actor = QueueActionActor::default();

        for after in ["print", "lamination_1"] {
            let edit = MapEdit {
                expected_revision: production_map_fingerprint(&map),
                after_node_id: Some(after.into()),
            };
            let preview = sink.edit_flexo_lak_on_map(
                ORDER, &catalog, true, None, Some(&actor), Some(&edit),
            ).await.unwrap();
            assert!(preview.source.is_none());
            assert_eq!(preview.partial_count, Some(0));
            let saved = sink.edit_flexo_lak_on_map(
                ORDER, &catalog, true, preview.confirmation_token.as_deref(), Some(&actor), Some(&edit),
            ).await.unwrap();
            map = saved.source.unwrap().map;
            let lak = map.nodes.iter().find(|node| node.flexo_lak).unwrap();
            assert!(map.edges.iter().any(|edge| edge.from == after && edge.to == lak.id));
        }
        assert_eq!(task_store.apparatus_sequences().await.unwrap()[APPARATUS_ID], [ORDER]);
        let lak = &map.nodes.iter().find(|node| node.flexo_lak).unwrap().id;
        let mut waiting = original_batch();
        waiting.next_apparatus = APPARATUS_ID.into();
        waiting.payload_json["next_stage_node_id"] = serde_json::json!(lak);
        task_store.put_order_progress_batch(waiting.clone()).await.unwrap();
        let mut claimed = waiting.clone();
        claimed.batch_id = "lak-claimed".into();
        claimed.qr_payload = "lak-claimed-qr".into();
        task_store.put_order_progress_batch(claimed.clone()).await.unwrap();
        let claimed = task_store.progress_batch(&claimed.batch_id).await.unwrap().unwrap();
        let claim = claim_for_apparatus(&map, &claimed, APPARATUS_ID, lak, "lak-map-session", "lak-map-start");
        task_store.put_apparatus_queue_states_with_event_and_progress(&claim).await.unwrap();
        let mounted = task_store.progress_batch(&claimed.batch_id).await.unwrap().unwrap();

        let remove = MapEdit {
            expected_revision: production_map_fingerprint(&map),
            after_node_id: None,
        };
        let preview = sink.edit_flexo_lak_on_map(
            ORDER, &catalog, false, None, Some(&actor), Some(&remove),
        ).await.unwrap();
        assert_eq!(preview.partial_count, Some(1));
        assert!(preview.history_retained);
        let saved = sink.edit_flexo_lak_on_map(
            ORDER, &catalog, false, preview.confirmation_token.as_deref(), Some(&actor), Some(&remove),
        ).await.unwrap();
        let map = saved.source.unwrap().map;
        assert!(saved.history_retained);
        assert!(map.edges.iter().any(|edge| edge.from == "lamination_1" && edge.to == "rezka_5"));
        assert_eq!(task_store.progress_batch(&claimed.batch_id).await.unwrap().unwrap(), mounted);
        let restored = task_store.progress_batch(&waiting.batch_id).await.unwrap().unwrap();
        assert_eq!(restored.next_apparatus, CUT);
        assert_eq!(restored.qr_payload, waiting.qr_payload);
    }).await;
    cleanup(pool, store, admin, name).await;
    result.unwrap();
}

#[tokio::test]
async fn postgres_parallel_alternative_claims_have_one_owner_and_replay_is_safe() {
    let (pool, store, admin, name) = fixture().await;
    let map = alternative_map();
    store.put_map(map.clone()).await.unwrap();
    store.put_order_progress_batch(original_batch()).await.unwrap();
    let original = store.progress_batch("reported-route-roll").await.unwrap().unwrap();
    let first = claim_for_apparatus(&map, &original, CUT, "apparatus_6", "cut1-race-session", "cut1-race-event");
    let second = claim_for_apparatus(&map, &original, CUT2, "apparatus_7", "cut2-race-session", "cut2-race-event");
    let (first_result, second_result) = tokio::join!(
        store.put_apparatus_queue_states_with_event_and_progress(&first),
        store.put_apparatus_queue_states_with_event_and_progress(&second),
    );
    assert_eq!(usize::from(first_result.is_ok()) + usize::from(second_result.is_ok()), 1,
        "exactly one transactional physical roll owner: {first_result:?}, {second_result:?}");
    let winner = if first_result.is_ok() { &first } else { &second };
    let loser = if first_result.is_ok() { &second } else { &first };
    let claimed = store.progress_batch(&original.batch_id).await.unwrap().unwrap();
    assert_eq!(claimed.used_by_apparatus, winner.apparatus);
    assert_eq!(claimed.used_by_session_id, winner.session.as_ref().unwrap().session_id);
    assert_eq!(claimed.wip_status, OrderProgressBatchWipStatus::InUse);
    store.put_apparatus_queue_states_with_event_and_progress(winner).await.unwrap();
    assert!(store.put_apparatus_queue_states_with_event_and_progress(loser).await.is_err(),
        "stale competing action must not steal or duplicate a claimed roll");
    assert_eq!(store.progress_batch(&original.batch_id).await.unwrap().unwrap(), claimed);
    assert_eq!(store.order_run_sessions_for_order(ORDER).await.unwrap().len(), 1);
    let event_count: i64 = sqlx::query_scalar("SELECT count(*) FROM mini_queue_action_events WHERE order_id=$1")
        .bind(ORDER).fetch_one(&pool).await.unwrap();
    assert_eq!(event_count, 1, "winner replay and loser must create no extra queue event");
    cleanup(pool, store, admin, name).await;
}

#[tokio::test]
async fn postgres_independent_apparatus_commit_does_not_wait_for_peer_order_lock() {
    let (pool, store, admin, name) = fixture().await;
    let first_map = alternative_map();
    let mut second_map = first_map.clone();
    second_map.id = "zakaz-independent-route-0005".into();
    store.put_map(first_map.clone()).await.unwrap();
    store.put_map(second_map.clone()).await.unwrap();
    let first_batch = original_batch();
    let mut second_batch = first_batch.clone();
    second_batch.batch_id = "independent-route-roll".into();
    second_batch.order_id = second_map.id.clone();
    second_batch.qr_payload = "400118DA2F17C3617F59DDC7".into();
    store.put_order_progress_batch(first_batch.clone()).await.unwrap();
    store.put_order_progress_batch(second_batch.clone()).await.unwrap();
    let first_batch = store.progress_batch(&first_batch.batch_id).await.unwrap().unwrap();
    let second_batch = store.progress_batch(&second_batch.batch_id).await.unwrap().unwrap();
    let first = claim_for_apparatus(&first_map, &first_batch, CUT, "apparatus_6", "independent-cut1-session", "independent-cut1-event");
    let second = claim_for_apparatus(&second_map, &second_batch, CUT2, "apparatus_7", "independent-cut2-session", "independent-cut2-event");
    let mut blocker = pool.begin().await.unwrap();
    super::super::transaction_locks::lock_order_and_apparatuses_tx(&mut blocker, ORDER, &[CUT]).await.unwrap();
    let waiting_store = store.clone();
    let mut waiting = tokio::spawn(async move {
        waiting_store.put_apparatus_queue_states_with_event_and_progress(&first).await
    });
    assert!(tokio::time::timeout(Duration::from_millis(50), &mut waiting).await.is_err(),
        "the same physical apparatus/order must wait for its mutation lock");
    tokio::time::timeout(Duration::from_secs(2),
        store.put_apparatus_queue_states_with_event_and_progress(&second)).await
        .expect("another apparatus/order must commit while the first is blocked").unwrap();
    blocker.commit().await.unwrap();
    waiting.await.unwrap().unwrap();
    assert_eq!(store.progress_batch(&first_batch.batch_id).await.unwrap().unwrap().used_by_apparatus, CUT);
    assert_eq!(store.progress_batch(&second_batch.batch_id).await.unwrap().unwrap().used_by_apparatus, CUT2);
    cleanup(pool, store, admin, name).await;
}

#[tokio::test]
async fn postgres_route_save_preserves_old_qr_and_rejects_destructive_edits() {
    let (pool, store, admin, name) = fixture().await;
    store.put_map(old_map()).await.unwrap();
    store
        .put_order_progress_batch(original_batch())
        .await
        .unwrap();
    let original = store
        .progress_batch("reported-route-roll")
        .await
        .unwrap()
        .unwrap();
    let replacement = alternative_map();
    store.put_map(replacement.clone()).await.unwrap();
    assert_eq!(
        store
            .progress_batch(&original.batch_id)
            .await
            .unwrap()
            .unwrap(),
        original,
        "map edits must not rewrite a physical roll or its printed QR"
    );
    let mut tx = pool.begin().await.unwrap();
    let inputs = inputs_tx(&mut tx, ORDER).await.unwrap();
    assert_eq!(inputs.len(), 1);
    assert_eq!(inputs[0].target_node, "apparatus_6");
    tx.rollback().await.unwrap();
    for case in ["producer_deleted", "destination_unanchored", "ambiguous"] {
        let mut unsafe_map = replacement.clone();
        match case {
            "producer_deleted" => unsafe_map.nodes.retain(|n| n.id != "lamination_1"),
            "destination_unanchored" => {
                unsafe_map.nodes[2].apparatus_id = "apparatus:default:paket".into()
            }
            "ambiguous" => {
                let mut other = unsafe_map.nodes[2].clone();
                other.id = "different_operation".into();
                other.alternative_group_id.clear();
                other.apparatus_id = "apparatus:default:paket".into();
                unsafe_map.nodes.push(other);
                unsafe_map.edges.push(ProductionMapEdge {
                    from: "lamination_1".into(),
                    to: "different_operation".into(),
                    branch: String::new(),
                });
                unsafe_map.edges.push(ProductionMapEdge {
                    from: "different_operation".into(),
                    to: "end".into(),
                    branch: String::new(),
                });
            }
            _ => unreachable!(),
        }
        assert!(
            store.put_map(unsafe_map).await.is_err(),
            "{case} must fail closed"
        );
        assert_eq!(store.map_by_id(ORDER).await.unwrap().unwrap(), replacement);
    }
    let write = claim_write(&replacement, &original);
    store
        .put_apparatus_queue_states_with_event_and_progress(&write)
        .await
        .unwrap();
    let mut deleted_pin = replacement.clone();
    deleted_pin.nodes.retain(|n| n.id != "apparatus_7");
    deleted_pin
        .edges
        .retain(|e| e.from != "apparatus_7" && e.to != "apparatus_7");
    assert_eq!(
        store.put_map(deleted_pin).await,
        Err(ProductionMapError::WipRouteDestinationUnresolved)
    );
    cleanup(pool, store, admin, name).await;
}

#[tokio::test]
async fn postgres_route_save_preserves_the_actual_legacy_unpinned_consumer() {
    let (pool, store, admin, name) = fixture().await;
    let map = alternative_map();
    store.put_map(map.clone()).await.unwrap();
    let mut legacy = original_batch();
    legacy.payload_json["next_stage_node_id"] = serde_json::json!("apparatus_6");
    legacy.wip_status = OrderProgressBatchWipStatus::InUse;
    legacy.used_by_apparatus = CUT2.into();
    legacy.used_by_session_id = "legacy-cut-session".into();
    legacy.current_apparatus = CUT2.into();
    legacy.current_location = CUT2.into();
    legacy.refresh_status_detail();
    store.put_order_progress_batch(legacy).await.unwrap();
    let before = store
        .progress_batch("reported-route-roll")
        .await
        .unwrap()
        .unwrap();
    assert!(before.payload_json.get("wip_route_binding").is_none());
    let mut without_cut2 = map.clone();
    without_cut2.nodes.retain(|node| node.id != "apparatus_7");
    without_cut2
        .edges
        .retain(|edge| edge.from != "apparatus_7" && edge.to != "apparatus_7");
    assert_eq!(
        store.put_map(without_cut2.clone()).await,
        Err(ProductionMapError::WipRouteDestinationUnresolved),
        "retaining the original Cut1 target must not allow deleting active Cut2"
    );
    assert_eq!(store.map_by_id(ORDER).await.unwrap().unwrap(), map);
    assert_eq!(
        store
            .progress_batch(&before.batch_id)
            .await
            .unwrap()
            .unwrap(),
        before
    );
    let mut renamed_cut2 = map.clone();
    renamed_cut2
        .nodes
        .iter_mut()
        .find(|node| node.id == "apparatus_7")
        .unwrap()
        .id = "replacement_cut2".into();
    for edge in &mut renamed_cut2.edges {
        if edge.from == "apparatus_7" {
            edge.from = "replacement_cut2".into();
        }
        if edge.to == "apparatus_7" {
            edge.to = "replacement_cut2".into();
        }
    }
    assert_eq!(
        store.put_map(renamed_cut2).await,
        Err(ProductionMapError::WipRouteDestinationUnresolved),
        "the same canonical machine and alternative group cannot replace the active stage occurrence"
    );
    assert_eq!(store.map_by_id(ORDER).await.unwrap().unwrap(), map);
    assert_eq!(
        store
            .progress_batch(&before.batch_id)
            .await
            .unwrap()
            .unwrap(),
        before,
        "rejecting a canonical-equivalent replacement must preserve all stored roll facts"
    );

    let mut processing_on_cut1 = before.clone();
    processing_on_cut1.used_by_apparatus = CUT.into();
    processing_on_cut1.current_apparatus = CUT.into();
    processing_on_cut1.current_location = CUT.into();
    processing_on_cut1.refresh_status_detail();
    store
        .put_order_progress_batch(processing_on_cut1)
        .await
        .unwrap();
    let positive_before = store
        .progress_batch(&before.batch_id)
        .await
        .unwrap()
        .unwrap();
    store.put_map(without_cut2.clone()).await.unwrap();
    assert_eq!(
        store.map_by_id(ORDER).await.unwrap().unwrap(),
        without_cut2,
        "an unused alternative can be removed while the actual Cut1 occurrence remains"
    );
    assert_eq!(
        store
            .progress_batch(&before.batch_id)
            .await
            .unwrap()
            .unwrap(),
        positive_before,
        "neither accepted nor rejected map saves may rewrite legacy roll ownership or QR"
    );
    cleanup(pool, store, admin, name).await;
}

#[tokio::test]
async fn postgres_route_claim_revalidates_batch_and_binding_without_partial_writes() {
    let (pool, store, admin, name) = fixture().await;
    let map = alternative_map();
    // Seed the already-broken historic shape directly into the isolated fixture:
    // the current map has no rezka_5, while the waiting roll still does.
    store.put_map(map.clone()).await.unwrap();
    store
        .put_order_progress_batch(original_batch())
        .await
        .unwrap();
    let original = store
        .progress_batch("reported-route-roll")
        .await
        .unwrap()
        .unwrap();
    let write = claim_write(&map, &original);
    for case in [
        "missing_metadata",
        "wrong_qr",
        "wrong_binding",
        "wrong_receiver",
        "same_apparatus_metadata_bypass",
    ] {
        let mut invalid = write.clone();
        match case {
            "missing_metadata" => invalid.event.payload_json = serde_json::json!({}),
            "wrong_qr" => invalid.progress_batch_updates[0].qr_payload = "replacement-qr".into(),
            "wrong_binding" => {
                invalid.progress_batch_updates[0].payload_json["wip_route_binding"]["stage_node_id"] =
                    serde_json::json!("apparatus_6")
            }
            "wrong_receiver" => invalid.progress_batch_updates[0].used_by_apparatus = CUT.into(),
            "same_apparatus_metadata_bypass" => {
                invalid.apparatus = LAM.into();
                invalid.event.apparatus = LAM.into();
                invalid.event.assigned_apparatus = vec![LAM.into()];
                invalid.event.payload_json = serde_json::json!({});
                invalid.session.as_mut().unwrap().apparatus = LAM.into();
                invalid.progress_batch_updates[0].used_by_apparatus = LAM.into();
            }
            _ => unreachable!(),
        }
        assert_eq!(
            store
                .put_apparatus_queue_states_with_event_and_progress(&invalid)
                .await,
            Err(ProductionMapError::WipRouteChanged),
            "{case}"
        );
        assert_eq!(
            store
                .progress_batch(&original.batch_id)
                .await
                .unwrap()
                .unwrap(),
            original
        );
        assert!(
            store
                .order_run_sessions_for_order(ORDER)
                .await
                .unwrap()
                .is_empty()
        );
    }
    let mut self_consumed = original.clone();
    self_consumed.wip_status = OrderProgressBatchWipStatus::Processed;
    self_consumed.used_by_apparatus = LAM.into();
    self_consumed.used_by_session_id = original.session_id.clone();
    self_consumed.processed_by_apparatus = LAM.into();
    self_consumed.processed_by_session_id = original.session_id.clone();
    self_consumed.payload_json["wip_processed_at_unix"] = serde_json::json!(90);
    self_consumed.refresh_status_detail();
    store.put_order_progress_batch(self_consumed).await.unwrap();
    let recovered_source = store
        .progress_batch(&original.batch_id)
        .await
        .unwrap()
        .unwrap();
    let recovered_claim = claim_write(&map, &recovered_source);
    let mut recovery_tx = pool.begin().await.unwrap();
    super::super::transaction_locks::lock_order_tx(&mut recovery_tx, ORDER)
        .await
        .unwrap();
    validate_input_claims_tx(&mut recovery_tx, &recovered_claim)
        .await
        .unwrap();
    recovery_tx.rollback().await.unwrap();
    assert_eq!(
        store
            .progress_batch(&original.batch_id)
            .await
            .unwrap()
            .unwrap(),
        recovered_source,
        "legacy normalization validation must not rewrite the stored source"
    );
    store
        .put_order_progress_batch(original.clone())
        .await
        .unwrap();
    let correction: ProgressBatchCorrectionInput = serde_json::from_value(serde_json::json!({
        "batch_id":original.batch_id,"expected_revision":original.revision,
        "produced_qty":6000,"uom":"m","reason":"correct fixture meter reading"
    }))
    .unwrap();
    store
        .correct_progress_batch(original.clone(), correction, write.event.actor.clone())
        .await
        .unwrap();
    assert_eq!(
        store
            .put_apparatus_queue_states_with_event_and_progress(&write)
            .await,
        Err(ProductionMapError::WipRouteChanged),
        "stale batch must not overwrite correction"
    );
    let current = store
        .progress_batch(&original.batch_id)
        .await
        .unwrap()
        .unwrap();
    let fresh_write = claim_write(&map, &current);
    store
        .put_apparatus_queue_states_with_event_and_progress(&fresh_write)
        .await
        .unwrap();
    let claimed = store
        .progress_batch(&original.batch_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(claimed.qr_payload, QR);
    assert_eq!(claimed.produced_qty, 6000.0);
    assert_eq!(claimed.used_by_apparatus, CUT2);
    assert_eq!(claimed.payload_json["next_stage_node_id"], "rezka_5");
    assert_eq!(
        claimed.payload_json["wip_route_binding"]["stage_node_id"],
        "apparatus_7"
    );
    let mut renamed = map.clone();
    renamed.title.push_str(" (display edit)");
    store.put_map(renamed).await.unwrap();
    store
        .put_apparatus_queue_states_with_event_and_progress(&fresh_write)
        .await
        .unwrap();
    assert_eq!(
        store
            .progress_batch(&original.batch_id)
            .await
            .unwrap()
            .unwrap(),
        claimed,
        "the identical committed event stays idempotent across subsequent map edits"
    );
    // An established roll removed during handoff can resume at the same pinned
    // occurrence without adopting a route from the later display-only edit.
    let mut removed = claimed.clone();
    removed.wip_status = OrderProgressBatchWipStatus::Waiting;
    removed.used_by_apparatus.clear();
    removed.used_by_session_id.clear();
    removed.payload_json["roll_removed_from_apparatus"] = serde_json::json!(true);
    removed.refresh_status_detail();
    store.put_order_progress_batch(removed).await.unwrap();
    store
        .put_apparatus_queue_states(CUT2, BTreeMap::from([(ORDER.into(), "paused".into())]))
        .await
        .unwrap();
    let mut resume = fresh_write.clone();
    resume.event.event_id = "route-resume-event".into();
    resume.event.action = queue_state::ApparatusQueueAction::Resume;
    resume.event.from_state = queue_state::ApparatusQueueOrderState::Paused;
    resume.event.payload_json = serde_json::json!({});
    resume.progress_batch_updates[0] = claimed.clone();
    resume.progress_batch_updates[0].payload_json["roll_removed_from_apparatus"] =
        serde_json::json!(false);
    let mut replaced_pin = resume.clone();
    replaced_pin.progress_batch_updates[0].payload_json["wip_route_binding"]["stage_node_id"] =
        serde_json::json!("apparatus_6");
    assert_eq!(
        store
            .put_apparatus_queue_states_with_event_and_progress(&replaced_pin)
            .await,
        Err(ProductionMapError::WipRouteChanged),
        "Resume must not choose a new occurrence"
    );
    store
        .put_apparatus_queue_states_with_event_and_progress(&resume)
        .await
        .unwrap();
    let resumed = store
        .progress_batch(&original.batch_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(resumed.qr_payload, QR);
    assert_eq!(resumed.used_by_session_id, claimed.used_by_session_id);
    assert_eq!(
        resumed.payload_json["wip_route_binding"],
        claimed.payload_json["wip_route_binding"]
    );
    let active_receipt: String = sqlx::query_scalar(
        "SELECT claim_id FROM mini_scanned_wip_inputs
         WHERE session_id = $1 AND batch_id = $2 AND returned_at_unix IS NULL",
    )
    .bind(&resumed.used_by_session_id)
    .bind(&resumed.batch_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(active_receipt, fresh_write.event.event_id);
    cleanup(pool, store, admin, name).await;
}

#[tokio::test]
async fn postgres_route_start_waits_for_map_lock_then_rejects_stale_preview() {
    let (pool, store, admin, name) = fixture().await;
    let map = alternative_map();
    store.put_map(map.clone()).await.unwrap();
    store
        .put_order_progress_batch(original_batch())
        .await
        .unwrap();
    let original = store
        .progress_batch("reported-route-roll")
        .await
        .unwrap()
        .unwrap();
    let write = claim_write(&map, &original);
    let mut edit_tx = pool.begin().await.unwrap();
    super::super::transaction_locks::lock_order_tx(&mut edit_tx, ORDER)
        .await
        .unwrap();
    let mut changed = map.clone();
    changed.title.push_str(" concurrently edited");
    super::super::map_helpers::put_map_inner_tx(&mut edit_tx, &changed)
        .await
        .unwrap();
    let claimant = store.clone();
    let mut pending = tokio::spawn(async move {
        claimant
            .put_apparatus_queue_states_with_event_and_progress(&write)
            .await
    });
    assert!(
        tokio::time::timeout(Duration::from_millis(80), &mut pending)
            .await
            .is_err(),
        "Start must serialize behind the map edit's order lock"
    );
    edit_tx.commit().await.unwrap();
    assert_eq!(
        pending.await.unwrap(),
        Err(ProductionMapError::WipRouteChanged)
    );
    assert_eq!(
        store
            .progress_batch(&original.batch_id)
            .await
            .unwrap()
            .unwrap(),
        original
    );
    assert!(
        store
            .order_run_sessions_for_order(ORDER)
            .await
            .unwrap()
            .is_empty()
    );
    let events: i64 =
        sqlx::query_scalar("SELECT count(*) FROM mini_queue_action_events WHERE order_id=$1")
            .bind(ORDER)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        events, 0,
        "no queue event may survive the rejected stale claim"
    );
    cleanup(pool, store, admin, name).await;
}
