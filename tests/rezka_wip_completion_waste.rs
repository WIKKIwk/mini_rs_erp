#![cfg(feature = "verification")]

use mini_rs_erp::core::{apparatus_standard::*, production_map::*};
use serde_json::json;
use std::{collections::BTreeMap, sync::Arc};

const PRESS: &str = "apparatus:default:bosma_7";
const CUT: &str = "apparatus:default:asset-010";
const LAM: &str = "apparatus:default:asset-007";
const ORDER: &str = "zakaz-rezka-wip-completion-waste";

struct Resolver(Vec<Arc<RuntimeApparatusConfiguration>>);

#[async_trait::async_trait]
impl CanonicalApparatusResolver for Resolver {
    async fn resolve(
        &self,
        id: &ApparatusId,
    ) -> Result<Option<Arc<RuntimeApparatusConfiguration>>, ProductionMapError> {
        Ok(self
            .0
            .iter()
            .find(|item| &item.runtime.apparatus_id == id)
            .cloned())
    }

    async fn list(&self) -> Result<Vec<Arc<RuntimeApparatusConfiguration>>, ProductionMapError> {
        Ok(self.0.clone())
    }
}

fn resolver() -> Arc<Resolver> {
    Arc::new(Resolver(
        [PRESS, CUT, LAM]
            .into_iter()
            .map(|id| {
                let mut revision = mini_rs_apparatus_contract::isa95::test_support::revision_with(
                    id,
                    &format!("physical-asset:{}", id.rsplit(':').next().unwrap()),
                    "Fixture",
                );
                if id != PRESS {
                    let (operation, technology, capability) = if id == CUT {
                        (
                            ExecutionOperation::Cut,
                            ProcessTechnology::Slitting,
                            EquipmentCapabilityCode::Cut,
                        )
                    } else {
                        (
                            ExecutionOperation::Laminate,
                            ProcessTechnology::AdhesiveLamination,
                            EquipmentCapabilityCode::Laminate,
                        )
                    };
                    revision.execution_profile.operation = operation;
                    revision.execution_profile.technology = technology;
                    revision.execution_profile.color_station_count = None;
                    revision.capabilities = vec![EquipmentCapability {
                        code: capability,
                        level: 1,
                    }];
                    revision.training.enabled = false;
                    revision.training.queue_enabled = false;
                    revision.training.material_tracking_enabled = false;
                }
                revision.policies.queue = QueueDiscipline::FreePick;
                revision.policies.material = MaterialExecutionPolicy::NotRequired {
                    item_group_ids: vec![],
                };
                revision.policies.tooling = ToolingExecutionPolicy::NotRequired;
                revision.capacity.availability = CapacityAvailability::Always;
                revision.validate().unwrap();
                Arc::new(
                    project_apparatus_revision(&revision, AasxSha256::digest(id.as_bytes())).into(),
                )
            })
            .collect(),
    ))
}

fn actor() -> QueueActionActor {
    QueueActionActor {
        role: "aparatchi".into(),
        ref_: "cut-worker".into(),
        display_name: "Cut worker".into(),
    }
}

async fn strict_limit(service: &ProductionMapService) {
    service.set_rezka_net_strict(true, &QueueActionActor {
        role: "admin".into(), ref_: "admin".into(), display_name: "Admin".into(),
    }).await.unwrap();
}

async fn fixture(
    intermediate: bool,
    input_count: usize,
    upstream_closed: bool,
) -> (ProductionMapService, Arc<MemoryProductionMapStore>) {
    let store = Arc::new(MemoryProductionMapStore::new());
    let service = fixture_with_store(intermediate, input_count, upstream_closed, store.clone(), resolver()).await;
    (service, store)
}

async fn fixture_with_store(
    intermediate: bool,
    input_count: usize,
    upstream_closed: bool,
    store: Arc<dyn ProductionMapStorePort>,
    resolver: Arc<dyn CanonicalApparatusResolver>,
) -> ProductionMapService {
    fixture_with_frames(intermediate, input_count, upstream_closed, store, resolver, 1).await
}

async fn fixture_with_frames(
    intermediate: bool,
    input_count: usize,
    upstream_closed: bool,
    store: Arc<dyn ProductionMapStorePort>,
    resolver: Arc<dyn CanonicalApparatusResolver>,
    frames: usize,
) -> ProductionMapService {
    let service = ProductionMapService::new(store.clone(), resolver);
    let mut nodes = vec![
        json!({"id":"start", "kind":"start", "title":"Start"}),
        json!({"id":"press", "kind":"apparatus", "title":"Bosma", "apparatus_id":PRESS}),
        json!({"id":"cut", "kind":"apparatus", "title":"Rezka", "apparatus_id":CUT, "rezka_kadr_count":frames}),
    ];
    let mut edges = vec![
        json!({"from":"start", "to":"press"}),
        json!({"from":"press", "to":"cut"}),
    ];
    if intermediate {
        nodes.extend([
            json!({"id":"lam", "kind":"apparatus", "title":"Laminatsiya", "apparatus_id":LAM}),
            json!({"id":"cut-final", "kind":"apparatus", "title":"Rezka", "apparatus_id":CUT, "rezka_kadr_count":1}),
        ]);
        edges.extend([
            json!({"from":"cut", "to":"lam"}),
            json!({"from":"lam", "to":"cut-final"}),
            json!({"from":"cut-final", "to":"end"}),
        ]);
    } else {
        edges.push(json!({"from":"cut", "to":"end"}));
    }
    nodes.push(json!({"id":"end", "kind":"end", "title":"End"}));
    service
        .upsert_map(
            serde_json::from_value(json!({
                "id":ORDER, "product_code":"CUT-WASTE", "title":"Rezka WIP completion",
                "nodes":nodes, "edges":edges,
            }))
            .unwrap(),
        )
        .await
        .unwrap();
    store.put_order_run_session(serde_json::from_value(json!({
        "session_id":"press-run", "apparatus":PRESS, "order_id":ORDER, "stage_node_id":"press",
        "status":if upstream_closed {"completed"} else {"active"},
        "worker_role":"aparatchi", "worker_ref":"printer", "worker_display_name":"Printer",
        "started_at_unix":1, "updated_at_unix":2,
        "payload_json":if upstream_closed {json!({"stage_work_protocol":1, "stage_work_report":{
            "report_id":"press-report", "sequence":1, "submitted_at_unix":2,
            "worker_ref":"printer", "worker_role":"aparatchi", "worker_display_name":"Printer",
        }})} else {json!({"stage_work_protocol":1})},
    })).unwrap()).await.unwrap();
    store
        .put_apparatus_queue_states(
            PRESS,
            BTreeMap::from([(
                ORDER.into(),
                if upstream_closed {
                    "completed"
                } else {
                    "in_progress"
                }
                .into(),
            )]),
        )
        .await
        .unwrap();
    for index in 0..input_count {
        store.put_order_progress_batch(serde_json::from_value(json!({
            "batch_id":format!("input-{index}"), "session_id":"press-run", "apparatus":PRESS,
            "order_id":ORDER, "started_at_unix":1, "completed_at_unix":2,
            "action":"complete", "status":"completed", "produced_qty":100.0, "uom":"m",
            "qr_payload":format!("input-qr-{index}"), "wip_status":"waiting", "next_apparatus":CUT,
                "label_item_code":"CUT-WASTE", "label_item_name":"Film", "executor_name":"Printer",
                "worker_role":"aparatchi", "worker_ref":"printer", "worker_display_name":"Printer",
            "finished_goods_meter":100.0, "finished_goods_kg":10.0,
            "payload_json":{"stage_node_id":"press", "next_stage_node_id":"cut"},
        })).unwrap()).await.unwrap();
    }
    service
}

