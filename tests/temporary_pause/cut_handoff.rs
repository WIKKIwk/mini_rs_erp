use super::*;
use queue_state::ApparatusQueueOrderState as State;

type Worker = (&'static str, &'static str);
const A1: Worker = ("aparatchi", "cut-1");
const A2: Worker = ("aparatchi", "cut-2");
const R1: Worker = ("rezka_master", "master-1");
const R2: Worker = ("rezka_master", "master-2");
const PAIRS: [(Worker, Worker); 6] = [(A1, A1), (A1, A2), (A1, R1), (R1, A1), (R1, R1), (R1, R2)];

fn person((role, employee): Worker) -> QueueActionActor {
    QueueActionActor {
        role: role.into(),
        ref_: employee.into(),
        display_name: format!("Operator {employee}"),
    }
}

async fn queue(
    f: &Fixture,
    by: Worker,
    action: Action,
    input: QueueProgressInput,
) -> Result<ApparatusQueueActionResult, ProductionMapError> {
    f.service
        .apply_apparatus_queue_action_with_progress(
            CUT,
            A,
            action,
            &[CUT.into()],
            person(by),
            input,
        )
        .await
}

async fn stop(
    f: &Fixture,
    by: Worker,
    control: &TemporaryPauseControl,
) -> Result<(), ProductionMapError> {
    f.service
        .temporarily_pause_work(
            CUT,
            A,
            &control.session_id,
            &control.token,
            &[CUT.into()],
            person(by),
        )
        .await
}

async fn read(f: &Fixture) -> serde_json::Value {
    json!({
        "sessions":f.store.order_run_sessions_for_order(A).await.unwrap(),
        "queue":f.store.apparatus_queue_states().await.unwrap(),
        "sequence":f.store.apparatus_sequences().await.unwrap(),
        "wip":f.store.progress_batches_for_order(A).await.unwrap(),
        "materials":f.store.raw_material_assignments().await.unwrap(),
        "control":f.store.order_control_states().await.unwrap(),
        "schedule":f.service.apparatus_capacity_snapshot().await.unwrap().reservations,
        "audit":f.service.queue_action_logs_for_order(A).await.unwrap(),
    })
}

