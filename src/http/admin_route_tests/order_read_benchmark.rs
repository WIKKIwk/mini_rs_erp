use super::*;
use crate::db::{
    postgres::canonical_apparatus_service,
    postgres_mini_order::PostgresMiniOrderSink,
    postgres_production_map::{
        PostgresProductionMapStore, pending_orders::PostgresPendingOrderStore,
    },
};
use std::time::Instant;

pub(in crate::http) async fn clone_read_state(max_connections: u32, wait: Duration) -> AppState {
    let url = std::env::var("ERP_ORDER_BENCH_URL").unwrap();
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(wait)
        .after_connect(|conn, _| {
            Box::pin(async {
                sqlx::query("SET default_transaction_read_only = on")
                    .execute(conn)
                    .await?;
                Ok(())
            })
        })
        .connect(&url)
        .await
        .unwrap();
    let database: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(database, "erp_opt_clone");
    let mut state = test_state();
    state.order_page_db = Some(crate::db::order_page_snapshot::OrderPageDatabase::new(&pool));
    state.calculate_orders = Arc::new(crate::db::postgres_calculate_order::PostgresCalculateOrderStore::new(pool.clone()));
    state.apparatus = canonical_apparatus_service(pool.clone());
    state.production_maps = ProductionMapService::new(
        Arc::new(PostgresProductionMapStore::new(pool.clone())),
        Arc::new(CanonicalServiceApparatusResolver::new(
            state.apparatus.clone(),
        )),
    );
    state.pending_orders = Some(Arc::new(PostgresPendingOrderStore(pool.clone())));
    state.production_orders = Arc::new(PostgresMiniOrderSink::new(pool.clone()));
    state
}

// Benchmarks that intentionally model a cold generation advance the private
// clone's durable clock as well as the legacy process-local clock.
async fn advance_clone_revision(state: &AppState) {
    let pool = sqlx::PgPool::connect(&std::env::var("ERP_ORDER_BENCH_URL").unwrap()).await.unwrap();
    let name: String = sqlx::query_scalar("SELECT current_database()").fetch_one(&pool).await.unwrap();
    assert_eq!(name, "erp_opt_clone");
    sqlx::query("UPDATE mini_order_page_revision SET ticks=ticks+1 WHERE bucket=0")
        .execute(&pool).await.unwrap();
    pool.close().await;
    state.production_maps.notify_live();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 6)]
#[ignore = "requires ERP_ORDER_BENCH_URL pointing to an isolated erp_opt_clone database"]
async fn order_and_audit_pages_on_clone() {
    let state = clone_read_state(24, Duration::from_secs(30)).await;
    let token = session(&state, PrincipalRole::Admin).await;
    let app = build_router(state.clone());
    let fetch = |path: String| {
        let app = app.clone();
        let token = token.clone();
        async move {
            let start = Instant::now();
            let response = app.oneshot(request("GET", &path, &token)).await.unwrap();
            let status = response.status();
            let mut data = json_body(response).await;
            assert_eq!(status, StatusCode::OK);
            let elapsed = start.elapsed();
            let cursor = data["next_cursor"].as_str().map(str::to_owned);
            for key in ["epoch", "version", "rev", "next_cursor"] {
                data.as_object_mut().unwrap().remove(key);
            }
            use sha2::{Digest, Sha256};
            let hash = format!("{:x}", Sha256::digest(serde_json::to_vec(&data).unwrap()));
            (elapsed.as_micros(), hash, cursor)
        }
    };
    const PAGE: &str = "/v1/mobile/admin/production-maps/order-page";
    for clients in [1usize, 5, 10] {
        for round in 0..5 {
            advance_clone_revision(&state).await;
            let mut tasks = tokio::task::JoinSet::new();
            for index in 0..clients {
                tasks.spawn(fetch(format!(
                    "{PAGE}?view=orders&projection=orders_list_v1&compression=identity&limit={}",
                    20 + index
                )));
            }
            let mut timings = vec![];
            let mut hashes = vec![];
            while let Some(result) = tasks.join_next().await {
                let (time, hash, _) = result.unwrap();
                timings.push(time);
                hashes.push(hash);
            }
            timings.sort();
            hashes.sort();
            println!("BENCH orders {clients} {round} {timings:?} {hashes:?}");
        }
    }
    for round in 0..5 {
        advance_clone_revision(&state).await;
        let (cold, first, cursor) = fetch(format!("{PAGE}?view=audit&limit=1")).await;
        let (next, second, _) = fetch(format!(
            "{PAGE}?view=audit&limit=1&cursor={}",
            cursor.expect("clone requires multiple audit findings")
        ))
        .await;
        println!("BENCH audit {round} {cold} {next} {first} {second}");
    }
}