async fn start(service: &ProductionMapService, index: usize) {
    service
        .apply_apparatus_queue_action_with_progress(
            CUT,
            ORDER,
            queue_state::ApparatusQueueAction::Start,
            &[CUT.into()],
            actor(),
            QueueProgressInput {
                qr_payload: format!("input-qr-{index}"),
                ..Default::default()
            },
        )
        .await
        .unwrap();
}

fn output() -> QueueProgressInput {
    QueueProgressInput {
        produced_qty: Some(100.0),
        gross_qty: Some(10.0),
        diameter: Some(45.0),
        bobina_kg: Some(1.0),
        uom: "m".into(),
        ..Default::default()
    }
}

async fn seed_past_roll(store: &MemoryProductionMapStore, start: i64) {
    let mut session = store
        .active_order_run_session(CUT, ORDER)
        .await
        .unwrap()
        .unwrap();
    session.started_at_unix = 10;
    session.payload_json["wip_started_at_unix"] = json!(start);
    store.put_order_run_session(session).await.unwrap();
}

async fn timed_action(
    service: &ProductionMapService,
    action: queue_state::ApparatusQueueAction,
    input: QueueProgressInput,
) -> ApparatusQueueActionResult {
    service
        .apply_apparatus_queue_action_with_progress(
            CUT,
            ORDER,
            action,
            &[CUT.into()],
            actor(),
            input,
        )
        .await
        .unwrap_or_else(|error| panic!("{action:?}: {error:?}"))
}

#[tokio::test]
async fn wip_times_preserve_partial_roll_through_freeze_and_new_roll_starts_on_resume() {
    use queue_state::ApparatusQueueAction as Action;
    let (service, store) = fixture(false, 1, true).await;
    start(&service, 0).await;
    seed_past_roll(&store, 100).await;
    timed_action(
        &service,
        Action::Freeze,
        QueueProgressInput {
            description: "Timing test freeze".into(),
            ..Default::default()
        },
    )
    .await;
    service.unfreeze_stage(ORDER, CUT, "cut", actor()).await.unwrap();
    timed_action(&service, Action::Resume, QueueProgressInput::default()).await;
    let first = timed_action(&service, Action::DetachRoll, output())
        .await
        .progress_batch
        .unwrap();
    assert_eq!(
        first.started_at_unix, 100,
        "physical partial roll start survives freeze"
    );
    let resumed = timed_action(&service, Action::Resume, QueueProgressInput::default())
        .await
        .session
        .unwrap();
    // The first roll used 9 kg of this 10 kg WIP.
    let second = timed_action(
        &service,
        Action::DetachRoll,
        QueueProgressInput {
            gross_qty: Some(2.0),
            ..output()
        },
    )
    .await
    .progress_batch
    .unwrap();
    assert_eq!(second.started_at_unix, resumed.updated_at_unix);
    assert!(second.started_at_unix > first.started_at_unix);
    let mut corrected = first.clone();
    corrected.description = "Later measurement correction".into();
    corrected.started_at_unix = 1;
    corrected.completed_at_unix = second.completed_at_unix + 86_400;
    store.put_order_progress_batch(corrected).await.unwrap();
    let saved = store
        .progress_batch(&first.batch_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (saved.started_at_unix, saved.completed_at_unix),
        (first.started_at_unix, first.completed_at_unix)
    );
    assert_eq!(saved.description, "Later measurement correction");
}

#[tokio::test]
async fn wip_times_advance_only_at_continuous_roll_boundary() {
    use queue_state::ApparatusQueueAction as Action;
    let (service, store) = fixture(false, 2, true).await;
    start(&service, 0).await;
    seed_past_roll(&store, 100).await;
    // Replacing an exhausted input does not restart an unfinished output roll.
    timed_action(
        &service,
        Action::Merge,
        QueueProgressInput {
            qr_payload: "input-qr-1".into(),
            ..Default::default()
        },
    )
    .await;
    let first = timed_action(&service, Action::RollComplete, output())
        .await
        .progress_batch
        .unwrap();
    assert_eq!(first.started_at_unix, 100);
    let second = timed_action(&service, Action::RollComplete, output())
        .await
        .progress_batch
        .unwrap();
    assert_eq!(second.started_at_unix, first.completed_at_unix);
    let saved = store
        .progress_batch_by_qr(&first.qr_payload)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (saved.started_at_unix, saved.completed_at_unix),
        (first.started_at_unix, first.completed_at_unix)
    );
}

