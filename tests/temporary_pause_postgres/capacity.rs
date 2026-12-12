use super::*;

fn client(f: &Fixture) -> ProductionMapService {
    ProductionMapService::new(
        Arc::new(PostgresProductionMapStore::new(f.pool.clone())),
        Arc::new(CanonicalServiceApparatusResolver::new(f.apparatus.clone())),
    )
}

async fn lock(f: &Fixture, resource: &str) -> sqlx::Transaction<'static, sqlx::Postgres> {
    let mut tx = f.pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))")
        .bind(format!("mini-rs-erp:production-map:{resource}"))
        .execute(&mut *tx)
        .await
        .unwrap();
    tx
}

// Wait for both independent clients to finish preparing the same queue revision.
// The second Resume can be waiting on the first one's order lock.
async fn wait_for_claims(f: &Fixture, count: i64) {
    tokio::time::timeout(Duration::from_secs(20), async {
        loop {
            let blocked: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM pg_locks WHERE locktype='advisory' AND NOT granted
                AND database=(SELECT oid FROM pg_database WHERE datname=current_database())",
            )
            .fetch_one(&f.pool)
            .await
            .unwrap();
            if blocked >= count {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("claims did not reach the transaction barrier");
}

fn claim(
    f: &Fixture,
    order: &str,
    action: Action,
) -> tokio::task::JoinHandle<Result<ApparatusQueueActionResult, ProductionMapError>> {
    let service = client(f);
    let id = order.to_owned();
    tokio::spawn(async move {
        service
            .apply_apparatus_queue_action_with_progress(
                MACHINE,
                &id,
                action,
                &[MACHINE.into()],
                actor(),
                Default::default(),
            )
            .await
    })
}

#[tokio::test]
#[ignore = "requires TEMPORARY_PAUSE_TEST_DATABASE_URL on a disposable PostgreSQL server"]
async fn simultaneous_claims_commit_only_one_queue_and_session_transition() {
    for other in [Action::Start, Action::Resume] {
        let f = Fixture::new().await;
        f.policy(QueueDiscipline::FreePick).await;
        f.stop(&f.control().await).await.unwrap();
        let paused = f.current().await;
        let tx = lock(&f, &format!("apparatus:{MACHINE}")).await;
        let resume = claim(&f, &f.a, Action::Resume);
        let peer = claim(&f, if other == Action::Start { &f.b } else { &f.a }, other);
        wait_for_claims(&f, 2).await;
        tx.commit().await.unwrap();
        let results = [resume.await.unwrap(), peer.await.unwrap()];
        assert_eq!(
            results.iter().filter(|r| r.is_ok()).count(),
            1,
            "{results:?}"
        );
        assert!(
            results.contains(&Err(ProductionMapError::QueueActionNotAllowed)),
            "{results:?}"
        );
        let winner = results
            .into_iter()
            .find_map(Result::ok)
            .unwrap()
            .session
            .unwrap();
        let states = f.store.apparatus_queue_states().await.unwrap();
        assert_eq!(
            states[MACHINE]
                .values()
                .filter(|s| *s == "in_progress")
                .count(),
            1
        );
        assert_eq!(states[MACHINE][&winner.order_id], "in_progress");
        let active: Vec<String> = sqlx::query_scalar(
            "SELECT session_id FROM mini_order_run_sessions
             WHERE status='active' AND canonical_apparatus_id=$1",
        )
        .bind(MACHINE)
        .fetch_all(&f.pool)
        .await
        .unwrap();
        assert_eq!(active.as_slice(), std::slice::from_ref(&winner.session_id));
        if winner.order_id == f.a {
            assert_eq!(winner.session_id, paused.session_id);
        } else {
            assert_eq!(f.current().await, paused);
        }
        let retry = claim(
            &f,
            &winner.order_id,
            if winner.order_id == f.a {
                Action::Resume
            } else {
                Action::Start
            },
        )
        .await
        .unwrap();
        assert_eq!(retry, Err(ProductionMapError::QueueActionNotAllowed));
        let events: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM mini_queue_action_events WHERE action IN ('start','resume')",
        )
        .fetch_one(&f.pool)
        .await
        .unwrap();
        assert_eq!(events, 1);
    }
}

async fn reserve(f: &Fixture, order: &str, when: i64) -> ApparatusScheduleReservation {
    client(f)
        .schedule_apparatus_order(request(order, when))
        .await
        .unwrap()
        .reservation
}

fn request(order: &str, when: i64) -> ApparatusScheduleRequest {
    ApparatusScheduleRequest {
        order_id: order.into(),
        apparatus_id: MACHINE.into(),
        apparatus: String::new(),
        earliest_start_unix: when,
        latest_end_unix: None,
        duration_minutes: 30,
        priority: 0,
        source: "claims".into(),
        reason: String::new(),
        idempotency_key: format!("slot-{order}"),
        capability_requirements: vec![],
        candidate_apparatuses: vec![],
        actor: actor(),
    }
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

#[tokio::test]
#[ignore = "requires TEMPORARY_PAUSE_TEST_DATABASE_URL on a disposable PostgreSQL server"]
async fn claims_recheck_capacity_reserved_after_preparation_under_the_order_lock() {
    for action in [Action::Resume, Action::Start] {
        let f = Fixture::new().await;
        f.policy(QueueDiscipline::FreePick).await;
        f.stop(&f.control().await).await.unwrap();
        let paused = f.current().await;
        let order = if action == Action::Start { &f.b } else { &f.a };
        let tx = lock(&f, &format!("order:{order}")).await;
        let pending = claim(&f, order, action);
        wait_for_claims(&f, 1).await;
        let reservation = reserve(&f, &f.c, now() - 120).await;
        assert!(reservation.starts_at_unix <= now() && now() < reservation.ends_at_unix);
        tx.commit().await.unwrap();
        let result = pending.await.unwrap();
        let fresh = client(&f);
        assert_eq!(result, Err(ProductionMapError::CapacityConflict));
        assert_eq!(f.current().await, paused);
        assert_eq!(
            f.store.apparatus_queue_states().await.unwrap()[MACHINE][&f.a],
            "paused"
        );
        assert!(
            f.store
                .active_order_run_session(MACHINE, &f.b)
                .await
                .unwrap()
                .is_none()
        );
        let controls = fresh.live_snapshot().await.unwrap().queue_action_controls;
        assert!(!controls[MACHINE][order].allowed_actions.contains(&action));
        assert_eq!(
            controls[MACHINE][order].interaction.blocking_reason_code,
            "capacity_conflict"
        );
        assert_eq!(
            f.run(order, action, Default::default()).await,
            Err(ProductionMapError::CapacityConflict)
        );
        let events: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM mini_queue_action_events WHERE action IN ('start','resume')",
        )
        .fetch_one(&f.pool)
        .await
        .unwrap();
        assert_eq!(events, 0);
    }
}

#[tokio::test]
#[ignore = "requires TEMPORARY_PAUSE_TEST_DATABASE_URL on a disposable PostgreSQL server"]
async fn reallocated_paused_reservation_cannot_be_double_booked_on_resume() {
    let f = Fixture::new().await;
    f.stop(&f.control().await).await.unwrap();
    let first = reserve(&f, &f.a, now() + 3600).await;
    f.run(&f.a, Action::Resume, Default::default())
        .await
        .unwrap();
    f.stop(&f.control().await).await.unwrap();
    let paused = f.current().await;
    let second = reserve(&f, &f.b, first.starts_at_unix).await;
    assert_eq!(first.starts_at_unix, second.starts_at_unix);
    let before = f.store.apparatus_schedule_reservations().await.unwrap();
    assert_eq!(
        f.run(&f.a, Action::Resume, Default::default()).await,
        Err(ProductionMapError::CapacityConflict)
    );
    assert_eq!(f.current().await, paused);
    assert_eq!(
        f.store.apparatus_schedule_reservations().await.unwrap(),
        before
    );
    f.service
        .cancel_apparatus_schedule_reservation(ApparatusScheduleCancelRequest {
            reservation_id: second.reservation_id,
            reason: "released".into(),
            actor: actor(),
        })
        .await
        .unwrap();
    let resumed = f
        .run(&f.a, Action::Resume, Default::default())
        .await
        .unwrap()
        .session
        .unwrap();
    assert_eq!(resumed.session_id, paused.session_id);
}

#[tokio::test]
#[ignore = "requires TEMPORARY_PAUSE_TEST_DATABASE_URL on a disposable PostgreSQL server"]
async fn schedule_rechecks_an_unscheduled_resume_that_committed_while_waiting() {
    let f = Fixture::new().await;
    f.stop(&f.control().await).await.unwrap();
    let tx = lock(&f, &format!("apparatus:{MACHINE}")).await;
    let resume = claim(&f, &f.a, Action::Resume);
    wait_for_claims(&f, 1).await;
    let service = client(&f);
    let input = request(&f.b, now());
    let peer = tokio::spawn(async move { service.schedule_apparatus_order(input).await });
    wait_for_claims(&f, 2).await;
    tx.commit().await.unwrap();
    resume.await.unwrap().unwrap();
    assert_eq!(
        peer.await.unwrap(),
        Err(ProductionMapError::CapacityConflict)
    );
    assert!(
        f.store
            .apparatus_schedule_reservations()
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
#[ignore = "requires TEMPORARY_PAUSE_TEST_DATABASE_URL on a disposable PostgreSQL server"]
async fn downtime_committed_before_resume_prevents_mutation_and_is_projected() {
    let f = Fixture::new().await;
    f.stop(&f.control().await).await.unwrap();
    let paused = f.current().await;
    let tx = lock(&f, &format!("order:{}", f.a)).await;
    let pending = claim(&f, &f.a, Action::Resume);
    wait_for_claims(&f, 1).await;
    client(&f)
        .put_apparatus_downtime(ApparatusDowntime {
            id: "maintenance".into(),
            apparatus_id: ApparatusId::new(MACHINE).unwrap(),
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
    tx.commit().await.unwrap();
    let result = pending.await.unwrap();
    assert_eq!(result, Err(ProductionMapError::CapacityUnavailable));
    assert_eq!(f.current().await, paused);
    let snapshot = client(&f).live_snapshot().await.unwrap();
    assert!(
        !snapshot.queue_action_controls[MACHINE][&f.a]
            .allowed_actions
            .contains(&Action::Resume)
    );
}

#[tokio::test]
#[ignore = "requires TEMPORARY_PAUSE_TEST_DATABASE_URL on a disposable PostgreSQL server"]
async fn postgres_reservation_roundtrips_replays_and_cancels_without_touching_execution() {
    let f = Fixture::new().await;
    f.stop(&f.control().await).await.unwrap();
    let when = now() - 120;
    let slot = reserve(&f, &f.b, when).await;
    assert_eq!(slot, reserve(&f, &f.b, when).await);
    assert_eq!(
        f.store
            .apparatus_schedule_reservations()
            .await
            .unwrap()
            .as_slice(),
        std::slice::from_ref(&slot)
    );
    let service = client(&f);
    let controls = service.queue_action_controls().await.unwrap();
    assert_eq!(
        f.run(&f.a, Action::Resume, Default::default()).await,
        Err(ProductionMapError::CapacityConflict)
    );
    assert!(
        !controls[MACHINE][&f.a]
            .allowed_actions
            .contains(&Action::Resume)
    );
    let cancelled = service
        .cancel_apparatus_schedule_reservation(ApparatusScheduleCancelRequest {
            reservation_id: slot.reservation_id,
            reason: "removed".into(),
            actor: actor(),
        })
        .await
        .unwrap();
    assert_eq!(cancelled.status, ApparatusScheduleStatus::Cancelled);
    f.run(&f.a, Action::Resume, Default::default())
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "requires TEMPORARY_PAUSE_TEST_DATABASE_URL on a disposable PostgreSQL server"]
async fn prepared_resume_rejects_a_new_map_revision_then_fresh_client_can_resume() {
    let f = Fixture::new().await;
    f.stop(&f.control().await).await.unwrap();
    let paused = f.current().await;
    let mut tx = lock(&f, &format!("order:{}", f.a)).await;
    let pending = claim(&f, &f.a, Action::Resume);
    wait_for_claims(&f, 1).await;
    // Simulate a concurrent metadata edit, leaving the started occurrence intact.
    sqlx::query("UPDATE mini_production_maps SET map_json=jsonb_set(map_json,'{title}',to_jsonb('renamed'::text)) WHERE id=$1")
        .bind(&f.a).execute(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(
        pending.await.unwrap(),
        Err(ProductionMapError::WipRouteChanged)
    );
    assert_eq!(f.current().await, paused);
    let resumed = claim(&f, &f.a, Action::Resume)
        .await
        .unwrap()
        .unwrap()
        .session
        .unwrap();
    assert_eq!(resumed.session_id, paused.session_id);
}

#[tokio::test]
#[ignore = "requires TEMPORARY_PAUSE_TEST_DATABASE_URL on a disposable PostgreSQL server"]
async fn maintenance_committed_while_booking_prevents_a_stale_slot_and_allows_retry() {
    let f = Fixture::new().await;
    f.stop(&f.control().await).await.unwrap();
    let start = (now() / 60 + 60) * 60;
    let input = request(&f.b, start);
    let tx = lock(
        &f,
        &format!("apparatus-schedule-idempotency:{}", input.idempotency_key),
    )
    .await;
    let service = client(&f);
    let pending = tokio::spawn(async move { service.schedule_apparatus_order(input).await });
    wait_for_claims(&f, 1).await;
    client(&f)
        .put_apparatus_downtime(ApparatusDowntime {
            id: "planned-stop".into(),
            apparatus_id: ApparatusId::new(MACHINE).unwrap(),
            apparatus: String::new(),
            starts_at_unix: start + 60,
            ends_at_unix: start + 3600,
            reason: "maintenance".into(),
            active: true,
            actor: actor(),
            created_at_unix: 0,
        })
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(
        pending.await.unwrap(),
        Err(ProductionMapError::CapacityConflict)
    );
    assert!(
        f.store
            .apparatus_schedule_reservations()
            .await
            .unwrap()
            .is_empty()
    );
    let retry = reserve(&f, &f.b, start).await;
    assert_eq!(retry.starts_at_unix, start + 3600);
    assert_eq!(reserve(&f, &f.b, start).await, retry);
}
