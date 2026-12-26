use super::*;

const CUT: &str = "apparatus:default:asset-010";
const A1: (&str, &str) = ("aparatchi", "ap-1");
const A2: (&str, &str) = ("aparatchi", "ap-2");
const R1: (&str, &str) = ("rezka_master", "rz-1");
const R2: (&str, &str) = ("rezka_master", "rz-2");

fn person((role, worker): (&str, &str)) -> QueueActionActor {
    QueueActionActor {
        role: role.into(),
        ref_: worker.into(),
        display_name: format!("Operator {worker}"),
    }
}

async fn seed(f: &Fixture, original: &QueueActionActor) -> OrderRunSession {
    // The print fixture produces a real batch with a QR and a previous history.
    f.cancel(&f.control().await.unwrap().resume_id)
        .await
        .unwrap();
    f.service.upsert_map(serde_json::from_value(json!({
        "id":f.order,"title":f.order,"product_code":"REP","roll_count":7,"width_mm":650,
        "nodes":[{"id":"start","kind":"start","title":"Start"},
            {"id":"print","kind":"apparatus","title":"Print","apparatus_id":MACHINE},
            {"id":"cut","kind":"apparatus","title":"Cut","apparatus_id":CUT,"rezka_kadr_count":1},
            {"id":"end","kind":"end","title":"End"}],
        "edges":[{"from":"start","to":"print"},{"from":"print","to":"cut"},{"from":"cut","to":"end"}]
    })).unwrap()).await.unwrap();
    let mut input = f.batches().await.remove(0);
    assert_eq!(input.worker_ref, actor().ref_);
    assert!(input.produced_qty > 0.0 && !input.qr_payload.is_empty());
    input.wip_status = OrderProgressBatchWipStatus::InUse;
    input.used_by_apparatus = CUT.into();
    // The first frame derives its QR from the numeric stamp in the run ID.
    input.used_by_session_id = format!(
        "order-run:10000000000:apparatus-default-asset-010:{}:{}",
        f.order, original.ref_
    );
    f.store
        .put_order_progress_batch(input.clone())
        .await
        .unwrap();
    let paused = OrderRunSession {
        session_id: input.used_by_session_id.clone(),
        apparatus: CUT.into(),
        order_id: f.order.clone(),
        stage_node_id: "cut".into(),
        status: OrderRunStatus::RollDetached,
        worker_role: original.role.clone(),
        worker_ref: original.ref_.clone(),
        worker_display_name: original.display_name.clone(),
        started_at_unix: 10,
        updated_at_unix: 15,
        payload_json: json!({
            "input_progress_batch_id":input.batch_id,"input_progress_qr_payload":input.qr_payload,
            "stage_work_protocol":1,"last_action":"detach_roll","pause_reason":"change bobbin",
            "rezka_recorded_output_closed":true,"rezka_output_revision":7,"rezka_output_report":[]
        }),
    };
    f.store.put_order_run_session(paused.clone()).await.unwrap();
    f.store
        .put_apparatus_sequence(CUT, vec![f.order.clone()])
        .await
        .unwrap();
    f.store
        .put_apparatus_queue_states(CUT, [(f.order.clone(), "paused".into())].into())
        .await
        .unwrap();
    paused
}

async fn rows(f: &Fixture) -> Value {
    cross_role_db::execution_rows(&f.pool, &f.order).await
}

async fn current(f: &Fixture) -> OrderRunSession {
    f.store
        .active_order_run_session(CUT, &f.order)
        .await
        .unwrap()
        .unwrap()
}

async fn resume(f: &Fixture, by: &QueueActionActor) -> String {
    f.service
        .apply_apparatus_queue_action_with_progress(
            CUT,
            &f.order,
            Action::Resume,
            &[CUT.into()],
            by.clone(),
            Default::default(),
        )
        .await
        .unwrap();
    let controls = f.service.queue_action_controls().await.unwrap();
    let control = controls[CUT][&f.order]
        .re_pause
        .as_ref()
        .expect("Cut resume authority");
    assert_eq!(control.worker_role, by.role);
    assert_eq!(control.worker_ref, by.ref_);
    let run = current(f).await;
    assert_eq!(run.status, OrderRunStatus::Active);
    assert_eq!(run.worker_role, by.role);
    assert_eq!(run.worker_ref, by.ref_);
    control.resume_id.clone()
}

async fn stop(f: &Fixture, token: &str, by: &QueueActionActor) -> Result<(), ProductionMapError> {
    f.service
        .re_pause_resumed_work(CUT, &f.order, token, &[CUT.into()], by.clone())
        .await
}

