use super::*;
use serde_json::Value;

type Worker = (&'static str, &'static str);
const A1: Worker = ("aparatchi", "ap-1");
const A2: Worker = ("aparatchi", "ap-2");
const A3: Worker = ("aparatchi", "ap-3");
const R1: Worker = ("rezka_master", "rz-1");
const R2: Worker = ("rezka_master", "rz-2");
const R3: Worker = ("rezka_master", "rz-3");

fn employee((role, name): Worker) -> QueueActionActor {
    QueueActionActor {
        role: role.into(),
        ref_: name.into(),
        display_name: format!("Worker {name}"),
    }
}

async fn snapshot(f: &Fixture) -> Value {
    let mut data = cross_role_db::execution_rows(&f.pool, &f.order).await;
    data["lifecycle"] = sqlx::query_scalar::<_, Value>(
        "SELECT to_jsonb(m) FROM mini_production_maps m WHERE id=$1",
    )
    .bind(&f.order)
    .fetch_one(&f.pool)
    .await
    .unwrap();
    data
}

async fn target(f: &Fixture, id: &str, by: Worker) -> ReactivationTarget {
    let result = f
        .service
        .preview_reactivation(&f.selector(), &[f.apparatus.into()], &employee(by))
        .await
        .unwrap();
    assert!(result.available, "{id}: {result:?}");
    let target = result.target.unwrap();
    assert_eq!(target.batch_id, f.output, "{id}");
    assert_eq!(target.session_id, f.source_session, "{id}");
    assert_eq!(target.order_id, f.order, "{id}");
    assert_eq!(target.apparatus, f.apparatus, "{id}");
    assert_eq!(target.token.len(), 64, "{id}");
    target
}

async fn reopen(
    f: &Fixture,
    id: &str,
    by: Worker,
    target: &ReactivationTarget,
) -> ReactivationRecloseTarget {
    let source = f
        .store
        .order_run_session(&f.source_session)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(source.status, OrderRunStatus::Completed, "{id}");
    let output = f.store.progress_batch(&f.output).await.unwrap().unwrap();
    let batches = f
        .store
        .progress_batches_for_order(&f.order)
        .await
        .unwrap()
        .len();
    let open = || async {
        f.service
            .reactivate_completed_work(target, &[f.apparatus.into()], &employee(by), &[])
            .await
            .unwrap_or_else(|e| panic!("{id}: reopen {e:?}"));
    };
    open().await;
    let committed = snapshot(f).await;
    open().await;
    assert_eq!(snapshot(f).await, committed, "{id}: duplicate continuation");
    let run = f
        .store
        .active_order_run_session(f.apparatus, &f.order)
        .await
        .unwrap()
        .unwrap();
    assert_ne!(run.session_id, source.session_id, "{id}");
    assert_eq!(run.status, OrderRunStatus::Paused, "{id}");
    assert_eq!(
        run.payload_json["_reactivation_of_session_id"], source.session_id,
        "{id}"
    );
    assert!(run.payload_json.get("stage_work_report").is_none(), "{id}");
    assert_eq!(run.worker_ref, by.1, "{id}");
    assert_eq!(run.worker_role, by.0, "{id}");
    assert_eq!(
        f.store
            .order_run_session(&f.source_session)
            .await
            .unwrap()
            .unwrap(),
        source,
        "{id}: original report"
    );
    let held = f.store.progress_batch(&f.input).await.unwrap().unwrap();
    assert_eq!(held.wip_status, OrderProgressBatchWipStatus::InUse, "{id}");
    assert_eq!(held.used_by_session_id, run.session_id, "{id}");
    assert_eq!(held.produced_qty, 100.0, "{id}");
    let prior = f.store.progress_batch(&f.output).await.unwrap().unwrap();
    assert_eq!(prior.worker_ref, source.worker_ref, "{id}");
    assert_eq!(prior.worker_role, source.worker_role, "{id}");
    assert_eq!(prior.produced_qty, 100.0, "{id}");
    assert_eq!(prior.qr_payload, output.qr_payload, "{id}");
    if f.apparatus == CUT {
        assert_eq!(prior.used_by_session_id, run.session_id, "{id}");
        assert_eq!(prior.wip_status, OrderProgressBatchWipStatus::InUse, "{id}");
    } else {
        assert_eq!(prior, output, "{id}: downstream batch changed");
    }
    assert_eq!(
        f.store
            .progress_batches_for_order(&f.order)
            .await
            .unwrap()
            .len(),
        batches,
        "{id}"
    );
    let progress: Vec<_> = committed["history"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["session_id"] == run.session_id)
        .collect();
    assert_eq!(progress.len(), 1, "{id}");
    assert_eq!(progress[0]["produced_qty"].as_f64(), Some(0.0), "{id}");
    let close = f.reclose_target().await;
    let card = &f.service.queue_action_controls().await.unwrap()[f.apparatus][&f.order];
    let grant = card.reclose.as_ref().unwrap();
    assert_eq!(grant.worker_ref, by.1, "{id}");
    assert_eq!(grant.worker_role, by.0, "{id}");
    assert_eq!(grant.session_id, close.session_id, "{id}");
    assert_eq!(grant.token, close.token, "{id}");
    assert!(card.allowed_actions.contains(&Action::Resume), "{id}");
    close
}

