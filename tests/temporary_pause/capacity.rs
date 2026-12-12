use super::*;

async fn reserve(f: &Fixture, order: &str, key: &str, start: i64) -> ApparatusScheduleReservation {
    f.service
        .schedule_apparatus_order(ApparatusScheduleRequest {
            order_id: order.into(),
            apparatus_id: PRESS.into(),
            apparatus: String::new(),
            earliest_start_unix: start,
            latest_end_unix: None,
            duration_minutes: 30,
            priority: 0,
            source: "test".into(),
            reason: String::new(),
            idempotency_key: key.into(),
            capability_requirements: vec![],
            candidate_apparatuses: vec![],
            actor: actor(),
        })
        .await
        .unwrap()
        .reservation
}

async fn cancel(f: &Fixture, reservation: ApparatusScheduleReservation) {
    f.service
        .cancel_apparatus_schedule_reservation(ApparatusScheduleCancelRequest {
            reservation_id: reservation.reservation_id,
            reason: "cancel test plan".into(),
            actor: actor(),
        })
        .await
        .unwrap();
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

#[tokio::test]
async fn cancelled_history_cannot_fail_a_start_after_the_queue_has_changed() {
    let f = Fixture::new(QueueDiscipline::FreePick).await;
    cancel(&f, reserve(&f, A, "a-cancelled", now()).await).await;
    let result = f.run(PRESS, A, Action::Start, Default::default()).await;
    let states = f.service.apparatus_queue_states().await.unwrap();
    assert!(result.is_ok(), "start={result:?}, queue={states:?}");
    assert_eq!(states[PRESS][A], "in_progress");
    assert_eq!(f.session(PRESS, A).await.status, OrderRunStatus::Active);
    assert_eq!(
        f.service
            .apparatus_capacity_snapshot()
            .await
            .unwrap()
            .reservations[0]
            .status,
        ApparatusScheduleStatus::Cancelled
    );
}

#[tokio::test]
async fn all_scheduled_intervals_follow_the_same_interruption() {
    let f = Fixture::new(QueueDiscipline::FreePick).await;
    let first = reserve(&f, A, "interval-1", now() + 3600).await;
    reserve(&f, A, "interval-2", first.ends_at_unix).await;
    f.run(PRESS, A, Action::Start, Default::default())
        .await
        .unwrap();
    f.pause(PRESS, A).await;
    let snapshot = f.service.apparatus_capacity_snapshot().await.unwrap();
    assert_eq!(snapshot.reservations.len(), 2);
    assert!(
        snapshot
            .reservations
            .iter()
            .all(|r| r.status == ApparatusScheduleStatus::Paused),
        "{snapshot:?}"
    );
}

#[tokio::test]
async fn resume_cannot_reactivate_an_interval_already_reallocated_to_a_peer() {
    let f = Fixture::new(QueueDiscipline::FreePick).await;
    let first = reserve(&f, A, "slot-a", now() + 3600).await;
    f.run(PRESS, A, Action::Start, Default::default())
        .await
        .unwrap();
    f.pause(PRESS, A).await;
    let paused = f.session(PRESS, A).await;
    let second = reserve(&f, B, "slot-b", first.starts_at_unix).await;
    assert_eq!(first.starts_at_unix, second.starts_at_unix);
    let before = f
        .service
        .apparatus_capacity_snapshot()
        .await
        .unwrap()
        .reservations;
    assert_eq!(
        f.run(PRESS, A, Action::Resume, Default::default()).await,
        Err(ProductionMapError::CapacityConflict)
    );
    assert_eq!(f.session(PRESS, A).await, paused);
    assert_eq!(
        f.service
            .apparatus_capacity_snapshot()
            .await
            .unwrap()
            .reservations,
        before
    );
    assert!(
        !f.control(PRESS, A)
            .await
            .allowed_actions
            .contains(&Action::Resume)
    );
    cancel(&f, second).await;
    assert!(
        f.control(PRESS, A)
            .await
            .allowed_actions
            .contains(&Action::Resume)
    );
    f.run(PRESS, A, Action::Resume, Default::default())
        .await
        .unwrap();
}

#[tokio::test]
async fn active_downtime_blocks_claims_in_controls_and_commands_only_while_active() {
    let f = Fixture::new(QueueDiscipline::FreePick).await;
    f.run(PRESS, A, Action::Start, Default::default())
        .await
        .unwrap();
    let mut downtime = f
        .service
        .put_apparatus_downtime(ApparatusDowntime {
            id: "maintenance".into(),
            apparatus_id: ApparatusId::new(PRESS).unwrap(),
            apparatus: String::new(),
            starts_at_unix: now() - 60,
            ends_at_unix: now() + 3600,
            reason: "maintenance".into(),
            active: true,
            actor: actor(),
            created_at_unix: 0,
        })
        .await
        .unwrap();
    f.pause(PRESS, A).await;
    for (order, action) in [(A, Action::Resume), (B, Action::Start)] {
        assert_eq!(
            f.run(PRESS, order, action, Default::default()).await,
            Err(ProductionMapError::CapacityUnavailable)
        );
        let control = f.control(PRESS, order).await;
        assert!(
            !control.allowed_actions.contains(&action),
            "{:?}",
            control.allowed_actions
        );
        assert_eq!(
            control.interaction.blocking_reason_code,
            "capacity_unavailable"
        );
    }
    downtime.active = false;
    f.service.put_apparatus_downtime(downtime).await.unwrap();
    assert!(
        f.control(PRESS, A)
            .await
            .allowed_actions
            .contains(&Action::Resume)
    );
    assert!(
        f.control(PRESS, B)
            .await
            .allowed_actions
            .contains(&Action::Start)
    );
}

#[tokio::test]
async fn detached_roll_keeps_its_session_while_a_peer_occupies_the_machine() {
    let f = Fixture::new(QueueDiscipline::FreePick).await;
    f.run(PRESS, A, Action::Start, Default::default())
        .await
        .unwrap();
    f.run(PRESS, A, Action::DetachRoll, output()).await.unwrap();
    let detached = f.session(PRESS, A).await;
    assert_eq!(detached.status, OrderRunStatus::RollDetached);
    assert_eq!(
        f.service.apparatus_queue_states().await.unwrap()[PRESS][A],
        "paused"
    );
    f.run(PRESS, B, Action::Start, Default::default())
        .await
        .unwrap();
    assert!(
        !f.control(PRESS, A)
            .await
            .allowed_actions
            .contains(&Action::Resume)
    );
    assert_eq!(
        f.run(PRESS, A, Action::Resume, Default::default()).await,
        Err(ProductionMapError::QueueActionNotAllowed)
    );
    assert_eq!(f.session(PRESS, A).await, detached);
    f.pause(PRESS, B).await;
    let resumed = f
        .run(PRESS, A, Action::Resume, Default::default())
        .await
        .unwrap()
        .session
        .unwrap();
    assert_eq!(resumed.session_id, detached.session_id);
}

#[tokio::test]
async fn calendar_expiry_invalidates_the_live_revision_without_another_write() {
    let f = Fixture::new(QueueDiscipline::FreePick).await;
    f.service
        .put_apparatus_downtime(ApparatusDowntime {
            id: "scheduled-stop".into(),
            apparatus_id: ApparatusId::new(PRESS).unwrap(),
            apparatus: String::new(),
            starts_at_unix: now() - 120,
            ends_at_unix: now() + 3,
            reason: "test".into(),
            active: true,
            actor: actor(),
            created_at_unix: 0,
        })
        .await
        .unwrap();
    let mut events = f.service.subscribe_live();
    let (first, revision) = f
        .service
        .live_snapshot_shared_with_revision()
        .await
        .unwrap();
    assert!(
        !first.queue_action_controls[PRESS][A]
            .allowed_actions
            .contains(&Action::Start)
    );
    let invalidation = tokio::time::timeout(std::time::Duration::from_secs(10), events.recv())
        .await
        .unwrap()
        .unwrap();
    assert!(matches!(invalidation, ProductionMapLiveEvent::Invalidate));
    let (second, next) = f
        .service
        .live_snapshot_shared_with_revision()
        .await
        .unwrap();
    assert!(next > revision);
    assert!(
        second.queue_action_controls[PRESS][A]
            .allowed_actions
            .contains(&Action::Start)
    );
    f.run(PRESS, A, Action::Start, Default::default())
        .await
        .unwrap();
}
