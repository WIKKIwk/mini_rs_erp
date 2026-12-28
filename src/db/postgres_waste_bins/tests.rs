use super::*;
use sqlx::postgres::PgPoolOptions;

const REZKA: &str = "apparatus:test:rezka";
const BOSMA: &str = "apparatus:test:bosma";
const LEGACY_STATION: &str = "apparatus:test:legacy";

fn actor(role: &str, name: &str) -> QueueActionActor {
    QueueActionActor {
        role: role.into(),
        ref_: name.into(),
        display_name: name.into(),
    }
}

async fn production_write(pool: &PgPool, entry: WasteEntry<'_>) -> Result<(), WasteBinError> {
    let mut tx = pool.begin().await?;
    record_production_waste(&mut tx, &entry).await?;
    tx.commit().await?;
    Ok(())
}

#[tokio::test]
async fn waste_bin_lifecycle() {
    let Ok(url) = std::env::var("MINI_ERP_TEST_ADMIN_DATABASE_URL") else {
        return;
    };
    let admin = PgPool::connect(&url).await.unwrap();
    let schema = format!("waste_bin_test_{}", new_id());
    sqlx::raw_sql(
        "DO $$ BEGIN
            IF to_regrole('mini_rs_erp_owner') IS NULL THEN CREATE ROLE mini_rs_erp_owner NOLOGIN; END IF;
            IF to_regrole('mini_rs_erp') IS NULL THEN CREATE ROLE mini_rs_erp NOLOGIN; END IF;
        END $$;",
    )
    .execute(&admin)
    .await
    .unwrap();
    let mut init = admin.acquire().await.unwrap();
    sqlx::raw_sql(&format!(
        "CREATE SCHEMA {schema} AUTHORIZATION mini_rs_erp_owner;
         SET search_path TO {schema};
         GRANT USAGE ON SCHEMA {schema} TO mini_rs_erp;
         CREATE TABLE mini_apparatus(id text PRIMARY KEY, name text NOT NULL);
         CREATE TABLE mini_warehouses(id text PRIMARY KEY, name text NOT NULL, is_group boolean NOT NULL DEFAULT false);
         CREATE TABLE mini_warehouse_assignments(warehouse_name text, assignment_kind text, principal_role text, principal_ref text);
         INSERT INTO mini_apparatus VALUES ('{REZKA}', 'Rezka'), ('{BOSMA}', 'Bosma'), ('{LEGACY_STATION}', 'Eski');
         GRANT SELECT ON mini_apparatus TO mini_rs_erp;
         GRANT SELECT, UPDATE ON mini_warehouses, mini_warehouse_assignments TO mini_rs_erp;",
    ))
    .execute(&mut *init)
    .await
    .unwrap();
    sqlx::raw_sql(include_str!(
        "../../../migrations/postgres/0208_waste_bins.sql"
    ))
    .execute(&mut *init)
    .await
    .unwrap();
    for migration in [
        include_str!("../../../migrations/postgres/0040_laminatsiya_astatka_reports.sql"),
        include_str!("../../../migrations/postgres/0269_production_waste_split.sql"),
        include_str!("../../../migrations/postgres/0270_split_waste_accounting.sql"),
    ] {
        sqlx::raw_sql(migration).execute(&mut *init).await.unwrap();
    }
    sqlx::raw_sql(include_str!(
        "../../../migrations/postgres/0210_waste_warehouses.sql"
    ))
    .execute(&mut *init)
    .await
    .unwrap();
    sqlx::raw_sql(&format!(
        "INSERT INTO mini_warehouses(id, name, is_waste) VALUES ('main', 'Chiqindi 1', true);
         INSERT INTO mini_warehouse_assignments
         VALUES ('Chiqindi 1', 'warehouse', 'chiqindi_qabulchi', 'receiver');
         INSERT INTO mini_waste_bins (code,tare_units,tolerance_units,registered_by_ref)
         VALUES ('OLD-EMPTY',0,0,'receiver'), ('OLD-ACTIVE',0,0,'receiver');
         INSERT INTO mini_waste_bin_cycles (id,bin_code,apparatus_id,opened_by_ref,opened_by_display_name)
         VALUES ('legacy-cycle','OLD-ACTIVE','{LEGACY_STATION}','Vali','Vali');",
    ))
    .execute(&mut *init)
    .await
    .unwrap();
    sqlx::raw_sql(include_str!(
        "../../../migrations/postgres/0211_waste_bin_access.sql"
    ))
    .execute(&mut *init)
    .await
    .unwrap();
    sqlx::raw_sql(include_str!(
        "../../../migrations/postgres/0213_waste_bin_generated_codes.sql"
    ))
    .execute(&mut *init)
    .await
    .unwrap();
    sqlx::raw_sql(include_str!(
        "../../../migrations/postgres/0224_waste_bin_weight_configuration.sql"
    ))
    .execute(&mut *init)
    .await
    .unwrap();
    sqlx::raw_sql(include_str!("../../../migrations/postgres/0272_waste_bin_modes.sql"))
        .execute(&mut *init).await.unwrap();
    drop(init);

    let pool = PgPoolOptions::new()
        .after_connect({
            let set = format!("SET search_path TO {schema}");
            move |db, _| {
                let set = set.clone();
                Box::pin(async move {
                    sqlx::query(&set).execute(&mut *db).await?;
                    sqlx::query("SET ROLE mini_rs_erp").execute(db).await?;
                    Ok(())
                })
            }
        })
        .connect(&url)
        .await
        .unwrap();
    let store = PostgresWasteBinStore::new(pool.clone());
    let admin_actor = actor("admin", "admin");
    let ali = actor("aparatchi", "Ali");
    let vali = actor("aparatchi", "Vali");
    let receiver = actor(RECEIVER_ROLE, "receiver");
    let access = WasteBinAccessInput {
        waste_mode: None,
        name: "Quruq chiqindi".into(),
        apparatus_ids: vec![REZKA.into(), BOSMA.into()],
    };

    assert_eq!(
        store.detail("OLD-EMPTY").await.unwrap()["configured"],
        false
    );
    assert_eq!(
        store.assign("OLD-EMPTY", REZKA, &ali).await,
        Err(WasteBinError::Forbidden)
    );
    let renamed = store
        .configure("OLD-EMPTY", None, None, &access, &receiver)
        .await
        .unwrap();
    assert_eq!(renamed["name"], "Quruq chiqindi");
    let operator_view = store
        .detail_for_operator("OLD-EMPTY", None, REZKA)
        .await
        .unwrap();
    assert_eq!(operator_view["name"], "Quruq chiqindi");
    assert!(operator_view.get("operators").is_none());
    assert_eq!(
        store
            .active_for_operator(LEGACY_STATION, &ali)
            .await
            .unwrap()["bin"]["code"],
        "OLD-ACTIVE"
    );
    assert_eq!(
        store
            .active_for_operator(LEGACY_STATION, &vali)
            .await
            .unwrap()["bin"]["name"],
        "OLD-ACTIVE"
    );
    assert_eq!(
        store
            .submit("OLD-ACTIVE", "legacy-cycle", None, &vali)
            .await
            .unwrap()["status"],
        "sealed"
    );

    // A manual 5 kg deposit is covered once, even across two materials and a retry.
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("INSERT INTO mini_waste_bin_entries
        (id,origin,request_id,apparatus_id,order_id,session_id,reported_units,units,
         reconcile_manual,reason,actor_role,actor_ref,actor_display_name)
        VALUES ('old','manual','old',$1,'split','shift',5000000,5000000,false,'old','aparatchi','Vali','Vali')")
        .bind(BOSMA).execute(&mut *tx).await.unwrap();
    for _ in 0..2 {
        for (kind, kg) in [("clean", 2.0), ("film", 4.0)] {
            let entry = WasteEntry {
                request_id: &format!("{kind}:progress:split"),
                apparatus_id: BOSMA, order_id: "split", session_id: Some("shift"),
                kg, waste_kind: Some(kind), reason: kind, actor: &vali, reconcile_manual: true,
            };
            record_production_waste(&mut tx, &entry).await.unwrap();
        }
    }
    let amounts: Vec<(String,i64)> = sqlx::query_as(
        "SELECT waste_kind, accounting_units FROM mini_waste_accounting
         WHERE order_id='split' AND accounting_units>0 ORDER BY waste_kind")
        .fetch_all(&mut *tx).await.unwrap();
    assert_eq!(amounts, vec![("clean".into(),2_000_000), ("film".into(),4_000_000)]);
    let recorded: i64 = sqlx::query_scalar("SELECT sum(units)::bigint FROM mini_waste_bin_entries WHERE order_id='split'")
        .fetch_one(&mut *tx).await.unwrap();
    assert_eq!(recorded, 6_000_000);
    use crate::core::production_map::{OrderProgressBatch, WasteSplit};
    const EVENT: &str = "CREATE TEMP TABLE mini_order_progress_events ON COMMIT DROP AS
        SELECT 'split'::text event_id, 'roll'::text batch_id, 'split'::text order_id, 'shift'::text session_id,
          $1::text canonical_apparatus_id, 'aparatchi'::text worker_role, 'Vali'::text worker_ref,
          'Vali'::text worker_display_name, jsonb_build_object('waste_split','{}'::jsonb) payload_json, now() created_at";
    sqlx::query(EVENT)
        .bind(BOSMA).execute(&mut *tx).await.unwrap();
    let mut batch: OrderProgressBatch = serde_json::from_value(json!({
        "batch_id":"roll","session_id":"shift","started_at_unix":1,"completed_at_unix":2,
        "apparatus":BOSMA,"order_id":"split","action":"complete","status":"completed",
        "produced_qty":100,"uom":"m","qr_payload":"roll","label_item_code":"item","label_item_name":"Item",
        "executor_name":"Vali","worker_role":"aparatchi","worker_ref":"Vali","worker_display_name":"Vali",
        "wip_status":"waiting","payload_json":{"waste_split":{"clean_kg":2.0,"film_kg":4.0}}
    })).unwrap();
    let changed = WasteSplit { clean_kg: 0.0, film_kg: 7.0 };
    correct_split(&mut tx, &batch, changed).await.unwrap();
    let remainder: i64 = sqlx::query_scalar("SELECT units FROM mini_waste_bin_entries WHERE request_id='film:progress:split'")
        .fetch_one(&mut *tx).await.unwrap();
    assert_eq!(remainder, 2_000_000);
    batch.payload_json["waste_split"] = json!(changed);
    sqlx::query("INSERT INTO mini_waste_bin_cycles
        (id, bin_code, apparatus_id, opened_by_ref, opened_by_display_name, expected_units, sealed_at, sealed_by_ref, sealed_by_display_name)
        VALUES ('closed-split', 'OLD-EMPTY', $1, 'Vali', 'Vali', 2000000, now(), 'Vali', 'Vali')")
        .bind(BOSMA).execute(&mut *tx).await.unwrap();
    sqlx::query("UPDATE mini_waste_bin_entries SET cycle_id='closed-split', assigned_at=now(), assigned_by_ref='Vali'
        WHERE request_id='film:progress:split'").execute(&mut *tx).await.unwrap();
    assert_eq!(correct_split(&mut tx, &batch, WasteSplit { clean_kg: 1.0, film_kg: 1.0 }).await,
        Err(WasteBinError::Forbidden));
    let covered: i64 = sqlx::query_scalar("SELECT sum(units)::bigint FROM mini_waste_bin_manual_coverage WHERE manual_entry_id='old'")
        .fetch_one(&mut *tx).await.unwrap();
    assert_eq!(covered, 5_000_000);
    tx.rollback().await.unwrap();

    let special = |mode: &str| WasteBinAccessInput {
        name: mode.into(), apparatus_ids: vec![BOSMA.into()], waste_mode: Some(mode.into()),
    };
    let mut codes = Vec::new();
    for mode in ["clean", "film", "mixed"] {
        let bin = store.register(mode, 1.0, None, &special(mode), &receiver).await.unwrap();
        codes.push(bin["code"].as_str().unwrap().to_owned());
    }
    let clean = store.assign(&codes[0], BOSMA, &ali).await.unwrap();
    let film = store.assign(&codes[1], BOSMA, &ali).await.unwrap();
    assert_eq!(store.assign(&codes[2], BOSMA, &ali).await, Err(WasteBinError::Conflict));
    assert_eq!(store.active_for_operator(BOSMA, &ali).await.unwrap()["bins"].as_array().unwrap().len(), 2);
    let clean_id = clean["cycle"]["id"].as_str().unwrap();
    let film_id = film["cycle"]["id"].as_str().unwrap();
    for (kind, kg) in [("clean", 2.0), ("film", 4.0)] {
        let entry = WasteEntry {
            request_id: kind, apparatus_id: BOSMA, order_id: "split-bins", session_id: None,
            kg, waste_kind: Some(kind), reason: kind, actor: &ali, reconcile_manual: true,
        };
        production_write(&pool, entry).await.unwrap();
        production_write(&pool, entry).await.unwrap();
    }
    assert_eq!(store.detail(&codes[0]).await.unwrap()["cycle"]["expected_kg"], 2.0);
    assert_eq!(store.detail(&codes[1]).await.unwrap()["cycle"]["expected_kg"], 4.0);
    // Both slots were open at report time, but the zero film amount had no entry.
    let mut tx = pool.begin().await.unwrap();
    sqlx::query(EVENT).bind(BOSMA).execute(&mut *tx).await.unwrap();
    record_production_waste(&mut tx, &WasteEntry {
        request_id: "clean:progress:split", apparatus_id: BOSMA, order_id: "split",
        session_id: Some("shift"), kg: 12.0, waste_kind: Some("clean"), reason: "clean",
        actor: &vali, reconcile_manual: true,
    }).await.unwrap();
    batch.payload_json["waste_split"] = json!({"clean_kg":12.0,"film_kg":0.0});
    let corrected = WasteSplit { clean_kg: 12.0, film_kg: 2.0 };
    correct_split(&mut tx, &batch, corrected).await.unwrap();
    tx.commit().await.unwrap();
    for (code, id, net) in [(&codes[0], clean_id, 14.0), (&codes[1], film_id, 6.0)] {
        assert_eq!(store.detail(code).await.unwrap()["cycle"]["expected_kg"], net);
        store.submit(code, id, None, &ali).await.unwrap();
        store.receive(code, id, "main", net + 1.0, "manual", "", &receiver).await.unwrap();
    }
    let mixed = store.assign(&codes[2], BOSMA, &ali).await.unwrap();
    assert_eq!(mixed["cycle"]["waste_mode"], "mixed");
    assert_eq!(store.configure(&codes[2], None, None, &special("film"), &receiver).await,
        Err(WasteBinError::Conflict));
    // The manual entry carries all the physical weight, so both report cycle IDs are NULL.
    let mixed_id = mixed["cycle"]["id"].as_str().unwrap();
    let mut tx = pool.begin().await.unwrap();
    sqlx::query(EVENT).bind(BOSMA).execute(&mut *tx).await.unwrap();
    sqlx::query("UPDATE mini_order_progress_events SET event_id='manual', order_id='manual'")
        .execute(&mut *tx).await.unwrap();
    batch.order_id = "manual".into();
    sqlx::query("INSERT INTO mini_waste_bin_entries
        (id,origin,request_id,apparatus_id,order_id,session_id,reported_units,units,
         reconcile_manual,reason,actor_role,actor_ref,actor_display_name,cycle_id,assigned_at,assigned_by_ref)
        VALUES ('manual','manual','manual',$1,'manual','shift',5000000,5000000,false,
                'deposit','aparatchi','Vali','Vali',$2,now(),'Vali')")
        .bind(BOSMA).bind(mixed_id).execute(&mut *tx).await.unwrap();
    for (kind, kg) in [("clean", 3.0), ("film", 2.0)] {
        record_production_waste(&mut tx, &WasteEntry {
            request_id: &format!("{kind}:progress:manual"), apparatus_id: BOSMA, order_id: "manual",
            session_id: Some("shift"), kg, waste_kind: Some(kind), reason: kind,
            actor: &vali, reconcile_manual: true,
        }).await.unwrap();
    }
    batch.payload_json["waste_split"] = json!({"clean_kg":3.0,"film_kg":2.0});
    let final_split = WasteSplit { clean_kg: 2.0, film_kg: 3.0 };
    correct_split(&mut tx, &batch, final_split).await.unwrap();
    tx.commit().await.unwrap();
    for _ in 0..2 {
        store.receive_materials(&codes[2], mixed_id, "main", 6.0, "manual", "", &receiver,
            Some(5.0), Some(final_split), None).await.unwrap();
    }
    let mut tx = pool.begin().await.unwrap();
    sqlx::query(EVENT).bind(BOSMA).execute(&mut *tx).await.unwrap();
    sqlx::query("UPDATE mini_order_progress_events SET event_id='manual', order_id='manual'")
        .execute(&mut *tx).await.unwrap();
    batch.payload_json["waste_split"] = json!(final_split);
    assert_eq!(correct_split(&mut tx, &batch, WasteSplit { clean_kg: 3.0, film_kg: 2.0 }).await,
        Err(WasteBinError::Forbidden));
    let materials: (i64, i64) = sqlx::query_as(
        "SELECT clean_units, film_units FROM mini_waste_cycle_materials WHERE cycle_id=$1")
        .bind(mixed_id).fetch_one(&mut *tx).await.unwrap();
    assert_eq!(materials, (2_000_000, 3_000_000));
    tx.rollback().await.unwrap();
    let stock: (i64, i64, i64) = sqlx::query_as(
        "SELECT clean_kg::bigint, film_kg::bigint, receipt_count FROM mini_waste_warehouse_balances
         WHERE warehouse_id='main'").fetch_one(&pool).await.unwrap();
    assert_eq!(stock, (16, 9, 3));

    let first_bin = store
        .register("first-registration", 5.0, Some(0.5), &access, &receiver)
        .await
        .unwrap();
    let first_code = first_bin["code"].as_str().unwrap();
    assert_eq!(first_bin["qr_payload"], format!("{QR_PREFIX}{first_code}"));
    let second_bin = store
        .register("second-registration", 3.0, None, &access, &receiver)
        .await
        .unwrap();
    let second_code = second_bin["code"].as_str().unwrap();
    assert_ne!(second_code, first_code);
    assert_eq!(second_bin["tolerance_kg"], 0.5);
    let pending = WasteEntry {
        request_id: "astatka:before-bin",
        apparatus_id: REZKA,
        order_id: "order",
        session_id: Some("session"),
        kg: 8.0,
        reason: "Astatka hisoboti",
        actor: &vali,
        waste_kind: None,
        reconcile_manual: true,
    };
    assert_eq!(
        production_write(&pool, WasteEntry { order_id: "", ..pending }).await,
        Err(WasteBinError::InvalidInput)
    );
    production_write(&pool, pending).await.unwrap();
    let later_pending = WasteEntry {
        request_id: "progress:before-bin",
        order_id: "next-order",
        kg: 3.0,
        reason: "Ishlab chiqarish hisoboti",
        ..pending
    };
    production_write(&pool, later_pending).await.unwrap();
    let status = store.active_for_operator(REZKA, &vali).await.unwrap();
    assert!(status["bin"].is_null());
    let queued = status["pending"].as_array().unwrap();
    assert_eq!(queued.len(), 2);
    let pending_id = queued
        .iter()
        .find(|entry| entry["reason"] == pending.reason)
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();

    let initial = store.assign(first_code, REZKA, &ali).await.unwrap();
    assert_eq!(initial["cycle"]["apparatus_name"], "Rezka");
    assert_eq!(initial["cycle"]["expected_kg"], 0.0);
    assert_eq!(
        store
            .configure(first_code, Some(6.0), Some(1.0), &access, &receiver)
            .await,
        Err(WasteBinError::Conflict)
    );
    let first = initial["cycle"]["id"].as_str().unwrap();
    assert_eq!(
        store.assign(second_code, REZKA, &vali).await,
        Err(WasteBinError::Conflict)
    );
    assert_eq!(
        store.assign(first_code, BOSMA, &vali).await,
        Err(WasteBinError::Conflict)
    );
    let report = WasteEntry {
        request_id: "progress-first",
        kg: 12.0,
        actor: &ali,
        ..pending
    };
    production_write(&pool, report).await.unwrap();
    production_write(&pool, report).await.unwrap();
    assert_eq!(
        store.detail(first_code).await.unwrap()["cycle"]["expected_kg"],
        12.0
    );
    assert_eq!(
        store
            .reconcile(first_code, first, std::slice::from_ref(&pending_id), &ali)
            .await,
        Err(WasteBinError::NotFound)
    );
    let combined = store
        .reconcile(first_code, first, &[pending_id], &vali)
        .await
        .unwrap();
    assert_eq!(combined["cycle"]["expected_kg"], 20.0);
    assert_eq!(combined["cycle"]["entries"].as_array().unwrap().len(), 2);
    let after_selection = store.active_for_operator(REZKA, &vali).await.unwrap();
    let unselected = after_selection["pending"].as_array().unwrap();
    assert_eq!(unselected.len(), 1);
    assert_eq!(unselected[0]["order_id"], later_pending.order_id);
    assert_eq!(unselected[0]["kg"], 3.0);

    let swapped = store.submit(first_code, first, Some(second_code), &ali).await.unwrap();
    assert_eq!(swapped["status"], "sealed");
    let second = swapped["replacement"]["cycle"]["id"].as_str().unwrap();
    assert_eq!(
        store.active(REZKA).await.unwrap()["bin"]["cycle"]["id"],
        second
    );
    assert_eq!(
        store.submit(first_code, first, Some(second_code), &ali).await.unwrap(),
        swapped
    );
    production_write(&pool, report).await.unwrap();
    production_write(&pool, pending).await.unwrap();
    assert_eq!(
        store.active(REZKA).await.unwrap()["bin"]["cycle"]["expected_kg"],
        0.0
    );
    let closing = WasteEntry {
        request_id: "progress-second",
        kg: 4.0,
        ..report
    };
    production_write(&pool, closing).await.unwrap();
    production_write(&pool, closing).await.unwrap();
    assert_eq!(
        store.active(REZKA).await.unwrap()["bin"]["cycle"]["expected_kg"],
        4.0
    );

    assert_eq!(
        store
            .receive(first_code, first, "main", 23.0, "gscale", "", &ali)
            .await,
        Err(WasteBinError::Forbidden)
    );
    assert_eq!(
        store.reset(first_code, first, &receiver).await,
        Err(WasteBinError::Conflict)
    );
    assert_eq!(
        store
            .receive(first_code, first, "main", 23.0, "gscale", "", &receiver)
            .await,
        Err(WasteBinError::DiscrepancyNoteRequired)
    );
    let accepted = store
        .receive(
            first_code,
            first,
            "main",
            23.0,
            "gscale",
            "Qayta tortildi",
            &receiver,
        )
        .await
        .unwrap();
    let receipt = &accepted["cycle"]["receipt"];
    assert_eq!(receipt["net_kg"], 18.0);
    assert_eq!(receipt["difference_kg"], -2.0);
    assert_eq!(receipt["outside_tolerance"], true);
    assert_eq!(
        store
            .receive(
                first_code,
                first,
                "main",
                23.0,
                "gscale",
                "Qayta tortildi",
                &receiver
            )
            .await
            .unwrap(),
        accepted
    );
    assert_eq!(
        store
            .receive(first_code, first, "main", 24.0, "manual", "Yangilash", &receiver)
            .await,
        Err(WasteBinError::Conflict)
    );
    for prohibited in [&ali, &admin_actor] {
        assert_eq!(
            store.reset(first_code, first, prohibited).await,
            Err(WasteBinError::Forbidden)
        );
    }
    let reset = store.reset(first_code, first, &receiver).await.unwrap();
    assert_eq!(reset["status"], "empty");
    assert_eq!(reset["cycle"]["receipt"], *receipt);
    assert_eq!(
        store.history(first_code).await.unwrap()["cycles"][0]["receipt"],
        *receipt
    );
    assert_eq!(
        store
            .configure(first_code, None, Some(-1.0), &access, &receiver)
            .await,
        Err(WasteBinError::InvalidInput)
    );
    let changed = store
        .configure(first_code, Some(6.25), None, &access, &receiver)
        .await
        .unwrap();
    assert_eq!(changed["tare_kg"], 6.25);
    assert_eq!(changed["tolerance_kg"], 0.5);
    let changed = store
        .configure(first_code, None, Some(1.0), &access, &receiver)
        .await
        .unwrap();
    assert_eq!(changed["tare_kg"], 6.25);
    assert_eq!(changed["tolerance_kg"], 1.0);
    let reopened = store.assign(first_code, BOSMA, &vali).await.unwrap();
    assert_ne!(reopened["cycle"]["id"], first);
    assert_eq!(
        store.detail_cycle(first_code, first).await.unwrap()["cycle"]["receipt"],
        *receipt
    );
    assert!(
        sqlx::query("UPDATE mini_waste_bin_receipts SET note='overwrite'")
            .execute(&pool)
            .await
            .is_err()
    );
    assert_eq!(
        store.list(Some("open"), None).await.unwrap()["bins"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let next = reopened["cycle"]["id"].as_str().unwrap();
    let received = store
        .receive(first_code, next, "main", 7.0, "manual", "", &receiver)
        .await
        .unwrap();
    assert_eq!(received["cycle"]["receipt"]["tare_kg"], 6.25);
    assert_eq!(received["cycle"]["receipt"]["net_kg"], 0.75);
    assert_eq!(received["cycle"]["receipt"]["outside_tolerance"], false);

    pool.close().await;
    sqlx::query(&format!("DROP SCHEMA {schema} CASCADE"))
        .execute(&admin)
        .await
        .unwrap();
}