#[tokio::test]
async fn wip_times_seed_legacy_resume_clock_before_freeze_discards_checkpoint() {
    use queue_state::ApparatusQueueAction as Action;
    let (service, store) = fixture(false, 1, true).await;
    start(&service, 0).await;
    let mut session = store
        .active_order_run_session(CUT, ORDER)
        .await
        .unwrap()
        .unwrap();
    session.started_at_unix = 10;
    session.updated_at_unix = 100;
    session
        .payload_json
        .as_object_mut()
        .unwrap()
        .remove("wip_started_at_unix");
    session.payload_json["_resume_pause"] = json!({"legacy_checkpoint":true});
    store.put_order_run_session(session).await.unwrap();
    timed_action(
        &service,
        Action::Freeze,
        QueueProgressInput {
            description: "Freeze a pre-migration resume".into(),
            ..Default::default()
        },
    )
    .await;
    service.unfreeze_stage(ORDER, CUT, "cut", actor()).await.unwrap();
    timed_action(&service, Action::Resume, QueueProgressInput::default()).await;
    let output = timed_action(&service, Action::DetachRoll, output())
        .await
        .progress_batch
        .unwrap();
    assert_eq!(output.started_at_unix, 100);
}

#[tokio::test]
async fn wip_times_freeze_at_individual_frame_recording_even_when_cycle_closes_later() {
    use queue_state::ApparatusQueueAction as Action;
    let (service, store) = fixture(false, 1, true).await;
    start(&service, 0).await;
    seed_past_roll(&store, 100).await;
    let cycle = store
        .active_order_run_session(CUT, ORDER)
        .await
        .unwrap()
        .unwrap()
        .session_id;
    let frame: RezkaFrameProgressInput = serde_json::from_value(json!({
        "produced_qty":100.0,"gross_qty":10.0,"diameter":45.0,"bobina_kg":1.0
    }))
    .unwrap();
    let record = QueueProgressInput {
        rezka_record_frame_index: Some(1),
        rezka_output_cycle: cycle.clone(),
        rezka_frames: vec![frame.clone()],
        ..Default::default()
    };
    let printed = timed_action(&service, Action::RollComplete, record.clone())
        .await
        .progress_batch
        .unwrap();
    assert_eq!(printed.started_at_unix, 100);
    timed_action(&service, Action::RollComplete, record).await;
    tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
    let closed = timed_action(
        &service,
        Action::RollComplete,
        QueueProgressInput {
            rezka_output_cycle: cycle,
            rezka_frames: vec![frame],
            total_waste: Some(2.5),
            ..Default::default()
        },
    )
    .await
    .session
    .unwrap();
    assert!(closed.updated_at_unix > printed.completed_at_unix);
    let saved = store
        .progress_batch(&printed.batch_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (saved.started_at_unix, saved.completed_at_unix),
        (printed.started_at_unix, printed.completed_at_unix)
    );
    assert_eq!(saved.total_waste, Some(2.5));
    // The first roll used 9 kg of this 10 kg WIP.
    let next = timed_action(
        &service,
        Action::RollComplete,
        QueueProgressInput {
            gross_qty: Some(2.0),
            ..output()
        },
    )
    .await
    .progress_batch
    .unwrap();
    assert_eq!(next.started_at_unix, closed.updated_at_unix);
}

async fn check_completion_cycle(intermediate: bool) {
    let (service, store) = fixture(intermediate, 2, true).await;
    start(&service, 0).await;
    let controls = service.queue_action_controls().await.unwrap();
    let control = &controls[CUT][ORDER];
    assert_eq!(control.stage_node_id, "cut");
    assert!(!control.complete_requires_full_report);
    assert!(!control.complete_requires_rezka_total_waste_only);

    // Output quantities remain required even when waste accounting is deferred.
    assert_eq!(
        service
            .apply_apparatus_queue_action_with_progress(
                CUT,
                ORDER,
                queue_state::ApparatusQueueAction::Complete,
                &[CUT.into()],
                actor(),
                QueueProgressInput {
                    diameter: None,
                    ..output()
                },
            )
            .await,
        Err(ProductionMapError::RezkaProgressMetricsRequired)
    );

    let result = service
        .apply_apparatus_queue_action_with_progress(
            CUT,
            ORDER,
            queue_state::ApparatusQueueAction::Complete,
            &[CUT.into()],
            actor(),
            output(),
        )
        .await
        .expect("another input remains: complete this WIP without waste");
    assert_eq!(result.states[ORDER], "pending");
    let batches = store.progress_batches_for_order(ORDER).await.unwrap();
    assert_eq!(
        batches
            .iter()
            .find(|b| b.batch_id == "input-0")
            .unwrap()
            .wip_status,
        OrderProgressBatchWipStatus::Processed
    );
    assert_eq!(
        batches
            .iter()
            .find(|b| b.batch_id == "input-1")
            .unwrap()
            .wip_status,
        OrderProgressBatchWipStatus::Waiting
    );
    let produced = batches.iter().find(|b| b.apparatus == CUT).unwrap();
    assert_eq!(produced.total_waste, None);
    assert_eq!(produced.next_apparatus, if intermediate { LAM } else { "" });

    start(&service, 1).await;
    let controls = service.queue_action_controls().await.unwrap();
    let control = &controls[CUT][ORDER];
    assert_eq!(
        control.stage_node_id, "cut",
        "use the current occurrence of a repeated Rezka"
    );
    assert_eq!(control.complete_requires_full_report, !intermediate);
    assert_eq!(
        control.complete_requires_rezka_total_waste_only,
        intermediate
    );

    // A caller cannot bypass final accounting by setting the partial flag itself.
    assert_eq!(
        service
            .apply_apparatus_queue_action_with_progress(
                CUT,
                ORDER,
                queue_state::ApparatusQueueAction::Complete,
                &[CUT.into()],
                actor(),
                QueueProgressInput {
                    allow_partial_station_completion: true,
                    ..output()
                },
            )
            .await,
        Err(ProductionMapError::RezkaProgressMetricsRequired)
    );
    service
        .apply_apparatus_queue_action_with_progress(
            CUT,
            ORDER,
            queue_state::ApparatusQueueAction::Complete,
            &[CUT.into()],
            actor(),
            QueueProgressInput {
                total_waste: Some(0.5),
                ..output()
            },
        )
        .await
        .expect("last WIP accepts its waste report");
}

#[tokio::test]
async fn intermediate_rezka_defers_waste_until_its_last_wip() {
    check_completion_cycle(true).await;
}

