#![cfg(feature = "verification")]

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use mini_rs_erp::app::AppState;
use mini_rs_erp::config::AppConfig;
use mini_rs_erp::core::auth::models::{Principal, PrincipalRole};
use mini_rs_erp::core::qolip::{QolipService, QolipStorePort};
use mini_rs_erp::core::session::manager::SessionManager;
use mini_rs_erp::http::router::build_router;
use std::sync::Arc;
use tower::ServiceExt;

#[path = "qolip_catalog/product_information.rs"]
mod product_information;

async fn verify_http_catalog(pool: &sqlx::PgPool) {
    use mini_rs_erp::db::postgres_qolip::PostgresQolipStore;
    let (mut state, _files) = test_state();
    state.qolip = QolipService::new(Arc::new(PostgresQolipStore::new(pool.clone())));
    let token = session_for(&state, PrincipalRole::Qolipchi, "owner-a").await;
    let denied = session_for(&state, PrincipalRole::Customer, "catalog-customer").await;
    let app = build_router(state);
    let base = "/v1/mobile/qolip/products/page?limit=200";
    let mut path = base.to_owned();
    let mut seen = std::collections::BTreeSet::new();
    let mut first_id = String::new();
    let mut first_cursor = String::new();
    for expected in [200, 200, 3] {
        let response = app
            .clone()
            .oneshot(request("GET", &path, &token))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers()[header::CACHE_CONTROL],
            "private, no-store"
        );
        let body = json_body(response).await;
        let items = body["items"].as_array().unwrap();
        assert_eq!(items.len(), expected);
        for item in items {
            assert_eq!(
                item.as_object().unwrap().len(),
                4,
                "only identity, name, legacy order and cover references"
            );
            assert!(item["name"].is_string());
            assert!(item["order_image_order_id"].is_string());
            assert!(item["cover_image_url"].is_string());
            assert!(item.get("code").is_none());
            assert!(item.get("qolip_code").is_none());
            assert!(seen.insert(item["id"].as_str().unwrap().to_owned()));
        }
        if first_id.is_empty() {
            first_id = items[0]["id"].as_str().unwrap().to_owned();
            assert_eq!(items[0]["name"], items[1]["name"]);
            assert_ne!(items[0]["id"], items[1]["id"]);
            assert_eq!(items[0]["order_image_order_id"], "catalog-order-image");
            assert_eq!(items[1]["order_image_order_id"], "");
            assert_eq!(
                items[0]["cover_image_url"],
                format!("/v1/mobile/qolip/products/cover?id={first_id}&image_id=catalog-image")
            );
            assert_eq!(items[1]["cover_image_url"], "");
            first_cursor = body["next_cursor"].as_str().unwrap().to_owned();
        }
        if let Some(cursor) = body["next_cursor"].as_str() {
            path = format!("{base}&cursor={cursor}");
            assert_eq!(body["has_more"], true);
        } else {
            assert_eq!(body["has_more"], false);
        }
    }
    assert_eq!(seen.len(), 403);
    let detail = format!("/v1/mobile/qolip/products/detail?id={first_id}");
    let response = app
        .clone()
        .oneshot(request("GET", &detail, &token))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["products"].as_array().unwrap().len(), 205);
    assert_eq!(
        body["products"][0]["order_image_order_id"],
        "catalog-order-image"
    );
    assert!(
        body["products"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["code"] == "ITEM-000")
    );

    let response = app
        .clone()
        .oneshot(request(
            "GET",
            "/v1/mobile/qolip/products/page?q=Product%20401",
            &token,
        ))
        .await
        .unwrap();
    assert_eq!(
        json_body(response).await["items"].as_array().unwrap().len(),
        1
    );
    for (path, actor, status) in [
        (base.to_owned(), "invalid", StatusCode::UNAUTHORIZED),
        (base.to_owned(), denied.as_str(), StatusCode::FORBIDDEN),
        (
            format!("{base}&cursor=bad"),
            token.as_str(),
            StatusCode::BAD_REQUEST,
        ),
        (
            format!("{base}&q=different&cursor={first_cursor}"),
            token.as_str(),
            StatusCode::BAD_REQUEST,
        ),
        (
            "/v1/mobile/qolip/products/detail?id=bad".into(),
            token.as_str(),
            StatusCode::BAD_REQUEST,
        ),
        (
            "/v1/mobile/qolip/products/detail?id=qp1.SElEREVO".into(),
            token.as_str(),
            StatusCode::NOT_FOUND,
        ),
    ] {
        assert_eq!(
            app.clone()
                .oneshot(request("GET", &path, actor))
                .await
                .unwrap()
                .status(),
            status,
            "{path}"
        );
    }
    // A local write returns exactly its authoritative catalog changes.
    let mutation = |method: &str, path: &str, body: serde_json::Value| {
        Request::builder()
            .method(method)
            .uri(path)
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    };
    let response = app.clone().oneshot(mutation("POST", "/v1/mobile/qolip/product-molds",
        serde_json::json!({"changes": [{"item_code": "ITEM-002", "remove": ["ITEM-002-MOLD-1"]}]})))
        .await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(
        body["catalog_delta"]["upserts"].as_array().unwrap().len(),
        0
    );
    assert_eq!(
        body["catalog_delta"]["removed_ids"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    let response = app
        .clone()
        .oneshot(mutation(
            "POST",
            "/v1/mobile/qolip/product-molds",
            serde_json::json!({"changes": [{"item_code": "ITEM-002", "warehouse": "Molds A",
            "add": [{"qolip_code": "ITEM-002-MOLD-1", "existing_only": true}]}]}),
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    let rows = body["catalog_delta"]["upserts"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["name"], "Product 002");
    assert_eq!(rows[0]["products"].as_array().unwrap().len(), 1);
    assert_eq!(rows[0]["products"][0]["qolip_code"], "ITEM-002-MOLD-1");

    let response = app
        .clone()
        .oneshot(mutation(
            "DELETE",
            "/v1/mobile/qolip/product-specs",
            serde_json::json!({"qolip_codes": ["ITEM-003-MOLD-1"]}),
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["deleted_count"], 1);
    assert_eq!(
        body["catalog_delta"]["removed_ids"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    sqlx::query("DELETE FROM mini_warehouse_assignments WHERE principal_ref = 'owner-a'")
        .execute(pool)
        .await
        .unwrap();
    let response = app
        .clone()
        .oneshot(request(
            "GET",
            &format!("{base}&cursor={first_cursor}"),
            &token,
        ))
        .await
        .unwrap();
    assert!(
        json_body(response).await["items"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        app.oneshot(request("GET", &detail, &token))
            .await
            .unwrap()
            .status(),
        StatusCode::NOT_FOUND
    );
}

async fn postgres_catalog_fixture() -> (sqlx::PgPool, sqlx::PgPool, String) {
    use mini_rs_erp::db::postgres::apply_postgres_migrations_through_version;
    let url = std::env::var("MINI_ERP_TEST_ADMIN_DATABASE_URL")
        .expect("isolated PostgreSQL test admin URL");
    let database = format!("qolip_catalog_{:032x}", rand::random::<u128>());
    let admin = sqlx::PgPool::connect(&url).await.unwrap();
    sqlx::query(&format!("CREATE DATABASE \"{database}\""))
        .execute(&admin)
        .await
        .unwrap();
    let pool = sqlx::PgPool::connect_with(
        url.parse::<sqlx::postgres::PgConnectOptions>()
            .unwrap()
            .database(&database),
    )
    .await
    .unwrap();
    apply_postgres_migrations_through_version(&pool, "0121")
        .await
        .unwrap();
    for migration in [
        include_str!("../migrations/postgres/0136_qolip_alternative_sets.sql"),
        include_str!("../migrations/postgres/0137_qolip_set_integrity.sql"),
        include_str!("../migrations/postgres/0147_qolip_shared_sets.sql"),
        include_str!("../migrations/postgres/0148_qolip_product_overrides.sql"),
        include_str!("../migrations/postgres/0152_qolip_set_management.sql"),
        include_str!("../migrations/postgres/0165_qolip_reworks.sql"),
        include_str!("../migrations/postgres/0166_qolip_mileage.sql"),
        include_str!("../migrations/postgres/0167_qolip_set_names.sql"),
        include_str!("../migrations/postgres/0173_qolip_paddons.sql"),
        include_str!("../migrations/postgres/0174_qolip_storage_guards.sql"),
        include_str!("../migrations/postgres/0180_qolip_paddon_delete.sql"),
        include_str!("../migrations/postgres/0207_qolip_product_information.sql"),
        include_str!("../migrations/postgres/0215_qolip_archive_paddon_information.sql"),
        include_str!("../migrations/postgres/0216_qolip_paddon_information.sql"),
    ] {
        sqlx::raw_sql(migration).execute(&pool).await.unwrap();
    }
    sqlx::raw_sql(r#"
        INSERT INTO mini_item_groups (name) VALUES ('All Item Groups') ON CONFLICT DO NOTHING;
        INSERT INTO mini_item_groups (name, parent_item_group)
            VALUES ('Tayyor mahsulot', 'All Item Groups') ON CONFLICT DO NOTHING;
        INSERT INTO mini_items (code, name, item_group)
        SELECT 'ITEM-' || lpad(n::text, 3, '0'),
            CASE WHEN n < 2 THEN 'Duplicate name' ELSE 'Product ' || lpad(n::text, 3, '0') END,
            'Tayyor mahsulot' FROM generate_series(0, 401) n;
        INSERT INTO mini_items (code, name, item_group) VALUES ('HIDDEN', 'Hidden product', 'Tayyor mahsulot');
        -- Cover migration 0225 requires the source image to exist.
        INSERT INTO mini_quick_order_images
            (owner_key, image_id, image_name, image_mime, image_size_bytes, body)
        VALUES ('catalog-owner', 'catalog-image', 'catalog.jpg', 'image/jpeg', 3, decode('ffd8ff', 'hex'));
        INSERT INTO mini_production_maps (id, product_code, title, map_json, updated_at) VALUES
            ('catalog-order-image', 'ITEM-000', 'Product image', '{"image_id":"catalog-image"}', now() - interval '1 day'),
            ('catalog-order-no-image', 'ITEM-000', 'Newer order without image', '{}', now()),
            ('hidden-order-image', 'HIDDEN', 'Hidden product image', '{"image_id":"hidden-image"}', now());
        INSERT INTO mini_warehouses (id, name, parent_warehouse) VALUES
            ('owner-a', 'Molds A', ''), ('owner-b', 'Molds B', '');
        INSERT INTO mini_warehouse_assignments
            (warehouse, warehouse_name, assignment_kind, principal_role, principal_ref)
        VALUES ('Molds A', 'Molds A', 'warehouse', 'qolipchi', 'owner-a');
        INSERT INTO mini_qolip_product_specs
            (item_code, item_name, item_group, qolip_code, size, payload_json)
        SELECT item.code, item.name, item.item_group,
            item.code || '-MOLD-' || mold, 40,
            jsonb_build_object('warehouse', 'Molds A', 'qolip_set_id', 'set-' || item.code)
        FROM mini_items item
        CROSS JOIN LATERAL generate_series(1, CASE WHEN item.code = 'ITEM-000' THEN 205 ELSE 1 END) mold
        WHERE item.code <> 'HIDDEN';
        INSERT INTO mini_qolip_product_specs
            (item_code, item_name, item_group, qolip_code, size, payload_json)
        VALUES ('HIDDEN', 'Hidden product', 'Tayyor mahsulot', 'SECRET-MOLD', 40, '{"warehouse":"Molds B"}');
        INSERT INTO mini_qolip_set_products (set_id, item_code, created_by_role, created_by_ref, created_by_name)
            VALUES ('set-ITEM-000', 'ITEM-001', 'admin', 'admin', 'Admin');
        INSERT INTO mini_qolip_locations
            (id, block, warehouse, item_code, item_name, qolip_code, size, quantity, created_by_role, created_by_ref)
        VALUES ('legacy', 'A', 'Molds A', 'LEGACY-ITEM', 'Legacy product', 'LEGACY-MOLD', 40, 1, 'qolipchi', 'owner-a');
        INSERT INTO mini_qolip_checkouts
            (id, location_id, block, warehouse, item_code, item_name, qolip_code, size, quantity,
             issued_to_ref, issued_to_name, issued_by_role, issued_by_ref)
        VALUES ('locked', 'unused', 'A', 'Molds A', 'ITEM-000', 'Duplicate name',
            'ITEM-000-MOLD-1', 40, 1, 'worker', 'Worker', 'qolipchi', 'owner-a');
    "#).execute(&pool).await.unwrap();
    // Both detail and page projections use the shared item-cover resolver.
    // Apply the backfill after inserting the historical order pictures.
    for migration in [
        include_str!("../migrations/postgres/0225_item_cover_images.sql"),
        include_str!("../migrations/postgres/0236_manual_item_cover_images.sql"),
    ] {
        sqlx::raw_sql(migration).execute(&pool).await.unwrap();
    }
    (admin, pool, database)
}

#[tokio::test]
#[ignore = "requires MINI_ERP_TEST_ADMIN_DATABASE_URL; creates an isolated database"]
async fn qolip_catalog_postgres_pages_match_visible_inventory_and_details_are_unbounded() {
    use mini_rs_erp::db::postgres_qolip::PostgresQolipStore;
    let (admin, pool, database) = postgres_catalog_fixture().await;
    let store = PostgresQolipStore::new(pool.clone());
    for allowed in [
        None,
        Some(vec!["Molds A".to_owned()]),
        Some(vec!["Molds B".to_owned()]),
        Some(Vec::new()),
    ] {
        let expected = store
            .products("", 20000, true, allowed.as_deref())
            .await
            .unwrap()
            .into_iter()
            .map(|product| product.code.to_lowercase())
            .collect::<std::collections::BTreeSet<_>>();
        let mut seen = std::collections::BTreeSet::new();
        let mut after = None;
        loop {
            let page = store
                .catalog_page("", 200, after.as_ref(), allowed.as_deref())
                .await
                .unwrap();
            if page.is_empty() {
                break;
            }
            assert!(page.len() <= 200);
            for item in &page {
                assert!(seen.insert(item.code.to_lowercase()));
            }
            let last = page.last().unwrap();
            after = Some(mini_rs_erp::core::qolip::QolipCatalogPosition {
                name: last.name.to_lowercase(),
                code: last.code.to_lowercase(),
            });
        }
        assert_eq!(
            seen, expected,
            "names must cover exactly the existing warehouse-scoped inventory"
        );
    }
    let allowed = vec!["Molds A".to_owned()];
    let detail = store
        .catalog_detail("ITEM-000", Some(&allowed))
        .await
        .unwrap();
    assert_eq!(detail.len(), 205);
    assert!(
        detail
            .iter()
            .any(|mold| mold.qolip_code == "ITEM-000-MOLD-1" && mold.is_in_use)
    );
    assert_eq!(
        store
            .catalog_detail("ITEM-001", Some(&allowed))
            .await
            .unwrap()
            .len(),
        206
    );
    assert!(
        store
            .catalog_detail("HIDDEN", Some(&allowed))
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        store
            .catalog_detail("LEGACY-ITEM", Some(&allowed))
            .await
            .unwrap()
            .len(),
        1
    );
    let search = store
        .catalog_page("Product 401", 201, None, Some(&allowed))
        .await
        .unwrap();
    assert_eq!(search.len(), 1);
    assert_eq!(search[0].code, "ITEM-401");
    product_information::verify(&pool).await;
    product_information::verify_archive_paddons(&pool).await;
    product_information::verify_paddons(&pool).await;
    sqlx::query("UPDATE mini_qolip_checkouts SET status = 'returned' WHERE id = 'locked'")
        .execute(&pool)
        .await
        .unwrap();
    assert!(
        store
            .catalog_detail("ITEM-000", Some(&allowed))
            .await
            .unwrap()
            .iter()
            .all(|mold| !mold.is_in_use)
    );
    verify_http_catalog(&pool).await;
    verify_archive_availability(&pool).await;
    pool.close().await;
    sqlx::query(&format!("DROP DATABASE \"{database}\" WITH (FORCE)"))
        .execute(&admin)
        .await
        .unwrap();
    admin.close().await;
}

#[tokio::test]
#[ignore = "requires MINI_ERP_TEST_ADMIN_DATABASE_URL; creates an isolated database"]
async fn shared_mold_checkout_reports_compatible_names_and_hold_sources() {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    use mini_rs_erp::db::postgres::canonical_apparatus_service;
    use mini_rs_erp::db::postgres_qolip::PostgresQolipStore;

    let (admin, pool, database) = postgres_catalog_fixture().await;
    canonical_apparatus_service(pool.clone())
        .bootstrap_factory_defaults()
        .await
        .unwrap();
    for migration in [
        include_str!("../migrations/postgres/0156_production_live_invalidation.sql"),
        include_str!("../migrations/postgres/0162_stage_order_controls.sql"),
    ] {
        sqlx::raw_sql(migration).execute(&pool).await.unwrap();
    }
    sqlx::raw_sql(r#"
        INSERT INTO mini_warehouses (id, name, parent_warehouse)
        VALUES ('catalog-block-a', 'A', 'Molds A');
        INSERT INTO mini_qolip_set_products
            (set_id, item_code, created_by_role, created_by_ref, created_by_name)
        VALUES ('set-ITEM-000', 'ITEM-002', 'admin', 'admin', 'Admin');
        INSERT INTO mini_order_run_sessions
            (session_id, apparatus, canonical_apparatus_id, order_id, status, payload_json)
        VALUES ('catalog-qolip-run', 'apparatus:default:bosma_8', 'apparatus:default:bosma_8',
            'catalog-order-image', 'active',
            '{"qolip_lock_owner":true,"qolip_codes":["ITEM-000-MOLD-1","ITEM-000-MOLD-2"]}');
    "#)
    .execute(&pool)
    .await
    .unwrap();

    {
        let (mut state, _files) = test_state();
        state.qolip = QolipService::new(Arc::new(PostgresQolipStore::new(pool.clone())));
        let token = session_for(&state, PrincipalRole::Qolipchi, "owner-a").await;
        let app = build_router(state);

        for item in ["ITEM-000", "ITEM-002"] {
            let id = URL_SAFE_NO_PAD.encode(item);
            let uri = format!("/v1/mobile/qolip/products/detail?id=qp1.{id}");
            let response = app.clone().oneshot(request("GET", &uri, &token)).await.unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let body = json_body(response).await;
            let molds = body["products"].as_array().unwrap();
            for (code, source) in [
                ("ITEM-000-MOLD-1", "checkout"),
                ("ITEM-000-MOLD-2", "apparatus"),
            ] {
                let mold = molds.iter().find(|mold| mold["qolip_code"] == code).unwrap();
                assert_eq!(mold["is_in_use"], true);
                assert_eq!(mold["unavailable_reason"], "qolip_in_use");
                assert_eq!(mold["in_use_source"], source);
            }
        }

        let preview = |code: &str| {
            app.clone().oneshot(request(
                "GET",
                &format!("/v1/mobile/qolip/checkouts/return-preview?qolip_code={code}"),
                &token,
            ))
        };
        let expected_name: String = sqlx::query_scalar(
            "SELECT name FROM mini_apparatus WHERE id = 'apparatus:default:bosma_8'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        for (code, checkout_id) in [("item-000-mold-1", Some("locked")), ("ITEM-000-MOLD-2", None)] {
            let response = preview(code).await.unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let body = json_body(response).await;
            assert_eq!(body["checkout"]["id"].as_str(), checkout_id);
            assert_eq!(body["apparatus_names"], serde_json::json!([expected_name]));
            assert_eq!(body["can_return"], false);
        }
        assert_eq!(preview("SECRET-MOLD").await.unwrap().status(), StatusCode::FORBIDDEN);
        let live = json_body(app.clone().oneshot(request("GET", "/v1/mobile/qolip/checkouts", &token)).await.unwrap()).await;
        let debt = &live["checkouts"][0];
        assert_eq!(debt["mold"]["usage"][0]["product"], "Product image");
        assert_eq!(debt["mold"]["usage"][0]["apparatus"], expected_name);
        sqlx::query("UPDATE mini_order_run_sessions SET status = 'completed' WHERE session_id = 'catalog-qolip-run'")
            .execute(&pool)
            .await
            .unwrap();
        let response = preview("ITEM-000-MOLD-1").await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = json_body(response).await;
        assert_eq!(body["checkout"]["id"], "locked");
        assert_eq!(body["checkout"]["status"], "open");
        assert_eq!(body["apparatus_names"], serde_json::json!([]));
        assert_eq!(body["can_return"], true);

        let response = app.clone()
            .oneshot(request("GET", "/v1/mobile/qolip/checkouts?all_open=true", &token))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = json_body(response).await;
        assert_eq!(body["checkouts"].as_array().unwrap().len(), 1);
        let debt = &body["checkouts"][0];
        assert_eq!(debt["id"], "locked");
        assert_eq!(debt["item_name"], "Duplicate name");
        assert_eq!(debt["mold"]["set_id"], "set-ITEM-000");
        assert_eq!(debt["mold"]["set_size"], 205);
        assert_eq!(
            debt["compatible_product_names"],
            serde_json::json!(["Duplicate name", "Product 002"])
        );
        let mut req = request("POST", "/v1/mobile/qolip/checkouts/return", &token);
        *req.body_mut() = Body::from(serde_json::json!({
            "checkout_id": "locked", "row_letter": "A", "column_number": 2
        }).to_string());
        let response = app.oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK, "{}", json_body(response).await);
        let restored = sqlx::query_as::<_, (String, String, i32)>(
            "SELECT item_code, qolip_code, quantity FROM mini_qolip_locations WHERE qolip_code='ITEM-000-MOLD-1'"
        ).fetch_one(&pool).await.unwrap();
        assert_eq!(restored, ("ITEM-000".into(), "ITEM-000-MOLD-1".into(), 1));
    }
    pool.close().await;
    sqlx::query(&format!("DROP DATABASE \"{database}\" WITH (FORCE)"))
        .execute(&admin)
        .await
        .unwrap();
    admin.close().await;
}

async fn verify_archive_availability(pool: &sqlx::PgPool) {
    use mini_rs_erp::db::postgres_qolip::PostgresQolipStore;
    use serde_json::json;
    sqlx::raw_sql(r#"
        INSERT INTO mini_warehouse_assignments
            (warehouse, warehouse_name, assignment_kind, principal_role, principal_ref)
        VALUES ('Molds A', 'Molds A', 'warehouse', 'qolipchi', 'owner-a');
        INSERT INTO mini_items (code, name, item_group)
        SELECT 'ARCH-ITEM-' || n, 'Archive test ' || n, 'Tayyor mahsulot'
        FROM generate_series(1, 6) n;
        INSERT INTO mini_qolip_product_specs
            (item_code, item_name, item_group, qolip_code, size, payload_json)
        SELECT 'ARCH-ITEM-' || n, 'Archive test ' || n, 'Tayyor mahsulot',
            'ARCH-MOLD-' || n, 40,
            jsonb_build_object('warehouse', 'Molds A', 'qolip_set_id', 'archive-set-' || n)
        FROM generate_series(1, 6) n;
        INSERT INTO mini_qolip_locations
            (id, block, warehouse, item_code, item_name, qolip_code, size, quantity,
             row_letter, column_number, created_by_role, created_by_ref)
        SELECT 'archive-test-location-' || n, 'A', 'Molds A', 'ARCH-ITEM-' || n,
            'Archive test ' || n, 'ARCH-MOLD-' || n, 40, 1, 'A', n, 'qolipchi', 'owner-a'
        FROM generate_series(5, 6) n;
        UPDATE mini_qolip_locations SET inventory_transfer_id = 'archive-test-transit'
        WHERE id = 'archive-test-location-5';
        INSERT INTO mini_qolip_paddons
            (code, warehouse, created_by_role, created_by_ref, created_by_name, archived_at)
        VALUES ('QP-00011', 'Molds A', 'qolipchi', 'owner-a', 'Test', now()),
               ('QP-00012', 'Molds A', 'qolipchi', 'owner-a', 'Test', NULL);
        INSERT INTO mini_qolip_paddon_members
            (id, paddon_code, qolip_code, added_by_ref, added_by_name)
        VALUES ('archived-member', 'QP-00011', 'ARCH-MOLD-2', 'owner-a', 'Test'),
               ('packed-member', 'QP-00012', 'ARCH-MOLD-3', 'owner-a', 'Test');
        INSERT INTO mini_qolip_reworks
            (id, qolip_code, qolip_set_id, warehouse, item_code, item_name, color,
             size, sent_at, created_by_role, created_by_ref)
        VALUES ('archive-test-rework', 'ARCH-MOLD-4', 'archive-set-4', 'Molds A', 'ARCH-ITEM-4',
            'Archive test 4', '', 40, now(), 'qolipchi', 'owner-a');
    "#).execute(pool).await.unwrap();

    let (mut state, _files) = test_state();
    state.qolip = QolipService::new(Arc::new(PostgresQolipStore::new(pool.clone())));
    let token = session_for(&state, PrincipalRole::Qolipchi, "owner-a").await;
    let app = build_router(state);
    let placement = "/v1/mobile/qolip/products?placement_warehouse=Molds%20A&q=ARCH-MOLD";
    let read = |path: &str| app.clone().oneshot(request("GET", path, &token));
    let archive = |body: serde_json::Value| {
        app.clone().oneshot(Request::post("/v1/mobile/qolip/archive/action")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string())).unwrap())
    };
    let before = json_body(read(placement).await.unwrap()).await;
    assert_eq!(before["placement_filtered"], true);
    let products = before["products"].as_array().unwrap();
    assert_eq!(products.len(), 1);
    assert_eq!(products[0]["qolip_code"], "ARCH-MOLD-1");
    let revision = before["storage_revision"].as_str().unwrap();
    let watch = tokio::spawn(read(&format!("/v1/mobile/qolip/storage/revision?after={revision}")));
    let response = archive(json!({
        "action": "archive", "request_id": "archive-test", "qolip_codes": ["ARCH-MOLD-1"]
    })).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let archived = json_body(response).await;
    let entry_id = archived["entries"][0]["id"].as_str().unwrap();
    let watched = tokio::time::timeout(std::time::Duration::from_secs(2), watch)
        .await.unwrap().unwrap().unwrap();
    assert_ne!(json_body(watched).await["storage_revision"], revision);
    assert_eq!(json_body(read(placement).await.unwrap()).await["products"], json!([]));

    for (number, reason) in [
        (1, "qolip_archived"), (2, "qolip_archived"), (3, "qolip_in_paddon"),
        (4, "qolip_in_rework"), (5, "qolip_in_transfer"),
    ] {
        let response = read(&format!("/v1/mobile/qolip/scan?qr=ARCH-MOLD-{number}"))
            .await.unwrap();
        assert_eq!(response.status(), StatusCode::CONFLICT);
        assert_eq!(json_body(response).await["error"], reason);
        let composition = json_body(read(&format!(
            "/v1/mobile/qolip/shared-sets?item_code=ARCH-ITEM-{number}"
        )).await.unwrap()).await;
        assert_eq!(composition["products"][0]["unavailable_reason"], reason);
    }
    let attach_picker = json_body(read("/v1/mobile/qolip/products?q=ARCH-ITEM-1").await.unwrap()).await;
    assert_eq!(attach_picker["products"][0]["code"], "ARCH-ITEM-1");
    assert_eq!(attach_picker["products"][0]["has_qolip_spec"], false);
    let sets = json_body(read("/v1/mobile/qolip/sets").await.unwrap()).await;
    assert_eq!(sets["ok"], true, "{sets}");
    assert!(sets["sets"].as_array().unwrap().iter().any(|set|
        set["set_id"] == "archive-set-1" && set["unavailable_reason"] == "qolip_archived"
    ));

    let response = archive(json!({
        "action": "restore", "request_id": "restore-test", "entry_ids": [entry_id]
    })).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let restored = json_body(read(placement).await.unwrap()).await;
    assert_eq!(restored["products"].as_array().unwrap().len(), 1);
    assert_eq!(restored["products"][0]["qolip_code"], "ARCH-MOLD-1");
}

fn test_state() -> (AppState, tempfile::TempDir) {
    let files = tempfile::tempdir().unwrap();
    let mut config = AppConfig::from_env().unwrap();
    config.session_store_path = files.path().join("sessions.json");
    config.profile_store_path = files.path().join("profiles.json");
    config.push_token_store_path = files.path().join("push.json");
    let mut state = AppState::verification(config);
    state.sessions = SessionManager::memory(Some(3600));
    (state, files)
}

async fn session_for(state: &AppState, role: PrincipalRole, reference: &str) -> String {
    state
        .sessions
        .create(Principal {
            role,
            display_name: "Catalog reader".into(),
            legal_name: "Catalog reader".into(),
            ref_: reference.into(),
            phone: String::new(),
            avatar_url: String::new(),
        })
        .await
        .unwrap()
}

fn request(method: &str, path: &str, token: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(path)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap()
}

async fn json_body(response: axum::response::Response) -> serde_json::Value {
    serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap()
}

#[tokio::test]
#[ignore = "requires isolated MINI_ERP_TEST_ADMIN_DATABASE_URL"]
async fn recipe_changes_only_selected_product_preserving_stock_and_existing_loans() {
    use mini_rs_erp::db::postgres_qolip::PostgresQolipStore;
    use serde_json::json;
    let (admin, pool, database) = postgres_catalog_fixture().await;
    let (mut state, _files) = test_state();
    state.qolip = QolipService::new(Arc::new(PostgresQolipStore::new(pool.clone())));
    let token = session_for(&state, PrincipalRole::Qolipchi, "owner-a").await;
    let denied = session_for(&state, PrincipalRole::Customer, "catalog-customer").await;
    let app = build_router(state);
    let get_set = |id: &str| {
        app.clone().oneshot(request(
            "GET",
            &format!("/v1/mobile/qolip/shared-sets?identifier={id}"),
            &token,
        ))
    };
    let save = |body: serde_json::Value, user: &str| {
        let mut req = request("PUT", "/v1/mobile/qolip/shared-sets", user);
        *req.body_mut() = Body::from(body.to_string());
        app.clone().oneshot(req)
    };
    let before = sqlx::query_scalar::<_, serde_json::Value>(
        "SELECT to_jsonb(c) FROM mini_qolip_checkouts c WHERE id='locked'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let locked = json_body(get_set("set-ITEM-000").await.unwrap()).await;
    assert!(
        locked["set"]["members"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["qolip_code"] == "ITEM-000-MOLD-1" && m["mold"]["source"] == "checkout"),
        "{locked}"
    );
    let mut input = json!({"set_id":"set-ITEM-000", "item_code":"ITEM-003",
        "fingerprint":locked["set"]["fingerprint"],"previous":{}, "colors":{"ITEM-000-MOLD-1":"#FF0000"}});
    assert!(
        !save(input.clone(), &token)
            .await
            .unwrap()
            .status()
            .is_success()
    );
    sqlx::query("INSERT INTO mini_qolip_product_specs (item_code,item_name,item_group,qolip_code,size,payload_json) SELECT item_code,item_name,item_group,'SECOND',size,payload_json FROM mini_qolip_product_specs WHERE qolip_code='ITEM-002-MOLD-1'").execute(&pool).await.unwrap();
    let set = json_body(get_set("set-ITEM-002").await.unwrap()).await;
    input["set_id"] = json!("set-ITEM-002");
    input["fingerprint"] = set["set"]["fingerprint"].clone();
    assert!(
        !save(input.clone(), &token)
            .await
            .unwrap()
            .status()
            .is_success()
    );
    input["colors"] = json!({"SECOND":"#FF0000"});
    assert_eq!(
        save(input.clone(), &denied).await.unwrap().status(),
        StatusCode::FORBIDDEN
    );
    let result = save(input.clone(), &token).await.unwrap();
    let status = result.status();
    let saved = json_body(result).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["products"].as_array().unwrap().len(), 1);
    assert_eq!(saved["products"][0]["color"], "#FF0000");
    assert_eq!(saved["products"][0]["qolip_code"], "SECOND");
    assert_eq!(
        save(input, &token).await.unwrap().status(),
        StatusCode::CONFLICT
    );
    let db = PostgresQolipStore::new(pool.clone());
    let origin = db.linked_product_specs("ITEM-002").await.unwrap();
    assert_eq!(origin.len(), 2);
    assert!(origin.iter().all(|m| m.color.is_empty()));
    let target = db.linked_product_specs("ITEM-003").await.unwrap();
    assert!(
        target
            .iter()
            .any(|m| m.qolip_code == "SECOND" && m.color == "#FF0000")
    );
    assert!(!target.iter().any(|m| m.qolip_code == "ITEM-002-MOLD-1"));
    let required = QolipService::new(Arc::new(PostgresQolipStore::new(pool.clone())))
        .required_qolips_for_order("ITEM-003", "Product 003")
        .await
        .unwrap();
    assert!(
        required
            .iter()
            .any(|m| m.qolip_code == "SECOND" && m.color == "#FF0000")
    );
    assert!(!required.iter().any(|m| m.qolip_code == "ITEM-002-MOLD-1"));
    let found = json_body(
        app.clone()
            .oneshot(request(
                "GET",
                "/v1/mobile/qolip/products/page?q=set-ITEM-002",
                &token,
            ))
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(found["items"].as_array().unwrap().len(), 2);
    let mut other = json!({"set_id":"set-ITEM-002", "item_code":"ITEM-004",
        "fingerprint":set["set"]["fingerprint"],"previous":{}, "colors":{"SECOND":"#0000FF"}});
    assert_eq!(
        save(other.clone(), &token).await.unwrap().status(),
        StatusCode::OK
    );
    let service = QolipService::new(Arc::new(PostgresQolipStore::new(pool.clone())));
    let layout =
        ["ITEM-003", "ITEM-004"].map(|code| mini_rs_erp::core::order_layout::OrderProduct {
            id: code.to_owned(),
            item_code: code.to_owned(),
            product: code.to_owned(),
            frame_product_size_mm: 40.0,
            frame_count: 1,
        });
    assert!(
        service
            .required_qolips_for_layout(&layout, "", "")
            .await
            .is_err()
    );
    other["previous"] = other["colors"].clone();
    other["colors"] = json!({"SECOND":"#FF0000"});
    assert_eq!(save(other, &token).await.unwrap().status(), StatusCode::OK);
    let shared = service
        .required_qolips_for_layout(&layout, "", "")
        .await
        .unwrap();
    assert_eq!(shared.len(), 1);
    assert_eq!(shared[0].qolip_code, "SECOND");
    let after = sqlx::query_scalar::<_, serde_json::Value>(
        "SELECT to_jsonb(c) FROM mini_qolip_checkouts c WHERE id='locked'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(before, after);
    drop(app);
    drop(db);
    pool.close().await;
    sqlx::query(&format!("DROP DATABASE \"{database}\" WITH (FORCE)"))
        .execute(&admin)
        .await
        .unwrap();
    admin.close().await;
}
