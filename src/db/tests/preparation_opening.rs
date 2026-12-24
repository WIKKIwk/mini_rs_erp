use crate::core::auth::models::{Principal, PrincipalRole};
use crate::db::postgres_preparation::{PostgresPreparationStore, opening_wip::OpeningRoll};
use serde_json::json;
use sqlx::postgres::PgConnectOptions;

#[tokio::test]
#[ignore = "requires an isolated MINI_ERP_TEST_ADMIN_DATABASE_URL"]
async fn preparation_opening_rolls_stock_history_limits_and_concurrency() {
    let url = std::env::var("MINI_ERP_TEST_ADMIN_DATABASE_URL").unwrap();
    let admin = sqlx::PgPool::connect(&url).await.unwrap();
    let db = format!("test_opening_{:016x}", rand::random::<u64>());
    sqlx::query(&format!("CREATE DATABASE {db}"))
        .execute(&admin)
        .await
        .unwrap();
    let pool = sqlx::PgPool::connect_with(url.parse::<PgConnectOptions>().unwrap().database(&db))
        .await
        .unwrap();
    let result = tokio::spawn(check_opening(pool.clone())).await;
    pool.close().await;
    sqlx::query(&format!("DROP DATABASE {db} WITH (FORCE)"))
        .execute(&admin)
        .await
        .unwrap();
    result.unwrap();
}

