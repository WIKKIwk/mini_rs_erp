use super::*;
use crate::core::admin::ports::AdminStatePort;
use crate::db::postgres_auth::PostgresAuthStore;

#[tokio::test]
async fn a_sealed_batch_cannot_accept_later_checks() {
    let (tx, mut rx) = mpsc::channel(MAX_PENDING);
    let (reply, _result) = oneshot::channel();
    tx.try_send(("first".into(), reply)).unwrap();
    let batch = seal(&mut rx).await;
    assert_eq!(batch.len(), 1);
    let (late, _) = oneshot::channel();
    assert!(tx.try_send(("first".into(), late)).is_err());
}

#[tokio::test]
#[ignore = "requires MINI_ERP_TEST_ADMIN_DATABASE_URL on an isolated test database"]
async fn postgres_account_checks_share_only_pending_reads_and_keep_each_identity_separate() {
    let url = std::env::var("MINI_ERP_TEST_ADMIN_DATABASE_URL").unwrap();
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect(&url)
        .await
        .unwrap();
    sqlx::raw_sql(
        r#"
        CREATE TEMP TABLE mini_auth_accounts(principal_ref text primary key,
            access_state jsonb NOT NULL, credential_hash text);
        INSERT INTO pg_temp.mini_auth_accounts VALUES
          ('allowed','{}'),('A','{"blocked":true}'),('a','{}'),
          ('removed','{"removed":true}'),('invalid','{"blocked":"false"}');
    "#,
    )
    .execute(&pool)
    .await
    .unwrap();
    let store = PostgresAuthStore::new(pool.clone());
    let submit = |id: &str| store.checks.submit(&pool, id);
    // No await until the entire wave is queued on this single-thread runtime.
    let mut wave = (0..1000).map(|_| submit("allowed")).collect::<Vec<_>>();
    drop(wave.pop()); // One cancelled receiver cannot abort the other checks.
    let blocked = submit("A");
    let other = submit("a");
    let removed = submit("removed");
    let absent = submit("directory-only");
    let invalid = submit("invalid");
    for result in wave {
        assert!(result.await.unwrap());
    }
    assert!(!blocked.await.unwrap());
    assert!(other.await.unwrap());
    assert!(!removed.await.unwrap());
    assert!(absent.await.unwrap()); // Same default as state() for a directory identity.
    assert!(invalid.await.is_err());
    assert_eq!(
        store
            .checks
            .reads
            .load(std::sync::atomic::Ordering::Relaxed),
        1
    );
    for id in ["allowed", "A", "a", "removed", "directory-only"] {
        let original = store.state(id).await.unwrap();
        assert_eq!(
            store.account_is_active(id).await.unwrap(),
            !original.blocked && !original.removed
        );
    }
    assert!(store.account_is_active("invalid").await.is_err());
    sqlx::query(r#"UPDATE pg_temp.mini_auth_accounts SET access_state='{"blocked":true}' WHERE principal_ref='allowed'"#)
        .execute(&pool).await.unwrap();
    assert!(!store.account_is_active(" allowed ").await.unwrap());
    sqlx::query(
        "UPDATE pg_temp.mini_auth_accounts SET access_state='{}' WHERE principal_ref='allowed'",
    )
    .execute(&pool)
    .await
    .unwrap();
    assert!(store.account_is_active("allowed").await.unwrap());
    let overflow = (0..=MAX_PENDING)
        .map(|_| submit("allowed"))
        .collect::<Vec<_>>();
    for result in overflow {
        assert!(result.await.unwrap());
    }
    pool.close().await;
    assert!(store.account_is_active("allowed").await.is_err());
}
