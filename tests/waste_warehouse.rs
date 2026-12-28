use std::sync::Arc;

use mini_rs_erp::{
    core::{
        auth::models::PrincipalRole,
        production_map::{CanonicalServiceApparatusResolver, QueueActionActor},
        quantity::erp_quantity_to_units,
        warehouses::{
            WarehouseAssignmentUpsert, WarehouseDeleteRequest, WarehouseError, WarehouseService,
            WarehouseUpsert,
        },
    },
    db::{
        postgres,
        postgres_warehouse::PostgresWarehouseStore,
        postgres_waste_bins::{PostgresWasteBinStore, WasteBinAccessInput, WasteBinError},
    },
};
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};

fn actor(role: &str, name: &str) -> QueueActionActor {
    QueueActionActor {
        role: role.into(),
        ref_: name.into(),
        display_name: name.into(),
    }
}

fn bin_access(name: &str, apparatuses: &[&str]) -> WasteBinAccessInput {
    WasteBinAccessInput {
        waste_mode: None,
        name: name.into(),
        apparatus_ids: apparatuses.iter().map(|id| (*id).into()).collect(),
    }
}

async fn seed_reported_waste(
    pool: &PgPool,
    cycle: &str,
    apparatus: &str,
    actor: &QueueActionActor,
    reason: &str,
    kg: f64,
) {
    let report_id = format!("fixture-report-{cycle}-{}", actor.ref_);
    sqlx::query(
        "INSERT INTO mini_waste_bin_entries
            (id, origin, request_id, cycle_id, apparatus_id, order_id, reported_units,
             units, reconcile_manual, reason, actor_role, actor_ref, actor_display_name,
             assigned_at, assigned_by_ref)
         VALUES ($1,'production',$1,$2,$3,$4,$5,$5,true,$6,$7,$8,$9,now(),$8)",
    )
    .bind(&report_id)
    .bind(cycle)
    .bind(apparatus)
    .bind(format!("fixture-order-{}", actor.ref_))
    .bind(erp_quantity_to_units(kg).unwrap())
    .bind(reason)
    .bind(&actor.role)
    .bind(&actor.ref_)
    .bind(&actor.display_name)
    .execute(pool)
    .await
    .unwrap();
}

fn assignment(warehouse: &str, role: PrincipalRole, id: &str) -> WarehouseAssignmentUpsert {
    WarehouseAssignmentUpsert {
        assignment_kind: "warehouse".into(),
        warehouse: warehouse.into(),
        warehouse_name: None,
        apparatus_id: None,
        principal_role: role,
        principal_ref: id.into(),
        display_name: id.into(),
    }
}