#[tokio::test]
async fn final_rezka_preserves_its_last_wip_waste_report() {
    check_completion_cycle(false).await;
}

#[tokio::test]
async fn intermediate_rezka_defers_waste_while_upstream_is_open() {
    let (service, _) = fixture(true, 1, false).await;
    start(&service, 0).await;
    let controls = service.queue_action_controls().await.unwrap();
    assert!(!controls[CUT][ORDER].complete_requires_rezka_total_waste_only);
    let result = service
        .apply_apparatus_queue_action_with_progress(
            CUT,
            ORDER,
            queue_state::ApparatusQueueAction::Complete,
            &[CUT.into()],
            actor(),
            output(),
        )
        .await
        .expect("upstream can still produce WIP: defer accounting");
    assert_eq!(result.states[ORDER], "pending");
}

#[tokio::test]
async fn unsaved_issue_outputs_preserve_waste_in_durable_history() {
    for intermediate in [false, true] {
        let (service, store) = fixture(intermediate, 1, true).await;
        start(&service, 0).await;
        let result = service
            .apply_apparatus_queue_action_with_progress(
                CUT, ORDER, queue_state::ApparatusQueueAction::Complete,
                &[CUT.into()], actor(), QueueProgressInput {
                    rezka_frames: vec![RezkaFrameProgressInput {
                        issue_note: "All output damaged".into(), ..Default::default()
                    }],
                    total_waste: Some(2.5),
                    rezka_bosma_waste: (!intermediate).then_some(1.0),
                    rezka_lamination_waste: (!intermediate).then_some(1.0),
                    rezka_edge_waste: (!intermediate).then_some(0.5),
                    ..Default::default()
                },
            ).await.unwrap();
        let event = result.progress_event.unwrap();
        assert_eq!(event.total_waste, Some(2.5));
        assert_eq!(event.payload_json["total_waste"], 2.5);
        assert_eq!(event.rezka_bosma_waste, (!intermediate).then_some(1.0));
        assert!(store.progress_batches_for_order(ORDER).await.unwrap()
            .iter().all(|batch| batch.apparatus != CUT), "No invented output batch");
        let logs = service.queue_action_logs_for_order(ORDER).await.unwrap();
        let reports: Vec<_> = logs.iter().filter_map(|log| log.zero_output_waste.as_ref()).collect();
        assert_eq!(reports.len(), 1);
        assert_eq!(reports[0]["total_waste"], 2.5);
    }
}

#[tokio::test]
async fn next_roll_does_not_erase_or_repeat_issue_cycle_waste() {
    let (service, _) = fixture(false, 1, true).await;
    start(&service, 0).await;
    service.apply_apparatus_queue_action_with_progress(
        CUT, ORDER, queue_state::ApparatusQueueAction::RollComplete,
        &[CUT.into()], actor(), QueueProgressInput {
            rezka_frames: vec![RezkaFrameProgressInput {
                issue_note: "Damaged roll".into(), ..Default::default()
            }], total_waste: Some(2.5), ..Default::default()
        },
    ).await.unwrap();
    let next = service.apply_apparatus_queue_action_with_progress(
        CUT, ORDER, queue_state::ApparatusQueueAction::RollComplete,
        &[CUT.into()], actor(), output(),
    ).await.unwrap();
    assert_eq!(next.progress_event.unwrap().total_waste, None);
    let logs = service.queue_action_logs_for_order(ORDER).await.unwrap();
    let waste: Vec<_> = logs.iter().filter_map(|log| log.zero_output_waste.as_ref()).collect();
    assert_eq!(waste.len(), 1, "Later roll must neither erase nor repeat waste");
    assert_eq!(waste[0]["total_waste"], 2.5);
}