async fn cannot_close(f: &Fixture, id: &str, close: &ReactivationRecloseTarget, by: Worker) {
    let before = snapshot(f).await;
    assert_eq!(
        f.service
            .reclose_reactivated_work(close, &[CUT.into()], &employee(by))
            .await,
        Err(ProductionMapError::QueueActionNotAllowed),
        "{id}: {by:?}"
    );
    assert_eq!(
        snapshot(f).await,
        before,
        "{id}: denied Reclose changed history or reservations"
    );
}

#[tokio::test]
#[ignore = "isolated REACTIVATION_TEST_DATABASE_URL required"]
async fn cut_reopen_binds_preview_to_requester_and_keeps_completed_history() {
    cross_role_db::isolated("REACTIVATION_TEST_DATABASE_URL", |pool| async move {
        for (id, allowed, from, by) in [
            ("CR-REOPEN-007", "CR-REOPEN-002", A1, A2),
            ("CR-REOPEN-008", "CR-REOPEN-003", A1, R1),
            ("CR-REOPEN-009", "CR-REOPEN-005", R1, A1),
            ("CR-REOPEN-010", "CR-REOPEN-006", R1, R2),
        ] {
            let f = Fixture::with_seed_pool(pool.clone(), CUT, false, employee(from)).await;
            let other = target(&f, id, from).await;
            let own = target(&f, allowed, by).await;
            assert_ne!(other.token, own.token, "{id}");
            let before = snapshot(&f).await;
            assert_eq!(
                f.service
                    .reactivate_completed_work(&other, &[CUT.into()], &employee(by), &[])
                    .await,
                Err(ProductionMapError::ReactivationDenied(
                    "stale_target".into()
                )),
                "{id}: token theft"
            );
            assert_eq!(
                snapshot(&f).await,
                before,
                "{id}: denied request changed data"
            );
            let close = reopen(&f, allowed, by, &own).await;
            f.service
                .reclose_reactivated_work(&close, &[CUT.into()], &employee(by))
                .await
                .unwrap();
            assert!(
                f.store
                    .active_order_run_session(CUT, &f.order)
                    .await
                    .unwrap()
                    .is_none(),
                "{id}"
            );
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "isolated REACTIVATION_TEST_DATABASE_URL required"]
async fn reclose_is_private_before_resume_and_spent_after_re_pause() {
    cross_role_db::isolated("REACTIVATION_TEST_DATABASE_URL", |pool| async move {
        for (owner, by, denied, attempts) in [
            (
                A1,
                A2,
                "CR-RECLOSE-003",
                [
                    ("CR-RECLOSE-009", A1),
                    ("CR-RECLOSE-013", A3),
                    ("CR-RECLOSE-014", R1),
                ],
            ),
            (
                A1,
                R1,
                "CR-RECLOSE-005",
                [
                    ("CR-RECLOSE-010", A1),
                    ("CR-RECLOSE-015", A2),
                    ("CR-RECLOSE-016", R2),
                ],
            ),
            (
                R1,
                A1,
                "CR-RECLOSE-004",
                [
                    ("CR-RECLOSE-011", R1),
                    ("CR-RECLOSE-017", A2),
                    ("CR-RECLOSE-018", R2),
                ],
            ),
            (
                R1,
                R2,
                "CR-RECLOSE-006",
                [
                    ("CR-RECLOSE-012", R1),
                    ("CR-RECLOSE-019", A1),
                    ("CR-RECLOSE-020", R3),
                ],
            ),
        ] {
            let f = Fixture::with_seed_pool(pool.clone(), CUT, false, employee(owner)).await;
            let preview = target(&f, denied, owner).await;
            let close = reopen(&f, denied, owner, &preview).await;
            cannot_close(&f, denied, &close, by).await;
            if by.0 != owner.0 {
                cannot_close(&f, denied, &close, (by.0, owner.1)).await;
            }
            f.service
                .apply_apparatus_queue_action_with_progress(
                    CUT,
                    &f.order,
                    Action::Resume,
                    &[CUT.into()],
                    employee(by),
                    Default::default(),
                )
                .await
                .unwrap();
            let controls = f.service.queue_action_controls().await.unwrap();
            let token = &controls[CUT][&f.order].re_pause.as_ref().unwrap().resume_id;
            f.service
                .re_pause_resumed_work(CUT, &f.order, token, &[CUT.into()], employee(by))
                .await
                .unwrap();
            let paused = f
                .store
                .order_run_session(&close.session_id)
                .await
                .unwrap()
                .unwrap();
            assert_eq!(paused.status, OrderRunStatus::Paused, "{denied}");
            assert_eq!(paused.worker_ref, by.1, "{denied}");
            assert_eq!(
                paused.payload_json["_reactivation_started"], true,
                "{denied}"
            );
            assert!(
                f.service.queue_action_controls().await.unwrap()[CUT][&f.order]
                    .reclose
                    .is_none(),
                "{denied}"
            );
            for (id, third) in attempts {
                cannot_close(&f, id, &close, third).await;
            }
            // Same actor as the paused session. Employee mismatch cannot hide a stale token.
            cannot_close(&f, denied, &close, by).await;
            f.release().await;
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "isolated REACTIVATION_TEST_DATABASE_URL required"]
async fn lamination_reopen_never_takes_the_next_workers_cut_roll() {
    let id = "CR-REOPEN-013";
    cross_role_db::isolated("REACTIVATION_TEST_DATABASE_URL", move |pool| async move {
        let f = Fixture::with_seed_pool(pool, LAM, false, employee(A1)).await;
        let downstream = continuation::claim_output_downstream(&f, "in_use").await;
        let other = f
            .store
            .order_run_session(&downstream)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(other.worker_role, A2.0, "{id}");
        assert_ne!(other.worker_ref, A1.1, "{id}");
        let output = f.store.progress_batch(&f.output).await.unwrap().unwrap();
        assert_eq!(output.used_by_session_id, downstream, "{id}");
        let own = target(&f, id, A1).await;
        reopen(&f, id, A1, &own).await;
        assert_eq!(
            f.store
                .order_run_session(&downstream)
                .await
                .unwrap()
                .unwrap(),
            other,
            "{id}"
        );
        assert_eq!(
            f.store.progress_batch(&f.output).await.unwrap().unwrap(),
            output,
            "{id}"
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "isolated REACTIVATION_TEST_DATABASE_URL required"]
async fn one_zero_metric_decision_is_durable_and_a_stale_reviewer_cannot_replace_it() {
    const D1: Worker = ("admin", "admin-1");
    const D2: Worker = ("admin", "admin-2");
    const G1: Worker = ("brigader", "lead-1");
    const G2: Worker = ("brigader", "lead-2");
    cross_role_db::isolated("REACTIVATION_TEST_DATABASE_URL", |pool| async move {
        for (owner, first, rivals) in [
            (A1, D1, [("CR-APPROVE-015", D2), ("CR-APPROVE-016", G1)]),
            (A1, G1, [("CR-APPROVE-017", D1), ("CR-APPROVE-018", G2)]),
            (R1, D1, [("CR-APPROVE-019", D2), ("CR-APPROVE-020", G1)]),
            (R1, G1, [("CR-APPROVE-021", D1), ("CR-APPROVE-022", G2)]),
        ] {
            let id = rivals[0].0;
            let f = Fixture::with_seed_pool(pool.clone(), CUT, false, employee(owner)).await;
            let preview = target(&f, id, owner).await;
            let close = reopen(&f, id, owner, &preview).await;
            f.service
                .apply_apparatus_queue_action_with_progress(
                    CUT,
                    &f.order,
                    Action::Resume,
                    &[CUT.into()],
                    employee(owner),
                    Default::default(),
                )
                .await
                .unwrap();
            let request = f
                .service
                .request_completion_with_issue(
                    CUT,
                    &f.order,
                    &[CUT.into()],
                    employee(owner),
                    "Check zero waste",
                    vec!["total_waste".into()],
                    None,
                )
                .await
                .unwrap()
                .completion_request;
            let event = &request.event_id;
            assert!(
                f.service
                    .completion_requests(50)
                    .await
                    .unwrap()
                    .iter()
                    .any(|r| r.event_id == *event && r.worker_ref == owner.1),
                "{id}"
            );
            let batches = f
                .store
                .progress_batches_for_order(&f.order)
                .await
                .unwrap()
                .len();
            let result = f
                .service
                .decide_completion_request(
                    event,
                    CompletionRequestDecision::Approved,
                    employee(first),
                )
                .await
                .unwrap_or_else(|e| panic!("{id}: approve {e:?}"));
            assert_eq!(result.decision.request_event_id, *event, "{id}");
            assert_eq!(result.decision.decided_by_ref, first.1, "{id}");
            let after = snapshot(&f).await;
            let original: Vec<_> = after["actions"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|e| e["event_id"] == *event)
                .collect();
            assert_eq!(original.len(), 1, "{id}");
            let payload = &original[0]["payload_json"];
            assert_eq!(payload["completion_request_status"], "approved", "{id}");
            assert_eq!(payload["worker_ref"], owner.1, "{id}");
            assert_eq!(payload["decided_by_role"], first.0, "{id}");
            assert_eq!(payload["decided_by_ref"], first.1, "{id}");
            assert_eq!(
                payload["decision_event_id"], result.decision.event_id,
                "{id}"
            );
            assert_eq!(
                after["batches"].as_array().unwrap().len(),
                batches,
                "{id}: additional output"
            );
            let session = f
                .store
                .order_run_session(&close.session_id)
                .await
                .unwrap()
                .unwrap();
            assert_eq!(session.status, OrderRunStatus::Completed, "{id}");
            assert_eq!(session.worker_ref, owner.1, "{id}");
            assert!(
                f.service
                    .completion_requests(50)
                    .await
                    .unwrap()
                    .iter()
                    .all(|r| r.event_id != *event),
                "{id}"
            );
            for (case, by) in rivals {
                let denied = f
                    .service
                    .decide_completion_request(
                        event,
                        CompletionRequestDecision::Rejected,
                        employee(by),
                    )
                    .await;
                assert!(
                    matches!(denied, Err(ProductionMapError::QueueActionNotAllowed)),
                    "{case}: stale decision"
                );
                assert_eq!(
                    snapshot(&f).await,
                    after,
                    "{case}: stale decision wrote SQL"
                );
            }
            f.release().await;
        }
    })
    .await;
}
