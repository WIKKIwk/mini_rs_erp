use super::*;
use crate::db::{
    postgres::{
        apply_foundation_migration, apply_postgres_migrations_through_version,
        canonical_apparatus_service, postgres_test_database_options,
    },
    postgres_admin_catalog::PostgresAdminCatalogStore,
    postgres_gscale_receipt::PostgresGscaleReceiptStore,
    postgres_inventory_movements::PostgresInventoryMovementStore,
    postgres_production_map::PostgresProductionMapStore,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::time::Instant;

const MACHINE: &str = "apparatus:default:bosma_7";
const ORDER: &str = "zakaz-test";

fn routed_state(pool: &PgPool) -> AppState {
    let mut state = test_state();
    state.apparatus = canonical_apparatus_service(pool.clone());
    state.production_maps = ProductionMapService::new(
        Arc::new(PostgresProductionMapStore::new(pool.clone())),
        Arc::new(CanonicalServiceApparatusResolver::new(
            state.apparatus.clone(),
        )),
    );
    state.gscale = GscaleService::new()
        .with_receipt_store(Arc::new(PostgresGscaleReceiptStore::new(pool.clone())));
    state.inventory_movements =
        InventoryMovementService::new(Arc::new(PostgresInventoryMovementStore::new(pool.clone())));
    state.admin = state
        .admin
        .with_read_port(Arc::new(PostgresAdminCatalogStore::new(pool.clone())));
    state
}

async fn fixture(pool: &PgPool, count: usize) {
    apply_postgres_migrations_through_version(pool, "0121")
        .await
        .unwrap();
    canonical_apparatus_service(pool.clone())
        .bootstrap_factory_defaults()
        .await
        .unwrap();
    apply_foundation_migration(pool).await.unwrap();
    let state = routed_state(pool);
    let admin = session(&state, PrincipalRole::Admin).await;
    let router = build_router(state.clone());
    for (path, body) in [
        (
            "/v1/mobile/admin/production-maps",
            pechat_order_map_json_with_dims(ORDER, "Scan benchmark", "0571", MACHINE, 1, 765.0),
        ),
        (
            "/v1/mobile/admin/raw-material-rules",
            canonical_material_policy_body(
                MACHINE,
                1,
                json!({"mode":"all_required","item_group_ids":["Rulon"]}),
                false,
            ),
        ),
    ] {
        let reply = router
            .clone()
            .oneshot(request_with_body("PUT", path, &admin, &body))
            .await
            .unwrap();
        assert_eq!(reply.status(), StatusCode::OK, "{}", json_body(reply).await);
    }
    let seed_sql = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tools/benchmarks/material_scan_fixture.sql"
    ))
    .unwrap();
    sqlx::raw_sql(&seed_sql).execute(pool).await.unwrap();
    sqlx::query(
        "INSERT INTO mini_raw_material_stock(id,warehouse,item_code,item_name,barcode,qty,width_mm)
        SELECT 'id-'||n,'bench','ROLL-765','Roll','ROLL-'||n,100,765 FROM generate_series(1,399) n",
    )
    .execute(pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO mini_raw_material_assignments(barcode,order_id,apparatus,canonical_apparatus_id,item_code,item_group,payload_json)
        SELECT code,ord,'Bosma',$2,'ROLL-765','Rulon',jsonb_build_object('order_id',ord,'barcode',code,'item_code','ROLL-765',
            'item_name','Roll','item_group','Rulon','assigned_by_role','admin','assigned_by_ref','bench',
            'assigned_by_display_name','bench','assigned_at','2026-01-01T00:00:00Z')
        FROM (SELECT 'ROLL-'||n code,CASE WHEN n <= $1 THEN 'zakaz-test' ELSE 'background' END ord
              FROM generate_series(1,399) n) s")
        .bind(count as i32).bind(MACHINE).execute(pool).await.unwrap();
    sqlx::query("INSERT INTO mini_inventory_placements(asset_kind,asset_ref,physical_location_id)
        SELECT 'raw_material',id,(SELECT id FROM mini_inventory_locations WHERE factory_location_id='bench-state')
        FROM mini_raw_material_stock WHERE item_code='ROLL-765' ON CONFLICT DO NOTHING").execute(pool).await.unwrap();
    sqlx::raw_sql("ANALYZE mini_raw_material_stock; ANALYZE mini_raw_material_assignments; ANALYZE mini_inventory_placements;").execute(pool).await.unwrap();
}

async fn calls(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT COALESCE(sum(calls),0)::bigint FROM pg_stat_statements
        WHERE dbid=(SELECT oid FROM pg_database WHERE datname=current_database()) AND query NOT LIKE '%pg_stat_statements%'")
        .fetch_one(pool).await.unwrap()
}

async fn exercise(pool: &PgPool, count: usize, sample: usize) {
    let state = routed_state(pool);
    state
        .admin
        .upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: "bench-worker".into(),
            role_id: "aparatchi".into(),
            assigned_apparatus: vec![MACHINE.into()],
            assigned_item_groups: vec![],
        })
        .await
        .unwrap();
    let token = session_for(&state, PrincipalRole::Aparatchi, "bench-worker").await;
    let router = build_router(state);
    let codes: Vec<_> = (1..=count).map(|n| format!("ROLL-{n}")).collect();
    let uri = format!(
        "/v1/mobile/admin/raw-material-start-requirements?order_id={ORDER}&apparatus={MACHINE}&material_barcodes={}",
        codes.join(",")
    );
    let start = json!({"order_id":ORDER,"apparatus":MACHINE,"action":"start","material_barcodes":codes,"include_control":true}).to_string();
    for (op, req) in [
        ("warm", request("GET", &uri, &token)),
        ("card", request("GET", &uri, &token)),
        (
            "start",
            request_with_body(
                "POST",
                "/v1/mobile/admin/production-maps/queue-action",
                &token,
                &start,
            ),
        ),
    ] {
        let before = calls(pool).await;
        let now = Instant::now();
        let reply = router.clone().oneshot(req).await.unwrap();
        let status = reply.status();
        let bytes = axum::body::to_bytes(reply.into_body(), 8 << 20)
            .await
            .unwrap();
        let us = now.elapsed().as_micros();
        let queries = calls(pool).await - before;
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(status, StatusCode::OK, "{body}");
        if op == "warm" {
            continue;
        }
        if op == "card" {
            assert_eq!(body["assignments"].as_array().unwrap().len(), count);
            assert_eq!(body["assignments"], body["start_assignments"]);
            assert_eq!(body["scan_satisfied"], true);
            // The full JSON is deterministic and comparable across builds.
            use sha2::{Digest, Sha256};
            println!(
                "CARD_HASH {count} {:x}",
                Sha256::digest(serde_json::to_vec(&body).unwrap())
            );
        } else {
            assert_eq!(body["states"][ORDER], "in_progress", "{body}");
            let held: i64 = sqlx::query_scalar("SELECT count(*) FROM mini_raw_material_stock WHERE status='in_use' AND reserved_order_id=$1")
                .bind(ORDER).fetch_one(pool).await.unwrap();
            assert_eq!(held, count as i64);
        }
        println!("MATERIAL_SCAN {count},{sample},{op},{us},{queries}");
    }
}