#[tokio::test]
#[ignore = "requires WASTE_TEST_DATABASE_URL pointing at a disposable PostgreSQL server"]
async fn postgres_unsaved_issue_waste_survives_order_and_closed_history_reads() {
    use mini_rs_erp::db::{postgres, postgres_production_map::PostgresProductionMapStore};
    use mini_rs_erp::db::postgres_waste_bins::{
        PostgresWasteBinStore, WasteBinAccessInput,
    };
    let url = std::env::var("WASTE_TEST_DATABASE_URL").expect("disposable database URL required");
    let admin = sqlx::PgPool::connect(&url).await.unwrap();
    for intermediate in [false, true] {
        let name = format!("issue_waste_test_{:032x}", rand::random::<u128>());
        sqlx::query(&format!("CREATE DATABASE {name}")).execute(&admin).await.unwrap();
        let options = url.parse::<sqlx::postgres::PgConnectOptions>().unwrap().database(&name);
        let pool = sqlx::PgPool::connect_with(options.clone()).await.unwrap();
        postgres::apply_postgres_migrations_through_version(&pool, "0121").await.unwrap();
        postgres::canonical_apparatus_service(pool.clone()).bootstrap_factory_defaults().await.unwrap();
        postgres::apply_foundation_migration(&pool).await.unwrap();
        let store = Arc::new(PostgresProductionMapStore::new(pool.clone()));
        let resolver = Arc::new(CanonicalServiceApparatusResolver::new(
            postgres::canonical_apparatus_service(pool.clone()),
        ));
        let service = fixture_with_store(intermediate, 1, true, store.clone(), resolver).await;
        store.put_apparatus_sequence(CUT, vec![ORDER.into()]).await.unwrap();
        let bins = PostgresWasteBinStore::new(pool.clone());
        let receiver = QueueActionActor {
            role: "chiqindi_qabulchi".into(),
            ref_: "waste-receiver".into(),
            display_name: "Chiqindi qabul qiluvchi".into(),
        };
        let cycle_id = if intermediate {
            let other = QueueActionActor {
                ref_: "other-cut-worker".into(),
                ..actor()
            };
            let access = WasteBinAccessInput {
                waste_mode: None,
                name: "Smenalar uchun quti".into(),
                apparatus_ids: vec![CUT.into()],
            };
            let private = bins
                .register("cut-private-registration", 1.0, None, &access, &receiver)
                .await
                .unwrap();
            let active = bins.assign(private["code"].as_str().unwrap(), CUT, &other)
                .await
                .unwrap();
            Some(active["cycle"]["id"].as_str().unwrap().to_owned())
        } else {
            let access = WasteBinAccessInput {
                waste_mode: None,
                name: "Rezka chiqindisi".into(),
                apparatus_ids: vec![CUT.into()],
            };
            let saved = bins
                .register("cut-test-registration", 1.0, None, &access, &receiver)
                .await
                .unwrap();
            let next = bins
                .register("cut-next-registration", 1.0, None, &access, &receiver)
                .await
                .unwrap();
            let code = saved["code"].as_str().unwrap();
            let next_code = next["code"].as_str().unwrap();
            let bin = bins.assign(code, CUT, &actor()).await.unwrap();
            let cycle_id = bin["cycle"]["id"].as_str().unwrap();
            // Old deployments could already have counted part of this report.
            let operator = actor();
            sqlx::query(
                "INSERT INTO mini_waste_bin_entries
                    (id, origin, request_id, apparatus_id, order_id, expected_cycle_id, cycle_id,
                     reported_units, units, reconcile_manual, reason, actor_role, actor_ref,
                     actor_display_name, assigned_at, assigned_by_ref)
                 VALUES ('legacy-cut-entry','manual','legacy-cut-entry',$1,$2,$3,$3,
                         1000000,1000000,false,'Chet chiqindisi',$4,$5,$6,now(),$5)",
            )
            .bind(CUT)
            .bind(ORDER)
            .bind(cycle_id)
            .bind(&operator.role)
            .bind(&operator.ref_)
            .bind(&operator.display_name)
            .execute(&pool)
            .await
            .unwrap();
            let sealed = bins
                .submit(code, cycle_id, Some(next_code), &actor())
                .await
                .unwrap();
            assert_eq!(sealed["cycle"]["expected_kg"], 1.0);
            Some(sealed["replacement"]["cycle"]["id"].as_str().unwrap().to_owned())
        };
        start(&service, 0).await;
        let result = service.apply_apparatus_queue_action_with_progress(
            CUT, ORDER, queue_state::ApparatusQueueAction::Complete,
            &[CUT.into()], actor(), QueueProgressInput {
                rezka_frames: vec![RezkaFrameProgressInput { issue_note: "Every output damaged".into(), ..Default::default() }],
                total_waste: Some(2.5), rezka_bosma_waste: (!intermediate).then_some(1.0),
                rezka_lamination_waste: (!intermediate).then_some(1.0),
                rezka_edge_waste: (!intermediate).then_some(0.5), ..Default::default()
            },
        ).await.unwrap();
        assert!(result.progress_batches.is_empty());
        let persisted: serde_json::Value = sqlx::query_scalar(
            "SELECT payload_json->'zero_output_waste' FROM mini_queue_action_events WHERE order_id=$1 AND action='complete'")
            .bind(ORDER).fetch_one(&pool).await.unwrap();
        assert_eq!(persisted["total_waste"], 2.5);
        assert_eq!(persisted["rezka_bosma_waste"], if intermediate { json!(null) } else { json!(1.0) });
        let ledger: Vec<(Option<String>, i64, String)> = sqlx::query_as(
            "SELECT cycle_id, units, actor_ref FROM mini_waste_bin_entries
             WHERE order_id=$1 AND apparatus_id=$2 AND origin='production'",
        )
        .bind(ORDER).bind(CUT).fetch_all(&pool).await.unwrap();
        let new_units = if intermediate { 2_500_000 } else { 1_500_000 };
        assert_eq!(ledger, vec![(cycle_id, new_units, actor().ref_)]);
        assert!(store.progress_batches_for_order(ORDER).await.unwrap().iter().all(|b| b.apparatus != CUT));
        pool.close().await;
        // Both SQL projections and the closed-order serializer read the durable
        // event after reconnect, without relying on a session/cache payload.
        let pool = sqlx::PgPool::connect_with(options).await.unwrap();
        let service = ProductionMapService::new(
            Arc::new(PostgresProductionMapStore::new(pool.clone())),
            Arc::new(CanonicalServiceApparatusResolver::new(
                postgres::canonical_apparatus_service(pool.clone()),
            )),
        );
        let logs = service.queue_action_logs_for_order(ORDER).await.unwrap();
        let order_reports: Vec<_> = logs.iter().filter_map(|log| log.zero_output_waste.as_ref()).collect();
        assert_eq!(order_reports, vec![&persisted]);
        let logs = service.queue_action_logs_for_worker(&[actor().ref_], "Worker", 100).await.unwrap();
        let worker_reports: Vec<_> = logs.iter().filter_map(|log| log.zero_output_waste.as_ref()).collect();
        assert_eq!(worker_reports, vec![&persisted]);
        assert!(serde_json::to_value(&logs).unwrap().as_array().unwrap().iter()
            .any(|log| log.get("zero_output_waste") == Some(&persisted)));
        let closed = service.fully_completed_orders(100).await.unwrap();
        if intermediate {
            assert!(closed.iter().all(|order| order.order_id != ORDER));
        } else {
            let order = closed.iter().find(|order| order.order_id == ORDER).expect("closed final-cut order");
            let closed_json = serde_json::to_value(order).unwrap();
            let closed_reports: Vec<_> = closed_json["logs"].as_array().unwrap().iter()
                .filter_map(|log| log.get("zero_output_waste")).collect();
            assert_eq!(closed_reports, vec![&persisted]);
        }
        pool.close().await;
        sqlx::query(&format!("DROP DATABASE {name}")).execute(&admin).await.unwrap();
    }
    admin.close().await;
}

