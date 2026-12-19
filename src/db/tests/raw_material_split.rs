//! Store-native transaction, exact numeric, concurrency and immutability oracles.
use crate::core::{
    auth::models::{Principal, PrincipalRole},
    inventory_movements::InventoryActor,
    preparation::PreparationError,
    raw_material_split::*,
};
use crate::db::{
    postgres::apply_foundation_migration,
    postgres_preparation::{PostgresPreparationStore, paddons::PaddonQuery},
    postgres_raw_material_split::PostgresRawMaterialSplitStore,
};
use serde_json::{Value, json};
use sqlx::{PgPool, postgres::PgConnectOptions};

fn input(barcode: &str, key: &str) -> SplitCreate {
    SplitCreate {
        detach: false,
        guided_apparatus_id: None,
        request_id: key.into(),
        issue_id: None,
        source_barcode: barcode.into(),
        expected_kg: "100".into(),
        expected_revision: "1.000000".into(),
        expected_width_mm: "1000".into(),
        expected_micron: "20".into(),
        waste_kg: "2".into(),
        outputs: vec![
            SplitOutput {
                diameter_mm: None,
                order_id: None,
                kg: "39".into(),
                width_mm: "400".into(),
                gross_kg: Some("40".into()),
                bobina_kg: Some("1".into()),
                length_m: Some("1000".into()),
            },
            SplitOutput {
                diameter_mm: None,
                order_id: None,
                kg: "59".into(),
                width_mm: "600".into(),
                gross_kg: Some("60".into()),
                bobina_kg: Some("1".into()),
                length_m: Some("1500".into()),
            },
        ],
    }
}
async fn seed(pool: &PgPool, barcode: &str, warehouse: &str, code: &str) {
    sqlx::query("INSERT INTO mini_raw_material_stock(id,warehouse,item_code,item_name,barcode,qty,width_mm,micron,updated_at)
        VALUES($1,$2,$3,'Test film 1000/20',$1,100,1000,20,to_timestamp(1))").bind(barcode).bind(warehouse).bind(code).execute(pool).await.unwrap();
}
#[tokio::test]
async fn raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage() {
    // Explicitly supplied disposable database only; never fall back to a live DSN.
    let url = std::env::var("MINI_ERP_TEST_ADMIN_DATABASE_URL")
        .expect("isolated test PostgreSQL URL required");
    let admin = PgPool::connect(&url).await.unwrap();
    let db = format!("mini_rs_erp_test_raw_split_{:016x}", rand::random::<u64>());
    sqlx::query(&format!(
        "CREATE DATABASE {db} ENCODING 'UTF8' TEMPLATE template0"
    ))
    .execute(&admin)
    .await
    .unwrap();
    let pool = PgPool::connect_with(url.parse::<PgConnectOptions>().unwrap().database(&db))
        .await
        .unwrap();
    apply_foundation_migration(&pool).await.unwrap();
    sqlx::raw_sql("INSERT INTO mini_system_users(id,role,name,phone) VALUES
        ('split-1','homashyo_rezkachi','Cutter','901234591'),('split-2','homashyo_rezkachi','Other','901234592');
        INSERT INTO mini_warehouses(id,name) VALUES ('split-w','Raw W'),('split-other','Other W');
        INSERT INTO mini_warehouse_assignments(assignment_kind,warehouse,warehouse_name,principal_role,principal_ref)
            VALUES ('warehouse','Raw W','Raw W','homashyo_rezkachi','split-1');
        INSERT INTO mini_items(code,name,uom,item_group) VALUES('FILM','Test film','kg','All Item Groups'),('FAIL','Test film','kg','All Item Groups');")
        .execute(&pool).await.unwrap();
    let actor = Principal {
        role: PrincipalRole::HomashyoRezkachi,
        ref_: "split-1".into(),
        display_name: "Cutter".into(),
        legal_name: String::new(),
        phone: String::new(),
        avatar_url: String::new(),
    };
    let store = PostgresRawMaterialSplitStore::new(pool.clone());
    seed(&pool, "parent", "Raw W", "FILM").await;
    let mut no_waste = input("parent", "split-zero-waste");
    no_waste.waste_kg = "0".into();
    no_waste.outputs[0].kg = "41".into();
    no_waste.outputs[0].gross_kg = Some("42".into());
    assert!(matches!(
        store.split(&actor, no_waste).await,
        Err(SplitError::Invalid("Atxot 0 dan katta bo‘lishi kerak"))
    ));
    assert_eq!(
        store.source("split-1", "parent").await.unwrap()["kg"],
        "100"
    );
    assert_eq!(
        store.snapshot("split-1").await.unwrap()["history"],
        json!([])
    );
    let mut invalid = input("parent", "split-bad-balance");
    for widths in [["350", "650"], ["500", "600"], ["355", "354.999999"]] {
        let mut bad_widths = input("parent", "split-bad-widths");
        bad_widths.outputs[0].width_mm = widths[0].into();
        bad_widths.outputs[1].width_mm = widths[1].into();
        assert!(matches!(
            store.split(&actor, bad_widths).await,
            Err(SplitError::Invalid(_))
        ));
    }
    assert_eq!(
        store.source("split-1", "parent").await.unwrap()["kg"],
        "100"
    );
    assert_eq!(
        store.snapshot("split-1").await.unwrap()["history"],
        json!([])
    );
    invalid.outputs[0].kg = "39.000001".into();
    assert!(matches!(
        store.split(&actor, invalid).await,
        Err(SplitError::Invalid(_))
    ));
    let mut stale = input("parent", "split-stale-kg");
    stale.expected_kg = "99".into();
    stale.outputs[0].kg = "38".into();
    stale.outputs[0].gross_kg = Some("39".into());
    assert!(matches!(
        store.split(&actor, stale).await,
        Err(SplitError::Conflict(_))
    ));
    let other = Principal {
        ref_: "split-2".into(),
        ..actor.clone()
    };
    assert!(matches!(
        store
            .split(&other, input("parent", "split-wrong-owner"))
            .await,
        Err(SplitError::Forbidden)
    ));
    let legacy = Principal {
        role: PrincipalRole::Aparatchi,
        ..actor.clone()
    };
    assert!(matches!(
        store
            .split(&legacy, input("parent", "split-wrong-role"))
            .await,
        Err(SplitError::Forbidden)
    ));
    assert_eq!(
        store.snapshot("split-2").await.unwrap()["warehouses"],
        json!([])
    );
    // Audit reports are exact, scoped, immutable and never act as stock saves.
    let mut issue = SplitIssueCreate {
        command: input("parent", "split-issue-001"),
        note: " Tarozi qayta tekshirilsin ".into(),
    };
    issue.command.waste_kg = "1".into();
    for forbidden in [&other, &legacy] {
        assert!(matches!(
            store.report_issue(forbidden, issue.clone()).await,
            Err(SplitError::Forbidden)
        ));
    }
    let mut stale_issue = issue.clone();
    stale_issue.command.expected_revision = "0".into();
    assert!(matches!(
        store.report_issue(&actor, stale_issue).await,
        Err(SplitError::Conflict(_))
    ));
    let (a, b) = tokio::join!(
        store.report_issue(&actor, issue.clone()),
        store.report_issue(&actor, issue.clone())
    );
    let report = a.unwrap();
    assert_eq!(report, b.unwrap());
    assert_eq!(report["request_id"], "split-issue-001");
    assert_eq!(report["difference_kg"], "1.000000");
    assert_eq!(report["output_kg"], "98.000000");
    assert_eq!(report["actor_ref"], "split-1");
    assert_eq!(report["actor_name"], "Cutter");
    assert_eq!(report["note"], "Tarozi qayta tekshirilsin");
    let timestamp_matches: bool = sqlx::query_scalar("SELECT created_at=($1::jsonb->>'created_at')::timestamptz FROM mini_raw_material_split_issues WHERE id=$1::jsonb->>'id'")
        .bind(&report).fetch_one(&pool).await.unwrap();
    assert!(timestamp_matches);
    let unchanged: (i64, i64, i64, i64, String) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM mini_raw_material_split_issues),
        (SELECT count(*) FROM mini_raw_material_splits),
        (SELECT count(*) FROM mini_raw_material_events),
        (SELECT count(*) FROM mini_raw_material_stock),
        (SELECT trim_scale(qty)::text FROM mini_raw_material_stock WHERE id='parent')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(unchanged, (1, 0, 0, 1, "100".into()));
    assert_eq!(
        store.snapshot("split-1").await.unwrap()["issues"],
        json!([report.clone()])
    );
    assert_eq!(
        store.snapshot("split-2").await.unwrap()["issues"],
        json!([])
    );
    assert!(
        store
            .saved(&actor, report["id"].as_str().unwrap())
            .await
            .is_err()
    ); // Cannot print an issue.
    let mut changed_issue = issue.clone();
    changed_issue.note = "Different".into();
    assert!(matches!(
        store.report_issue(&actor, changed_issue).await,
        Err(SplitError::Conflict(_))
    ));
    for sql in [
        "UPDATE mini_raw_material_split_issues SET note='Changed'",
        "DELETE FROM mini_raw_material_split_issues",
    ] {
        assert!(sqlx::query(sql).execute(&pool).await.is_err());
    }
    for (waste, kind, difference) in [
        ("0", "zero_waste", json!("2.000000")),
        ("bad", "invalid_waste", Value::Null),
        ("2.000001", "excess_weight", json!("-0.000001")),
    ] {
        let mut variant = issue.clone();
        variant.command.request_id = format!("split-issue-{kind}");
        variant.command.waste_kg = waste.into();
        let saved = store.report_issue(&actor, variant).await.unwrap();
        assert_eq!(saved["kind"], kind);
        assert_eq!(saved["difference_kg"], difference);
        assert_eq!(saved["entered_waste_kg"], waste);
        assert_eq!(
            store.source("split-1", "parent").await.unwrap()["kg"],
            "100"
        );
    }
    let request = input("parent", "split-001");
    let (a, b) = tokio::join!(
        store.split(&actor, request.clone()),
        store.split(&actor, request.clone())
    );
    let result = a.unwrap();
    assert_eq!(result, b.unwrap());
    // A corrected, valid stock operation remains independent of the audit.
    assert_eq!(store.report_issue(&actor, issue).await.unwrap(), report);
    assert_eq!(result["output_kg"], "98.000000");
    assert_eq!(result["waste_kg"], "2.000000");
    assert_eq!(result["outputs"][0]["kg"], "39.000000");
    assert_eq!(result["outputs"][1]["kg"], "59.000000");
    assert_eq!(result["outputs"][0]["gross_kg"], "40.000000");
    assert_eq!(result["outputs"][0]["bobina_kg"], "1.000000");
    assert_eq!(result["outputs"][0]["item_name"], "Test film 400/20");
    assert_eq!(result["outputs"][1]["item_name"], "Test film 600/20");
    let weights: (String,String,String,String) = sqlx::query_as(
        "SELECT trim_scale(o.kg)::text,trim_scale(o.gross_kg)::text,trim_scale(o.bobina_kg)::text,s.item_name
        FROM mini_raw_material_split_outputs o JOIN mini_raw_material_stock s ON s.id=o.stock_id WHERE o.stock_id=$1")
        .bind(result["outputs"][0]["stock_id"].as_str()).fetch_one(&pool).await.unwrap();
    assert_eq!(
        weights,
        (
            "39".into(),
            "40".into(),
            "1".into(),
            "Test film 400/20".into()
        )
    );
    let parent: (String, String) = sqlx::query_as(
        "SELECT trim_scale(qty)::text,status FROM mini_raw_material_stock WHERE id='parent'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(parent, ("0".into(), "consumed".into()));
    let total: String =
        sqlx::query_scalar("SELECT trim_scale(sum(qty))::text FROM mini_raw_material_stock")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(total, "98");
    let events:(i64,String)=sqlx::query_as("SELECT count(*),trim_scale(sum(qty_delta))::text FROM mini_raw_material_events WHERE source_type='raw_material_split'")
        .fetch_one(&pool).await.unwrap();
    assert_eq!(events, (3, "-2".into()));
    let id = result["id"].as_str().unwrap();
    for _ in 0..3 {
        assert_eq!(store.saved(&actor, id).await.unwrap(), result);
    }
    assert!(store.saved(&other, id).await.is_err());
    assert!(store.source("split-1", "parent").await.is_err());
    assert!(
        store
            .split(&actor, input("parent", "split-again-new-key"))
            .await
            .is_err()
    );
    let mut changed = request.clone();
    changed.outputs[0].width_mm = "399".into();
    assert!(matches!(
        store.split(&actor, changed).await,
        Err(SplitError::Conflict(_))
    ));
    assert!(
        sqlx::query(
            "UPDATE mini_raw_material_stock SET qty=100,status='available' WHERE id='parent'"
        )
        .execute(&pool)
        .await
        .is_err()
    );
    assert!(
        sqlx::query("DELETE FROM mini_raw_material_splits WHERE id=$1")
            .bind(id)
            .execute(&pool)
            .await
            .is_err()
    );
    assert!(
        sqlx::query("UPDATE mini_raw_material_split_outputs SET kg=40 WHERE split_id=$1")
            .bind(id)
            .execute(&pool)
            .await
            .is_err()
    );

    // A saved child is a real usable shared-stock roll, and can be split again.
    let barcode = result["outputs"][0]["barcode"].as_str().unwrap();
    let child = store.source("split-1", barcode).await.unwrap();
    assert_eq!(child["kg"], "39");
    let mut next = input(barcode, "split-child-001");
    next.expected_revision = child["revision"].as_str().unwrap().into();
    next.expected_kg = "39".into();
    next.expected_width_mm = "400".into();
    next.waste_kg = "1".into();
    next.outputs = vec![SplitOutput {
        diameter_mm: None,
        order_id: None,
        kg: "38".into(),
        width_mm: "355".into(),
        gross_kg: Some("39".into()),
        bobina_kg: Some("1".into()),
        length_m: Some("950".into()),
    }];
    store.split(&actor, next).await.unwrap();
    assert_eq!(store.saved(&actor, id).await.unwrap(), result); // historical 39, not current zero

    // Different devices with different keys can consume a parent only once.
    seed(&pool, "race", "Raw W", "FILM").await;
    let (a, b) = tokio::join!(
        store.split(&actor, input("race", "split-race-1")),
        store.split(&actor, input("race", "split-race-2"))
    );
    assert_eq!(a.is_ok() as u8 + b.is_ok() as u8, 1);
    seed(&pool, "metadata", "Raw W", "FILM").await;
    sqlx::query("UPDATE mini_raw_material_stock SET item_name='Changed',updated_at=now() WHERE id='metadata'")
        .execute(&pool).await.unwrap();
    assert!(matches!(
        store
            .split(&actor, input("metadata", "split-stale-metadata"))
            .await,
        Err(SplitError::Conflict(_))
    ));

    seed(&pool, "reserved", "Raw W", "FILM").await;
    sqlx::query("UPDATE mini_raw_material_stock SET status='reserved',reserved_order_id='order-test' WHERE id='reserved'")
        .execute(&pool).await.unwrap();
    assert!(
        store
            .split(&actor, input("reserved", "split-reserved"))
            .await
            .is_err()
    );
    seed(&pool, "transit", "Raw W", "FILM").await;
    sqlx::query("UPDATE mini_raw_material_stock SET payload_json=$1 WHERE id='transit'")
        .bind(json!({"inventory_transfer_id":"transfer-1"}))
        .execute(&pool)
        .await
        .unwrap();
    assert!(
        store
            .split(&actor, input("transit", "split-transit"))
            .await
            .is_err()
    );
    seed(&pool, "outside", "Other W", "FILM").await;
    assert!(
        store
            .split(&actor, input("outside", "split-other-w"))
            .await
            .is_err()
    );
    seed(&pool, "rollback", "Raw W", "FAIL").await;
    sqlx::query("ALTER TABLE mini_raw_material_stock ADD CONSTRAINT test_split_failure CHECK (NOT (item_code='FAIL' AND barcode LIKE '30%'))")
        .execute(&pool).await.unwrap();
    assert!(
        store
            .split(&actor, input("rollback", "split-rollback"))
            .await
            .is_err()
    );
    let rolled_back:Value=sqlx::query_scalar("SELECT jsonb_build_object('kg',trim_scale(qty)::text,'status',status) FROM mini_raw_material_stock WHERE id='rollback'")
        .fetch_one(&pool).await.unwrap();
    assert_eq!(rolled_back, json!({"kg":"100","status":"available"}));
    let failed_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM mini_raw_material_splits WHERE request_id='split-rollback'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(failed_count, 0);
    // Completing a saved issue creates only measured stock and keeps the
    // discrepancy separate from measured waste (including zero/excess cases).
    for (barcode, waste, expected_difference) in [
        ("issue-shortage", "2", "3.250000"),
        ("issue-zero", "0", "5.250000"),
        ("issue-excess", "6", "-0.750000"),
    ] {
        seed(&pool, barcode, "Raw W", "FILM").await;
        sqlx::query("UPDATE mini_raw_material_stock SET qty=68.25 WHERE id=$1")
            .bind(barcode)
            .execute(&pool)
            .await
            .unwrap();
        let mut reported_command = input(barcode, &format!("report-{barcode}"));
        reported_command.expected_kg = "68.25".into();
        reported_command.waste_kg = waste.into();
        reported_command.outputs[0].kg = "59".into();
        reported_command.outputs[0].gross_kg = Some("60".into());
        reported_command.outputs[1].kg = "4".into();
        reported_command.outputs[1].gross_kg = Some("5".into());
        assert!(store.split(&actor, reported_command.clone()).await.is_err());
        let report = store
            .report_issue(
                &actor,
                SplitIssueCreate {
                    command: reported_command.clone(),
                    note: "Sababi qayd etildi".into(),
                },
            )
            .await
            .unwrap();
        let mut completion = reported_command;
        completion.request_id = format!("complete-{barcode}");
        completion.issue_id = Some(report["id"].as_str().unwrap().into());
        assert!(matches!(
            store.split(&other, completion.clone()).await,
            Err(SplitError::Forbidden)
        ));
        let mut forged = completion.clone();
        forged.issue_id = Some("raw-issue:missing".into());
        assert!(matches!(
            store.split(&actor, forged).await,
            Err(SplitError::Forbidden)
        ));
        let mut changed = completion.clone();
        changed.outputs[0].kg = "58".into();
        changed.outputs[0].gross_kg = Some("59".into());
        assert!(matches!(
            store.split(&actor, changed).await,
            Err(SplitError::Conflict(_))
        ));
        let (a, b) = tokio::join!(
            store.split(&actor, completion.clone()),
            store.split(&actor, completion.clone())
        );
        let saved = a.unwrap();
        assert_eq!(saved, b.unwrap());
        assert_eq!(saved["source_kg"], "68.250000");
        assert_eq!(saved["output_kg"], "63.000000");
        assert_eq!(saved["difference_kg"], expected_difference);
        assert_eq!(
            saved["waste_kg"],
            decimal_text(quantity(waste, true).unwrap())
        );
        assert_eq!(saved["issue_note"], "Sababi qayd etildi");
        assert_eq!(saved["issue_id"], report["id"]);
        assert_eq!(
            store
                .saved(&actor, saved["id"].as_str().unwrap())
                .await
                .unwrap(),
            saved
        );
        assert_eq!(saved["outputs"][0]["kg"], "59.000000");
        assert_eq!(saved["outputs"][1]["kg"], "4.000000");
        let stock: (String, String) = sqlx::query_as(
            "SELECT trim_scale(qty)::text,status FROM mini_raw_material_stock WHERE id=$1",
        )
        .bind(barcode)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(stock, ("0".into(), "consumed".into()));
        let persisted: (String, String, String, i64) = sqlx::query_as(
            "SELECT output_kg::text,waste_kg::text,difference_kg::text,
            (SELECT count(*) FROM mini_raw_material_events WHERE source_id=s.id)
            FROM mini_raw_material_splits s WHERE issue_id=$1",
        )
        .bind(report["id"].as_str().unwrap())
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            persisted,
            (
                "63.000000".into(),
                decimal_text(quantity(waste, true).unwrap()),
                expected_difference.into(),
                3
            )
        );
        completion.request_id.push_str("-again");
        assert!(store.split(&actor, completion).await.is_err());
    }
    preparation_receipt_assignment_survives_split(&pool, &actor, &store).await;
    verify_packed_roll_split(&pool, &actor, &other, &store).await;
    verify_cutting_order_journal(&pool, &actor, &store).await;
    verify_guided_rezka(&pool, &actor, &store).await;
    pool.close().await;
    sqlx::query(&format!("DROP DATABASE {db} WITH (FORCE)"))
        .execute(&admin)
        .await
        .unwrap();
    admin.close().await;
}

async fn verify_guided_rezka(
    pool: &PgPool,
    actor: &Principal,
    store: &PostgresRawMaterialSplitStore,
) {
    use crate::core::{
        apparatus_standard::ApparatusId,
        inventory_movements::{InventoryAssetQuery, InventoryMovementStorePort, InventoryStockUse},
        production_map::{ProductionMapError, ProductionMapStorePort, RawMaterialAssignment},
    };
    use crate::db::postgres_inventory_movements::PostgresInventoryMovementStore;
    use crate::db::postgres_production_map::PostgresProductionMapStore;
    use crate::core::raw_material_split::guided::RezkaSetup;
    use crate::db::postgres_raw_material_split::guided_roll;
    use crate::db::postgres_preparation::workers::WorkerApparatus;

    let prep = PostgresPreparationStore::new(pool.clone());
    let order_widths = [("zakaz-600", 600), ("zakaz-700", 700), ("zakaz-400", 400), ("zakaz-800", 800)];
    let order_ids: Vec<_> = order_widths.iter().map(|(id, _)| (*id).to_owned()).collect();
    let orders: Vec<_> = order_widths.iter().map(|(id, width)| {
        json!({"order_id":id,"code":id,"title":id,"lanes":1,"width_mm":width,
            "metres":if *id == "zakaz-700" {450} else {600}})
    }).collect();
    let plan = json!({"material_id":"CUT-FILM","material_name":"Cut film","warehouse":"Raw W",
        "parent_metres":600,"width_mm":2500,"micron":20,"extra_width_mm":0,"preparation_formula":{},
        "orders":orders,"variants":[{"order_id":"zakaz-700","lanes":1,"width_mm":700,"metres_per_lane":150}]});
    let setup = json!({"worker_required":true,"rezka_apparatus_enabled":true,"rezka_setup":{
        "large":{"apparatus_id":"large","max_width_mm":2500},
        "small":{"apparatus_id":"small","max_width_mm":1600}
    }});
    sqlx::query("INSERT INTO mini_preparation_apparatus_settings(owner_ref,settings_json) VALUES('cut-master',$1)")
        .bind(&setup).execute(pool).await.unwrap();
    sqlx::raw_sql("INSERT INTO mini_workers(id,name,level,preparation_only)
        VALUES ('cut-small','Small cutter','Master',true);
        INSERT INTO mini_preparation_worker_credentials(worker_id,phone,credential_hash)
        VALUES ('cut-small','901234595','test');
        INSERT INTO mini_preparation_team_memberships(team_id,worker_id,level,started_by,apparatus)
        SELECT id,'cut-small','Master','cut-master','small' FROM mini_preparation_teams WHERE master_ref='cut-master';")
        .execute(pool).await.unwrap();

    let job: i64 = sqlx::query_scalar("INSERT INTO mini_preparation_cutting_jobs
        (team_id,submitted_by,request_id,request_json,plan)
        SELECT id,'cut-master','guided-legacy','{}',$1 FROM mini_preparation_teams WHERE master_ref='cut-master' RETURNING id")
        .bind(&plan).fetch_one(pool).await.unwrap();
    let worker = Principal { role: PrincipalRole::TayyorlovIshchisi, ref_: "cut-worker".into(), ..actor.clone() };
    let small_worker = Principal { ref_: "cut-small".into(), ..worker.clone() };
    let act = |data| prep.apply_cutting_command(&worker, job, serde_json::from_value(data).unwrap());
    act(json!({"request_id":"guided-start","revision":0,"action":"start"})).await.unwrap();
    let result = act(json!({"request_id":"guided-finish","revision":1,"action":"complete",
        "remainder_m":0,"rolls":[{"width_mm":2500,"metres":600,"kg":100}]})).await.unwrap();
    let barcode = result.label_barcode.unwrap();
    crate::db::postgres_preparation::order_progress::check_guided_progress(pool, false).await;
    let metal = json!({"metalayzer_machine":{"name":"Metalayzer №1","stage":"metalayzer","active":true}});
    prep.patch_apparatus_settings("cut-master", serde_json::from_value(metal).unwrap()).await.unwrap();
    let settings = prep.apparatus_settings("cut-master").await.unwrap().unwrap();
    let metal_id = settings["metalayzer_machines"][0]["apparatus_id"].as_str().unwrap();
    let id = &small_worker.ref_;
    assert!(store.worker_metalayzer(id, &barcode, Some("stale")).await.is_err());
    assert!(prep.assign_worker_machine("cut-master",id,WorkerApparatus::Metalayzer,Some("foreign")).await.is_err());
    prep.assign_worker_machine("cut-master",id,WorkerApparatus::Metalayzer,Some(metal_id)).await.unwrap();
    assert!(store.preparation_source(id, &barcode).await.is_err());
    let snapshot = store.preparation_snapshot(id).await.unwrap();
    assert_eq!(snapshot["apparatus"], "metalayzer");
    assert_eq!(snapshot["scope"], store.preparation_live_scope(id).await.unwrap());
    assert!(snapshot["queue"].as_array().unwrap().iter().any(|row| row["barcode"] == barcode));
    assert!(snapshot["queue"].as_array().unwrap().iter().all(|row| row["warehouse"] == "Raw W"));
    seed(pool, "foreign-metal", "Other W", "FILM").await;
    assert!(store.worker_metalayzer(id, "foreign-metal", Some("stale")).await.is_err());
    assert!(!sqlx::query_scalar::<_, bool>("SELECT is_metalayzer FROM mini_raw_material_stock WHERE barcode='foreign-metal'").fetch_one(pool).await.unwrap());
    let policy = |machine: &str, before: &str, next: &str| serde_json::from_value(json!({
        "queue_policy":{"apparatus_id":machine,"expected":before,"policy":next}
    })).unwrap();
    let strict = "strict_sequence";
    let free = "free_pick";
    seed(pool, "metal-first", "Raw W", "FILM").await;
    let metal_map = store.master_sequence("cut-master", metal_id).await.unwrap();
    let metal_rows = metal_map["queue"].as_array().unwrap();
    let move_first = serde_json::from_value(json!({"apparatus_id":metal_id,
        "stock_id":"metal-first","before_id":metal_rows.iter().find(|r|r["stock_id"]!="metal-first").unwrap()["stock_id"],
        "expected_version":crate::db::postgres_raw_material_split::sequence::version(metal_id,metal_rows),
        "request_id":"metal-first"})).unwrap();
    store.move_rezka("cut-master",move_first).await.unwrap();
    prep.patch_apparatus_settings("cut-master",policy(metal_id,free,strict)).await.unwrap();
    assert!(matches!(store.worker_metalayzer(id,&barcode,Some("stale")).await, Err(SplitError::Conflict(_))));
    let (initial,work) = store.worker_metalayzer(id, &barcode, None).await.unwrap();
    prep.patch_apparatus_settings("cut-master",policy(metal_id,strict,free)).await.unwrap();
    assert!(!initial.is_metalayzer);
    let revision=work["revision"].as_str().unwrap();
    assert!(store.worker_metalayzer(id,&barcode,Some(revision)).await.is_err());
    let start=serde_json::from_value(json!({"stock_id":initial.id,"source_barcode":barcode,
        "expected_revision":revision,"guided_apparatus_id":metal_id})).unwrap();
    store.start(&small_worker,&start).await.unwrap();
    for _ in 0..2 {
        let (marked,_) = store.worker_metalayzer(id, &barcode, Some(revision)).await.unwrap();
        assert!(marked.is_metalayzer);
        assert_eq!(marked.qty, initial.qty);
        assert_eq!(marked.uom, initial.uom);
    }
    let after = store.preparation_snapshot(id).await.unwrap();
    assert!(after["queue"].as_array().unwrap().iter().all(|row| row["barcode"] != barcode));
    assert_eq!(after["history"][0]["barcode"], barcode);
    prep.set_worker_apparatus("cut-master",id,WorkerApparatus::Small).await.unwrap();
    assert!(store.worker_metalayzer(id, &barcode, Some("stale")).await.is_err());
    let legacy = prep.legacy_rezka_layout("cut-master", &barcode, None).await.unwrap();
    let revision = legacy["revision"].as_str().unwrap();
    assert!(prep.legacy_rezka_layout("split-2", &barcode, Some((revision, &order_ids))).await.is_err());
    assert!(prep.legacy_rezka_layout("cut-master", &barcode, Some(("stale", &order_ids))).await.is_err());
    assert!(prep.legacy_rezka_layout("cut-master", &barcode, Some((revision, &order_ids[..3]))).await.is_err());

    prep.set_worker_apparatus("cut-master", &worker.ref_, WorkerApparatus::Large).await.unwrap();
    let receipt: String = sqlx::query_scalar("SELECT source_receipt_id FROM mini_raw_material_stock WHERE barcode=$1")
        .bind(&barcode).fetch_one(pool).await.unwrap();
    let plan_request = |mode: Option<&str>, revisions: Value| serde_json::from_value(json!({
        "receipt_names":[receipt],"mode":mode,"revisions":revisions
    })).unwrap();
    let create_machine = json!({"rezka_machine":{
        "name":"Katta rezka №2","stage":"large","max_width_mm":2550,"diameter_enabled":true,"active":true
    }});
    prep.patch_apparatus_settings("cut-master", serde_json::from_value(create_machine).unwrap()).await.unwrap();
    let preview = store.rezka_plan("cut-master", plan_request(None, json!({}))).await.unwrap();
    let second = preview["machines"].as_array().unwrap().iter().find(|m| m["name"] == "Katta rezka №2")
        .unwrap()["apparatus_id"].as_str().unwrap();
    let mut pinned = plan_request(Some("direct"), preview["revisions"].clone());
    pinned.apparatus_id = Some(second.to_owned());
    store.rezka_plan("cut-master", pinned).await.unwrap();
    assert_eq!(store.preparation_snapshot(&worker.ref_).await.unwrap()["queue"], json!([]));
    assert!(prep.assign_worker_machine("cut-master",&worker.ref_,WorkerApparatus::Small,Some(second)).await.is_err());
    prep.assign_worker_machine("cut-master",&worker.ref_,WorkerApparatus::Large,Some(second)).await.unwrap();
    let queue = store.preparation_snapshot(&worker.ref_).await.unwrap();
    assert_eq!(queue["apparatus_id"],second);
    assert_eq!(queue["queue"][0]["barcode"], barcode);
    assert_eq!(store.preparation_source(&worker.ref_,&barcode).await.unwrap().0["diameter_enabled"],true);
    prep.set_worker_apparatus("cut-master",&worker.ref_,WorkerApparatus::Large).await.unwrap();
    let preview = store.rezka_plan("cut-master", plan_request(None, json!({}))).await.unwrap();
    assert_eq!(preview["apparatus_id"],second);
    assert_eq!(preview["options"], json!(["halves","direct"]));
    assert!(store.rezka_plan("split-2", plan_request(None, json!({}))).await.is_err());
    let revisions = preview["revisions"].clone();
    assert!(store.rezka_plan("cut-master", plan_request(Some("small"), revisions.clone())).await.is_err());
    store.rezka_plan("cut-master", plan_request(Some("halves"), revisions.clone())).await.unwrap();
    assert!(store.rezka_plan("cut-master", plan_request(Some("direct"), revisions)).await.is_err());
    let large_queue = store.preparation_snapshot(&worker.ref_).await.unwrap();
    assert_eq!(large_queue["queue"][0]["barcode"], barcode);
    assert_eq!(large_queue["queue"][0]["lanes"][1]["astatka"]["after_m"], "450.000000");
    assert_eq!(store.preparation_snapshot(&small_worker.ref_).await.unwrap()["queue"], json!([]));
    assert!(store.snapshot(&actor.ref_).await.unwrap().get("queue").is_none());
    let (source, _) = store.preparation_source(&worker.ref_, &barcode).await.unwrap();
    let layout = guided_roll(&source).unwrap().unwrap();
    let suggestion = layout.cut("2500").unwrap().unwrap();
    assert_eq!(suggestion.cut_positions_mm.iter().map(|s| quantity(s, false).unwrap()).collect::<Vec<_>>(), [1_300_000_000]);
    let mut cut = input(&barcode, "guided-large");
    cut.expected_width_mm = "2500".into();
    cut.expected_revision = source["revision"].as_str().unwrap().into();
    cut.waste_kg = "0".into();
    cut.outputs[0].kg = "52".into();
    cut.outputs[0].gross_kg = Some("53".into());
    cut.outputs[0].width_mm = "1300".into();
    cut.outputs[1].kg = "48".into();
    cut.outputs[1].gross_kg = Some("49".into());
    cut.outputs[1].width_mm = "1200".into();
    for output in &mut cut.outputs {
        output.length_m = Some("600".into());
    }
    assert!(store.split(actor, cut.clone()).await.is_err());
    cut.guided_apparatus_id = Some(RezkaSetup::LARGE_APPARATUS_ID.into());
    assert!(store.split(actor, cut.clone()).await.is_err());
    let mut wrong = cut.clone();
    wrong.outputs[0].width_mm = "1250".into();
    wrong.outputs[1].width_mm = "1250".into();
    prep.set_worker_apparatus("cut-master", &worker.ref_, WorkerApparatus::Small).await.unwrap();
    assert!(prep.cutting_queue(&worker.ref_).await.is_err());
    assert!(store.preparation_source(&worker.ref_, "rollback-parent").await.is_err());
    assert!(matches!(store.split(&worker, cut.clone()).await,
        Err(SplitError::Forbidden)));
    prep.set_worker_apparatus("cut-master", &worker.ref_, WorkerApparatus::Large).await.unwrap();
    assert!(store.split(&worker, wrong).await.is_err());
    let mut wrong_machine = cut.clone();
    wrong_machine.guided_apparatus_id = Some("large".into());
    assert!(matches!(store.split(&worker, wrong_machine).await, Err(SplitError::Conflict(_))));
    let start = SplitStart {
        cut_mode: None,
        resume: false,
        source_barcode: barcode.clone(),
        stock_id: source["stock_id"].as_str().unwrap().into(),
        expected_revision: cut.expected_revision.clone(),
        guided_apparatus_id: cut.guided_apparatus_id.clone().unwrap(),
    };
    assert!(matches!(store.split(&worker, cut.clone()).await, Err(SplitError::Conflict(_))));
    assert!(store.start(&small_worker, &start).await.is_err());
    assert!(store.start(actor, &start).await.is_err());
    let mut stale = start.clone();
    stale.expected_revision = "stale".into();
    assert!(store.start(&worker, &stale).await.is_err());
    assert!(store.preparation_source(&worker.ref_, &barcode).await.unwrap().0["started_at"].is_null());
    let started = store.start(&worker, &start).await.unwrap();
    assert!(started["started_at"].is_string());
    assert!(store.rezka_plan("cut-master", plan_request(None, json!({}))).await.is_err());
    assert_eq!(store.start(&worker, &start).await.unwrap(), started);
    assert_eq!(store.preparation_snapshot(&worker.ref_).await.unwrap()["queue"][0]["started_at"], started["started_at"]);
    assert!(prep.set_worker_apparatus("cut-master", &worker.ref_, WorkerApparatus::Small).await.is_err());
    prep.set_worker_apparatus("cut-master", &small_worker.ref_, WorkerApparatus::Large).await.unwrap();
    assert!(store.start(&small_worker, &start).await.is_err());
    assert!(store.split(&small_worker, cut.clone()).await.is_err());
    assert_eq!(store.preparation_snapshot(&small_worker.ref_).await.unwrap()["queue"], json!([]));
    prep.set_worker_apparatus("cut-master", &small_worker.ref_, WorkerApparatus::Small).await.unwrap();
    let children = store.split(&worker, cut.clone()).await.unwrap();
    assert_eq!(children["started_at"], started["started_at"]);
    assert!(children["outputs"][0].get("astatka").is_none());
    assert_eq!(children["outputs"][0]["lanes"][1]["astatka"]["metres"], "150.000000");
    assert!(children["duration_seconds"].as_i64().unwrap() >= 0);
    assert!(store.start(&worker, &start).await.is_err());
    assert_eq!(store.split(&worker, cut).await.unwrap(), children);
    assert_eq!(store.preparation_snapshot(&worker.ref_).await.unwrap()["queue"], json!([]));
    let small_queue = store.preparation_snapshot(&small_worker.ref_).await.unwrap();
    assert_eq!(small_queue["queue"].as_array().unwrap().len(), 2);
    for roll in children["outputs"].as_array().unwrap() {
        assert!(small_queue["queue"].as_array().unwrap().iter().any(|row| row["barcode"] == roll["barcode"]));
    }
    // A shared child can have different priorities on two physical machines.
    let add_small = json!({"rezka_machine":{"stage":"small","name":"Kichik rezka №2",
        "max_width_mm":1600,"active":true,"diameter_enabled":false}});
    prep.patch_apparatus_settings("cut-master",serde_json::from_value(add_small).unwrap()).await.unwrap();
    let settings = prep.apparatus_settings("cut-master").await.unwrap().unwrap();
    let machine = settings["rezka_machines"].as_array().unwrap().last().unwrap()["apparatus_id"].as_str().unwrap();
    prep.patch_apparatus_settings("cut-master",policy(machine,free,strict)).await.unwrap();
    let before = store.master_sequence("cut-master",machine).await.unwrap();
    let rows = before["queue"].as_array().unwrap();
    assert_eq!(rows.len(),2);
    let version = crate::db::postgres_raw_material_split::sequence::version(machine,rows);
    let movement = |key:&str| serde_json::from_value(json!({"apparatus_id":machine,
        "stock_id":rows[1]["stock_id"], "before_id":rows[0]["stock_id"],
        "expected_version":version,"request_id":key})).unwrap();
    assert!(store.move_rezka("split-2",movement("foreign")).await.is_err());
    store.move_rezka("cut-master",movement("first")).await.unwrap();
    store.move_rezka("cut-master",movement("first")).await.unwrap();
    assert!(store.move_rezka("cut-master",movement("stale")).await.is_err());
    assert_eq!(store.preparation_snapshot(&small_worker.ref_).await.unwrap()["queue"], small_queue["queue"]);
    prep.assign_worker_machine("cut-master",&small_worker.ref_,WorkerApparatus::Small,Some(machine)).await.unwrap();
    let strict_queue = store.preparation_snapshot(&small_worker.ref_).await.unwrap();
    assert_eq!(strict_queue["queue"][0]["stock_id"],rows[1]["stock_id"]);
    assert_eq!(strict_queue["queue"][1]["queue_blocked"],true);
    let skipped = &rows[0];
    let skipped_start = SplitStart {
        cut_mode: None, resume: false,
        source_barcode: skipped["barcode"].as_str().unwrap().into(),
        stock_id: skipped["stock_id"].as_str().unwrap().into(),
        expected_revision: skipped["revision"].as_str().unwrap().into(),
        guided_apparatus_id: machine.into(),
    };
    assert!(matches!(store.start(&small_worker,&skipped_start).await, Err(SplitError::Conflict(_))));
    let skipped_source = store.preparation_source(&small_worker.ref_,&skipped_start.source_barcode).await.unwrap().0;
    assert!(skipped_source["started_at"].is_null());
    assert_eq!(skipped_source["queue_blocked"],true);
    prep.set_worker_apparatus("cut-master",&small_worker.ref_,WorkerApparatus::Small).await.unwrap();

    let large_id = children["id"].as_str().unwrap();
    assert_eq!(store.saved(&worker, large_id).await.unwrap(), children);
    assert!(matches!(store.saved(&small_worker, large_id).await, Err(SplitError::Forbidden)));
    let same_ref_other_role = Principal { ref_: worker.ref_.clone(), ..actor.clone() };
    assert!(matches!(store.saved(&same_ref_other_role, large_id).await, Err(SplitError::Forbidden)));
    let parent_has_layout: bool = sqlx::query_scalar(
        "SELECT payload_json ? 'guided_roll' FROM mini_raw_material_stock WHERE barcode=$1",
    ).bind(&barcode).fetch_one(pool).await.unwrap();
    assert!(parent_has_layout);
    assert_eq!(store.preparation_snapshot(&worker.ref_).await.unwrap()["warehouses"], json!(["Raw W"]));

    let inventory = PostgresInventoryMovementStore::new(pool.clone());
    let master = InventoryActor::new(
        Principal { role: PrincipalRole::TayyorlovMasteri, ref_: "cut-master".into(), ..actor.clone() },
        false,
        ["Raw W".into()],
    );
    let prepared_rolls = InventoryAssetQuery {
        warehouse_id: "split-w".into(),
        stock_use: Some(InventoryStockUse::PreparedRoll),
        limit: 10,
        ..Default::default()
    };
    for output in children["outputs"].as_array().unwrap() {
        let query = InventoryAssetQuery {
            identifier: output["barcode"].as_str().unwrap().into(),
            ..prepared_rolls.clone()
        };
        assert!(inventory.assets(&master, &query).await.unwrap().is_empty());
    }

    let first = children["outputs"][0]["barcode"].as_str().unwrap();
    let production = PostgresProductionMapStore::new(pool.clone());
    let assignment = RawMaterialAssignment {
        barcode: first.into(),
        order_id: "zakaz-600".into(),
        apparatus_id: ApparatusId::new("apparatus:test:rezka").unwrap(),
        apparatus: "Test".into(),
        item_code: "CUT-FILM".into(),
        item_name: "Cut film".into(),
        item_group: "Rulon".into(),
        assigned_by_role: "admin".into(),
        assigned_by_ref: "admin".into(),
        assigned_by_display_name: "Admin".into(),
        assigned_at: String::new(),
    };
    assert!(matches!(
        production.put_raw_material_assignment(assignment).await,
        Err(ProductionMapError::RawMaterialStockUnavailable)
    ));
    let source = store.source(&actor.ref_, first).await.unwrap();
    let layout = guided_roll(&source).unwrap().unwrap();
    let suggestion = layout.cut("1300").unwrap().unwrap();
    assert_eq!(suggestion.outputs.iter().map(|o| o.order_id.unwrap()).collect::<Vec<_>>(), ["zakaz-600", "zakaz-700"]);
    let mut cut = input(first, "guided-small");
    cut.expected_revision = source["revision"].as_str().unwrap().into();
    cut.expected_width_mm = "1300".into();
    cut.expected_kg = "52".into();
    cut.waste_kg = "0".into();
    cut.guided_apparatus_id = Some(RezkaSetup::SMALL_APPARATUS_ID.into());
    for (output, (order, width, kg)) in cut.outputs.iter_mut().zip([("zakaz-600", 600, 24), ("zakaz-700", 700, 28)]) {
        output.order_id = Some(order.into());
        output.width_mm = width.to_string();
        output.kg = kg.to_string();
        output.gross_kg = Some((kg + 1).to_string());
        output.length_m = Some("600".into());
    }
    assert!(store.split(actor, cut.clone()).await.is_err());
    assert!(matches!(store.split(&worker, cut.clone()).await,
        Err(SplitError::Forbidden)));
    let small_start = SplitStart {
        cut_mode: None,
        resume: false,
        source_barcode: first.into(),
        stock_id: source["stock_id"].as_str().unwrap().into(),
        expected_revision: cut.expected_revision.clone(),
        guided_apparatus_id: cut.guided_apparatus_id.clone().unwrap(),
    };
    let mut resume = small_start.clone();
    store.start(&small_worker, &small_start).await.unwrap();
    let mut partial = cut.clone();
    partial.request_id = "small-detach".into();
    partial.detach = true;
    for command in [&mut partial, &mut cut] {
        for (line, kg) in command.outputs.iter_mut().zip([12, 14]) {
            line.kg = kg.to_string();
            line.gross_kg = Some((kg + 1).to_string());
            line.length_m = Some("300".into());
        }
    }
    let saved = store.split(&small_worker, partial.clone()).await.unwrap();
    assert_eq!(saved["remaining_kg"], "26");
    assert_eq!(saved["remaining_length_m"], "300");
    assert_eq!(store.split(&small_worker, partial).await.unwrap(), saved);
    let paused = store.preparation_source(&small_worker.ref_, first).await.unwrap().0;
    assert_eq!(paused["paused"], true);
    assert_eq!(paused["kg"], "26");
    assert_eq!(paused["length_m"], "300");
    assert!(saved["outputs"][1].get("astatka").is_none());
    assert_eq!(paused["guided_roll"]["lanes"][1]["astatka"]["after_m"], "150.000000");
    assert_eq!(saved["cut_mode"], "small");
    assert_eq!(saved["outputs"][0]["lanes"][0]["order_id"], "zakaz-600");
    let stock = paused["stock_id"].as_str().unwrap();
    let request = |mode: Option<&str>, revisions: Value| serde_json::from_value(json!({
        "receipt_names": [], "paused_stock_id":stock, "mode":mode, "revisions":revisions
    })).unwrap();
    let plan = store.rezka_plan("cut-master", request(None, json!({}))).await.unwrap();
    assert_eq!(plan["paused"], true);
    assert_eq!(plan["options"], json!(["small"]));
    let rev = &plan["revisions"];
    assert!(store.rezka_plan("cut-master", request(Some("direct"), rev.clone())).await.is_err());
    assert!(store.rezka_plan("split-2", request(Some("small"), rev.clone())).await.is_err());
    let mut moved = request(Some("small"), rev.clone());
    moved.apparatus_id = Some("another".into());
    assert!(store.rezka_plan("cut-master", moved).await.is_err());
    store.rezka_plan("cut-master", request(Some("small"), rev.clone())).await.unwrap();
    assert!(store.rezka_plan("cut-master", request(Some("auto"), rev.clone())).await.is_err());
    let after = store.preparation_source(&small_worker.ref_, first).await.unwrap().0;
    assert_ne!(after["revision"], paused["revision"]);
    for key in ["barcode", "started_at", "paused", "kg", "length_m"] {
        assert_eq!(after[key], paused[key]);
    }
    assert_eq!(store.saved(&small_worker, saved["id"].as_str().unwrap()).await.unwrap(), saved);
    let mut stale = resume.clone();
    stale.resume = true;
    stale.expected_revision = paused["revision"].as_str().unwrap().into();
    assert!(store.start(&small_worker, &stale).await.is_err());
    cut.expected_revision = after["revision"].as_str().unwrap().into();
    cut.expected_kg = "26".into();
    assert!(store.split(&small_worker, cut.clone()).await.is_err());
    resume.expected_revision = cut.expected_revision.clone();
    assert!(store.start(&small_worker, &resume).await.is_err());
    resume.resume = true;
    assert!(store.start(&worker, &resume).await.is_err());
    let started = store.start(&small_worker, &resume).await.unwrap();
    assert_eq!(store.start(&small_worker, &resume).await.unwrap(), started);
    assert!(store.rezka_plan("cut-master", request(None, json!({}))).await.is_err());
    let finals = store.split(&small_worker, cut.clone()).await.unwrap();
    assert_eq!(finals["started_at"], started["started_at"]);
    assert!(finals["outputs"][0].get("astatka").is_none());
    assert_eq!(finals["outputs"][1]["astatka"], json!({
        "code":"zakaz-700","order_id":"zakaz-700","metres":"150.000000"
    }));
    let stock_tail: Value = sqlx::query_scalar("SELECT payload_json->'astatka' FROM mini_raw_material_stock WHERE id=$1")
        .bind(finals["outputs"][1]["stock_id"].as_str().unwrap()).fetch_one(pool).await.unwrap();
    assert_eq!(stock_tail, finals["outputs"][1]["astatka"]);
    assert_eq!(store.split(&small_worker, cut).await.unwrap(), finals);
    let remaining = store.preparation_snapshot(&small_worker.ref_).await.unwrap();
    assert_eq!(remaining["queue"].as_array().unwrap().len(), 1);
    assert_eq!(remaining["queue"][0]["barcode"], children["outputs"][1]["barcode"]);
    let small_id = finals["id"].as_str().unwrap();
    assert_eq!(store.saved(&small_worker, small_id).await.unwrap(), finals);
    assert!(matches!(store.saved(&worker, small_id).await, Err(SplitError::Forbidden)));
    assert_eq!(store.preparation_snapshot(&worker.ref_).await.unwrap()["history"][0]["id"], large_id);
    assert_eq!(store.preparation_snapshot(&small_worker.ref_).await.unwrap()["history"][0]["id"], small_id);
    for (owner, stage, id) in [
        (&worker.ref_, "large", large_id),
        (&small_worker.ref_, "small", small_id),
    ] {
        let day: String = sqlx::query_scalar(
            "SELECT (created_at AT TIME ZONE 'Asia/Tashkent')::date::text
             FROM mini_raw_material_splits WHERE id=$1",
        )
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap();
        let day = day.parse::<chrono::NaiveDate>().unwrap();
        let entries = prep.daily_cutting_remainders(owner, day).await.unwrap();
        if stage == "small" {
            assert_eq!(entries.len(), 1);
            assert_eq!(entries[0]["order_id"], "zakaz-700");
            assert_eq!(entries[0]["quantity"].as_f64(), Some(150.));
        } else {
            assert!(entries.is_empty());
        }
        let daily = prep.cutting_daily(owner, day).await.unwrap();
        assert_eq!(daily.apparatus.as_deref(), Some(stage));
        assert!(daily.jobs.is_empty());
        assert_eq!(daily.splits.len(), if stage == "small" { 2 } else { 1 });
        assert_eq!(daily.splits[0]["id"], id);
        assert!(daily.splits[0]["created_at"].is_string());
        let prior = prep.cutting_daily(owner, day.pred_opt().unwrap()).await.unwrap();
        assert!(prior.splits.is_empty());
    }
    for output in finals["outputs"].as_array().unwrap() {
        let qr = output["barcode"].as_str().unwrap();
        let query = InventoryAssetQuery { identifier: qr.into(), ..prepared_rolls.clone() };
        let rolls = inventory.assets(&master, &query).await.unwrap();
        assert_eq!(rolls.len(), 1);
        assert_eq!(rolls[0].identifier, qr);
        assert_eq!(rolls[0].preparation_qr, Some(false));
        assert_eq!(rolls[0].split_output_qr, Some(true));
    }
    let final_qr = finals["outputs"][0]["barcode"].as_str().unwrap();
    let source = store.source(&actor.ref_, final_qr).await.unwrap();
    assert!(guided_roll(&source).unwrap().unwrap().cut("600").unwrap().is_none());
    crate::db::postgres_preparation::order_progress::check_guided_progress(pool, true).await;
    let row = prep.production_journal_order("cut-master", "zakaz-600", 0, 30).await.unwrap().unwrap();
    assert_eq!(row["order"]["roll_count"], 2);

    let paddon_code = "XP-C0FFEE0100000002";
    sqlx::query(
        "INSERT INTO mini_raw_material_paddons
            (id,code,owner_role,owner_ref,warehouse_id,request_id,request_json)
         VALUES ('guided-paddon',$1,'tayyorlov_masteri','cut-master','split-w','guided-paddon','{}')",
    )
    .bind(paddon_code)
    .execute(pool)
    .await
    .unwrap();
    let master = master.principal;
    let final_outputs = finals["outputs"].as_array().unwrap();
    let mut final_ids: Vec<_> = final_outputs
        .iter()
        .map(|output| output["stock_id"].as_str().unwrap())
        .collect();
    final_ids.sort_unstable();
    let options = |ids: &[&str]| serde_json::from_value(json!({"asset_refs": ids})).unwrap();
    let candidates = prep.inventory_paddon_options(&master, &[], options(&final_ids)).await.unwrap();
    assert_eq!(candidates["paddons"][0]["paddon_code"], paddon_code);
    let intermediate = children["outputs"][1]["stock_id"].as_str().unwrap();
    assert!(matches!(prep.inventory_paddon_options(&master, &[], options(&[intermediate])).await,
        Err(PreparationError::Conflict(_))));
    let other_master = Principal { ref_: "split-2".into(), ..master.clone() };
    assert!(matches!(prep.inventory_paddon_options(&other_master, &[], options(&final_ids)).await,
        Err(PreparationError::Conflict(_))));

    let attach = || serde_json::from_value(json!({
        "asset_refs": final_ids, "code": paddon_code, "request_id": "guided-attach-finals",
    })).unwrap();
    let packed = prep.attach_inventory_rolls(&master, &[], attach()).await.unwrap();
    assert_eq!(packed["asset_refs"], json!(final_ids));
    assert_eq!(prep.attach_inventory_rolls(&master, &[], attach()).await.unwrap(), packed);
    let contents: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT s.barcode, s.status, u.unit_kg::text FROM mini_raw_material_paddon_units u
         JOIN mini_raw_material_stock s ON s.id = u.stock_id WHERE u.paddon_id = 'guided-paddon'",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    assert_eq!(contents.len(), 2);
    for output in final_outputs {
        let barcode = output["barcode"].as_str().unwrap();
        let (_, status, kg) = contents.iter().find(|(qr, _, _)| qr == barcode).unwrap();
        assert_eq!(status, "on_paddon");
        assert_eq!(quantity(kg, false).unwrap(), quantity(output["kg"].as_str().unwrap(), false).unwrap());
    }
}

async fn verify_packed_roll_split(
    pool: &PgPool,
    cutter: &Principal,
    other: &Principal,
    store: &PostgresRawMaterialSplitStore,
) {
    let owner = Principal {
        role: PrincipalRole::MaterialTaminotchi,
        ref_: "split-paddon-owner".into(),
        ..cutter.clone()
    };
    let paddons = PostgresPreparationStore::new(pool.clone());
    let code = "XP-C0FFEE0100000001";
    for (barcode, item) in [
        ("packed-cut", "FILM"),
        ("packed-cut-failure", "FAIL"),
        ("packed-unprepared", "FILM"),
        ("packed-cut-race", "FILM"),
    ] {
        seed(pool, barcode, "Raw W", item).await;
    }
    sqlx::raw_sql(
        "INSERT INTO mini_warehouse_assignments
            (assignment_kind,warehouse,warehouse_name,principal_role,principal_ref)
         VALUES ('warehouse','Raw W','Raw W','material_taminotchi','split-paddon-owner');
         INSERT INTO mini_raw_material_paddons(id,code,owner_role,owner_ref,warehouse_id,request_id,request_json)
         VALUES ('split-paddon','XP-C0FFEE0100000001','material_taminotchi','split-paddon-owner','split-w','split-paddon','{}');
         UPDATE mini_raw_material_stock SET status='on_paddon'
         WHERE id IN ('packed-cut','packed-cut-failure','packed-unprepared','packed-cut-race');
         INSERT INTO mini_raw_material_paddon_units
            (paddon_id,line_no,unit_no,kind,lot_number,unit_kg,stock_id,prepared_roll)
         VALUES ('split-paddon',1,1,'roll','LOT-1',100,'packed-cut',true),
                ('split-paddon',2,1,'roll','LOT-2',100,'packed-cut-failure',true),
                ('split-paddon',3,1,'roll','LOT-3',100,'packed-unprepared',false),
                ('split-paddon',4,1,'roll','LOT-4',100,'packed-cut-race',true);",
    )
    .execute(pool)
    .await
    .unwrap();
    let balance = || async {
        let query: PaddonQuery = serde_json::from_value(json!({"code": code})).unwrap();
        paddons.raw_material_paddons(&owner, query).await.unwrap()["paddons"][0].clone()
    };
    assert_eq!(balance().await["remaining_count"], 4);
    assert!(matches!(store.source(&other.ref_, "packed-cut").await, Err(SplitError::Forbidden)));
    assert!(matches!(store.source(&cutter.ref_, "packed-unprepared").await, Err(SplitError::Forbidden)));
    assert_eq!(store.source(&cutter.ref_, "packed-cut").await.unwrap()["kg"], "100");
    assert!(matches!(
        store.split(other, input("packed-cut", "packed-cut-denied")).await,
        Err(SplitError::Forbidden)
    ));

    let mut review = input("packed-cut-failure", "packed-cut-report");
    review.waste_kg = "1".into();
    store
        .report_issue(cutter, SplitIssueCreate { command: review, note: "Vazn farqi".into() })
        .await
        .unwrap();
    assert_eq!(balance().await["remaining_count"], 4);
    assert!(store.split(cutter, input("packed-cut-failure", "packed-cut-rollback")).await.is_err());
    assert_eq!(balance().await["remaining_count"], 4);
    assert!(paddons.raw_material_paddon_issues(&owner, code).await.unwrap().is_empty());
    assert_eq!(store.source(&cutter.ref_, "packed-cut-failure").await.unwrap()["kg"], "100");

    let command = input("packed-cut", "packed-cut-save");
    let (saved, replay) = tokio::join!(store.split(cutter, command.clone()), store.split(cutter, command));
    let saved = saved.unwrap();
    assert_eq!(saved, replay.unwrap());
    assert_eq!(saved["source_paddon_code"], code);
    assert_eq!(balance().await["remaining_count"], 3);
    assert_eq!(balance().await["remaining_kg"], "300.000000");
    let original: (String, String) = sqlx::query_as(
        "SELECT s.status,u.issue_id FROM mini_raw_material_stock s
         JOIN mini_raw_material_paddon_units u ON u.stock_id=s.id WHERE s.id='packed-cut'",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    assert_eq!(original.0, "consumed");
    let history = paddons.raw_material_paddon_issues(&owner, code).await.unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0]["issue_id"], original.1);
    assert_eq!(history[0]["raw_material_split_id"], saved["id"]);
    let print = serde_json::from_value(json!({
        "issue_id": original.1, "barcode":"packed-cut", "attempt":"split-print-attempt", "action":"start"
    })).unwrap();
    assert!(matches!(paddons.track_paddon_print(&owner, print).await, Err(PreparationError::Forbidden)));
    for output in saved["outputs"].as_array().unwrap() {
        let barcode = output["barcode"].as_str().unwrap();
        let source = store.source(&cutter.ref_, barcode).await.unwrap();
        assert_eq!(source["warehouse"], "Raw W");
        assert_eq!(
            quantity(source["kg"].as_str().unwrap(), false).unwrap(),
            quantity(output["kg"].as_str().unwrap(), false).unwrap()
        );
    }

    let inventory_actor = InventoryActor::new(owner.clone(), false, ["Raw W".into()]);
    let manual_issue = serde_json::from_value(json!({
        "request_id": "manual-race-unpack", "code": code, "line_no": 4, "weights": ["100"],
    }))
    .unwrap();
    let (cut, unpack) = tokio::join!(
        store.split(cutter, input("packed-cut-race", "packed-race-cut")),
        paddons.issue_raw_material_paddon(&inventory_actor, manual_issue),
    );
    assert_ne!(cut.is_ok(), unpack.is_ok(), "cut={cut:?}, unpack={unpack:?}");
    assert_eq!(balance().await["remaining_count"], 2);
    assert_eq!(paddons.raw_material_paddon_issues(&owner, code).await.unwrap().len(), 2);
}

async fn preparation_receipt_assignment_survives_split(pool: &PgPool, actor: &Principal, cutter: &PostgresRawMaterialSplitStore) {
    use crate::core::apparatus_standard::{ApparatusId, CanonicalApparatusService, ProcessTechnology,
        test_support::{canonical_draft, TestApparatusSpec}};
    use crate::core::gscale::{models::CreateMaterialReceiptDraftInput, ports::MaterialReceiptStorePort};
    use crate::db::{postgres_canonical_apparatus::PostgresCanonicalApparatusRepository,
        postgres_gscale_receipt::PostgresGscaleReceiptStore};
    let apparatus = "apparatus:default:bosma_7";
    CanonicalApparatusService::new(std::sync::Arc::new(PostgresCanonicalApparatusRepository::new(pool.clone())))
        .seed_for_test(ApparatusId::new(apparatus).unwrap(), canonical_draft(&TestApparatusSpec::print(
            apparatus, "Bosma 7", ProcessTechnology::Rotogravure, Some(7),
        ))).await.unwrap();
    sqlx::query("INSERT INTO mini_production_maps(id,product_code,title,map_json) VALUES('zakaz-preparation','prep','Preparation','{}')")
        .execute(pool).await.unwrap();
    let receipts = PostgresGscaleReceiptStore::new(pool.clone());
    let assignment = json!({"order_id":"zakaz-preparation","apparatus":apparatus,"apparatus_id":apparatus,
        "barcode":"","item_code":"FILM","item_name":"Test film","item_group":"All Item Groups",
        "assigned_by_role":"tayyorlov_masteri","assigned_by_ref":"preparer","assigned_by_display_name":"Preparer","assigned_at":"2026-09-16T00:00:00Z"});
    for barcode in ["linked-parent", "supplier-parent", "busy-parent", "rollback-parent"] {
        let draft = receipts.create_material_receipt_draft(CreateMaterialReceiptDraftInput {
            item_code:"FILM".into(), item_name:"Test film 1000/20".into(), warehouse:"Raw W".into(),
            barcode:barcode.into(), qty:100.0, width_mm:Some(1000.0), micron:Some(20.0), length_m:Some(2500.0),
            actor_role:"tayyorlov_masteri".into(), actor_ref:"preparer".into(),
            order_assignment:Some(assignment.clone()), ..Default::default()
        }).await.unwrap();
        receipts.submit_stock_entry_draft(&draft.name).await.unwrap();
    }
    let source = cutter.source(&actor.ref_, "linked-parent").await.unwrap();
    let mut command = input("linked-parent", "linked-parent-cut");
    command.expected_revision = source["revision"].as_str().unwrap().into();
    let result = cutter.split(actor, command.clone()).await.unwrap();
    assert_eq!(result["order_id"], "zakaz-preparation");
    assert_eq!(result["apparatus"], apparatus);
    assert_eq!(cutter.split(actor, command).await.unwrap(), result);
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM mini_raw_material_assignments WHERE barcode='linked-parent'")
        .fetch_one(pool).await.unwrap();
    assert_eq!(count, 0);
    for output in result["outputs"].as_array().unwrap() {
        let payload: Value = sqlx::query_scalar("SELECT payload_json FROM mini_raw_material_assignments WHERE barcode=$1")
            .bind(output["barcode"].as_str().unwrap()).fetch_one(pool).await.unwrap();
        assert_eq!(payload["order_id"], "zakaz-preparation");
        assert_eq!(payload["apparatus"], apparatus);
        assert_eq!(payload["item_name"], output["item_name"]);
        assert_eq!(payload["assigned_by_role"], "tayyorlov_masteri");
        assert_eq!(payload["parent_barcode"], "linked-parent");
    }
    sqlx::query("UPDATE mini_raw_material_assignments SET payload_json=jsonb_set(payload_json,'{assigned_by_role}','\"material_taminotchi\"') WHERE barcode='supplier-parent'")
        .execute(pool).await.unwrap();
    assert!(cutter.source(&actor.ref_, "supplier-parent").await.is_err());
    sqlx::query("UPDATE mini_raw_material_stock SET status='in_use',reserved_order_id='zakaz-preparation' WHERE barcode='busy-parent'")
        .execute(pool).await.unwrap();
    assert!(cutter.source(&actor.ref_, "busy-parent").await.is_err());
    let source = cutter.source(&actor.ref_, "rollback-parent").await.unwrap();
    sqlx::raw_sql("CREATE FUNCTION reject_split_assignment() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN
        IF NEW.payload_json->>'parent_barcode'='rollback-parent' THEN RAISE EXCEPTION 'forced child failure'; END IF; RETURN NEW; END $$;
        CREATE TRIGGER reject_split_assignment BEFORE INSERT ON mini_raw_material_assignments FOR EACH ROW EXECUTE FUNCTION reject_split_assignment();")
        .execute(pool).await.unwrap();
    let mut command = input("rollback-parent", "rollback-parent-cut");
    command.expected_revision = source["revision"].as_str().unwrap().into();
    assert!(cutter.split(actor, command).await.is_err());
    assert_eq!(cutter.source(&actor.ref_, "rollback-parent").await.unwrap()["kg"], "100");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM mini_raw_material_assignments WHERE barcode='rollback-parent'")
        .fetch_one(pool).await.unwrap();
    assert_eq!(count, 1);
}

async fn verify_cutting_order_journal(
    pool: &PgPool,
    cutter: &Principal,
    splits: &PostgresRawMaterialSplitStore,
) {
    sqlx::raw_sql("INSERT INTO mini_system_users(id,role,name,phone) VALUES
            ('cut-master','tayyorlov_masteri','Cut master','901234593');
        INSERT INTO mini_preparation_teams(master_ref) VALUES ('cut-master');
        INSERT INTO mini_workers(id,name,level,preparation_only) VALUES ('cut-worker','Cut worker','Master',true);
        INSERT INTO mini_preparation_worker_credentials(worker_id,phone,credential_hash)
            VALUES ('cut-worker','901234594','test');
        INSERT INTO mini_preparation_team_memberships(team_id,worker_id,level,started_by,apparatus)
            SELECT id,'cut-worker','Master','cut-master','preparation' FROM mini_preparation_teams WHERE master_ref='cut-master';
        INSERT INTO mini_warehouse_assignments(assignment_kind,warehouse,warehouse_name,principal_role,principal_ref)
            VALUES ('warehouse','Raw W','Raw W','tayyorlov_masteri','cut-master');
        INSERT INTO mini_item_groups(name,parent_item_group) VALUES ('Rulon','All Item Groups') ON CONFLICT DO NOTHING;
        INSERT INTO mini_items(code,name,uom,item_group) VALUES ('CUT-FILM','Cut film','kg','Rulon');")
        .execute(pool).await.unwrap();
    let plan = json!({"material_id":"CUT-FILM","material_name":"Cut film","warehouse":"Raw W",
        "parent_metres":600,"width_mm":750,"micron":20,"extra_width_mm":150,"preparation_formula":{},
        "orders":[{"order_id":"zakaz-a","code":"A","title":"A","lanes":1,"width_mm":300,"metres":600},
                  {"order_id":"zakaz-b","code":"B","title":"B","lanes":1,"width_mm":300,"metres":600}],
        "variants":[]});
    let job: i64 = sqlx::query_scalar("INSERT INTO mini_preparation_cutting_jobs
        (team_id,submitted_by,request_id,request_json,plan)
        SELECT id,'cut-master','test-plan','{}',$1 FROM mini_preparation_teams WHERE master_ref='cut-master' RETURNING id")
        .bind(plan).fetch_one(pool).await.unwrap();
    let prep = PostgresPreparationStore::new(pool.clone());
    let detail = |order| prep.production_journal_order("cut-master", order, 0, 30);
    let planned = detail("zakaz-a").await.unwrap().unwrap();
    assert_eq!(planned["order"]["roll_count"], 0);
    assert_eq!(planned["order"]["order_code"], "A");
    assert_eq!(
        planned["batches"][0]["cutting"]["allocation"]["width_mm"],
        300
    );
    assert!(
        prep.production_journal_order("split-2", "zakaz-a", 0, 30)
            .await
            .unwrap()
            .is_none()
    );
    let worker = Principal {
        role: PrincipalRole::TayyorlovIshchisi,
        ref_: "cut-worker".into(),
        ..cutter.clone()
    };
    let act =
        |value| prep.apply_cutting_command(&worker, job, serde_json::from_value(value).unwrap());
    act(json!({"request_id":"test-start","revision":0,"action":"start"}))
        .await
        .unwrap();
    let detached = act(
        json!({"request_id":"test-wide","revision":1,"action":"detach_roll",
        "rolls":[{"width_mm":750,"metres":600,"kg":100}]}),
    )
    .await
    .unwrap();
    let parent = detached.label_barcode.unwrap();
    let prepared = detail("zakaz-b").await.unwrap().unwrap();
    assert_eq!(prepared["order"]["roll_count"], 0);
    assert_eq!(
        prepared["batches"][0]["cutting"]["parents"][0]["barcode"],
        parent
    );
    act(json!({"request_id":"test-resume","revision":2,"action":"resume"}))
        .await
        .unwrap();
    let mut finish = json!({"request_id":"test-final","revision":3,"action":"complete","remainder_m":0,
        "rolls":[{"order_id":"zakaz-outside","width_mm":300,"metres":50,"kg":5}]});
    assert!(act(finish.clone()).await.is_err());
    finish["rolls"][0]["order_id"] = json!("zakaz-a");
    let mut wrong_width = finish.clone();
    wrong_width["rolls"][0]["width_mm"] = json!(301);
    assert!(matches!(
        act(wrong_width).await,
        Err(PreparationError::Invalid(_))
    ));
    act(finish.clone()).await.unwrap();
    act(finish).await.unwrap();
    let source = splits.source(&cutter.ref_, &parent).await.unwrap();
    let mut command = input(&parent, "test-cut-ordered");
    command.expected_revision = source["revision"].as_str().unwrap().into();
    command.expected_width_mm = "750".into();
    for (index, id) in ["zakaz-a", "zakaz-b"].iter().enumerate() {
        command.outputs[index].order_id = Some(id.to_string());
        command.outputs[index].width_mm = "300".into();
        command.outputs[index].length_m = Some("550".into());
    }
    let mut bad = command.clone();
    bad.outputs[1].order_id = Some("zakaz-forged".into());
    assert!(splits.split(cutter, bad).await.is_err());
    let mut wrong_width = command.clone();
    wrong_width.outputs[0].width_mm = "301".into();
    assert!(matches!(
        splits.split(cutter, wrong_width).await,
        Err(SplitError::Invalid(_))
    ));
    let saved = splits.split(cutter, command.clone()).await.unwrap();
    assert_eq!(saved, splits.split(cutter, command).await.unwrap());
    let by_parent = prep
        .production_journal_orders("cut-master", &parent, "all", 0, 30)
        .await
        .unwrap();
    assert_eq!(by_parent["orders"].as_array().unwrap().len(), 2);
    let child_barcode = saved["outputs"][1]["barcode"].as_str().unwrap();
    let by_child = prep
        .production_journal_orders("cut-master", child_barcode, "all", 0, 30)
        .await
        .unwrap();
    assert_eq!(by_child["orders"].as_array().unwrap().len(), 1);
    assert_eq!(by_child["orders"][0]["order_id"], "zakaz-b");
    for (id, count, kg, metres) in [("zakaz-a", 2, 44., 600.), ("zakaz-b", 1, 59., 550.)] {
        let page = detail(id).await.unwrap().unwrap();
        let order = &page["order"];
        assert_eq!(order["roll_count"], count);
        assert_eq!(
            order["total_net_kg"]
                .as_str()
                .unwrap()
                .parse::<f64>()
                .unwrap(),
            kg
        );
        assert_eq!(
            order["total_length_m"]
                .as_str()
                .unwrap()
                .parse::<f64>()
                .unwrap(),
            metres
        );
        let batch = &page["batches"][0];
        assert_eq!(
            batch["cutting"]["outputs"].as_array().unwrap().len(),
            count as usize
        );
        assert_eq!(batch["cutting"]["parents"].as_array().unwrap().len(), 1);
        assert!(
            batch["cutting"]["outputs"]
                .as_array()
                .unwrap()
                .iter()
                .any(|o| o["parent_barcode"] == parent)
        );
    }
}
