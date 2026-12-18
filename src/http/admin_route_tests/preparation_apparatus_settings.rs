use super::*;
use crate::core::authz::RoleAssignmentUpsert;
use crate::core::workers::WorkerUpsert;
use crate::db::postgres::{
    apply_postgres_migrations_through_version, canonical_apparatus_service,
    postgres_test_database_options,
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
    apply_postgres_migrations_through_version(&pool, "0228")
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO mini_system_users (id, role, name, phone) VALUES
         ('prep-settings', 'tayyorlov_masteri', 'Master', '901234567'),
         ('prep-other', 'tayyorlov_masteri', 'Other', '901234568'),
         ('prep-successor', 'tayyorlov_masteri', 'Successor', '901234569')",
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO mini_workers (id, name, level, preparation_owner_ref)
         VALUES ('legacy-prep', 'Avvalgi ishchi', '3 - darajali', 'prep-settings')",
    )
    .execute(&pool)
    .await
    .unwrap();
    apply_postgres_migrations_through_version(&pool, "0238")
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
    state.workers = crate::core::workers::WorkerService::new(std::sync::Arc::new(
        crate::db::postgres_worker::PostgresWorkerStore::new(runtime.clone()),
    ));
    let preparation = PostgresPreparationStore::new(runtime);
    state.auth = state.auth.clone().with_preparation_worker_lookup(std::sync::Arc::new(preparation.clone()));
    state.preparation = Some(preparation);
    let master = session_for(&state, PrincipalRole::TayyorlovMasteri, "prep-settings").await;
    let second_device = session_for(&state, PrincipalRole::TayyorlovMasteri, "prep-settings").await;
    let other = session_for(&state, PrincipalRole::TayyorlovMasteri, "prep-other").await;
    let successor = session_for(&state, PrincipalRole::TayyorlovMasteri, "prep-successor").await;
    let admin = session_for(&state, PrincipalRole::Admin, "admin").await;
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
        json!({"settings":{"worker_required":true,"roll_limits":crate::core::preparation::default_roll_limits()}})
    );
    let workers = router
        .clone()
        .oneshot(request("GET", WORKERS, &second_device))
        .await
        .unwrap();
    assert_eq!(workers.status(), StatusCode::OK);
    let workers = json_body(workers).await;
    assert_eq!(workers["workers"].as_array().unwrap().len(), 1);
    assert_eq!(workers["workers"][0]["id"], "legacy-prep");
    assert_eq!(workers["renameable_worker_ids"], json!(["legacy-prep"]));

    let settings = json!({
        "mouth_width_mm": 1100.5, "worker_required": true,
        "variant_limit_m": 40000.0,
        "roll_limits":[{"micron":30,"max_metres":9500.0}],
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

    let mut negative_limit = settings.clone();
    negative_limit["variant_limit_m"] = json!(-1);
    let invalid = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            PATH,
            &master,
            &negative_limit.to_string(),
        ))
        .await
        .unwrap();
    assert_eq!(invalid.status(), StatusCode::BAD_REQUEST);

    for (token, expected) in [
        (&second_device, settings.clone()),
        (&other, json!({"roll_limits":crate::core::preparation::default_roll_limits()})),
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

    let response = router
        .clone()
        .oneshot(request_with_body(
            "PATCH",
            PATH,
            &other,
            r#"{"worker_required":true}"#,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let input = r#"{"request_id":"prep-test","name":"Yangi ishchi","level":"Master"}"#;
    let created = router
        .clone()
        .oneshot(request_with_body("POST", WORKERS, &master, input))
        .await
        .unwrap();
    assert_eq!(created.status(), StatusCode::OK);
    let created = json_body(created).await;
    let worker_id = created["worker"]["id"].as_str().unwrap();
    let replay = router
        .clone()
        .oneshot(request_with_body("POST", WORKERS, &master, input))
        .await
        .unwrap();
    assert_eq!(json_body(replay).await, created);
    let cross_master = router
        .clone()
        .oneshot(request("GET", WORKERS, &other))
        .await
        .unwrap();
    assert_eq!(
        json_body(cross_master).await,
        json!({"workers":[],"editable_worker_ids":[],"renameable_worker_ids":[],"login_worker_ids":[]})
    );
    let own = router
        .clone()
        .oneshot(request("GET", WORKERS, &second_device))
        .await
        .unwrap();
    let own = json_body(own).await;
    assert_eq!(own["workers"].as_array().unwrap().len(), 2);
    assert_eq!(
        own["editable_worker_ids"],
        json!(["legacy-prep", worker_id])
    );

    let worker_path = format!("{WORKERS}/{worker_id}");
    assert_eq!(own["login_worker_ids"], json!(["legacy-prep", worker_id]));
    check_worker_login(&router, &pool, &worker_path, &master, &other).await;
    let assigned_path = format!("{WORKERS}/prep-visible");
    for (token, path, expected) in [
        (&other, worker_path.as_str(), StatusCode::FORBIDDEN),
        (&master, assigned_path.as_str(), StatusCode::FORBIDDEN),
        (&second_device, worker_path.as_str(), StatusCode::OK),
    ] {
        let response = router
            .clone()
            .oneshot(request_with_body(
                "PATCH",
                path,
                token,
                r#"{"name":"Usta yordamchisi","level":"2 - darajali"}"#,
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), expected);
        if expected == StatusCode::OK {
            let edited = json_body(response).await;
            assert_eq!(edited["worker"]["name"], "Usta yordamchisi");
            assert_eq!(edited["worker"]["level"], "2 - darajali");
        }
    }

    for (method, path, body) in [
        (
            "POST",
            WORKERS,
            r#"{"request_id":"brigader","name":"Xodim","level":" brigader "}"#,
        ),
        ("PATCH", worker_path.as_str(), r#"{"level":"Brigader"}"#),
    ] {
        let response = router
            .clone()
            .oneshot(request_with_body(method, path, &master, body))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    const TEAMS: &str = "/v1/mobile/admin/preparation-teams";
    let denied = router
        .clone()
        .oneshot(request("GET", TEAMS, &master))
        .await
        .unwrap();
    assert_eq!(denied.status(), StatusCode::FORBIDDEN);
    let teams = router
        .clone()
        .oneshot(request("GET", TEAMS, &admin))
        .await
        .unwrap();
    assert_eq!(teams.status(), StatusCode::OK);
    let teams = json_body(teams).await;
    let first_team = teams["teams"][0]["id"].as_i64().unwrap();
    let general = router
        .clone()
        .oneshot(request("GET", "/v1/mobile/admin/workers", &admin))
        .await
        .unwrap();
    let general = json_body(general).await;
    assert_eq!(general.as_array().unwrap().len(), 2);
    assert!(
        general
            .as_array()
            .unwrap()
            .iter()
            .any(|worker| worker["id"] == "prep-visible")
    );

    let team_path = format!("{TEAMS}/{first_team}");
    let response = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            &team_path,
            &admin,
            r#"{"master_ref":"prep-successor","expected_master_ref":"prep-settings"}"#,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let response = router
        .clone()
        .oneshot(request_with_body(
            "PATCH",
            PATH,
            &successor,
            r#"{"worker_required":true}"#,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let lost = router
        .clone()
        .oneshot(request("GET", WORKERS, &master))
        .await
        .unwrap();
    assert_eq!(json_body(lost).await["workers"], json!([]));
    let inherited = router
        .clone()
        .oneshot(request("GET", WORKERS, &successor))
        .await
        .unwrap();
    assert_eq!(
        json_body(inherited).await["workers"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    let inherited_login = router
        .clone()
        .oneshot(request("GET", &format!("{worker_path}/login"), &successor))
        .await
        .unwrap();
    assert_eq!(inherited_login.status(), StatusCode::FORBIDDEN);

    let attach_path = format!("{TEAMS}/workers/prep-visible");
    let response = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            &attach_path,
            &admin,
            r#"{"master_ref":"prep-successor","expected_team_id":null,"level":"1 - darajali"}"#,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let rename = router
        .clone()
        .oneshot(request_with_body(
            "PATCH",
            &assigned_path,
            &successor,
            r#"{"name":"Global nomni almashtirish"}"#,
        ))
        .await
        .unwrap();
    assert_eq!(rename.status(), StatusCode::FORBIDDEN);
    let edit = router
        .clone()
        .oneshot(request_with_body(
            "PATCH",
            &assigned_path,
            &successor,
            r#"{"level":"2 - darajali"}"#,
        ))
        .await
        .unwrap();
    assert_eq!(edit.status(), StatusCode::OK);
    let global_level: String =
        sqlx::query_scalar("SELECT level FROM mini_workers WHERE id = 'prep-visible'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(global_level, "Master");

    let moved = router.clone().oneshot(request_with_body(
        "PUT", &attach_path, &admin,
        &json!({"master_ref":"prep-other","expected_team_id":first_team,"level":"2 - darajali"}).to_string(),
    )).await.unwrap();
    assert_eq!(moved.status(), StatusCode::OK);
    let stale_move = router.clone().oneshot(request_with_body(
        "PUT", &attach_path, &admin,
        &json!({"master_ref":"prep-successor","expected_team_id":first_team,"level":"2 - darajali"}).to_string(),
    )).await.unwrap();
    assert_eq!(stale_move.status(), StatusCode::CONFLICT);
    let other_workers = router
        .clone()
        .oneshot(request("GET", WORKERS, &other))
        .await
        .unwrap();
    assert_eq!(
        json_body(other_workers).await["workers"][0]["id"],
        "prep-visible"
    );
    let timeline: Vec<(i64, bool)> = sqlx::query_as(
        "SELECT team_id, ended_at IS NOT NULL FROM mini_preparation_team_memberships
         WHERE worker_id = 'prep-visible' ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(timeline.len(), 2);
    assert_eq!(timeline[0], (first_team, true));
    assert_ne!(timeline[1].0, first_team);
    assert!(!timeline[1].1);

    for (token, expected) in [
        (&customer, StatusCode::FORBIDDEN),
        (&master, StatusCode::OK),
    ] {
        let response = router
            .clone()
            .oneshot(request_with_body(
                "PATCH",
                PATH,
                token,
                r#"{"rezka_apparatus_enabled":true}"#,
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), expected);
    }
    let read = router
        .clone()
        .oneshot(request("GET", PATH, &other))
        .await
        .unwrap();
    assert!(json_body(read).await["settings"]["rezka_apparatus_enabled"].is_null());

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
    let denied_create = router
        .clone()
        .oneshot(request_with_body("POST", WORKERS, &master, input))
        .await
        .unwrap();
    assert_eq!(denied_create.status(), StatusCode::FORBIDDEN);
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
    updated["rezka_apparatus_enabled"] = json!(true);
    let read = router.clone().oneshot(request("GET", PATH, &second_device)).await.unwrap();
    assert_eq!(json_body(read).await, json!({"settings": updated}));

    let response = router
        .clone()
        .oneshot(request_with_body(
            "PATCH",
            PATH,
            &master,
            r#"{"rezka_apparatus_enabled":false}"#,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    updated["rezka_apparatus_enabled"] = json!(false);
    let read = router.oneshot(request("GET", PATH, &master)).await.unwrap();
    assert_eq!(json_body(read).await, json!({"settings": updated}));
}

async fn check_worker_login(
    router: &axum::Router,
    pool: &sqlx::PgPool,
    worker: &str,
    master: &str,
    other: &str,
) {
    let path = format!("{worker}/login");
    let send = |method: &str, uri: &str, token: &str, body: &str| {
        router.clone().oneshot(request_with_body(method, uri, token, body))
    };
    for (token, expected) in [(master, StatusCode::OK), (other, StatusCode::FORBIDDEN)] {
        assert_eq!(send("GET", &path, token, "").await.unwrap().status(), expected);
    }
    let set_phone = r#"{"action":"phone","phone":"90 123 88 22"}"#;
    assert_eq!(send("PATCH", &path, other, set_phone).await.unwrap().status(), StatusCode::FORBIDDEN);
    let phone = send("PATCH", &path, master, set_phone).await.unwrap();
    assert_eq!(phone.status(), StatusCode::OK);
    let phone = json_body(phone).await;
    assert_eq!(phone["profile"]["phone"], "+998901238822");
    assert_eq!(phone["profile"]["login_enabled"], false);

    let generate = r#"{"action":"generate"}"#;
    let generated = send("PATCH", &path, master, generate).await.unwrap();
    assert_eq!(generated.status(), StatusCode::OK);
    assert_eq!(generated.headers()[header::CACHE_CONTROL], "private, no-store");
    let generated = json_body(generated).await;
    let code = generated["code"].as_str().unwrap();
    assert!(code.starts_with("97") && code.len() == 12);
    let response = send("GET", &path, master, "").await.unwrap();
    assert_eq!(response.headers()[header::CACHE_CONTROL], "private, no-store");
    let profile = json_body(response).await;
    assert_eq!(profile["profile"]["login_enabled"], true);
    assert_eq!(profile["code"], code);
    let denied = send("GET", &path, other, "").await.unwrap();
    assert_eq!(denied.status(), StatusCode::FORBIDDEN);
    assert_eq!(json_body(denied).await["code"], "preparation_scope");

    let login_path = "/v1/mobile/auth/login";
    let input = json!({"phone":"+998901238822","code":code}).to_string();
    let login = send("POST", login_path, "", &input).await.unwrap();
    assert_eq!(login.status(), StatusCode::OK);
    let login = json_body(login).await;
    assert_eq!(login["profile"]["role"], "tayyorlov_ishchisi");
    assert_eq!(login["capabilities"], json!([]));
    let token = login["token"].as_str().unwrap();
    assert_eq!(send("GET", "/v1/mobile/me", token, "").await.unwrap().status(), StatusCode::OK);
    assert_eq!(send("GET", "/v1/mobile/preparation/snapshot", token, "").await.unwrap().status(), StatusCode::FORBIDDEN);

    let rotated = send("PATCH", &path, master, generate).await.unwrap();
    assert_eq!(rotated.status(), StatusCode::OK);
    assert_eq!(send("POST", login_path, "", &input).await.unwrap().status(), StatusCode::UNAUTHORIZED);
    assert_eq!(send("GET", "/v1/mobile/me", token, "").await.unwrap().status(), StatusCode::UNAUTHORIZED);
    let rotated = json_body(rotated).await;
    let profile = json_body(send("GET", &path, master, "").await.unwrap()).await;
    assert_eq!(profile["code"], rotated["code"]);
    let new_input = json!({"phone":"+998901238822","code":rotated["code"]}).to_string();
    let login = send("POST", login_path, "", &new_input).await.unwrap();
    assert_eq!(login.status(), StatusCode::OK);
    let login = json_body(login).await;
    let token = login["token"].as_str().unwrap();

    let disabled = send("PATCH", &path, master, r#"{"action":"disable"}"#).await.unwrap();
    assert_eq!(disabled.status(), StatusCode::OK);
    let disabled = json_body(disabled).await;
    assert_eq!(disabled["profile"]["login_enabled"], false);
    assert!(disabled.get("code").is_none());
    assert_eq!(send("POST", login_path, "", &new_input).await.unwrap().status(), StatusCode::UNAUTHORIZED);
    assert_eq!(send("GET", "/v1/mobile/me", token, "").await.unwrap().status(), StatusCode::UNAUTHORIZED);

    // An older credential has only a hash until the worker signs in with it.
    let legacy_code = "971234567890";
    let legacy_hash = crate::core::auth::password::hash_password(legacy_code.into()).await.unwrap();
    sqlx::query("UPDATE mini_preparation_worker_credentials SET credential_hash = $1 WHERE phone = $2")
        .bind(legacy_hash)
        .bind("+998901238822")
        .execute(pool)
        .await
        .unwrap();
    let profile = json_body(send("GET", &path, master, "").await.unwrap()).await;
    assert_eq!(profile["profile"]["login_enabled"], true);
    assert!(profile.get("code").is_none());

    let bad_input = json!({"phone":"+998901238822","code":"970000000000"}).to_string();
    assert_eq!(send("POST", login_path, "", &bad_input).await.unwrap().status(), StatusCode::UNAUTHORIZED);
    let profile = json_body(send("GET", &path, master, "").await.unwrap()).await;
    assert!(profile.get("code").is_none());

    let legacy_input = json!({"phone":"+998901238822","code":legacy_code}).to_string();
    assert_eq!(send("POST", login_path, "", &legacy_input).await.unwrap().status(), StatusCode::OK);
    let profile = json_body(send("GET", &path, master, "").await.unwrap()).await;
    assert_eq!(profile["code"], legacy_code);
}