#[tokio::test]
async fn rezka_net_limit_follows_the_scanned_roll_across_pause_and_merge() {
    use queue_state::ApparatusQueueAction as Action;
    let (service, store) = fixture(false, 2, true).await;
    strict_limit(&service).await;
    start(&service, 0).await;
    let first = timed_action(&service, Action::Pause, output()).await;
    assert_eq!(first.progress_batches.len(), 1);
    assert_eq!(
        first.rezka_weight_warning,
        Some(json!({
            "remaining_kg":1.0, "next_kg":9.0, "frame_count":1
        }))
    );
    timed_action(&service, Action::Resume, QueueProgressInput::default()).await;
    let before = store.progress_batches_for_order(ORDER).await.unwrap();
    let session = store.active_order_run_session(CUT, ORDER).await.unwrap();
    // 10 kg input, 9 kg already detached. A waiting second roll gives no credit.
    let rejected = service
        .apply_apparatus_queue_action_with_progress(
            CUT,
            ORDER,
            Action::Pause,
            &[CUT.into()],
            actor(),
            QueueProgressInput {
                gross_qty: Some(2.000001),
                ..output()
            },
        )
        .await;
    assert_eq!(rejected.unwrap_err(), ProductionMapError::WipOutputLimit {
        meters: false, input: 10_000_000, used: 9_000_000, requested: 1_000_001,
    });
    assert_eq!(
        store.progress_batches_for_order(ORDER).await.unwrap(),
        before
    );
    assert_eq!(
        store.active_order_run_session(CUT, ORDER).await.unwrap(),
        session
    );
    timed_action(
        &service,
        Action::Merge,
        QueueProgressInput {
            qr_payload: "input-qr-1".into(),
            ..Default::default()
        },
    )
    .await;
    timed_action(
        &service,
        Action::Pause,
        QueueProgressInput {
            gross_qty: Some(12.0),
            ..output()
        },
    )
    .await;
}

#[tokio::test]
async fn rezka_four_frames_warn_after_second_group_and_allow_smaller_rolls() {
    use queue_state::ApparatusQueueAction as Action;
    let store = Arc::new(MemoryProductionMapStore::new());
    let service = fixture_with_frames(false, 1, true, store.clone(), resolver(), 4).await;
    let mut source = store.progress_batch("input-0").await.unwrap().unwrap();
    source.finished_goods_kg = Some(102.0);
    source.bobina_kg = Some(2.0);
    store.put_order_progress_batch(source).await.unwrap();
    strict_limit(&service).await;
    start(&service, 0).await;
    let group = |gross| QueueProgressInput {
        rezka_frames: vec![
            RezkaFrameProgressInput {
                produced_qty: Some(100.0),
                gross_qty: Some(gross),
                diameter: Some(45.0),
                bobina_kg: Some(1.0),
                ..Default::default()
            };
            4
        ],
        ..Default::default()
    };
    let first = timed_action(&service, Action::Pause, group(11.0)).await;
    assert_eq!(first.rezka_weight_warning, None);
    timed_action(&service, Action::Resume, QueueProgressInput::default()).await;
    let second = timed_action(&service, Action::Pause, group(11.0)).await;
    assert_eq!(
        second.rezka_weight_warning,
        Some(json!({
            "frame_count":4, "next_kg":40.0, "remaining_kg":20.0
        }))
    );
    let resumed = timed_action(&service, Action::Resume, QueueProgressInput::default()).await;
    let cycle = resumed.session.unwrap().payload_json["rezka_output_cycle"]
        .as_str()
        .unwrap()
        .to_owned();
    let single = |gross| QueueProgressInput {
        rezka_record_frame_index: Some(1),
        rezka_output_cycle: cycle.clone(),
        rezka_frames: vec![group(gross).rezka_frames.remove(0)],
        ..Default::default()
    };
    for (action, input) in [
        (Action::RollComplete, single(21.1)),
        (Action::Pause, group(6.1)),
        (
            Action::Complete,
            QueueProgressInput {
                total_waste: Some(2.5),
                rezka_bosma_waste: Some(1.0),
                rezka_lamination_waste: Some(1.0),
                rezka_edge_waste: Some(0.5),
                ..group(6.1)
            },
        ),
    ] {
        let error = service
            .apply_apparatus_queue_action_with_progress(
                CUT,
                ORDER,
                action,
                &[CUT.into()],
                actor(),
                input,
            )
            .await
            .unwrap_err();
        assert!(matches!(error, ProductionMapError::WipOutputLimit { meters: false, .. }));
    }
    assert_eq!(
        store.progress_batches_for_order(ORDER).await.unwrap().len(),
        9
    );
    let saved = timed_action(&service, Action::RollComplete, single(6.0)).await;
    assert_eq!(saved.rezka_weight_warning, None);
    let closed = timed_action(
        &service,
        Action::Pause,
        QueueProgressInput {
            rezka_output_cycle: cycle,
            ..group(6.0)
        },
    )
    .await;
    assert_eq!(closed.progress_batches.len(), 3);
    assert_eq!(closed.rezka_weight_warning.unwrap()["remaining_kg"], 0.0);
    assert_eq!(
        store.progress_batches_for_order(ORDER).await.unwrap().len(),
        13
    );
}

#[tokio::test]
async fn rezka_weight_correction_replaces_the_original_roll_in_the_balance() {
    use queue_state::ApparatusQueueAction as Action;
    let (service, store) = fixture(true, 1, true).await;
    start(&service, 0).await;
    let roll = timed_action(&service, Action::Pause, output())
        .await
        .progress_batch
        .unwrap();
    let correction = |gross| {
        serde_json::from_value(json!({
            "batch_id":roll.batch_id, "expected_revision":roll.revision,
            "produced_qty":roll.produced_qty, "uom":roll.uom,
            "finished_goods_kg":gross, "bobina_kg":1.0, "diameter":45.0,
            "finished_goods_meter":100.0, "reason":"Correct scale reading"
        })).unwrap()
    };
    let error = service
        .correct_progress_batch(correction(11.1), &actor())
        .await
        .unwrap_err();
    assert!(matches!(error, ProductionMapError::WipOutputLimit { meters: false, .. }));
    assert_eq!(store.progress_batch(&roll.batch_id).await.unwrap().unwrap(), roll);
    service
        .correct_progress_batch(correction(11.0), &actor())
        .await
        .unwrap();
}

