use super::*;
use crate::db::{
    postgres::canonical_apparatus_service,
    postgres_mini_order::PostgresMiniOrderSink,
    postgres_production_map::{
        PostgresProductionMapStore, pending_orders::PostgresPendingOrderStore,
    },
};
use std::time::Instant;

#[tokio::test(flavor = "multi_thread", worker_threads = 6)]
#[ignore = "requires ERP_ORDER_BENCH_URL pointing to an isolated erp_opt_clone database"]
async fn order_and_audit_pages_on_clone() {
    let url = std::env::var("ERP_ORDER_BENCH_URL").unwrap();
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(24)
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
