use super::*;
use crate::core::authz::RoleAssignmentUpsert;
use crate::core::workers::WorkerUpsert;
use crate::db::postgres::{
    apply_foundation_migration, apply_postgres_migrations_through_version,
    canonical_apparatus_service, postgres_test_database_options,
};
use crate::db::postgres_preparation::PostgresPreparationStore;
use serde_json::json;
use sqlx::postgres::PgPoolOptions;

#[tokio::test]
#[ignore = "requires MINI_ERP_TEST_ADMIN_DATABASE_URL; creates an isolated database"]
async fn preparation_apparatus_settings_persist_for_the_authenticated_master() {
    let url = std::env::var("MINI_ERP_TEST_ADMIN_DATABASE_URL").unwrap();
    let admin = sqlx::PgPool::connect(&url).await.unwrap();
    let db = format!(
        "mini_test_apparatus_settings_{:016x}",
        rand::random::<u64>()
    );
    sqlx::query(&format!("CREATE DATABASE {db}"))
        .execute(&admin)
        .await
        .unwrap();
    let result = tokio::spawn(check_settings(url, db.clone())).await;
    sqlx::query(&format!("DROP DATABASE {db} WITH (FORCE)"))
        .execute(&admin)
        .await
        .unwrap();
    result.unwrap();
}