#[tokio::test]
async fn producer_history_reports_only_direct_input_weights_even_after_a_splice() {
    use queue_state::ApparatusQueueAction as Action;
    let (service, store) = fixture(false, 3, true).await;
    let mut source = store.progress_batch("input-1").await.unwrap().unwrap();
    source.bobina_kg = Some(1.5);
    store.put_order_progress_batch(source).await.unwrap();
    start(&service, 0).await;
    let first = timed_action(&service, Action::Pause, output())
        .await
        .progress_batch
        .unwrap();
    timed_action(&service, Action::Resume, QueueProgressInput::default()).await;
    timed_action(
        &service,
        Action::Merge,
        QueueProgressInput {
            qr_payload: "input-qr-1".into(),
            ..Default::default()
        },
    )
    .await;
    let splice = timed_action(
        &service,
        Action::Pause,
        QueueProgressInput {
            gross_qty: Some(9.0),
            ..output()
        },
    )
    .await
    .progress_batch
    .unwrap();
    let mut query = WipProgressBatchQuery::new("", "", "", None, true, ORDER, 500);
    query.producer_apparatus = CUT.into();
    let rows = service.wip_progress_batches(query).await.unwrap();
    assert_eq!(rows.len(), 2);
    let inputs = |id: &str| {
        rows.iter().find(|b| b.batch_id == id).unwrap().payload_json["history_input_net_kg"].clone()
    };
    assert_eq!(inputs(&first.batch_id), json!({"input-0":10.0}));
    assert_eq!(
        inputs(&splice.batch_id),
        json!({"input-0":10.0, "input-1":8.5})
    );
    assert!(
        store
            .progress_batch(&splice.batch_id)
            .await
            .unwrap()
            .unwrap()
            .payload_json
            .get("history_input_net_kg")
            .is_none()
    );
}

