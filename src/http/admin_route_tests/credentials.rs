use super::*;
use crate::core::auth::credentials::{Change, ChangeError, CommitCredentials, CredentialStore};
use serde_json::{Value, json};

struct MemoryCredentials(WorkerService, Arc<FakeAdminStatePort>);

#[async_trait]
impl CredentialStore for MemoryCredentials {
    async fn prepare(&self, change: &Change) -> Result<CommitCredentials, ChangeError> {
        let mut state = self.1.state(&change.id).await.unwrap();
        if state.custom_code != change.old_hash {
            return Err(ChangeError::Stale);
        }
        let workers = self.0.clone();
        let accounts = self.1.clone();
        let id = change.id.clone();
        let phone = (change.old_phone != change.phone).then(|| change.phone.clone());
        if let Some(target) = &phone
            && workers
                .workers("", 500)
                .await
                .unwrap()
                .iter()
                .any(|worker| {
                    worker.id != id
                        && crate::core::auth::service::normalize_phone(&worker.phone)
                            .as_ref()
                            .ok()
                            == Some(target)
                })
        {
            return Err(ChangeError::Duplicate);
        }
        let hash = change.new_hash.clone();
        Ok(Box::pin(async move {
            if let Some(phone) = phone {
                workers
                    .update_worker_phone(WorkerUpsert {
                        id: id.clone(),
                        name: String::new(),
                        level: String::new(),
                        phone,
                    })
                    .await
                    .map_err(|_| ChangeError::Duplicate)?;
            }
            if let Some(hash) = hash {
                state.custom_code = hash;
                accounts.put_state(&id, state).await.unwrap();
            }
            Ok(())
        }))
    }
}

async fn call(router: &axum::Router, token: &str, input: Value, expected: u16) -> Value {
    let (verb, path) = if token.is_empty() {
        ("POST", "/v1/mobile/auth/login")
    } else {
        ("PUT", "/v1/mobile/profile/credentials")
    };
    let response = router
        .clone()
        .oneshot(request_with_body(verb, path, token, &input.to_string()))
        .await
        .unwrap();
    let actual = response.status().as_u16();
    let body = json_body(response).await;
    assert_eq!(actual, expected, "{path} error={}", body["error"]);
    body
}

async fn worker_fixture() -> (AppState, Arc<FakeAdminStatePort>) {
    let mut state = test_state();
    let accounts = Arc::new(FakeAdminStatePort::new());
    state.auth = state
        .auth
        .with_worker_dependencies(Arc::new(state.workers.clone()), accounts.clone());
    state.credentials = Some(Arc::new(MemoryCredentials(
        state.workers.clone(),
        accounts.clone(),
    )));
    for (id, phone) in [("self", "901112233"), ("other", "+998901112234")] {
        state
            .workers
            .upsert_worker(WorkerUpsert {
                id: id.into(),
                name: id.into(),
                phone: phone.into(),
                level: "Master".into(),
            })
            .await
            .unwrap();
        accounts
            .put_state(
                id,
                AdminState {
                    custom_code: crate::core::auth::password::hash_password_sync("401234").unwrap(),
                    assigned_item_codes: vec!["keep".into()],
                    ..Default::default()
                },
            )
            .await
            .unwrap();
    }
    (state, accounts)
}

#[tokio::test]
async fn failed_session_revocation_leaves_the_login_unchanged() {
    let (mut state, accounts) = worker_fixture().await;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("sessions.json");
    state.sessions = SessionManager::persistent(path.clone(), None);
    let workers = state.workers.clone();
    let sessions = state.sessions.clone();
    let router = build_router(state);
    let first = call(
        &router,
        "",
        json!({"phone":"901112233","code":"401234"}),
        200,
    )
    .await;
    let token = first["token"].as_str().unwrap();
    let original = accounts.state("self").await.unwrap().custom_code;
    let snapshot = std::fs::read(&path).unwrap();
    // The current token is cached. Only the persistent revocation should fail.
    std::fs::write(&path, b"invalid fixture").unwrap();
    let response = router
        .clone()
        .oneshot(request_with_body(
            "PUT",
            "/v1/mobile/profile/credentials",
            token,
            &json!({"code":"401234","phone":"901112235","new_code":"40123456"}).to_string(),
        ))
        .await
        .unwrap();
    std::fs::write(path, snapshot).unwrap();
    assert_eq!(
        workers.workers_by_ids(&["self".into()]).await.unwrap()[0].phone,
        "901112233"
    );
    assert!(original == accounts.state("self").await.unwrap().custom_code);
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(sessions.get(token).await.unwrap().ref_, "self");
    call(
        &router,
        "",
        json!({"phone":"901112233","code":"401234"}),
        200,
    )
    .await;
}