#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server with pg_stat_statements preloaded"]
async fn benchmark_material_scan_and_start() {
    let url = std::env::var("MINI_ERP_TEST_ADMIN_DATABASE_URL").unwrap();
    let admin = PgPool::connect(&url).await.unwrap();
    let samples: usize = std::env::var("MATERIAL_SCAN_SAMPLES")
        .ok()
        .map(|s| s.parse().unwrap())
        .unwrap_or(20);
    for count in [1, 8, 15] {
        let template = format!("scan_seed_{:016x}", rand::random::<u64>());
        sqlx::query(&format!("CREATE DATABASE {template}"))
            .execute(&admin)
            .await
            .unwrap();
        let pool = PgPool::connect_with(postgres_test_database_options(&url, &template))
            .await
            .unwrap();
        let seed = tokio::spawn({
            let pool = pool.clone();
            async move { fixture(&pool, count).await }
        })
        .await;
        pool.close().await;
        // CREATE DATABASE TEMPLATE needs exclusive access to this private seed.
        sqlx::query(
            "SELECT pg_terminate_backend(pid, 5000) FROM pg_stat_activity WHERE datname=$1",
        )
        .bind(&template)
        .execute(&admin)
        .await
        .unwrap();
        let mut outcome = seed;
        for sample in 0..samples {
            if outcome.is_err() {
                break;
            }
            let db = format!("scan_run_{:016x}", rand::random::<u64>());
            sqlx::query(&format!("CREATE DATABASE {db} TEMPLATE {template}"))
                .execute(&admin)
                .await
                .unwrap();
            let pool = PgPool::connect_with(postgres_test_database_options(&url, &db))
                .await
                .unwrap();
            outcome = tokio::spawn({
                let pool = pool.clone();
                async move { exercise(&pool, count, sample).await }
            })
            .await;
            pool.close().await;
            sqlx::query(&format!("DROP DATABASE {db} WITH (FORCE)"))
                .execute(&admin)
                .await
                .unwrap();
        }
        sqlx::query(&format!("DROP DATABASE {template} WITH (FORCE)"))
            .execute(&admin)
            .await
            .unwrap();
        outcome.unwrap();
    }
}
