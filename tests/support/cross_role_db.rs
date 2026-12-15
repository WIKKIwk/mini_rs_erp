//! For ignored tests only. Supply a verified, disposable PostgreSQL server.
//! No fallback to DATABASE_URL, the application's .env or the active server.
use mini_rs_erp::db::postgres;
use sqlx::{PgPool, postgres::PgConnectOptions};
use std::future::Future;

pub async fn isolated<F, Fut>(variable: &str, test: F)
where
    F: FnOnce(PgPool) -> Fut + Send + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    let url = std::env::var(variable).unwrap_or_else(|_| panic!("missing {variable}"));
    let options: PgConnectOptions = url.parse().expect("invalid test connection string");
    assert_ne!(
        options.get_database(),
        Some("mini_rs_erp"),
        "application database"
    );
    if matches!(
        options.get_host(),
        "127.0.0.1" | "localhost" | "::1" | "0.0.0.0"
    ) || options.get_host().starts_with('/')
        || options.get_socket().is_some()
    {
        assert_ne!(
            options.get_port(),
            5432,
            "active server is not a test server"
        );
    }

    let admin = PgPool::connect_with(options.clone()).await.unwrap();
    let db = format!("cross_role_{:032x}", rand::random::<u128>());
    sqlx::query(&format!("CREATE DATABASE {db}"))
        .execute(&admin)
        .await
        .unwrap();
    let options = options.database(&db);
    let result = tokio::spawn(async move {
        let pool = PgPool::connect_with(options).await.unwrap();
        let setup_pool = pool.clone();
        let outcome = tokio::spawn(async move {
            postgres::apply_postgres_migrations_through_version(&setup_pool, "0121")
                .await
                .unwrap();
            postgres::canonical_apparatus_service(setup_pool.clone())
                .bootstrap_factory_defaults()
                .await
                .unwrap();
            postgres::apply_foundation_migration(&setup_pool)
                .await
                .unwrap();
            test(setup_pool).await;
        })
        .await;
        pool.close().await;
        outcome
    })
    .await;
    sqlx::query(&format!("DROP DATABASE {db}"))
        .execute(&admin)
        .await
        .unwrap();
    admin.close().await;
    if let Err(err) = result.and_then(|outcome| outcome) {
        std::panic::resume_unwind(err.into_panic());
    }
}

pub async fn execution_rows(pool: &PgPool, order: &str) -> serde_json::Value {
    sqlx::query_scalar(r#"
        SELECT jsonb_build_object(
          'sessions', (SELECT jsonb_agg(to_jsonb(t) ORDER BY session_id) FROM mini_order_run_sessions t WHERE order_id=$1),
          'queue', (SELECT jsonb_agg(to_jsonb(t) ORDER BY canonical_apparatus_id) FROM mini_queue_states t WHERE order_id=$1),
          'actions', (SELECT jsonb_agg(to_jsonb(t) ORDER BY id) FROM mini_queue_action_events t WHERE order_id=$1),
          'history', (SELECT jsonb_agg(to_jsonb(t) ORDER BY id) FROM mini_order_progress_events t WHERE order_id=$1),
          'batches', (SELECT jsonb_agg(to_jsonb(t) ORDER BY batch_id) FROM mini_progress_batches t WHERE order_id=$1),
          'materials', (SELECT jsonb_agg(to_jsonb(t) ORDER BY event_id) FROM mini_raw_material_events t WHERE order_id=$1))
    "#).bind(order).fetch_one(pool).await.unwrap()
}
