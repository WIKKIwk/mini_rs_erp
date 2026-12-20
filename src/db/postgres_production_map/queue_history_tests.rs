use super::*;

#[tokio::test]
async fn queue_history_matches_fresh_reads_on_edits_moves_and_late_commits() {
    let (pool, store, admin, name) = fixture().await;
    let first = alternative_map();
    let mut second = first.clone();
    second.id = "zakaz-history-peer".into();
    let ids = [first.id.clone(), second.id.clone()];
    store.put_map(first).await.unwrap();
    store.put_map(second).await.unwrap();
    let fresh = PostgresProductionMapStore::new(pool.clone()).with_legacy_queue_reads();
    let verify = async |scope: &[String]| {
        let logs = store.queue_snapshot_logs_for_orders(scope).await.unwrap();
        let sessions = store.order_run_sessions_for_orders(scope).await.unwrap();
        assert_eq!(
            logs,
            fresh.queue_snapshot_logs_for_orders(scope).await.unwrap()
        );
        assert_eq!(
            sessions,
            fresh.order_run_sessions_for_orders(scope).await.unwrap()
        );
        (logs, sessions)
    };
    let (logs, sessions) = verify(&ids).await;
    assert!(logs.is_empty() && sessions.is_empty());

    // Same timestamp and stage. Preserve both the latest freeze and latest
    // event, deduplicating when those are the same event.
    sqlx::query("INSERT INTO mini_queue_action_events
        (event_id, apparatus, canonical_apparatus_id, order_id, action, from_state, to_state, policy)
        VALUES ('f',$1,$1,$2,'freeze','in_progress','frozen','strict_sequence'),
               ('r',$1,$1,$2,'resume','frozen','in_progress','strict_sequence')")
        .bind(CUT).bind(&ids[0]).execute(&pool).await.unwrap();
    sqlx::query(
        "INSERT INTO mini_order_run_sessions
        (session_id,apparatus,canonical_apparatus_id,order_id,status)
        VALUES ('s1',$1,$1,$2,'completed'),('s2',$1,$1,$3,'paused')",
    )
    .bind(CUT)
    .bind(&ids[0])
    .bind(&ids[1])
    .execute(&pool)
    .await
    .unwrap();
    let (logs, sessions) = verify(&ids).await;
    assert_eq!(logs[&ids[0]].len(), 2);
    assert_eq!(sessions.len(), 2);

    let mut late = pool.begin().await.unwrap();
    sqlx::query(
        "UPDATE mini_order_run_sessions SET worker_display_name='late' WHERE session_id='s1'",
    )
    .execute(&mut *late)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE mini_order_run_sessions SET payload_json='{\"edited\":true}' WHERE session_id='s2'",
    )
    .execute(&pool)
    .await
    .unwrap();
    let (_, early) = verify(&ids).await;
    assert_eq!(early[&ids[0]], sessions[&ids[0]]);
    assert_eq!(early[&ids[1]][0].payload_json["edited"], true);
    late.commit().await.unwrap();
    assert_eq!(verify(&ids).await.1[&ids[0]][0].worker_display_name, "late");

    let mut rollback = pool.begin().await.unwrap();
    sqlx::query("DELETE FROM mini_queue_action_events WHERE event_id='f'")
        .execute(&mut *rollback)
        .await
        .unwrap();
    rollback.rollback().await.unwrap();
    assert_eq!(verify(&ids).await.0, logs);
    sqlx::query("UPDATE mini_queue_action_events SET order_id=$1 WHERE event_id='r'")
        .bind(&ids[1])
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE mini_order_run_sessions SET order_id=$1 WHERE session_id='s1'")
        .bind(&ids[1])
        .execute(&pool)
        .await
        .unwrap();
    let (moved, sessions) = verify(&ids).await;
    assert_eq!(moved[&ids[0]].len(), 1);
    assert_eq!(moved[&ids[1]][0].event_id, "r");
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[&ids[1]].len(), 2);
    verify(&[ids[0].clone(), "missing".into()]).await;
    verify(&ids).await;
    sqlx::query("DELETE FROM mini_queue_action_events WHERE event_id='f'")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM mini_order_run_sessions WHERE session_id='s2'")
        .execute(&pool)
        .await
        .unwrap();
    verify(&ids).await;
    sqlx::raw_sql("TRUNCATE mini_queue_action_events,mini_order_run_sessions CASCADE")
        .execute(&pool)
        .await
        .unwrap();
    let (logs, sessions) = verify(&ids).await;
    assert!(logs.is_empty() && sessions.is_empty());
    drop(fresh);
    cleanup(pool, store, admin, name).await;
}