#[tokio::test]
async fn move_printed_frames_keeps_qrs_and_limits_the_new_input_independently() {
    use queue_state::ApparatusQueueAction as Action;
    let store = Arc::new(MemoryProductionMapStore::new());
    let service = fixture_with_frames(false, 3, true, store.clone(), resolver(), 3).await;
    strict_limit(&service).await;
    start(&service, 0).await;
    let cycle = store
        .active_order_run_session(CUT, ORDER)
        .await
        .unwrap()
        .unwrap()
        .session_id;
    let frame = |gross| RezkaFrameProgressInput {
        produced_qty: Some(100.0),
        gross_qty: Some(gross),
        diameter: Some(45.0),
        bobina_kg: Some(1.0),
        ..Default::default()
    };
    let mut printed = vec![];
    for index in 1..=2 {
        printed.push(
            timed_action(
                &service,
                Action::RollComplete,
                QueueProgressInput {
                    rezka_output_cycle: cycle.clone(),
                    rezka_record_frame_index: Some(index),
                    rezka_frames: vec![frame(5.0)],
                    ..Default::default()
                },
            )
            .await
            .progress_batch
            .unwrap(),
        );
    }
    let close = |gross| QueueProgressInput {
        rezka_output_cycle: cycle.clone(),
        rezka_frames: vec![frame(5.0), frame(5.0), frame(gross)],
        ..Default::default()
    };
    let assigned = [CUT.to_string()];
    let blocked = || {
        service.apply_apparatus_queue_action_with_progress(
            CUT,
            ORDER,
            Action::DetachRoll,
            &assigned,
            actor(),
            close(4.0),
        )
    };
    assert!(matches!(
        blocked().await,
        Err(ProductionMapError::WipOutputLimit { meters: false, .. })
    ));
    let mut other = actor();
    other.ref_ = "another".into();
    let transfer = |i: usize, qr, who| {
        service.move_wip_output(&printed[i].batch_id, "input-0", qr, &assigned, who)
    };
    assert!(transfer(1, "input-qr-1", other).await.is_err());
    assert!(transfer(1, "input-qr-0", actor()).await.is_err());
    assert_eq!(
        store
            .progress_batch(&printed[1].batch_id)
            .await
            .unwrap()
            .unwrap()
            .parent_batch_id,
        "input-0"
    );
    for i in [1, 0] {
        transfer(i, "input-qr-1", actor()).await.unwrap();
        let b = store
            .progress_batch(&printed[i].batch_id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(b.qr_payload, printed[i].qr_payload);
        assert_eq!(b.parent_batch_id, "input-1");
        assert_eq!(
            b.payload_json["source_input_links"][0]["input_batch_id"],
            "input-1"
        );
        assert_eq!(
            b.payload_json["source_input_links"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
    }
    assert!(transfer(0, "input-qr-2", actor()).await.is_err());
    assert!(matches!(
        blocked().await,
        Err(ProductionMapError::WipOutputLimit { meters: false, .. })
    ));
    let closed = timed_action(&service, Action::DetachRoll, close(3.0)).await;
    assert_eq!(closed.progress_batches.len(), 1);
    assert_eq!(closed.progress_batches[0].parent_batch_id, "input-1");
    timed_action(&service, Action::Resume, Default::default()).await;
    timed_action(
        &service,
        Action::Merge,
        QueueProgressInput {
            qr_payload: "input-qr-2".into(),
            ..Default::default()
        },
    )
    .await;
    let merged = timed_action(
        &service,
        Action::DetachRoll,
        QueueProgressInput {
            rezka_frames: vec![frame(4.0); 3],
            ..Default::default()
        },
    )
    .await;
    let links = merged.progress_batches[0].payload_json["source_input_links"]
        .as_array()
        .unwrap();
    assert_eq!(links.len(), 2);
    assert_eq!(links[0]["input_batch_id"], "input-1");
    assert_eq!(links[1]["input_batch_id"], "input-2");
}

#[tokio::test]
async fn lamination_move_uses_meters_preserves_detach_and_rejects_overflow() {
    use queue_state::ApparatusQueueAction as Action;
    let (service, store) = fixture(false, 3, true).await;
    let mut map = store.map_by_id(ORDER).await.unwrap().unwrap();
    let node = map.nodes.iter_mut().find(|n| n.id == "cut").unwrap();
    node.apparatus_id = LAM.into();
    node.rezka_kadr_count = None;
    store.put_map(map).await.unwrap();
    for i in 0..3 {
        let mut input = store
            .progress_batch(&format!("input-{i}"))
            .await
            .unwrap()
            .unwrap();
        input.next_apparatus = LAM.into();
        if i == 2 {
            input.finished_goods_meter = Some(30.0);
            input.produced_qty = 30.0;
        }
        store.put_order_progress_batch(input).await.unwrap();
    }
    let assigned = [LAM.to_owned()];
    let run = |action, progress| {
        service.apply_apparatus_queue_action_with_progress(
            LAM,
            ORDER,
            action,
            &assigned,
            actor(),
            progress,
        )
    };
    run(
        Action::Start,
        QueueProgressInput {
            qr_payload: "input-qr-0".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let roll = |m| QueueProgressInput {
        finished_goods_kg: Some(19.0),
        bobina_kg: Some(1.0),
        finished_goods_meter: Some(m),
        ..Default::default()
    };
    let printed = run(Action::DetachRoll, roll(60.0))
        .await
        .unwrap()
        .progress_batch
        .unwrap();
    let transfer =
        |qr| service.move_wip_output(&printed.batch_id, "input-0", qr, &assigned, actor());
    assert!(matches!(
        transfer("input-qr-2").await,
        Err(ProductionMapError::WipOutputLimit { meters: true, .. })
    ));
    assert_eq!(
        store
            .progress_batch("input-2")
            .await
            .unwrap()
            .unwrap()
            .wip_status,
        OrderProgressBatchWipStatus::Waiting
    );
    transfer("input-qr-1").await.unwrap();
    transfer("input-qr-1").await.unwrap();
    let moved = store
        .progress_batch(&printed.batch_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(moved.parent_batch_id, "input-1");
    assert_eq!(moved.qr_payload, printed.qr_payload);
    assert_eq!(moved.completed_at_unix, printed.completed_at_unix);
    run(Action::Resume, Default::default()).await.unwrap();
    assert!(matches!(
        run(Action::DetachRoll, roll(41.0)).await,
        Err(ProductionMapError::WipOutputLimit {
            meters: true,
            input: 100_000_000,
            used: 60_000_000,
            requested: 41_000_000
        })
    ));
    let rest = run(Action::DetachRoll, roll(40.0))
        .await
        .unwrap()
        .progress_batch
        .unwrap();
    assert_eq!(rest.parent_batch_id, "input-1");
}

#[tokio::test]
async fn transfer_cannot_relabel_a_physical_splice_or_used_roll() {
    use queue_state::ApparatusQueueAction as Action;
    let (service, store) = fixture(false, 3, true).await;
    start(&service, 0).await;
    timed_action(
        &service,
        Action::Merge,
        QueueProgressInput {
            qr_payload: "input-qr-1".into(),
            ..Default::default()
        },
    )
    .await;
    let splice = timed_action(&service, Action::DetachRoll, output())
        .await
        .progress_batch
        .unwrap();
    let assigned = [CUT.to_owned()];
    let transfer = |id| service.move_wip_output(id, "input-1", "input-qr-2", &assigned, actor());
    assert_eq!(
        splice.payload_json["source_input_links"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(matches!(
        transfer(&splice.batch_id).await,
        Err(ProductionMapError::WipMoveDenied)
    ));
    timed_action(&service, Action::Resume, Default::default()).await;
    let mut used = timed_action(&service, Action::DetachRoll, output())
        .await
        .progress_batch
        .unwrap();
    used.wip_status = OrderProgressBatchWipStatus::InUse;
    used.used_by_session_id = "downstream".into();
    store.put_order_progress_batch(used.clone()).await.unwrap();
    assert!(matches!(
        transfer(&used.batch_id).await,
        Err(ProductionMapError::WipMoveDenied)
    ));
    assert_eq!(
        store
            .progress_batch("input-2")
            .await
            .unwrap()
            .unwrap()
            .wip_status,
        OrderProgressBatchWipStatus::Waiting
    );
}

#[tokio::test]
async fn legacy_shortfall_closes_once_on_valid_scan_without_crediting_old_outputs() {
    use queue_state::ApparatusQueueAction as Action;
    let (service, store) = fixture(false, 3, true).await;
    strict_limit(&service).await;
    start(&service, 0).await;
    timed_action(&service, Action::Pause, output()).await;
    timed_action(&service, Action::Resume, QueueProgressInput::default()).await;
    let mut input = store.progress_batch("input-0").await.unwrap().unwrap();
    input.finished_goods_kg = Some(5.0);
    store.put_order_progress_batch(input).await.unwrap();
    let mut session = store.active_order_run_session(CUT, ORDER).await.unwrap().unwrap();
    session.payload_json["_closed_wip_group"] = json!({
        "session_id":session.session_id, "last_input":"input-0",
        "reason":"legacy_overrun", "lineage":session.payload_json["input_lineage"]
    });
    store.put_order_run_session(session.clone()).await.unwrap();
    let assigned = vec![CUT.to_owned()];
    let submit = |action, data| service.apply_apparatus_queue_action_with_progress(
        CUT, ORDER, action, &assigned, actor(), data);
    let scan = |i| QueueProgressInput { qr_payload:format!("input-qr-{i}"), ..Default::default() };
    assert!(submit(Action::Merge, scan(0)).await.is_err());
    assert!(matches!(submit(Action::Pause, output()).await, Err(ProductionMapError::WipOutputLimit { .. })));
    assert_eq!(store.active_order_run_session(CUT, ORDER).await.unwrap().unwrap(), session);
    let next = submit(Action::Merge, scan(1)).await.unwrap().session.unwrap();
    assert_eq!(next.payload_json["wip_previous_inputs"][0]["last_input"], "input-0");
    assert_eq!(next.payload_json["input_lineage"].as_array().unwrap().len(), 1);
    assert!(next.payload_json.get("_closed_wip_group").is_none());
    assert!(matches!(submit(Action::Pause, QueueProgressInput {
        gross_qty:Some(11.1), ..output()
    }).await, Err(ProductionMapError::WipOutputLimit { input:10_000_000, used:0, .. })));
    let saved = submit(Action::Pause, output()).await.unwrap();
    assert_eq!(saved.progress_batches[0].parent_batch_id, "input-1");
    assert_eq!(saved.progress_batches[0].payload_json["source_input_links"].as_array().unwrap().len(), 1);
    timed_action(&service, Action::Resume, QueueProgressInput::default()).await;
    let merged = submit(Action::Merge, scan(2)).await.unwrap().session.unwrap();
    assert_eq!(merged.payload_json["input_lineage"].as_array().unwrap().len(), 2);
    assert_eq!(merged.payload_json["wip_previous_inputs"].as_array().unwrap().len(), 1);
}