#[tokio::test]
#[ignore = "isolated RE_PAUSE_TEST_DATABASE_URL required"]
async fn cut_re_pause_restores_only_the_unused_resume_and_replays_its_receipt() {
    cross_role_db::isolated("RE_PAUSE_TEST_DATABASE_URL", |pool| async move {
        for (from, to, id, stale, revoked, retry) in [
            (
                A1,
                A1,
                "CR-REPAUSE-002",
                "CR-REPAUSE-033",
                "CR-REPAUSE-039",
                "CR-REPAUSE-045",
            ),
            (
                A1,
                A2,
                "CR-REPAUSE-003",
                "CR-REPAUSE-034",
                "CR-REPAUSE-040",
                "CR-REPAUSE-046",
            ),
            (
                A1,
                R1,
                "CR-REPAUSE-001",
                "CR-REPAUSE-035",
                "CR-REPAUSE-041",
                "CR-REPAUSE-047",
            ),
            (
                R1,
                A1,
                "CR-REPAUSE-004",
                "CR-REPAUSE-036",
                "CR-REPAUSE-042",
                "CR-REPAUSE-048",
            ),
            (
                R1,
                R1,
                "CR-REPAUSE-005",
                "CR-REPAUSE-037",
                "CR-REPAUSE-043",
                "CR-REPAUSE-049",
            ),
            (
                R1,
                R2,
                "CR-REPAUSE-006",
                "CR-REPAUSE-038",
                "CR-REPAUSE-044",
                "CR-REPAUSE-050",
            ),
        ] {
            eprintln!("{id} {stale} {revoked} {retry}");
            let second = Fixture::with_pool(pool.clone()).await;
            second.release().await;
            let f = Fixture::with_pool(pool.clone()).await;
            let previous = person(from);
            let by = person(to);
            let original = seed(&f, &previous).await;
            let before = rows(&f).await;
            let token = resume(&f, &by).await;
            let active = rows(&f).await;
            assert_eq!(active["batches"], before["batches"], "{id}");
            let other_role = if to.0 == A1.0 { R1.0 } else { A1.0 };
            for (label, op, token, assigned) in [
                (stale, by.clone(), "unspent-old-token", vec![CUT.into()]),
                (revoked, by.clone(), token.as_str(), vec![]),
                (
                    "different employee",
                    person((to.0, "other")),
                    token.as_str(),
                    vec![CUT.into()],
                ),
                (
                    "same ref wrong role",
                    person((other_role, to.1)),
                    token.as_str(),
                    vec![CUT.into()],
                ),
            ] {
                assert_eq!(
                    f.service
                        .re_pause_resumed_work(CUT, &f.order, token, &assigned, op)
                        .await,
                    Err(ProductionMapError::QueueActionNotAllowed),
                    "{id} {label}"
                );
                assert_eq!(rows(&f).await, active, "{id} {label}");
            }
            if from != to {
                assert_eq!(
                    stop(&f, &token, &previous).await,
                    Err(ProductionMapError::QueueActionNotAllowed),
                    "{id}"
                );
                assert_eq!(rows(&f).await, active, "{id}");
            }
            stop(&f, &token, &by).await.unwrap();
            let paused = current(&f).await;
            assert_eq!(paused.session_id, original.session_id, "{id}");
            assert_eq!(paused.status, OrderRunStatus::RollDetached, "{id}");
            assert_eq!(paused.worker_role, by.role, "{id}");
            assert_eq!(paused.worker_ref, by.ref_, "{id}");
            let mut expected = original.payload_json;
            expected["rezka_output_revision"] = json!(9);
            assert_eq!(paused.payload_json, expected, "{id}");
            let after = rows(&f).await;
            for key in ["batches", "materials"] {
                assert_eq!(after[key], before[key], "{id} {key}");
            }
            let actions = after["actions"].as_array().unwrap();
            let old = before["actions"].as_array().unwrap();
            assert_eq!(&actions[..old.len()], old.as_slice(), "{id}");
            assert_eq!(actions.len(), old.len() + 2, "{id}");
            for (entry, kind) in actions[old.len()..].iter().zip(["resume", "pause"]) {
                assert_eq!(entry["action"], kind, "{id}");
                assert_eq!(entry["actor_role"], by.role, "{id}");
                assert_eq!(entry["actor_ref"], by.ref_, "{id}");
                assert_eq!(entry["canonical_apparatus_id"], CUT, "{id}");
            }
            assert_eq!(actions[old.len()]["event_id"], token, "{id}");
            assert_eq!(
                actions.last().unwrap()["event_id"],
                format!("re-pause:{token}"),
                "{id}"
            );
            let history = after["history"].as_array().unwrap();
            let prior = before["history"].as_array().unwrap();
            assert_eq!(&history[..prior.len()], prior.as_slice(), "{id}");
            let stops: Vec<_> = history
                .iter()
                .filter(|e| {
                    e["payload_json"]["resume_id"] == token
                        && e["payload_json"]["event"] == "re_pause"
                })
                .collect();
            assert_eq!(stops.len(), 1, "{id}");
            assert_eq!(stops[0]["action"], "pause", "{id}");
            assert_eq!(
                stops[0]["event_id"],
                format!("progress:re-pause:{token}"),
                "{id}"
            );
            assert_eq!(stops[0]["produced_qty"].as_f64(), Some(0.0), "{id}");
            assert_eq!(stops[0]["worker_ref"], by.ref_, "{id}");
            assert_eq!(stops[0]["worker_role"], by.role, "{id}");
            assert_eq!(stops[0]["session_id"], original.session_id, "{id}");
            assert_eq!(
                f.service.apparatus_queue_states().await.unwrap()[CUT][&f.order],
                "paused",
                "{id}"
            );
            stop(&f, &token, &by).await.unwrap();
            assert_eq!(rows(&f).await, after, "{retry}: duplicate");
            let next = resume(&f, &by).await;
            assert_ne!(next, token, "{retry}");
            let later = rows(&f).await;
            stop(&f, &token, &by).await.unwrap();
            assert_eq!(
                rows(&f).await,
                later,
                "{retry}: must not overwrite new work"
            );
            for stranger in [person((other_role, to.1)), person((to.0, "other"))] {
                assert_eq!(
                    stop(&f, &token, &stranger).await,
                    Err(ProductionMapError::QueueActionNotAllowed),
                    "{retry}: {stranger:?} must not receive another operator's receipt"
                );
                assert_eq!(rows(&f).await, later, "{retry}: changed the new session");
            }
            // Same token, real second apparatus and order. The receipt must be scoped.
            let second_before = rows(&second).await;
            for (machine, order) in [
                ("apparatus:default:asset-011", &f.order),
                (CUT, &second.order),
            ] {
                assert_eq!(
                    f.service
                        .re_pause_resumed_work(
                            machine,
                            order,
                            &token,
                            &[machine.into()],
                            by.clone()
                        )
                        .await,
                    Err(ProductionMapError::QueueActionNotAllowed),
                    "{retry}: foreign object"
                );
            }
            assert_eq!(rows(&f).await, later, "{retry}");
            assert_eq!(rows(&second).await, second_before, "{retry}");
            stop(&f, &next, &by).await.unwrap();
            f.release().await;
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "isolated RE_PAUSE_TEST_DATABASE_URL required"]
async fn later_material_event_invalidates_every_cut_resume_without_rewriting_input() {
    cross_role_db::isolated("RE_PAUSE_TEST_DATABASE_URL", |pool| async move {
        for (id, from, to) in [
            ("CR-REPAUSE-027", A1, A1),
            ("CR-REPAUSE-028", A1, A2),
            ("CR-REPAUSE-029", A1, R1),
            ("CR-REPAUSE-030", R1, A1),
            ("CR-REPAUSE-031", R1, R1),
            ("CR-REPAUSE-032", R1, R2),
        ] {
            eprintln!("{id}");
            let f = Fixture::with_pool(pool.clone()).await;
            seed(&f, &person(from)).await;
            let by = person(to);
            let token = resume(&f, &by).await;
            let batches = f.batch_rows().await;
            let inserted = sqlx::query(
                r#"INSERT INTO mini_raw_material_events (
                       event_id, idempotency_key, event_type, warehouse, barcode, item_code,
                       order_id, apparatus, canonical_apparatus_id, actor_role, actor_ref,
                       source_type, source_id, stock_status_before, stock_status_after
                   ) VALUES ($1, $1, 'delivery_received', 'Warehouse', 'ROLL', 'FILM',
                             $1, $2, $2, $3, $4, 'material_delivery', $1, 'in_use', 'in_use')"#,
            )
            .bind(&f.order)
            .bind(CUT)
            .bind(to.0)
            .bind(to.1)
            .execute(&f.pool)
            .await
            .unwrap();
            assert_eq!(inserted.rows_affected(), 1, "{id}");
            let before = rows(&f).await;
            let active = current(&f).await;
            assert_eq!(active.status, OrderRunStatus::Active, "{id}");
            assert_eq!(active.worker_ref, by.ref_, "{id}");
            assert!(active.payload_json.get("_resume_pause").is_none(), "{id}");
            assert_eq!(
                stop(&f, &token, &by).await,
                Err(ProductionMapError::QueueActionNotAllowed),
                "{id}"
            );
            assert_eq!(rows(&f).await, before, "{id}");
            assert_eq!(f.batch_rows().await, batches, "{id}");
            f.release().await;
            f.store
                .put_apparatus_queue_states(CUT, [(f.order.clone(), "paused".into())].into())
                .await
                .unwrap();
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "isolated RE_PAUSE_TEST_DATABASE_URL required"]
async fn legacy_cut_input_survives_temporary_pause_only_for_the_holding_session() {
    cross_role_db::isolated("RE_PAUSE_TEST_DATABASE_URL", |pool| async move {
        let f = Fixture::with_pool(pool.clone()).await;
        let session = seed(&f, &person(A1)).await;
        resume(&f, &person(A1)).await;
        let input = f.batches().await.remove(0);
        assert!(input.next_apparatus.is_empty());
        assert!(input.payload_json.get("wip_route_binding").is_none());
        let controls = f.service.queue_action_controls().await.unwrap();
        let grant = controls[CUT][&f.order].temporary_pause.as_ref().unwrap();
        let assigned = [CUT.to_owned()];
        f.service
            .temporarily_pause_work(
                CUT,
                &f.order,
                &grant.session_id,
                &grant.token,
                &assigned,
                person(A2),
            )
            .await
            .unwrap();
        let continue_cut = || {
            f.service.apply_apparatus_queue_action_with_progress(
                CUT,
                &f.order,
                Action::Resume,
                &assigned,
                person(R1),
                Default::default(),
            )
        };
        for owner in ["foreign-session", session.session_id.as_str()] {
            sqlx::query("UPDATE mini_progress_batches SET used_by_session_id=$1 WHERE batch_id=$2")
                .bind(owner)
                .bind(&input.batch_id)
                .execute(&pool)
                .await
                .unwrap();
            let before = rows(&f).await;
            let result = continue_cut().await;
            if owner != session.session_id {
                assert!(result.is_err());
                assert_eq!(rows(&f).await, before);
            } else {
                result.unwrap();
                assert_eq!(rows(&f).await["batches"], before["batches"]);
            }
        }
        let active = current(&f).await;
        assert_eq!(active.session_id, session.session_id);
        assert_eq!(active.worker_ref, R1.1);
        assert_eq!(active.worker_role, R1.0);
        let frame = serde_json::from_value(json!({
            "produced_qty":25.0,"gross_qty":2.5,"bobina_kg":0.5,"diameter":45.0
        }))
        .unwrap();
        let output = f
            .service
            .apply_apparatus_queue_action_with_progress(
                CUT,
                &f.order,
                Action::RollComplete,
                &assigned,
                person(R1),
                QueueProgressInput {
                    rezka_record_frame_index: Some(1),
                    rezka_output_cycle: active.session_id,
                    rezka_frames: vec![frame],
                    ..Default::default()
                },
            )
            .await
            .unwrap()
            .progress_batch
            .unwrap();
        assert_eq!(output.produced_qty, 25.0);
        assert_eq!(output.worker_ref, R1.1);
        assert_eq!(output.parent_batch_id, input.batch_id);
        assert_eq!(f.batches().await.len(), 2);
    })
    .await;
}

// This case crosses the two kinds of pause. Only the historical receipt
// belongs to the stopper. Continuing the work cannot revive an old Re-pause.
#[tokio::test]
#[ignore = "isolated RE_PAUSE_TEST_DATABASE_URL required"]
async fn temporary_receipt_belongs_to_the_stopper_across_another_resume() {
    cross_role_db::isolated("RE_PAUSE_TEST_DATABASE_URL", |pool| async move {
        for (id, deny, owner, by) in [
            ("CR-TEMP-003", "CR-TEMP-016", A1, A2),
            ("CR-TEMP-007", "CR-TEMP-017", A1, R1),
            ("CR-TEMP-005", "CR-TEMP-018", R1, A1),
            ("CR-TEMP-006", "CR-TEMP-019", R1, R2),
        ] {
            let f = Fixture::with_pool(pool.clone()).await;
            let original = person(owner);
            let session = seed(&f, &original).await;
            let ordinary = resume(&f, &original).await;
            let card = &f.service.queue_action_controls().await.unwrap()[CUT][&f.order];
            let grant = card.temporary_pause.as_ref().unwrap();
            assert_eq!(grant.session_id, session.session_id, "{id}");
            let assigned = [CUT.to_owned()];
            let suspend = |actor: QueueActionActor| {
                f.service.temporarily_pause_work(
                    CUT,
                    &f.order,
                    &grant.session_id,
                    &grant.token,
                    &assigned,
                    actor,
                )
            };
            let before = rows(&f).await;
            suspend(person(by))
                .await
                .unwrap_or_else(|e| panic!("{id}: {e:?}"));
            let paused = current(&f).await;
            assert_eq!(paused.status, OrderRunStatus::Paused, "{id}");
            assert_eq!(paused.session_id, session.session_id, "{id}");
            assert_eq!(paused.worker_role, owner.0, "{id}");
            assert_eq!(paused.worker_ref, owner.1, "{id}");
            let after = rows(&f).await;
            for key in ["batches", "materials"] {
                assert_eq!(after[key], before[key], "{id}: {key}");
            }
            for key in ["actions", "history"] {
                let old = before[key].as_array().unwrap();
                let new = after[key].as_array().unwrap();
                assert_eq!(new.len(), old.len() + 1, "{id}: {key}");
                assert_eq!(&new[..old.len()], old.as_slice(), "{id}: {key}");
                let row = new.last().unwrap();
                assert_eq!(row["action"], "pause", "{id}: {key}");
                assert_eq!(
                    row["payload_json"]["event"], "temporary_pause",
                    "{id}: {key}"
                );
                assert_eq!(
                    row["payload_json"]["session_id"], session.session_id,
                    "{id}: {key}"
                );
                if key == "actions" {
                    assert_eq!(row["actor_role"], by.0, "{id}");
                    assert_eq!(row["actor_ref"], by.1, "{id}");
                    assert_eq!(row["canonical_apparatus_id"], CUT, "{id}");
                    assert_eq!(
                        row["event_id"],
                        format!("temporary-pause:{}", grant.token),
                        "{id}"
                    );
                } else {
                    assert_eq!(row["worker_role"], by.0, "{id}");
                    assert_eq!(row["worker_ref"], by.1, "{id}");
                    assert_eq!(row["produced_qty"].as_f64(), Some(0.0), "{id}");
                    assert_eq!(row["qr_payload"], "", "{id}");
                }
            }
            assert_eq!(
                suspend(original.clone()).await,
                Err(ProductionMapError::QueueActionNotAllowed),
                "{deny}"
            );
            assert_eq!(rows(&f).await, after, "{deny}: wrong receipt");
            f.service
                .apply_apparatus_queue_action_with_progress(
                    CUT,
                    &f.order,
                    Action::Resume,
                    &[CUT.into()],
                    original.clone(),
                    Default::default(),
                )
                .await
                .unwrap_or_else(|e| panic!("{id}: continue {e:?}"));
            let active = current(&f).await;
            assert_eq!(active.status, OrderRunStatus::Active, "{id}");
            assert_eq!(active.session_id, session.session_id, "{id}");
            let fresh = &f.service.queue_action_controls().await.unwrap()[CUT][&f.order];
            assert!(fresh.re_pause.is_none(), "{id}");
            assert_ne!(
                fresh.temporary_pause.as_ref().unwrap().token,
                grant.token,
                "{id}"
            );
            let later = rows(&f).await;
            assert_eq!(later["batches"], before["batches"], "{id}");
            assert_eq!(
                stop(&f, &ordinary, &original).await,
                Err(ProductionMapError::QueueActionNotAllowed),
                "{deny}: stale ordinary resume"
            );
            assert_eq!(rows(&f).await, later, "{deny}: rewound later work");
            suspend(person(by))
                .await
                .unwrap_or_else(|e| panic!("{id}: retry {e:?}"));
            assert_eq!(rows(&f).await, later, "{id}: duplicate receipt");
            assert_eq!(
                suspend(original.clone()).await,
                Err(ProductionMapError::QueueActionNotAllowed),
                "{deny}"
            );
            assert_eq!(
                rows(&f).await,
                later,
                "{deny}: historical receipt changed data"
            );
            f.release().await;
            f.store
                .put_apparatus_queue_states(CUT, [(f.order.clone(), "paused".into())].into())
                .await
                .unwrap();
        }
    })
    .await;
}