async fn check_settings(url: String, db: String) {
    let options = postgres_test_database_options(&url, &db);
    let pool = sqlx::PgPool::connect_with(options.clone()).await.unwrap();
    apply_postgres_migrations_through_version(&pool, "0121")
        .await
        .unwrap();
    canonical_apparatus_service(pool.clone())
        .bootstrap_factory_defaults()
        .await
        .unwrap();
    apply_foundation_migration(&pool).await.unwrap();
    sqlx::query(
        "INSERT INTO mini_system_users (id, role, name, phone) VALUES
         ('prep-settings', 'tayyorlov_masteri', 'Master', '901234567'),
         ('prep-other', 'tayyorlov_masteri', 'Other', '901234568')",
    )
    .execute(&pool)
    .await
    .unwrap();

    let runtime = PgPoolOptions::new()
        .after_connect(|connection, _| {
            Box::pin(async move {
                sqlx::query("SET ROLE mini_rs_erp")
                    .execute(connection)
                    .await?;
                Ok(())
            })
        })
        .connect_with(options)
        .await
        .unwrap();
    let mut state = test_state();
    state.preparation = Some(PostgresPreparationStore::new(runtime));
    let master = session_for(&state, PrincipalRole::TayyorlovMasteri, "prep-settings").await;
    let second_device = session_for(&state, PrincipalRole::TayyorlovMasteri, "prep-settings").await;
    let other = session_for(&state, PrincipalRole::TayyorlovMasteri, "prep-other").await;
    let customer = session_for(&state, PrincipalRole::Customer, "customer").await;
    for (role, id, role_id, apparatus) in [
        (
            PrincipalRole::TayyorlovMasteri,
            "prep-settings",
            "tayyorlov_masteri",
            "apparatus:default:asset-001",
        ),
        (
            PrincipalRole::Aparatchi,
            "prep-visible",
            "aparatchi",
            "apparatus:default:asset-001",
        ),
        (
            PrincipalRole::Aparatchi,
            "prep-hidden",
            "aparatchi",
            "apparatus:default:asset-002",
        ),
    ] {
        if role == PrincipalRole::Aparatchi {
            state
                .workers
                .upsert_worker(WorkerUpsert {
                    id: id.into(),
                    name: id.into(),
                    phone: String::new(),
                    level: "Master".into(),
                })
                .await
                .unwrap();
        }
        state
            .admin
            .upsert_role_assignment(RoleAssignmentUpsert {
                principal_role: role,
                principal_ref: id.into(),
                role_id: role_id.into(),
                assigned_apparatus: vec![apparatus.into()],
                assigned_item_groups: vec![],
            })
            .await
            .unwrap();
    }
    let router = build_router(state);

    const PATH: &str = "/v1/mobile/preparation/apparatus-settings";
    const WORKERS: &str = "/v1/mobile/preparation/workers";
    for token in [&master, &customer] {
        let response = router
            .clone()
            .oneshot(request("GET", WORKERS, token))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }
    let enabled = router
        .clone()
        .oneshot(request_with_body(
            "PATCH",
            PATH,
            &master,
            r#"{"worker_required":true}"#,
        ))
        .await
        .unwrap();
    assert_eq!(enabled.status(), StatusCode::OK);
    let enabled_settings = router
        .clone()
        .oneshot(request("GET", PATH, &master))
        .await
        .unwrap();
    assert_eq!(
        json_body(enabled_settings).await,
        json!({"settings":{"worker_required":true}})
    );
    let workers = router
        .clone()
        .oneshot(request("GET", WORKERS, &second_device))
        .await
        .unwrap();
    assert_eq!(workers.status(), StatusCode::OK);
    let workers = json_body(workers).await;
    assert_eq!(workers["workers"].as_array().unwrap().len(), 1);
    assert_eq!(workers["workers"][0]["id"], "prep-visible");

    let settings = json!({
        "mouth_width_mm": 1100.5, "worker_required": true,
        "width_rules": [{"from_micron": 20.0, "to_micron": 30.0, "extra_mm": 40.0}]
    });
    for (token, expected) in [
        ("", StatusCode::UNAUTHORIZED),
        (&customer, StatusCode::FORBIDDEN),
        (&master, StatusCode::OK),
    ] {
        let response = router
            .clone()
            .oneshot(request_with_body("PUT", PATH, token, &settings.to_string()))
            .await
            .unwrap();
        assert_eq!(
            response.status(),
            expected,
            "{:?}",
            json_body(response).await
        );
    }

    let mut overlapping = settings.clone();
    overlapping["width_rules"] = json!([
        {"from_micron": 20.0, "to_micron": 30.0, "extra_mm": 40.0},
        {"from_micron": 30.0, "to_micron": 40.0, "extra_mm": 0.0}
    ]);
    let invalid = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            PATH,
            &master,
            &overlapping.to_string(),
        ))
        .await
        .unwrap();
    assert_eq!(invalid.status(), StatusCode::BAD_REQUEST);

    for (token, expected) in [
        (&second_device, settings.clone()),
        (&other, serde_json::Value::Null),
    ] {
        let response = router
            .clone()
            .oneshot(request("GET", PATH, token))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(json_body(response).await, json!({"settings": expected}));
    }

    let legacy_settings = settings.clone();
    let mut settings = legacy_settings.clone();
    settings.as_object_mut().unwrap().remove("mouth_width_mm");
    settings["mouth_width_min_m"] = json!(0.85);
    settings["mouth_width_max_m"] = json!(1.25);

    let mut reversed = settings.clone();
    reversed["mouth_width_min_m"] = json!(1.5);
    let mut missing_end = settings.clone();
    missing_end
        .as_object_mut()
        .unwrap()
        .remove("mouth_width_max_m");
    for invalid in [reversed, missing_end] {
        let response = router
            .clone()
            .oneshot(request_with_body(
                "PUT",
                PATH,
                &master,
                &invalid.to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }
    let response = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            PATH,
            &master,
            &settings.to_string(),
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let response = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            PATH,
            &master,
            &legacy_settings.to_string(),
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CONFLICT);

    let saved = router
        .clone()
        .oneshot(request_with_body(
            "PATCH",
            PATH,
            &second_device,
            r#"{"worker_required":false}"#,
        ))
        .await
        .unwrap();
    assert_eq!(saved.status(), StatusCode::OK);
    let denied = router
        .clone()
        .oneshot(request("GET", WORKERS, &master))
        .await
        .unwrap();
    assert_eq!(denied.status(), StatusCode::FORBIDDEN);
    let mut updated = settings;
    updated.as_object_mut().unwrap().remove("worker_required");
    let saved = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            PATH,
            &master,
            &updated.to_string(),
        ))
        .await
        .unwrap();
    assert_eq!(saved.status(), StatusCode::OK);
    updated["worker_required"] = json!(false);
    updated["mouth_width_mm"] = json!(1250.0);
    let read = router.oneshot(request("GET", PATH, &master)).await.unwrap();
    assert_eq!(json_body(read).await, json!({"settings": updated}));
}
