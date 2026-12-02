use super::*;
use crate::db::{
    postgres::canonical_apparatus_service,
    postgres_mini_order::PostgresMiniOrderSink,
    postgres_production_map::{
        PostgresProductionMapStore, pending_orders::PostgresPendingOrderStore,
    },
};
use std::time::Instant;

async fn clone_read_state(max_connections: u32, wait: Duration) -> AppState {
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
            state.production_maps.notify_live();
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
        state.production_maps.notify_live();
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
            state.production_maps.notify_live();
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
        state.production_maps.notify_live();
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
        state.production_maps.notify_live();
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
        state.production_maps.notify_live();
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
        state.production_maps.notify_live();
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