const QUEUE_PAGE: &str = "/v1/mobile/admin/production-maps/order-page?view=orders&projection=orders_list_v1&compression=identity";

fn digest(data: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(data))
}

async fn read_queue_page(
    app: axum::Router,
    uri: String,
    token: &str,
) -> (StatusCode, u128, String, Option<String>) {
    let start = Instant::now();
    let response = app.oneshot(request("GET", &uri, token)).await.unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), 64 * 1024 * 1024)
        .await
        .unwrap();
    let micros = start.elapsed().as_micros();
    let mut data: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let cursor = data["next_cursor"].as_str().map(str::to_owned);
    for field in ["epoch", "rev", "version", "next_cursor"] {
        data.as_object_mut().unwrap().remove(field);
    }
    (
        status,
        micros,
        digest(&serde_json::to_vec(&data).unwrap()),
        cursor,
    )
}

#[tokio::test(flavor = "multi_thread", worker_threads = 6)]
#[ignore = "parallel HTTP benchmark on a private erp_opt_clone"]
async fn parallel_queue_pages_on_clone() {
    let wait_ms = std::env::var("ERP_QUEUE_POOL_WAIT_MS")
        .map(|v| v.parse().unwrap())
        .unwrap_or(5000);
    let state = clone_read_state(16, Duration::from_millis(wait_ms)).await;
    let app = build_router(state.clone());
    let mut tokens = Vec::new();
    for i in 0..10 {
        tokens.push(session_for(&state, PrincipalRole::Admin, &format!("queue-bench-{i}")).await);
    }
    for round in 0..3 {
        for clients in [1, 10] {
            advance_clone_revision(&state).await;
            let start = Arc::new(tokio::sync::Barrier::new(clients + 1));
            let mut tasks = tokio::task::JoinSet::new();
            for (index, token) in tokens.iter().take(clients).cloned().enumerate() {
                let start = start.clone();
                let app = app.clone();
                tasks.spawn(async move {
                    start.wait().await;
                    let (status, micros, hash, _) =
                        read_queue_page(app, format!("{QUEUE_PAGE}&limit={}", 20 + index), &token)
                            .await;
                    (index, status.as_u16(), micros, hash)
                });
            }
            start.wait().await;
            while let Some(result) = tasks.join_next().await {
                let (index, status, micros, hash) = result.unwrap();
                println!("QUEUE {round} {clients} {index} {status} {micros} {hash}");
                if wait_ms >= 5000 {
                    assert_eq!(status, 200);
                }
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 6)]
#[ignore = "reference and candidate digests on a private erp_opt_clone"]
async fn queue_page_parity_on_clone() {
    let state = clone_read_state(16, Duration::from_secs(5)).await;
    let app = build_router(state.clone());
    let token = session_for(&state, PrincipalRole::Admin, "queue-parity").await;
    for search in ["", "bosma"] {
        advance_clone_revision(&state).await;
        let mut cursor = String::new();
        let mut page = 0;
        loop {
            let (status, _, hash, next) = read_queue_page(
                app.clone(),
                format!("{QUEUE_PAGE}&limit=20&search={search}&cursor={cursor}"),
                &token,
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            println!("PAGE {search:?} {page} {hash}");
            let Some(next) = next else { break };
            assert_ne!(next, cursor);
            cursor = next;
            page += 1;
        }
    }
    let (maps, _) = state
        .production_maps
        .admin_order_catalog(None)
        .await
        .unwrap();
    let ids: Vec<_> = maps.into_iter().map(|m| m.id).collect();
    let scattered = (0..11)
        .flat_map(|i| ids.iter().skip(i).step_by(11).cloned())
        .collect();
    for (layout, orders) in [ids, scattered].iter().enumerate() {
        advance_clone_revision(&state).await;
        for (page, group) in orders.chunks(20).enumerate() {
            let (snapshot, _) = state
                .production_maps
                .order_snapshot_shared_with_revision(group)
                .await
                .unwrap();
            println!(
                "SNAP {layout} {page} {}",
                digest(&serde_json::to_vec(&*snapshot).unwrap())
            );
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 6)]
#[ignore = "checks simultaneous page reads and revision changes on a private erp_opt_clone"]
async fn parallel_queue_pages_retry_after_invalidation_on_clone() {
    let state = clone_read_state(16, Duration::from_millis(500)).await;
    let app = build_router(state.clone());
    let mut readers = Vec::new();
    for i in 0..10 {
        let token = session_for(
            &state,
            PrincipalRole::Admin,
            &format!("revision-reader-{i}"),
        )
        .await;
        let uri = format!("{QUEUE_PAGE}&limit={}", 20 + i);
        let (status, _, expected, _) = read_queue_page(app.clone(), uri.clone(), &token).await;
        assert_eq!(status, StatusCode::OK);
        readers.push((token, uri, expected));
    }
    for round in 0..3 {
        advance_clone_revision(&state).await;
        let barrier = Arc::new(tokio::sync::Barrier::new(readers.len() + 1));
        let mut tasks = tokio::task::JoinSet::new();
        for (index, (token, uri, _)) in readers.iter().enumerate() {
            let (app, token, uri, barrier) =
                (app.clone(), token.clone(), uri.clone(), barrier.clone());
            tasks.spawn(async move {
                barrier.wait().await;
                (index, read_queue_page(app, uri, &token).await)
            });
        }
        barrier.wait().await;
        tokio::time::sleep(Duration::from_millis(80)).await;
        advance_clone_revision(&state).await;
        let mut conflicts = 0;
        while let Some(result) = tasks.join_next().await {
            let (index, (status, _, hash, _)) = result.unwrap();
            if status == StatusCode::CONFLICT {
                conflicts += 1;
            } else {
                assert_eq!(status, StatusCode::OK);
                assert_eq!(hash, readers[index].2);
            }
        }
        for (token, uri, expected) in &readers {
            let (status, _, actual, _) = read_queue_page(app.clone(), uri.clone(), token).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(&actual, expected);
        }
        println!("INVALIDATION {round} {conflicts} conflicts, 10 verified rereads");
    }
}

/// Serve the real router on a private Unix socket. Only the session store is
/// local to the test. The driver starts two OS processes against one clone.
#[tokio::test(flavor = "multi_thread", worker_threads = 6)]
#[ignore = "private ERP_ORDER_BENCH_URL and ERP_BENCH_SOCKET required"]
async fn private_order_page_node() {
    let socket = std::path::PathBuf::from(std::env::var_os("ERP_BENCH_SOCKET").unwrap());
    let wait = std::env::var("ERP_BENCH_ACQUIRE_MS").ok()
        .and_then(|value| value.parse().ok()).unwrap_or(5_000);
    let mut state = clone_read_state(16, Duration::from_millis(wait)).await;
    let pool = sqlx::PgPool::connect(&std::env::var("ERP_ORDER_BENCH_URL").unwrap()).await.unwrap();
    state.calculate_orders = Arc::new(crate::db::postgres_calculate_order::PostgresCalculateOrderStore::new(pool.clone()));
    state.preparation = Some(crate::db::postgres_preparation::PostgresPreparationStore::new(pool.clone()));
    // The database clock must also work while a node has no LISTEN connection.
    if std::env::var_os("ERP_BENCH_LISTEN").is_some() {
        crate::db::postgres_production_map::realtime::start_listener(pool, state.production_maps.clone(), state.apparatus.clone()).unwrap();
    }
    let mut tokens = Vec::new();
    for index in 0..10 {
        tokens.push(session_for(&state, PrincipalRole::Admin, &format!("bench-reader-{index}")).await);
    }
    for owner in ["probe-owner", "other-owner"] {
        tokens.push(session_for(&state, PrincipalRole::TayyorlovMasteri, owner).await);
    }
    std::fs::write(socket.with_extension("sessions"), serde_json::to_vec(&tokens).unwrap()).unwrap();
    let app = build_router(state);
    axum::serve(tokio::net::UnixListener::bind(socket).unwrap(), app).await.unwrap();
}

#[tokio::test]
#[ignore = "full audit parity on private ERP_ORDER_BENCH_URL"]
async fn duplicate_qr_audit_on_clone() {
    let state = clone_read_state(16, Duration::from_secs(5)).await;
    let pool = sqlx::PgPool::connect(&std::env::var("ERP_ORDER_BENCH_URL").unwrap()).await.unwrap();
    let columns: String = sqlx::query_scalar("SELECT string_agg(quote_ident(attname),',' ORDER BY attnum)
        FROM pg_attribute WHERE attrelid='mini_progress_batches'::regclass AND attnum>0
        AND NOT attisdropped AND attgenerated='' AND attidentity=''").fetch_one(&pool).await.unwrap();
    let insert = format!("INSERT INTO mini_progress_batches({columns}) SELECT {columns}
        FROM jsonb_populate_record(null::mini_progress_batches,
        (SELECT to_jsonb(b) FROM mini_progress_batches b WHERE payload_json->>'origin' IS DISTINCT FROM 'layer_remainder'
        ORDER BY batch_id LIMIT 1) || jsonb_build_object('batch_id',$1::text,'qr_payload',$2::text))");
    let validate = || async {
        let full = state.production_maps.workflow_audit_with_qr_cache(false).await.unwrap();
        let indexed = state.production_maps.audit_production_workflow().await.unwrap();
        assert_eq!(full, indexed);
        indexed.violations.into_iter().filter(|v| v.code == "duplicate_qr_payload"
            && v.detail.contains("accord-audit-trial")).count()
    };
    let ids = ["accord-audit-trial-a", "accord-audit-trial-b", "accord-audit-trial-c"];
    let clear = || sqlx::query("DELETE FROM mini_progress_batches WHERE batch_id=ANY($1)").bind(&ids[..]).execute(&pool);
    clear().await.unwrap();
    assert_eq!(validate().await, 0);
    for (id, qr) in ids.iter().zip(["\u{2003}Test-ÄX", "TeSt-Äx ", "next-key"]) {
        sqlx::query(&insert).bind(id).bind(qr).execute(&pool).await.unwrap();
    }
    assert_eq!(validate().await, 1);
    let change = "UPDATE mini_progress_batches SET qr_payload=$2 WHERE batch_id=$1";
    let mut tx = pool.begin().await.unwrap();
    sqlx::query(change).bind(ids[1]).bind("next-KEY").execute(&mut *tx).await.unwrap();
    tx.rollback().await.unwrap();
    assert_eq!(validate().await, 1);
    let (a,b) = tokio::join!(
        sqlx::query(change).bind(ids[0]).bind("Next-KEY").execute(&pool),
        sqlx::query(change).bind(ids[1]).bind("next-KEY").execute(&pool));
    a.unwrap(); b.unwrap();
    assert_eq!(validate().await, 1);
    clear().await.unwrap();
    assert_eq!(validate().await, 0);
}

#[tokio::test]
#[ignore = "isolated QR grouping costs on a private erp_opt_clone"]
async fn qr_audit_group_cost_on_clone() {
    use crate::core::production_map::{ProductionMapStorePort, full_duplicate_qr_audit};
    let state = clone_read_state(16, Duration::from_secs(5)).await;
    let pool = sqlx::PgPool::connect(&std::env::var("ERP_ORDER_BENCH_URL").unwrap()).await.unwrap();
    let store = PostgresProductionMapStore::new(pool);
    let mut batches: std::collections::BTreeMap<_, _> = ProductionMapStorePort::progress_batches_for_audit(&store)
        .await.unwrap().into_iter().filter(|b| !b.batch_id.trim().is_empty())
        .map(|b| (b.batch_id.trim().to_owned(), b)).collect();
    let id = batches.keys().next().unwrap().clone();
    let original = batches[&id].qr_payload.clone();
    for round in 0..30 {
        let start = Instant::now();
        let full = full_duplicate_qr_audit(&batches);
        let full_us = start.elapsed().as_micros();
        let start = Instant::now();
        let groups = state.production_maps.audit_duplicate_qr_groups(&batches).await;
        let cached_us = start.elapsed().as_micros();
        assert_eq!(groups, full);
        println!("QR_GROUP {round} {full_us} {cached_us}");
        // Odd rounds have the same rows. Even rounds after cold start compare
        // two changed QR groups with a complete regroup of the same snapshot.
        if round % 2 == 1 {
            let row = batches.get_mut(&id).unwrap();
            row.qr_payload = if row.qr_payload == original {
                "accord-group-cost".to_owned()
            } else {
                original.clone()
            };
        }
    }
}

#[tokio::test]
#[ignore = "requires an isolated erp_opt_clone PostgreSQL database"]
async fn order_page_snapshot_survives_commits_and_nested_store_reads_on_clone() {
    use crate::db::order_page_snapshot::OrderPageDatabase;

    let pool = sqlx::PgPool::connect(&std::env::var("ERP_ORDER_BENCH_URL").unwrap()).await.unwrap();
    assert_eq!(sqlx::query_scalar::<_, String>("SELECT current_database()").fetch_one(&pool).await.unwrap(), "erp_opt_clone");
    let db = OrderPageDatabase::new(&pool);
    let page = db.begin().await.unwrap();
    let read = "SELECT sum(ticks)::bigint FROM mini_order_page_revision";
    let first_pid: i32 = sqlx::query_scalar("SELECT pg_backend_pid()").fetch_one(page.pool()).await.unwrap();
    let original: i64 = sqlx::query_scalar(read).fetch_one(page.pool()).await.unwrap();
    assert_eq!(sqlx::query_scalar::<_, String>("SHOW transaction_read_only").fetch_one(page.pool()).await.unwrap(), "on");
    sqlx::query("UPDATE mini_order_page_revision SET ticks=ticks+1 WHERE bucket=0").execute(&pool).await.unwrap();
    let mut nested = page.pool().begin().await.unwrap();
    assert_eq!(sqlx::query_scalar::<_, i64>(read).fetch_one(&mut *nested).await.unwrap(), original);
    nested.commit().await.unwrap();
    assert_eq!(sqlx::query_scalar::<_, i64>(read).fetch_one(page.pool()).await.unwrap(), original);
    page.finish().await.unwrap();
    drop(page);
    let next = db.begin().await.unwrap();
    assert_eq!(sqlx::query_scalar::<_, i64>(read).fetch_one(next.pool()).await.unwrap(), original+1);
    let pid: i32 = sqlx::query_scalar("SELECT pg_backend_pid()").fetch_one(next.pool()).await.unwrap();
    assert_eq!(pid, first_pid, "a completed read should reuse the idle backend");
    drop(next);
    tokio::time::timeout(Duration::from_secs(3), async {
        while sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT FROM pg_stat_activity WHERE pid=$1)")
            .bind(pid).fetch_one(&pool).await.unwrap() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }).await.unwrap();
}