#[tokio::test]
async fn worker_edits_own_login_in_place_and_keeps_identity() {
    let (state, accounts) = worker_fixture().await;
    let sessions = state.sessions.clone();
    let workers = state.workers.clone();
    let router = build_router(state);
    let original = json!({"phone":"901112233","code":"401234"});
    let first = call(&router, "", original.clone(), 200).await;
    let token = first["token"].as_str().unwrap();
    for (body, status) in [
        (json!({"code":"409999","phone":"901112235"}), 403),
        (
            json!({"code":"401234","phone":"901112235","ref":"other"}),
            400,
        ),
        (json!({"code":"401234","new_code":"50123456"}), 400),
        (json!({"code":"401234","new_code":"4012"}), 400),
        (json!({"code":"401234","phone":"++123456789"}), 400),
        (
            json!({"code":"401234","phone":"901112234","new_code":"40123456"}),
            409,
        ),
    ] {
        call(&router, token, body, status).await;
    }
    let old = call(&router, "", original.clone(), 200).await;
    let second = call(
        &router,
        token,
        json!({"code":"401234","phone":"+998 90 111 22 35","new_code":"40123456"}),
        200,
    )
    .await;
    assert_eq!(second["profile"]["ref"], "self");
    assert_eq!(second["profile"]["phone"], "+998901112235");
    assert_eq!(second["profile"]["role"], first["profile"]["role"]);
    assert!(sessions.get(token).await.is_err());
    assert!(sessions.get(old["token"].as_str().unwrap()).await.is_err());
    call(&router, "", original, 401).await;
    call(
        &router,
        "",
        json!({"phone":"901112235","code":"401234"}),
        401,
    )
    .await;
    let third = call(
        &router,
        second["token"].as_str().unwrap(),
        json!({"code":"40123456","new_code":"40876543"}),
        200,
    )
    .await;
    call(
        &router,
        "",
        json!({"phone":"901112235","code":"40123456"}),
        401,
    )
    .await;
    let fourth = call(
        &router,
        third["token"].as_str().unwrap(),
        json!({"code":"40876543","phone":"901112236"}),
        200,
    )
    .await;
    assert_eq!(fourth["profile"]["ref"], "self");
    assert_eq!(
        call(
            &router,
            "",
            json!({"phone":"901112236","code":"40876543"}),
            200
        )
        .await["profile"]["ref"],
        "self"
    );
    assert_eq!(
        call(
            &router,
            "",
            json!({"phone":"901112234","code":"401234"}),
            200
        )
        .await["profile"]["ref"],
        "other"
    );
    assert_eq!(
        workers.workers_by_ids(&["self".into()]).await.unwrap()[0].level,
        "Master"
    );
    assert_eq!(
        accounts.state("self").await.unwrap().assigned_item_codes,
        ["keep"]
    );
    assert_eq!(accounts.access_code("self").await.unwrap(), "");
}

#[tokio::test]
async fn editing_one_employee_never_rotates_another_or_an_admin() {
    let (state, accounts) = worker_fixture().await;
    let sessions = state.sessions.clone();
    let admin = json!({"phone":state.config.admin_phone,"code":state.config.admin_code});
    let router = build_router(state);
    let admin_token = call(&router, "", admin.clone(), 200).await;
    call(
        &router,
        admin_token["token"].as_str().unwrap(),
        json!({"code":admin["code"],"phone":"901112238"}),
        403,
    )
    .await;
    let self_login = call(
        &router,
        "",
        json!({"phone":"901112233","code":"401234"}),
        200,
    )
    .await;
    let other = call(
        &router,
        "",
        json!({"phone":"901112234","code":"401234"}),
        200,
    )
    .await;
    let token = other["token"].as_str().unwrap();
    let collision = call(
        &router,
        token,
        json!({"code":"401234","phone":"+998901112233"}),
        409,
    )
    .await;
    assert_eq!(collision["error"], "phone_in_use");
    call(
        &router,
        token,
        json!({"code":"401234","new_code":"40123456"}),
        200,
    )
    .await;
    assert_eq!(
        sessions
            .get(self_login["token"].as_str().unwrap())
            .await
            .unwrap()
            .ref_,
        "self"
    );
    assert!(sessions.get(token).await.is_err());
    assert!(
        sessions
            .get(admin_token["token"].as_str().unwrap())
            .await
            .is_ok()
    );
    let mut blocked = accounts.state("self").await.unwrap();
    blocked.blocked = true;
    accounts.put_state("self", blocked).await.unwrap();
    call(
        &router,
        self_login["token"].as_str().unwrap(),
        json!({"code":"401234","phone":"901112239"}),
        403,
    )
    .await;
}

#[tokio::test]
async fn simultaneous_edits_only_accept_one_confirmation() {
    let (state, _) = worker_fixture().await;
    let router = build_router(state);
    let first = call(
        &router,
        "",
        json!({"phone":"901112233","code":"401234"}),
        200,
    )
    .await;
    let token = first["token"].as_str().unwrap();
    let update = |new_code: &str| {
        router.clone().oneshot(request_with_body(
            "PUT",
            "/v1/mobile/profile/credentials",
            token,
            &json!({"code":"401234","new_code":new_code}).to_string(),
        ))
    };
    let (one, two) = tokio::join!(update("40123456"), update("40234567"));
    let (one, two) = (one.unwrap().status(), two.unwrap().status());
    assert!(matches!(
        (one.as_u16(), two.as_u16()),
        (200, 401 | 403 | 409) | (401 | 403 | 409, 200)
    ));
    let (used, unused) = if one == StatusCode::OK {
        ("40123456", "40234567")
    } else {
        ("40234567", "40123456")
    };
    call(&router, "", json!({"phone":"901112233","code":unused}), 401).await;
    let active = call(&router, "", json!({"phone":"901112233","code":used}), 200).await;
    assert_eq!(active["profile"]["ref"], "self");
}