// One actual Print input. The first of two Cut frames is already labelled.
// Return the unused pre-measurement token to exercise optimistic concurrency.
async fn running(owner: Worker, id: &str) -> (Fixture, TemporaryPauseControl) {
    let f = cut_fixture().await;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    f.service
        .schedule_apparatus_order(ApparatusScheduleRequest {
            order_id: A.into(),
            apparatus_id: CUT.into(),
            apparatus: String::new(),
            earliest_start_unix: now + 3600,
            latest_end_unix: None,
            duration_minutes: 30,
            priority: 0,
            source: "test".into(),
            reason: String::new(),
            idempotency_key: "cut-interval".into(),
            capability_requirements: vec![],
            candidate_apparatuses: vec![],
            actor: person(owner),
        })
        .await
        .unwrap_or_else(|e| panic!("{id}: schedule {e:?}"));
    queue(
        &f,
        owner,
        Action::Start,
        QueueProgressInput {
            qr_payload: "source-wip-qr".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap_or_else(|e| panic!("{id}: start {e:?}"));
    let before = f.control(CUT, A).await.temporary_pause.unwrap();
    let frame = serde_json::from_value(
        json!({"produced_qty":46.0,"gross_qty":6.5,"bobina_kg":0.5,"diameter":42.0}),
    )
    .unwrap();
    let output = queue(
        &f,
        owner,
        Action::RollComplete,
        QueueProgressInput {
            rezka_record_frame_index: Some(1),
            rezka_output_cycle: before.session_id.clone(),
            rezka_frames: vec![frame],
            ..Default::default()
        },
    )
    .await
    .unwrap_or_else(|e| panic!("{id}: frame {e:?}"))
    .progress_batch
    .unwrap();
    assert_eq!(output.worker_ref, owner.1, "{id}");
    assert_eq!(output.produced_qty, 46.0, "{id}");
    assert!(!output.qr_payload.is_empty(), "{id}");
    let input = f.store.progress_batch("source-wip").await.unwrap().unwrap();
    assert_eq!(input.wip_status, OrderProgressBatchWipStatus::InUse, "{id}");
    assert_eq!(input.used_by_session_id, before.session_id, "{id}");
    assert_eq!(input.worker_ref, "producer", "{id}");
    assert_eq!(input.produced_qty, 100.0, "{id}");
    assert_eq!(
        f.store.progress_batches_for_order(A).await.unwrap().len(),
        2,
        "{id}"
    );
    (f, before)
}

async fn suspended(f: &Fixture, id: &str, owner: Worker, by: Worker) -> TemporaryPauseControl {
    let before = f.session(CUT, A).await;
    assert_eq!(before.worker_ref, owner.1, "{id}");
    let rows = read(f).await;
    let control = f.control(CUT, A).await.temporary_pause.unwrap();
    assert_eq!(control.session_id, before.session_id, "{id}");
    stop(f, by, &control)
        .await
        .unwrap_or_else(|e| panic!("{id}: assigned stop by {by:?}: {e:?}"));
    let paused = f.session(CUT, A).await;
    assert_eq!(paused.status, OrderRunStatus::Paused, "{id}");
    assert_eq!(
        paused.worker_role, owner.0,
        "{id}: stop must retain the producer role"
    );
    assert_eq!(
        paused.worker_ref, owner.1,
        "{id}: stop must retain the producer"
    );
    assert_eq!(paused.session_id, before.session_id, "{id}");
    assert_eq!(paused.started_at_unix, before.started_at_unix, "{id}");
    for key in [
        "input_progress_batch_id",
        "input_lineage",
        "rezka_active_partial_rolls",
        "rezka_output_report",
        "rezka_output_cycle",
        "wip_started_at_unix",
    ] {
        assert_eq!(
            paused.payload_json[key], before.payload_json[key],
            "{id}: {key}"
        );
    }
    let after = read(f).await;
    for key in ["sequence", "wip", "materials", "control"] {
        assert_eq!(after[key], rows[key], "{id}: {key} changed");
    }
    assert_eq!(after["queue"][CUT][A], "paused", "{id}");
    let schedule = f.service.apparatus_capacity_snapshot().await.unwrap();
    assert_eq!(schedule.reservations.len(), 1, "{id}");
    assert_eq!(
        schedule.reservations[0].status,
        ApparatusScheduleStatus::Paused,
        "{id}"
    );
    let card = f.control(CUT, A).await;
    assert!(card.temporarily_paused, "{id}");
    assert!(
        card.temporary_pause.is_none() && card.re_pause.is_none(),
        "{id}"
    );
    assert!(card.allowed_actions.contains(&Action::Resume), "{id}");
    let log = f.service.queue_action_logs_for_order(A).await.unwrap();
    assert_eq!(
        log.len(),
        rows["audit"].as_array().unwrap().len() + 1,
        "{id}"
    );
    let pauses: Vec<_> = log.iter().filter(|e| e.action == Action::Pause).collect();
    assert_eq!(pauses.len(), 1, "{id}: one receipt");
    let event = pauses[0];
    assert_eq!(event.actor_role, by.0, "{id}: stop actor role");
    assert_eq!(event.actor_ref, by.1, "{id}: stop actor ref");
    assert_eq!(event.order_id, A, "{id}");
    assert_eq!(event.apparatus, CUT, "{id}");
    assert_eq!(event.from_state, State::InProgress, "{id}");
    assert_eq!(event.to_state, State::Paused, "{id}");
    control
}

async fn refused(f: &Fixture, id: &str, by: Worker, control: &TemporaryPauseControl) {
    let before = read(f).await;
    assert_eq!(
        stop(f, by, control).await,
        Err(ProductionMapError::QueueActionNotAllowed),
        "{id}: refused stop by {by:?}"
    );
    assert_eq!(read(f).await, before, "{id}: rejected stop changed data");
}

#[tokio::test]
async fn only_the_authenticated_stopper_can_replay_the_receipt_without_rewinding_work() {
    for ((owner, by), (id, replay)) in PAIRS.into_iter().zip([
        ("CR-TEMP-001", None),
        ("CR-TEMP-003", Some("CR-TEMP-016")),
        ("CR-TEMP-007", Some("CR-TEMP-017")),
        ("CR-TEMP-005", Some("CR-TEMP-018")),
        ("CR-TEMP-004", None),
        ("CR-TEMP-006", Some("CR-TEMP-019")),
    ]) {
        let (f, _) = running(owner, id).await;
        let control = suspended(&f, id, owner, by).await;
        if let Some(deny) = replay {
            refused(&f, deny, owner, &control).await;
        }
        // The owner can continue the same unfinished cycle. This does not
        // decide attribution of a different employee's temporary Resume.
        let kept = read(&f).await;
        let resumed = queue(&f, owner, Action::Resume, Default::default())
            .await
            .unwrap();
        let session = resumed.session.unwrap();
        assert_eq!(session.session_id, control.session_id, "{id}");
        assert_eq!(session.status, OrderRunStatus::Active, "{id}");
        assert!(resumed.progress_batch.is_none(), "{id}");
        let active = read(&f).await;
        assert_eq!(active["wip"], kept["wip"], "{id}");
        assert_eq!(active["queue"][CUT][A], "in_progress", "{id}");
        let next = f.control(CUT, A).await.temporary_pause.unwrap();
        assert_ne!(next.token, control.token, "{id}: token rotation");
        stop(&f, by, &control).await.unwrap();
        assert_eq!(
            read(&f).await,
            active,
            "{id}: exact retry rewound later work"
        );
        if let Some(deny) = replay {
            refused(&f, deny, owner, &control).await;
        }
    }
}

#[tokio::test]
async fn stale_dialog_wrong_session_and_frozen_cut_work_do_not_consume_a_valid_stop() {
    for ((owner, by), (stale, frozen)) in PAIRS.into_iter().zip([
        ("CR-TEMP-010", "CR-TEMP-020"),
        ("CR-TEMP-011", "CR-TEMP-021"),
        ("CR-TEMP-012", "CR-TEMP-022"),
        ("CR-TEMP-013", "CR-TEMP-023"),
        ("CR-TEMP-014", "CR-TEMP-024"),
        ("CR-TEMP-015", "CR-TEMP-025"),
    ]) {
        // Two real starts for the same employee, machine and order. The old
        // snapshot belongs to a different run and has no stop receipt.
        let (previous, _) = running(owner, stale).await;
        let prior = previous.control(CUT, A).await.temporary_pause.unwrap();
        let (f, unspent) = running(owner, stale).await;
        let current = f.control(CUT, A).await.temporary_pause.unwrap();
        assert_ne!(prior.session_id, current.session_id, "{stale}");
        assert_ne!(prior.token, current.token, "{stale}");
        assert_ne!(current.token, unspent.token, "{stale}");
        for invalid in [
            unspent,
            prior.clone(),
            TemporaryPauseControl {
                token: prior.token,
                ..current.clone()
            },
            TemporaryPauseControl {
                session_id: prior.session_id,
                ..current.clone()
            },
        ] {
            refused(&f, stale, by, &invalid).await;
        }
        if owner == R1 {
            refused(&f, "CR-TEMP-026", ("admin", "lead-1"), &current).await;
        }
        assert_eq!(
            f.control(CUT, A).await.temporary_pause,
            Some(current.clone()),
            "{stale}"
        );
        queue(
            &f,
            owner,
            Action::Freeze,
            QueueProgressInput {
                description: "maintenance".into(),
                ..Default::default()
            },
        )
        .await
        .unwrap_or_else(|e| panic!("{frozen}: freeze {e:?}"));
        assert_eq!(
            f.session(CUT, A).await.status,
            OrderRunStatus::Frozen,
            "{frozen}"
        );
        assert!(
            f.control(CUT, A).await.temporary_pause.is_none(),
            "{frozen}"
        );
        refused(&f, frozen, by, &current).await;
    }
}

#[tokio::test]
async fn temporary_resume_rejects_new_material_references_and_a_lost_input_claim() {
    for ((owner, by), (new, lost)) in PAIRS.into_iter().zip([
        ("CR-TEMPRESUME-019", "CR-TEMPRESUME-025"),
        ("CR-TEMPRESUME-020", "CR-TEMPRESUME-026"),
        ("CR-TEMPRESUME-021", "CR-TEMPRESUME-027"),
        ("CR-TEMPRESUME-022", "CR-TEMPRESUME-028"),
        ("CR-TEMPRESUME-023", "CR-TEMPRESUME-029"),
        ("CR-TEMPRESUME-024", "CR-TEMPRESUME-030"),
    ]) {
        let (f, _) = running(owner, new).await;
        let held = f.store.progress_batch("source-wip").await.unwrap().unwrap();
        let mut spare = held.clone();
        spare.batch_id = "new-roll".into();
        spare.qr_payload = "new-qr".into();
        spare.wip_status = OrderProgressBatchWipStatus::Waiting;
        spare.used_by_apparatus.clear();
        spare.used_by_session_id.clear();
        spare.current_apparatus = PRESS.into();
        spare.next_apparatus = CUT.into();
        f.store
            .put_order_progress_batch(spare.clone())
            .await
            .unwrap();
        suspended(&f, new, owner, owner).await;
        for (batch, qr) in [("new-roll", ""), ("", "new-qr"), ("new-roll", "new-qr")] {
            let before = read(&f).await;
            let response = queue(
                &f,
                by,
                Action::Resume,
                QueueProgressInput {
                    progress_batch_id: batch.into(),
                    qr_payload: qr.into(),
                    ..Default::default()
                },
            )
            .await;
            assert_eq!(
                response,
                Err(ProductionMapError::ProgressBatchNotResumable),
                "{new}: fresh input {batch}/{qr} on temporary Resume"
            );
            assert_eq!(read(&f).await, before, "{new}: changed WIP on rejection");
        }
        let mut changed = held.clone();
        changed.used_by_session_id = "next-shift-session".into();
        f.store.put_order_progress_batch(changed).await.unwrap();
        let before = read(&f).await;
        assert_eq!(
            queue(&f, by, Action::Resume, Default::default()).await,
            Err(ProductionMapError::ProgressBatchInUse {
                apparatus_name: "Cut".into()
            }),
            "{lost}: another session owns the input"
        );
        assert_eq!(read(&f).await, before, "{lost}: lost input was taken back");
        f.store
            .put_order_progress_batch(held.clone())
            .await
            .unwrap();
        queue(&f, owner, Action::Resume, Default::default())
            .await
            .unwrap_or_else(|e| panic!("{lost}: repaired claim {e:?}"));
        assert_eq!(
            f.store
                .progress_batch(&held.batch_id)
                .await
                .unwrap()
                .unwrap(),
            held,
            "{lost}"
        );
        assert_eq!(
            f.store
                .progress_batch(&spare.batch_id)
                .await
                .unwrap()
                .unwrap(),
            spare,
            "{new}"
        );
    }
}