#[tokio::test]
#[ignore = "requires a disposable PostgreSQL admin URL in MINI_ERP_TEST_ADMIN_DATABASE_URL"]
async fn waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history() {
    let url = std::env::var("MINI_ERP_TEST_ADMIN_DATABASE_URL").expect("disposable PostgreSQL");
    let base = url.parse::<PgConnectOptions>().unwrap();
    let admin = PgPool::connect_with(base.clone()).await.unwrap();
    let db_name = format!("waste_warehouse_test_{:016x}", rand::random::<u64>());
    sqlx::query(&format!("CREATE DATABASE {db_name}"))
        .execute(&admin)
        .await
        .unwrap();
    let options = base.database(&db_name);
    let setup = PgPool::connect_with(options.clone()).await.unwrap();
    postgres::apply_postgres_migrations_through_version(&setup, "0121")
        .await
        .unwrap();
    let apparatus = postgres::canonical_apparatus_service(setup.clone());
    apparatus.bootstrap_factory_defaults().await.unwrap();
    postgres::apply_postgres_migrations_through_version(&setup, "0210")
        .await
        .unwrap();
    sqlx::raw_sql(
        "INSERT INTO mini_waste_bins(code,tare_units,tolerance_units,registered_by_ref)
         VALUES ('OLD-EMPTY',4000000,500000,'previous-receiver'),
                ('OLD-ACTIVE',4000000,500000,'previous-receiver'),
                ('CQ-001',4000000,500000,'previous-receiver');
         INSERT INTO mini_waste_bin_cycles
             (id,bin_code,apparatus_id,opened_by_ref,opened_by_display_name)
         VALUES ('old-waste-cycle','OLD-ACTIVE','apparatus:default:asset-012',
                 'old-operator','Old operator');",
    )
    .execute(&setup)
    .await
    .unwrap();
    postgres::apply_foundation_migration(&setup).await.unwrap();

    // Run domain calls under the same grants as the application.
    let runtime = PgPoolOptions::new()
        .after_connect(|conn, _| {
            Box::pin(async move {
                sqlx::query("SET ROLE mini_rs_erp").execute(conn).await?;
                Ok(())
            })
        })
        .connect_with(options)
        .await
        .unwrap();
    let warehouses = WarehouseService::new(
        Arc::new(PostgresWarehouseStore::new(runtime.clone())),
        Arc::new(CanonicalServiceApparatusResolver::new(apparatus)),
    );
    for (name, is_waste, is_group) in [
        ("Chiqindi A", true, false),
        ("Chiqindi B", true, false),
        ("Oddiy", false, false),
        ("Guruh", false, true),
    ] {
        let saved = warehouses
            .upsert_warehouse(WarehouseUpsert {
                warehouse: name.into(),
                is_waste,
                is_group,
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(saved.is_waste, is_waste);
    }
    assert_eq!(
        warehouses
            .upsert_warehouse(WarehouseUpsert {
                warehouse: "Oddiy".into(),
                is_waste: true,
                ..Default::default()
            })
            .await,
        Err(WarehouseError::TypeMismatch),
    );
    let receiver = actor("chiqindi_qabulchi", "receiver-a");
    let other = actor("chiqindi_qabulchi", "receiver-b");
    let worker = actor("aparatchi", "operator");
    for (name, id) in [("Chiqindi A", &receiver.ref_), ("Chiqindi B", &other.ref_)] {
        warehouses
            .assign_warehouse(assignment(name, PrincipalRole::ChiqindiQabulchi, id))
            .await
            .unwrap();
    }
    assert_eq!(
        warehouses
            .assign_warehouse(assignment(
                "Oddiy",
                PrincipalRole::ChiqindiQabulchi,
                &receiver.ref_
            ))
            .await,
        Err(WarehouseError::TypeMismatch)
    );
    assert_eq!(
        warehouses
            .assign_warehouse(assignment(
                "Chiqindi A",
                PrincipalRole::Werka,
                "warehouse-worker"
            ))
            .await,
        Err(WarehouseError::TypeMismatch)
    );
    let bins = PostgresWasteBinStore::new(runtime.clone());
    let visible = bins.warehouses(Some(&receiver.ref_)).await.unwrap();
    let visible = visible["warehouses"].as_array().unwrap();
    assert_eq!(visible.len(), 1);
    assert_eq!(visible[0]["warehouse"], "Chiqindi A");
    let destination = visible[0]["id"].as_str().unwrap();
    let another_destination = bins.warehouses(Some(&other.ref_)).await.unwrap();
    let another_destination = another_destination["warehouses"][0]["id"].as_str().unwrap();
    let ordinary: Vec<String> = sqlx::query_scalar(
        "SELECT id FROM mini_warehouses WHERE name IN ('Oddiy','Guruh') ORDER BY name",
    )
    .fetch_all(&setup)
    .await
    .unwrap();

    let station = "apparatus:default:asset-010";
    let saved = bins
        .register(
            "receipt-registration",
            5.0,
            Some(0.5),
            &bin_access("Ombor sinovi qutisi", &[station]),
            &receiver,
        )
        .await
        .unwrap();
    let bin_code = saved["code"].as_str().unwrap();
    assert_eq!(bin_code, "CQ-002");
    assert_eq!(saved["qr_payload"], "ACCORD-WASTE:CQ-002");
    assert_eq!(
        bins.detail("ACCORD-WASTE:CQ-001").await.unwrap()["name"],
        "CQ-001"
    );
    let active = bins.assign(bin_code, station, &worker).await.unwrap();
    let cycle = active["cycle"]["id"].as_str().unwrap();
    seed_reported_waste(&runtime, cycle, station, &worker, "Chet chiqindisi", 20.0).await;

    // Failed receipts must leave the bin open and available to the apparatus.
    assert_eq!(
        bins.receive_with_expected(
            bin_code,
            cycle,
            destination,
            23.0,
            "manual",
            "",
            &receiver,
            Some(18.0)
        )
        .await,
        Err(WasteBinError::ExpectedWeightChanged),
    );
    assert_eq!(
        bins.receive_with_expected(
            bin_code,
            cycle,
            destination,
            23.0,
            "manual",
            "",
            &receiver,
            Some(20.0)
        )
        .await,
        Err(WasteBinError::DiscrepancyNoteRequired),
    );
    assert_eq!(
        bins.receive(
            bin_code,
            cycle,
            "",
            23.0,
            "manual",
            "Qayta tortildi",
            &receiver
        )
        .await,
        Err(WasteBinError::WarehouseRequired),
    );
    for forbidden in ordinary
        .iter()
        .map(String::as_str)
        .chain([another_destination])
    {
        assert_eq!(
            bins.receive(
                bin_code,
                cycle,
                forbidden,
                23.0,
                "manual",
                "Qayta tortildi",
                &receiver
            )
            .await,
            Err(WasteBinError::WarehouseNotAssigned),
        );
    }
    let still_open = bins.detail(bin_code).await.unwrap();
    assert_eq!(still_open["status"], "open");
    assert!(still_open["cycle"]["receipt"].is_null());
    for _ in 0..2 {
        let received = bins
            .receive_with_expected(
                bin_code,
                cycle,
                destination,
                23.0,
                "manual",
                "Qayta tortildi",
                &receiver,
                Some(20.0),
            )
            .await
            .unwrap();
        assert_eq!(received["status"], "received");
        assert_eq!(received["cycle"]["sealed_on_receipt"], true);
        assert_eq!(received["cycle"]["sealed_by_ref"], receiver.ref_);
        let receipt = &received["cycle"]["receipt"];
        assert_eq!(receipt["warehouse"], "Chiqindi A");
        assert_eq!(receipt["warehouse_id"], destination);
        assert_eq!(receipt["net_kg"].as_f64(), Some(18.0));
        assert_eq!(receipt["difference_kg"].as_f64(), Some(-2.0));
    }
    assert!(bins.active(station).await.unwrap()["bin"].is_null());
    assert_eq!(
        bins.reset(bin_code, cycle, &other).await,
        Err(WasteBinError::WarehouseNotAssigned)
    );
    bins.reset(bin_code, cycle, &receiver).await.unwrap();
    let history = bins.history(bin_code).await.unwrap();
    assert_eq!(history["cycles"][0]["receipt"]["warehouse"], "Chiqindi A");
    let totals = warehouses
        .warehouse_summaries("Chiqindi A", 10)
        .await
        .unwrap();
    assert!(totals[0].is_waste);
    assert_eq!(totals[0].waste_receipt_count, 1);
    assert_eq!(totals[0].waste_on_hand_kg, 18.0);
    assert_eq!(
        warehouses
            .delete_warehouse(WarehouseDeleteRequest {
                warehouse: "Chiqindi A".into(),
                delete_products: true,
            })
            .await,
        Err(WarehouseError::HasWasteReceipts),
    );

    let active = bins.assign(bin_code, station, &worker).await.unwrap();
    let cycle = active["cycle"]["id"].as_str().unwrap();
    bins.submit(bin_code, cycle, None, &worker)
        .await
        .unwrap();
    // This is the previous schema's accepted-but-unlocated receipt.
    sqlx::query(
        "INSERT INTO mini_waste_bin_receipts
         (cycle_id,gross_units,tare_units,expected_units,tolerance_units,measurement_source,
          note,received_by_ref,received_by_display_name)
         VALUES ($1,8000000,5000000,0,500000,'manual','Old receipt','old-receiver','Old receiver')",
    )
    .bind(cycle)
    .execute(&setup)
    .await
    .unwrap();
    assert!(bins.detail(bin_code).await.unwrap()["cycle"]["receipt"]["warehouse"].is_null());
    assert_eq!(
        bins.reset(bin_code, cycle, &receiver).await,
        Err(WasteBinError::WarehouseRequired)
    );
    for _ in 0..2 {
        let located = bins
            .record_legacy_destination(bin_code, cycle, destination, &receiver)
            .await
            .unwrap();
        assert_eq!(
            located["cycle"]["receipt"]["received_by_ref"],
            "old-receiver"
        );
        assert_eq!(located["cycle"]["receipt"]["warehouse"], "Chiqindi A");
    }
    bins.reset(bin_code, cycle, &receiver).await.unwrap();
    let stock = bins.warehouses(Some(&receiver.ref_)).await.unwrap();
    assert_eq!(stock["warehouses"][0]["on_hand_kg"].as_f64(), Some(21.0));
    assert_eq!(stock["warehouses"][0]["receipt_count"].as_i64(), Some(2));

    verify_legacy_bin_access(&bins, &receiver).await;
    verify_bin_race_and_scope(&bins, &runtime, &receiver, bin_code).await;
    runtime.close().await;
    setup.close().await;
    sqlx::query(&format!("DROP DATABASE {db_name}"))
        .execute(&admin)
        .await
        .unwrap();
    admin.close().await;
}

async fn verify_legacy_bin_access(bins: &PostgresWasteBinStore, receiver: &QueueActionActor) {
    const APPARATUS: &str = "apparatus:default:asset-012";
    let owner = actor("aparatchi", "old-operator");
    let other = actor("aparatchi", "another-operator");
    let empty = bins.detail("OLD-EMPTY").await.unwrap();
    assert_eq!(empty["name"], "OLD-EMPTY");
    assert_eq!(
        bins.assign("OLD-EMPTY", APPARATUS, &owner).await,
        Err(WasteBinError::Forbidden),
    );
    assert_eq!(
        bins.active_for_operator(APPARATUS, &other).await.unwrap()["bin"]["code"],
        "OLD-ACTIVE",
    );
    assert_eq!(
        bins.active_for_operator(APPARATUS, &owner).await.unwrap()["bin"]["code"],
        "OLD-ACTIVE",
    );
    bins.submit("OLD-ACTIVE", "old-waste-cycle", None, &other)
        .await
        .unwrap();
    let access = bin_access("Eski bo‘sh quti", &[APPARATUS]);
    let configured = bins
        .configure("OLD-EMPTY", None, None, &access, receiver)
        .await
        .unwrap();
    assert_eq!(configured["qr_payload"], empty["qr_payload"]);
    bins.assign("OLD-EMPTY", APPARATUS, &owner).await.unwrap();
}

async fn verify_bin_race_and_scope(
    bins: &PostgresWasteBinStore,
    runtime: &PgPool,
    receiver: &QueueActionActor,
    available_code: &str,
) {
    const FIRST: &str = "apparatus:default:asset-010";
    const SECOND: &str = "apparatus:default:asset-011";
    const THIRD: &str = "apparatus:default:asset-012";
    let ali = actor("aparatchi", "operator-ali");
    let vali = actor("aparatchi", "operator-vali");
    let access = bin_access("Umumiy plyonka", &[FIRST, SECOND]);
    let (bin, replay) = tokio::join!(
        bins.register("shared-registration", 4.0, None, &access, receiver),
        bins.register("shared-registration", 4.0, None, &access, receiver),
    );
    let bin = bin.unwrap();
    assert_eq!(bin, replay.unwrap());
    assert_eq!(bin["name"], "Umumiy plyonka");
    assert_eq!(bin["tolerance_kg"], 0.5);
    assert_eq!(
        bins.register("shared-registration", 5.0, None, &access, receiver)
            .await,
        Err(WasteBinError::Conflict)
    );
    let shared_code = bin["code"].as_str().unwrap();
    let access = bin_access("Plyonka qutisi", &[FIRST, SECOND]);
    assert_eq!(
        bins.configure(shared_code, None, None, &access, &ali).await,
        Err(WasteBinError::Forbidden),
    );
    let edited = bins
        .configure(shared_code, None, None, &access, receiver)
        .await
        .unwrap();
    assert_eq!(edited["name"], "Plyonka qutisi");
    assert_eq!(edited["qr_payload"], bin["qr_payload"]);
    // A bin configured by the old app already has an apparatus assignment.
    sqlx::query(
        "INSERT INTO mini_waste_bin_operators (bin_code, operator_role, operator_ref)
         VALUES ($1, $2, $3)",
    )
    .bind(shared_code)
    .bind(&ali.role)
    .bind(&ali.ref_)
    .execute(runtime)
    .await
    .unwrap();

    let private = bins
        .register(
            "private-registration",
            4.0,
            None,
            &bin_access("Uchinchi apparat", &[THIRD]),
            receiver,
        )
        .await
        .unwrap();
    let private_code = private["code"].as_str().unwrap();
    let first_only = bins
        .register(
            "first-only-registration",
            4.0,
            None,
            &bin_access("Faqat birinchi apparat", &[FIRST]),
            receiver,
        )
        .await
        .unwrap();
    let first_only_code = first_only["code"].as_str().unwrap();
    for (apparatus, expected) in [
        (FIRST, &[available_code, first_only_code, shared_code][..]),
        (SECOND, &[shared_code][..]),
    ] {
        let list = bins
            .list_for_operator(Some("empty"), apparatus)
            .await
            .unwrap();
        let mut codes: Vec<_> = list["bins"]
            .as_array()
            .unwrap()
            .iter()
            .map(|bin| {
                assert!(bin.get("apparatus_ids").is_none());
                bin["code"].as_str().unwrap()
            })
            .collect();
        codes.sort_unstable();
        let mut expected = expected.to_vec();
        expected.sort_unstable();
        assert_eq!(codes, expected);
    }
    assert_eq!(
        bins.assign(first_only_code, SECOND, &ali).await,
        Err(WasteBinError::Forbidden),
    );
    assert_eq!(
        bins.assign(bin["qr_payload"].as_str().unwrap(), THIRD, &vali).await,
        Err(WasteBinError::Forbidden),
    );
    assert_eq!(
        bins.detail_for_operator(shared_code, None, THIRD).await,
        Err(WasteBinError::NotFound),
    );

    let (first, second) = tokio::join!(
        bins.assign(shared_code, FIRST, &ali),
        bins.assign(shared_code, SECOND, &vali),
    );
    let (held, apparatus, other_apparatus, holder, peer) = match (first, second) {
        (Ok(bin), Err(WasteBinError::Conflict)) => (bin, FIRST, SECOND, &ali, &vali),
        (Err(WasteBinError::Conflict), Ok(bin)) => (bin, SECOND, FIRST, &vali, &ali),
        unexpected => panic!("expected exactly one reservation: {unexpected:?}"),
    };
    let cycle = held["cycle"]["id"].as_str().unwrap();
    assert_eq!(
        bins.assign(shared_code, apparatus, holder).await.unwrap()["cycle"]["id"],
        cycle
    );
    let handed_over = bins.assign(shared_code, apparatus, peer).await.unwrap();
    assert_eq!(handed_over["cycle"]["id"], cycle);
    assert_eq!(handed_over["cycle"]["opened_by_ref"], holder.ref_);
    assert_eq!(
        bins.detail_for_operator(shared_code, None, other_apparatus).await,
        Err(WasteBinError::NotFound),
    );
    assert_eq!(
        bins.submit(shared_code, cycle, Some(private_code), holder).await,
        Err(WasteBinError::Forbidden),
    );
    assert_eq!(
        bins.active_for_operator(apparatus, holder).await.unwrap()["bin"]["cycle"]["id"],
        cycle
    );
    assert_eq!(
        bins.active_for_operator(apparatus, peer).await.unwrap()["bin"]["cycle"]["id"],
        cycle
    );
    let deposits = [(holder, "Plyonka qirqimi", 3.25), (peer, "Brak plyonka", 1.75)];
    for (operator, reason, kg) in deposits {
        seed_reported_waste(runtime, cycle, apparatus, operator, reason, kg).await;
    }
    let detail = bins.detail(shared_code).await.unwrap();
    let entries = detail["cycle"]["entries"].as_array().unwrap();
    assert_eq!(detail["cycle"]["expected_kg"], 5.0);
    assert_eq!(entries.len(), 2);
    for (operator, reason, kg) in deposits {
        let entry = entries
            .iter()
            .find(|entry| entry["actor_ref"] == operator.ref_)
            .unwrap();
        assert_eq!(entry["reason"], reason);
        assert_eq!(entry["kg"], kg);
    }
    let next = bins
        .register("replacement-registration", 4.0, None, &access, receiver)
        .await
        .unwrap();
    let next_code = next["code"].as_str().unwrap();
    let replaced = bins
        .submit(shared_code, cycle, Some(next_code), peer)
        .await
        .unwrap();
    assert_eq!(replaced["replacement"]["code"], next_code);
    assert_eq!(replaced["cycle"]["sealed_by_ref"], peer.ref_);
    assert_eq!(
        bins.submit(shared_code, cycle, Some(next_code), holder)
            .await,
        Err(WasteBinError::Conflict),
    );
}