async fn check_opening(pool: sqlx::PgPool) {
    crate::db::postgres::apply_postgres_migrations_through(&pool, 121)
        .await
        .unwrap();
    super::seed_standard_canonical_apparatus(&pool).await;
    crate::db::postgres::apply_foundation_migration(&pool)
        .await
        .unwrap();
    sqlx::raw_sql("INSERT INTO mini_system_users(id,role,name,phone) VALUES
            ('wm1','tayyorlov_masteri','Master','901234567'),('wm2','tayyorlov_masteri','Other','901234568');
            INSERT INTO mini_production_sections(name,masters,materials,editor) VALUES ('wm1/cpp',jsonb_build_array('wm1'),jsonb_build_object('cpp','CPP'),'fixture'),
            ('wm2/cpp',jsonb_build_array('wm2'),jsonb_build_object('cpp','CPP'),'fixture');
            INSERT INTO mini_warehouses(id,name) VALUES ('rolls','Rolls');
            INSERT INTO mini_warehouse_assignments(assignment_kind,warehouse,warehouse_name,principal_role,principal_ref)
                VALUES ('warehouse','Rolls','Rolls','tayyorlov_masteri','wm1'),('warehouse','Rolls','Rolls','tayyorlov_masteri','wm2');
            INSERT INTO mini_item_groups(name,parent_item_group,is_group) VALUES('Rulon','All Item Groups',true) ON CONFLICT DO NOTHING;
            INSERT INTO mini_items(code,name,uom,item_group) VALUES ('cpp','CPP','kg','Rulon');")
            .execute(&pool).await.unwrap();
    for (id, status) in [
        ("zakaz-1", "released"),
        ("zakaz-2", "closed"),
        ("zakaz-3", "cancelled"),
    ] {
        sqlx::query("INSERT INTO mini_production_maps(id,product_code,title,code,map_json,lifecycle_status,production_completed_at,closed_at)
                VALUES($1,'P',$1,$1,$2,$3,CASE WHEN $3='closed' THEN now() END,CASE WHEN $3='closed' THEN now() END)")
                .bind(id).bind(json!({"id":id,"code":id,"title":id,"order_kg":500,"width_mm":600,"base_length":if id=="zakaz-2" {24500} else {12000},"nodes":[],"edges":[]})).bind(status).execute(&pool).await.unwrap();
        sqlx::query(
            "INSERT INTO mini_orders(id,code,order_number,product_name) VALUES($1,$1,$1,'P')",
        )
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query("INSERT INTO mini_order_products(id,order_id,product_name,layers_json) VALUES($1,$1,'P',$2)")
                .bind(id).bind(json!([{"material_id":"cpp","micron":if id=="zakaz-2" {50} else {20}}])).execute(&pool).await.unwrap();
    }
    let store = PostgresPreparationStore::new(pool.clone());
    let a = Principal {
        role: PrincipalRole::TayyorlovMasteri,
        ref_: "wm1".into(),
        display_name: "Master".into(),
        legal_name: String::new(),
        phone: String::new(),
        avatar_url: String::new(),
    };
    let b = Principal {
        ref_: "wm2".into(),
        ..a.clone()
    };
    let input = |id, n, m: f64| -> OpeningRoll {
        serde_json::from_value(json!({"request_id":format!("opening-{n}"),"order_id":format!("zakaz-{id}"),"material_id":"cpp","micron":if id==2 {50} else {20},"width_mm":600,"metres":m,"kg":30,"warehouse":"Rolls"})).unwrap()
    };
    assert_eq!(
        store.opening_page("wm1").await.unwrap()["orders"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(store.receive_opening(&a, input(3, 1, 1.)).await.is_err());
    assert!(
        store
            .receive_opening(&a, input(1, 1, 18001.))
            .await
            .is_err()
    );
    let visible = || store.order_list_catalog("wm1", "", true, None, true, true);
    let original = visible().await.unwrap().candidates.remove(0);
    assert_eq!(original.progress.remaining[&20], 12000.);
    let marks = std::collections::BTreeMap::from([(original.map.id.clone(), original.cut_key())]);
    store
        .change_cut_mark("wm1", "mark-old-01", None, &marks, false)
        .await
        .unwrap();
    assert!(!visible().await.unwrap().candidates[0].allowed);
    let baseline = store.opening_page("wm1").await.unwrap();
    let cursor = baseline["cursor"].as_str().unwrap();
    assert_eq!(baseline["type"], "snapshot");
    assert_eq!(
        store.opening_frame("wm1", Some(cursor)).await.unwrap()["type"],
        "unchanged"
    );
    let other = store.opening_frame("wm2", Some(cursor)).await.unwrap();
    assert_eq!(other["type"], "snapshot");
    assert_ne!(other["cursor"], baseline["cursor"]);
    let first = store.receive_opening(&a, input(1, 1, 3000.)).await.unwrap();
    assert_eq!(
        store.receive_opening(&a, input(1, 1, 3000.)).await.unwrap(),
        first
    );
    assert!(store.receive_opening(&a, input(1, 1, 2000.)).await.is_err());
    let qr = first["barcode"].as_str().unwrap();
    let delta = store.opening_frame("wm1", Some(cursor)).await.unwrap();
    assert_eq!(delta["type"], "delta");
    assert_eq!(delta["base_cursor"], cursor);
    assert_eq!(delta["orders"]["upserts"].as_array().unwrap().len(), 1);
    assert_eq!(
        delta["orders"]["upserts"][0]["remaining_m"].as_f64(),
        Some(9000.)
    );
    assert_eq!(delta["rolls"]["upserts"][0]["barcode"], qr);
    let shared = store
        .opening_frame("wm2", other["cursor"].as_str())
        .await
        .unwrap();
    assert_eq!(
        shared["orders"]["upserts"][0]["remaining_m"].as_f64(),
        Some(9000.)
    );
    assert!(shared.get("rolls").is_none());
    let mut rolled_back = pool.begin().await.unwrap();
    sqlx::query("UPDATE mini_production_sections SET archived=true WHERE masters ? 'wm1'")
        .execute(&mut *rolled_back)
        .await
        .unwrap();
    rolled_back.rollback().await.unwrap();
    assert_eq!(
        store
            .opening_frame("wm1", delta["cursor"].as_str())
            .await
            .unwrap()["type"],
        "unchanged"
    );
    assert!(store.opening_label("wm1", qr).await.is_ok());
    assert!(store.cancel_opening(&b, qr).await.is_err());
    assert!(store.opening_label("wm2", qr).await.is_err());
    assert_eq!(
        store.opening_page("wm1").await.unwrap()["rolls"][0]["can_cancel"],
        true
    );
    assert_eq!(store.opening_page("wm2").await.unwrap()["rolls"], json!([]));
    let partial = visible().await.unwrap().candidates.remove(0);
    assert!(partial.allowed);
    assert_eq!(partial.progress.remaining[&20], 9000.);
    store.receive_opening(&a, input(1, 2, 4000.)).await.unwrap();
    store.receive_opening(&a, input(1, 3, 2000.)).await.unwrap();
    let (left, right) = tokio::join!(
        store.receive_opening(&a, input(1, 4, 3000.)),
        store.receive_opening(&b, input(1, 5, 3000.))
    );
    assert_ne!(left.is_ok(), right.is_ok(), "{left:?} {right:?}");
    assert!(!visible().await.unwrap().candidates[0].allowed);
    assert!(
        !store
            .order_list_catalog("wm2", "", true, None, true, true)
            .await
            .unwrap()
            .candidates[0]
            .allowed
    );
    assert!(store.receive_opening(&a, input(1, 9, 1.)).await.is_err());
    // Reconnect after several commits. Retire the filled order, keep the closed one.
    let replay = store.opening_frame("wm1", Some(cursor)).await.unwrap();
    assert_eq!(replay["type"], "delta");
    assert_eq!(replay["orders"]["upserts"], json!([]));
    assert_eq!(replay["orders"]["ids"].as_array().unwrap().len(), 1);
    assert_eq!(
        store.opening_frame("wm1", Some("expired")).await.unwrap()["type"],
        "snapshot"
    );
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT count(DISTINCT barcode) FROM mini_raw_material_stock WHERE status='available'"
        )
        .fetch_one(&pool)
        .await
        .unwrap(),
        4
    );
    store.cancel_opening(&a, qr).await.unwrap();
    assert!(store.opening_label("wm1", qr).await.is_err());
    assert!(store.receive_opening(&a, input(1, 1, 3000.)).await.is_err());
    let row = visible().await.unwrap().candidates.remove(0);
    assert!(row.allowed);
    assert_eq!(row.progress.remaining[&20], 3000.);
    let page = store.opening_page("wm1").await.unwrap();
    let closed = |p: &serde_json::Value| {
        p["orders"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["order_id"] == "zakaz-2")
            .cloned()
    };
    assert_eq!(closed(&page).unwrap()["roll_limit_m"].as_f64(), Some(6000.));
    assert!(
        store
            .receive_opening(&a, input(2, 11, 6000.000001))
            .await
            .is_err()
    );
    let mut first_closed = None;
    for n in 11..15 {
        let receipt = store.receive_opening(&a, input(2, n, 6000.)).await.unwrap();
        first_closed.get_or_insert(receipt);
    }
    assert_eq!(
        closed(&store.opening_page("wm1").await.unwrap()).unwrap()["remaining_m"].as_f64(),
        Some(500.)
    );
    let last_roll = |expected: f64| {
        let mut request = json!(input(2, 15, 6000.));
        request["expected_remaining_m"] = json!(expected);
        serde_json::from_value::<OpeningRoll>(request).unwrap()
    };
    assert!(store.receive_opening(&a, last_roll(6500.)).await.is_err());
    let old = store.receive_opening(&a, last_roll(500.)).await.unwrap();
    assert_eq!(
        store.receive_opening(&a, last_roll(500.)).await.unwrap(),
        old
    );
    assert!(store.receive_opening(&a, input(2, 16, 1.)).await.is_err());
    let page = store.opening_page("wm1").await.unwrap();
    assert!(closed(&page).is_none());
    let last = page["rolls"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["barcode"] == old["barcode"])
        .unwrap();
    assert_eq!(last["metres"].as_f64(), Some(6000.));
    assert_eq!(last["astatka_m"].as_f64(), Some(5500.));
    let stock: (f64,f64) = sqlx::query_as("SELECT length_m::float8,(payload_json#>>'{astatka,metres}')::float8 FROM mini_raw_material_stock WHERE barcode=$1")
        .bind(old["barcode"].as_str().unwrap()).fetch_one(&pool).await.unwrap();
    assert_eq!(stock, (6000., 5500.));
    assert_eq!(
        sqlx::query_scalar::<_, String>(
            "SELECT lifecycle_status FROM mini_production_maps WHERE id='zakaz-2'"
        )
        .fetch_one(&pool)
        .await
        .unwrap(),
        "closed"
    );
    let journal = store
        .production_journal_order("wm1", "zakaz-2", 0, 10)
        .await
        .unwrap();
    let journal = journal.unwrap();
    assert_eq!(journal["batches"][0]["batch_code"], "Opening WIP");
    assert_eq!(
        journal["order"]["total_length_m"]
            .as_str()
            .unwrap()
            .parse::<f64>()
            .unwrap(),
        24500.
    );
    store
        .cancel_opening(&a, first_closed.unwrap()["barcode"].as_str().unwrap())
        .await
        .unwrap();
    assert_eq!(
        closed(&store.opening_page("wm1").await.unwrap()).unwrap()["remaining_m"].as_f64(),
        Some(6000.)
    );
    let before_limit = store.opening_page("wm1").await.unwrap();
    sqlx::query("INSERT INTO mini_preparation_apparatus_settings(owner_ref,settings_json) VALUES ('wm1',$1)")
        .bind(json!({"roll_limits":[{"micron":50,"max_metres":4500}]})).execute(&pool).await.unwrap();
    let limits = store
        .opening_frame("wm1", before_limit["cursor"].as_str())
        .await
        .unwrap();
    assert_eq!(limits["type"], "delta");
    assert!(limits.get("rolls").is_none());
    assert!(
        limits["orders"]["upserts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["roll_limit_m"].as_f64() == Some(4500.))
    );
    assert_eq!(
        closed(&store.opening_page("wm1").await.unwrap()).unwrap()["roll_limit_m"].as_f64(),
        Some(4500.)
    );
    assert!(
        store
            .receive_opening(&a, input(2, 17, 4501.))
            .await
            .is_err()
    );
    sqlx::query("UPDATE mini_raw_material_stock SET status='in_use',reserved_order_id='zakaz-2' WHERE barcode=$1")
            .bind(old["barcode"].as_str().unwrap()).execute(&pool).await.unwrap();
    assert!(
        store
            .cancel_opening(&a, old["barcode"].as_str().unwrap())
            .await
            .is_err()
    );
    let before_revoke = store.opening_page("wm1").await.unwrap();
    sqlx::query("UPDATE mini_production_sections SET archived=true WHERE masters ? 'wm1'")
        .execute(&pool)
        .await
        .unwrap();
    assert!(
        store
            .opening_label("wm1", old["barcode"].as_str().unwrap())
            .await
            .is_err()
    );
    assert!(store.receive_opening(&a, input(1, 10, 1.)).await.is_err());
    let removed = store
        .opening_frame("wm1", before_revoke["cursor"].as_str())
        .await
        .unwrap();
    assert_eq!(removed["orders"]["ids"], json!([]));
    assert_eq!(removed["rolls"]["ids"], json!([]));
    assert_eq!(store.opening_page("wm1").await.unwrap()["rolls"], json!([]));
}
