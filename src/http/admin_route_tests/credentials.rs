use super::*;
use crate::core::auth::credentials::{Change, ChangeError, CredentialStore};
use serde_json::{Value, json};

struct MemoryCredentials(WorkerService, Arc<FakeAdminStatePort>);

#[async_trait]
impl CredentialStore for MemoryCredentials {
    async fn change(&self, change: &Change) -> Result<(), ChangeError> {
        let mut state = self.1.state(&change.id).await.unwrap();
        if state.custom_code != change.old_hash {
            return Err(ChangeError::Stale);
        }
        if change.old_phone != change.phone {
            self.0
                .update_worker_phone(WorkerUpsert {
                    id: change.id.clone(),
                    name: String::new(),
                    level: String::new(),
                    phone: change.phone.clone(),
                })
                .await
                .map_err(|_| ChangeError::Duplicate)?;
        }
        if let Some(hash) = &change.new_hash {
            state.custom_code = hash.clone();
            self.1.put_state(&change.id, state).await.unwrap();
        }
        Ok(())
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

#[tokio::test]
async fn worker_edits_own_login_in_place_and_keeps_identity() {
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
