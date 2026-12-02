use super::*;
use crate::db::postgres::{
    apply_foundation_migration, canonical_apparatus_service, postgres_test_database_options,
};
use crate::db::postgres_production_map::material_link_requests::MaterialLinkStore;
use serde_json::{Value, json};
use sqlx::PgPool;

#[tokio::test]
#[ignore = "requires MINI_ERP_TEST_ADMIN_DATABASE_URL for a disposable PostgreSQL server"]
async fn mixed_roll_journal_postgres() {
    let url = std::env::var("MINI_ERP_TEST_ADMIN_DATABASE_URL").unwrap();
    let admin = PgPool::connect(&url).await.unwrap();
    let db = format!("mixed_roll_test_{:016x}", rand::random::<u64>());
    sqlx::query(&format!("CREATE DATABASE {db}"))
        .execute(&admin)
        .await
        .unwrap();
    let pool = PgPool::connect_with(postgres_test_database_options(&url, &db))
        .await
        .unwrap();
    let result = tokio::spawn(exercise(pool.clone())).await;
    pool.close().await;
    sqlx::query(&format!("DROP DATABASE {db} WITH (FORCE)"))
        .execute(&admin)
        .await
        .unwrap();
    result.unwrap();
}

async fn exercise(pool: PgPool) {
    crate::db::postgres::apply_postgres_migrations_through_version(&pool, "0121")
        .await
        .unwrap();
    canonical_apparatus_service(pool.clone())
        .bootstrap_factory_defaults()
        .await
        .unwrap();
    apply_foundation_migration(&pool).await.unwrap();
    sqlx::raw_sql(include_str!(
        "../../../tools/benchmarks/scanned_roll_plan_fixture.sql"
    ))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::raw_sql("UPDATE mini_orders SET calculation_json=jsonb_set(calculation_json,'{layers}',
        '[{\"material\":\"PET\",\"micron\":\"12\",\"alternatives\":[{\"material\":\"PET\",\"micron\":18},{\"material\":\"OPP\",\"micron\":12}]}]') WHERE id='bench-change';
        UPDATE mini_orders SET calculation_json=jsonb_set(calculation_json,'{layers}',(calculation_json->'layers') ||
           '[{\"material\":\"OPP\",\"micron\":\"20\"}]'::jsonb) WHERE id='bench-change';
        UPDATE mini_production_maps SET map_json=map_json || '{\"width_mm\":1000}' WHERE id='bench-change';
        UPDATE mini_raw_material_stock SET micron=12 WHERE id='bench-opp';
        INSERT INTO mini_raw_material_stock(id,warehouse,item_code,item_name,barcode,qty,micron)
          VALUES ('bench-pet18','bench','PET','PET','roll-pet18',20,18);
        UPDATE mini_raw_material_stock SET reserved_order_id='bench-change',status='in_use',width_mm=1000 WHERE id LIKE 'bench-%';
        INSERT INTO mini_raw_material_assignments(barcode,order_id,apparatus,canonical_apparatus_id,item_code,item_group)
          SELECT barcode,'bench-change','Bosma','apparatus:default:bosma_7',item_code,'roll' FROM mini_raw_material_stock WHERE id LIKE 'bench-%';
        INSERT INTO mini_queue_states(apparatus,canonical_apparatus_id,order_id,state)
          VALUES ('Bosma','apparatus:default:bosma_7','bench-change','in_progress');
        INSERT INTO mini_order_run_sessions(session_id,apparatus,canonical_apparatus_id,order_id,stage_node_id,status,worker_ref,worker_role)
          VALUES ('run','Bosma','apparatus:default:bosma_7','bench-change','print','active','worker','aparatchi');")
        .execute(&pool).await.unwrap();
    let mut state = test_state();
    state.material_link_requests = Some(MaterialLinkStore::new(pool.clone()));
    state
        .admin
        .upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: "worker".into(),
            role_id: "aparatchi".into(),
            assigned_apparatus: vec!["apparatus:default:bosma_7".into()],
            assigned_item_groups: vec![],
        })
        .await
        .unwrap();
    state
        .admin
        .upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: "laminator".into(),
            role_id: "aparatchi".into(),
            assigned_apparatus: vec!["apparatus:default:asset-007".into()],
            assigned_item_groups: vec![],
        })
        .await
        .unwrap();
    let laminator = session_for(&state, PrincipalRole::Aparatchi, "laminator").await;
    let worker = session_for(&state, PrincipalRole::Aparatchi, "worker").await;
    let admin = session(&state, PrincipalRole::Admin).await;
    let router = build_router(state);
    let endpoint = "/v1/mobile/layer-roll-readings?apparatus=apparatus:default:bosma_7&order_id=bench-change&stage_node_id=print";
    let send = |token: &str, url: &str, mark: Option<Value>| {
        let router = router.clone();
        let method = if mark.is_some() { "POST" } else { "GET" };
        let req = request_with_body(
            method,
            url,
            token,
            &mark.map(|v| v.to_string()).unwrap_or_default(),
        );
        async move {
            let res = router.oneshot(req).await.unwrap();
            (res.status(), json_body(res).await)
        }
    };
    let mark = |rev, meters, barcode: Option<&str>| {
        json!({"session_id":"run","layer":1,
        "expected_revision":rev,"counter_mm":meters*1000i64,"barcode":barcode})
    };
    let open = mark(0, 100, Some("roll-pet"));
    let switch = mark(1, 6100, Some("roll-opp"));
    let finish = mark(2, 10100, None);
    let (status, j) = send(&worker, endpoint, None).await;
    assert_eq!(status, StatusCode::OK, "{j}");
    assert_eq!(j["can_mount"], true);
    assert_eq!(j["rolls"].as_array().unwrap().len(), 3);
    assert_eq!(
        send(&admin, endpoint, Some(open.clone())).await.0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        send(
            &worker,
            &endpoint.replace("bosma_7", "bosma_9"),
            Some(open.clone())
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    let mut wrong = open.clone();
    wrong["layer"] = json!(2);
    assert!(!send(&worker, endpoint, Some(wrong)).await.0.is_success());
    assert_eq!(send(&worker, endpoint, Some(open)).await.0, StatusCode::OK);
    let (a, b) = tokio::join!(
        send(&worker, endpoint, Some(switch.clone())),
        send(&worker, endpoint, Some(switch))
    );
    for (status, j) in [a, b] {
        assert_eq!(status, StatusCode::OK, "{j}");
        assert_eq!(j["readings"].as_array().unwrap().len(), 2);
        assert!(j["mix_estimate"].is_null()); // second roll is still open
        assert!(j["readings"][1]["estimated_kg"].is_null());
    }
    let stale = mark(1, 6100, Some("roll-pet18"));
    assert_eq!(
        send(&worker, endpoint, Some(stale)).await.0,
        StatusCode::CONFLICT
    );
    assert!(
        !send(&worker, endpoint, Some(mark(2, 6099, None)))
            .await
            .0
            .is_success()
    );
    let complete = "UPDATE mini_order_run_sessions SET status='completed' WHERE session_id='run'";
    let err = sqlx::query(complete).execute(&pool).await.unwrap_err();
    assert_eq!(
        err.as_database_error().unwrap().constraint(),
        Some("mini_layer_roll_counter_open")
    );
    let (status, j) = send(&worker, endpoint, Some(finish)).await;
    assert_eq!(status, StatusCode::OK, "{j}");
    assert_eq!(j["readings"][0]["material"], "PET");
    assert_eq!(j["readings"][0]["used_mm"], 6_000_000);
    assert_eq!(j["readings"][1]["material"], "OPP");
    assert_eq!(j["readings"][1]["used_mm"], 4_000_000);
    near(&j["readings"][0]["estimated_kg"], 100.8);
    near(&j["readings"][1]["estimated_kg"], 43.44);
    near(&j["mix_estimate"]["kg_per_1000_m"], 35.024);
    // The machine was reset after the last roll was closed. A new mount may start at zero.
    for m in [mark(3, 0, Some("roll-pet18")), mark(4, 0, None)] {
        assert_eq!(send(&worker, endpoint, Some(m)).await.0, StatusCode::OK);
    }
    sqlx::query(complete).execute(&pool).await.unwrap();
    let (status, j) = send(&admin, &format!("{endpoint}&history=true"), None).await;
    assert_eq!(status, StatusCode::OK, "{j}");
    assert_eq!(j["readings"].as_array().unwrap().len(), 5);
    assert_eq!(j["readings"][3]["micron"], 18);
    assert_eq!(j["readings"][3]["used_mm"], 0);
    assert_eq!(j["can_mount"], false);
    assert!(
        !send(&worker, endpoint, Some(mark(5, 10500, Some("roll-pet"))))
            .await
            .0
            .is_success()
    );
    sqlx::raw_sql("INSERT INTO mini_order_run_sessions(session_id,apparatus,canonical_apparatus_id,order_id,stage_node_id,status,worker_ref,worker_role)
        VALUES ('run2','Bosma','apparatus:default:bosma_7','bench-change','print','active','worker','aparatchi')")
        .execute(&pool).await.unwrap();
    let mut checkpoint = mark(2, 9000, Some("roll-pet18"));
    checkpoint["checkpoint"] = json!(true);
    for mut m in [
        mark(0, 0, Some("roll-pet")),
        mark(1, 6000, Some("roll-pet18")),
        checkpoint.clone(),
        checkpoint,
        mark(3, 10000, None),
    ] {
        m["session_id"] = json!("run2");
        let (status, j) = send(&worker, endpoint, Some(m.clone())).await;
        assert_eq!(status, StatusCode::OK, "{j}");
        if m["checkpoint"] == true {
            assert_eq!(
                j["readings"].as_array().unwrap().last().unwrap()["barcode"],
                "roll-pet18"
            );
            near(&j["mix_estimate"]["kg_per_1000_m"], 40.2);
        }
    }
    let (_, j) = send(&worker, endpoint, None).await;
    let used = j["readings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["session_id"] == "run2")
        .filter_map(|r| Some((r["micron"].as_i64()?, r["used_mm"].as_i64()?)))
        .collect::<Vec<_>>();
    assert_eq!(
        used,
        vec![(12, 6_000_000), (18, 3_000_000), (18, 1_000_000)]
    );
    let (_, other) = send(&worker, &endpoint.replace("=print", "=other"), None).await;
    assert_eq!(other["readings"], json!([]));
    assert!(other["mix_estimate"].is_null());
    near(&j["mix_estimate"]["kg_per_1000_m"], 40.76);
    near(&j["mix_estimate"]["net_order_m"], 100_000.0 / 40.76);
    near(&j["mix_estimate"]["production_order_m"], 3000.0);

    // The laminated input is 9,800 good meters, independent of the 10,000 raw meters consumed.
    sqlx::raw_sql("INSERT INTO mini_progress_batches(batch_id,session_id,apparatus,canonical_apparatus_id,order_id,
        action,status,produced_qty,uom,finished_goods_meter,qr_payload,label_item_code,label_item_name)
        VALUES ('mixed-wip','run2','Bosma','apparatus:default:bosma_7','bench-change','complete','completed',9800,'m',9800,'mixed-wip','film','Film');
        INSERT INTO mini_queue_states(apparatus,canonical_apparatus_id,order_id,state)
        VALUES ('Laminatsiya','apparatus:default:asset-007','bench-change','in_progress');
        INSERT INTO mini_order_run_sessions(session_id,apparatus,canonical_apparatus_id,order_id,stage_node_id,status,worker_ref,worker_role,payload_json)
        VALUES ('lam','Laminatsiya','apparatus:default:asset-007','bench-change','lam','active','laminator','aparatchi',
            '{\"input_progress_batch_id\":\"mixed-wip\",\"input_wip_source_kind\":\"progress_batch\"}');")
        .execute(&pool).await.unwrap();
    let lam_url = endpoint
        .replace("bosma_7", "asset-007")
        .replace("=print", "=lam");
    let (status, j) = send(&laminator, &lam_url, None).await;
    assert_eq!(status, StatusCode::OK, "{j}");
    let batch = &j["mix_estimate"]["input_roll"];
    near(&batch["meters"], 9800.0);
    near(&batch["layers_kg"][0], 197.568);
    near(&batch["layers_kg"][1], 177.38);
    near(&batch["adhesive_kg"], 24.5);
    near(&batch["total_kg"], 399.448);
    assert_eq!(j["readings"], json!([])); // upstream private journal is not returned

    // An unrelated stock/catalog edit must not change completed film usage.
    sqlx::query("UPDATE mini_raw_material_stock SET width_mm=500 WHERE id='bench-pet'")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO mini_calculate_materials(id,lower_name,payload_json) VALUES ('builtin-pet','pet',
        '{\"id\":\"builtin-pet\",\"name\":\"PET\",\"density_g_cm3\":1.7,\"variants\":[]}') ON CONFLICT (id) DO UPDATE SET payload_json=excluded.payload_json")
        .execute(&pool).await.unwrap();
    let (_, j) = send(&worker, endpoint, None).await;
    near(&j["readings"][0]["estimated_kg"], 100.8);
    near(&j["mix_estimate"]["kg_per_1000_m"], 40.76);
    let revision: i64 = sqlx::query_scalar(
        "SELECT calculation_revision::bigint FROM mini_orders WHERE id='bench-change'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(revision, 0);
}

fn near(value: &Value, expected: f64) {
    assert!(
        (value.as_f64().unwrap_or(f64::NAN) - expected).abs() < 1e-7,
        "{value} != {expected}"
    );
}
