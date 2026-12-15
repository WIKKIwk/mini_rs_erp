use super::*;

async fn snapshot(f: &Fixture) -> serde_json::Value {
    let orders = [A.into(), B.into(), C.into()];
    json!({
        "sessions":f.store.order_run_sessions_for_orders(&orders).await.unwrap(),
        "queue":f.store.apparatus_queue_states().await.unwrap(),
        "priority":f.store.apparatus_sequences().await.unwrap(),
        "a":f.store.progress_batches_for_order(A).await.unwrap(),
        "b":f.store.progress_batches_for_order(B).await.unwrap(),
        "materials":f.store.raw_material_assignments().await.unwrap(),
        "control":f.store.order_control_states().await.unwrap()
    })
}

#[tokio::test]
async fn strict_start_leaves_the_first_unfinished_cycle_intact_until_reordered() {
    let id = "CR-START-016";
    let f = Fixture::new(QueueDiscipline::StrictSequence).await;
    f.run(PRESS, A, Action::Start, Default::default())
        .await
        .unwrap();
    let receipt = f.pause(PRESS, A).await;
    let first = f.session(PRESS, A).await;
    assert_eq!(first.worker_ref, actor().ref_, "{id}");
    assert_eq!(first.status, OrderRunStatus::Paused, "{id}");
    assert_eq!(first.session_id, receipt.session_id, "{id}");
    assert!(
        f.control(PRESS, A)
            .await
            .allowed_actions
            .contains(&Action::Resume),
        "{id}"
    );
    let blocked = f.control(PRESS, B).await;
    assert!(!blocked.allowed_actions.contains(&Action::Start), "{id}");
    assert_eq!(
        blocked.interaction.blocking_reason_code, "waiting_sequence",
        "{id}: wrong guard"
    );
    let before = snapshot(&f).await;
    assert_eq!(
        f.run(PRESS, B, Action::Start, Default::default()).await,
        Err(ProductionMapError::QueueActionNotAllowed),
        "{id}: must respect paused head"
    );
    assert_eq!(
        snapshot(&f).await,
        before,
        "{id}: denial changed the queue or roll"
    );

    let down = f.move_command(A, None, "strict-start-016").await;
    f.service
        .move_apparatus_sequence(down, actor())
        .await
        .unwrap();
    assert!(
        f.control(PRESS, B)
            .await
            .allowed_actions
            .contains(&Action::Start),
        "{id}"
    );
    let next = f
        .run(PRESS, B, Action::Start, Default::default())
        .await
        .unwrap()
        .session
        .unwrap();
    assert_eq!(next.order_id, B, "{id}");
    assert_eq!(next.worker_ref, first.worker_ref, "{id}");
    assert_ne!(next.session_id, first.session_id, "{id}");
    assert_eq!(f.session(PRESS, A).await, first, "{id}");
}
