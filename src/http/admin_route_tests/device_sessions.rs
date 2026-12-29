use super::*;
use serde_json::{Value, json};

const PATH: &str = "/v1/mobile/auth/devices";

async fn login_device(router: &axum::Router, id: &str) -> String {
    let mut req = request_with_body(
        "POST",
        "/v1/mobile/auth/login",
        "",
        r#"{"phone":"+998880000000","code":"19621978"}"#,
    );
    req.extensions_mut()
        .insert("192.0.2.8:5555".parse::<std::net::SocketAddr>().unwrap());
    req.headers_mut()
        .insert("x-forwarded-for", "203.0.113.10".parse().unwrap());
    let info = json!({"id":id,"model":"Galaxy A55","os":"Android 15","app_version":"2.3.0"});
    use base64::Engine;
    req.headers_mut().insert(
        "x-accord-device",
        base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(info.to_string())
            .parse()
            .unwrap(),
    );
    let response = router.clone().oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    json_body(response).await["token"]
        .as_str()
        .unwrap()
        .to_owned()
}

async fn manage(router: &axum::Router, token: &str, body: Value, expected: StatusCode) -> Value {
    let req = if body.is_null() {
        request("GET", PATH, token)
    } else {
        request_with_body("POST", PATH, token, &body.to_string())
    };
    let response = router.clone().oneshot(req).await.unwrap();
    assert_eq!(response.status(), expected);
    json_body(response).await
}

#[tokio::test]
async fn device_sessions_are_admin_scoped_and_individually_revocable() {
    let state = test_state();
    let router = build_router(state.clone());
    let other = session_for(&state, PrincipalRole::Admin, "other").await;
    let worker = session(&state, PrincipalRole::Aparatchi).await;
    let a = "device_11111111111111111111111111111111";
    let b = "device_22222222222222222222222222222222";
    let current = login_device(&router, a).await;
    let duplicate = login_device(&router, a).await;
    let remote = login_device(&router, b).await;
    let ok = StatusCode::OK;
    let list = manage(&router, &current, Value::Null, ok).await;
    let rows = list["sessions"].as_array().unwrap();
    assert_eq!(rows.len(), 3);
    assert!(!list.to_string().contains(&current));
    assert!(!list.to_string().contains(a));
    let here = rows.iter().find(|r| r["current"] == true).unwrap();
    assert_eq!(here["model"], "Galaxy A55");
    assert_eq!(here["ip"], "192.0.2.8");
    assert!(here["created_at"].is_string() && here["last_active"].is_string());
    let there = rows
        .iter()
        .find(|r| r["device_id"] != here["device_id"])
        .unwrap();
    let revoke = json!({"action":"revoke_session","session_id":there["session_id"]});
    manage(&router, &worker, revoke.clone(), StatusCode::FORBIDDEN).await;
    manage(&router, &other, revoke.clone(), StatusCode::NOT_FOUND).await;
    state.sessions.get(&remote).await.unwrap();
    let mut rename = json!({"action":"rename","device_id":there["device_id"],"name":"   "});
    manage(&router, &current, rename.clone(), StatusCode::BAD_REQUEST).await;
    rename["name"] = json!("Doston");
    manage(&router, &current, rename, ok).await;
    manage(&router, &current, revoke, ok).await;
    assert!(state.sessions.get(&remote).await.is_err());
    let new = login_device(&router, b).await;
    let list = manage(&router, &current, Value::Null, ok).await;
    assert!(
        list["sessions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["name"] == "Doston")
    );
    manage(&router, &current, json!({"action":"revoke_others"}), ok).await;
    assert!(state.sessions.get(&new).await.is_err());
    state.sessions.get(&duplicate).await.unwrap();
    manage(&router, &current, json!({"action":"revoke_all"}), ok).await;
    for token in [&current, &duplicate] {
        assert!(state.sessions.get(token).await.is_err());
    }
    for token in [&other, &worker] {
        state.sessions.get(token).await.unwrap();
    }
}

#[tokio::test]
async fn device_sessions_survive_restart_and_revoke_whole_device() {
    for lmdb in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let open = || {
            if lmdb {
                SessionManager::lmdb(dir.path().join("sessions"), 1024 * 1024, None).unwrap()
            } else {
                SessionManager::persistent(dir.path().join("sessions.json"), None)
            }
        };
        let mut state = test_state();
        state.sessions = open();
        let legacy = session(&state, PrincipalRole::Admin).await;
        let router = build_router(state);
        let id = "device_00000000000000000000000000000000";
        let first = login_device(&router, id).await;
        let second = login_device(&router, id).await;
        let list = manage(&router, &first, Value::Null, StatusCode::OK).await;
        let public = &list["sessions"][0]["device_id"];
        manage(
            &router,
            &first,
            json!({"action":"rename","device_id":public,"name":"Ali"}),
            StatusCode::OK,
        )
        .await;
        drop(router);
        let mut state = test_state();
        state.sessions = open();
        let router = build_router(state.clone());
        let list = manage(&router, &first, Value::Null, StatusCode::OK).await;
        assert_eq!(list["sessions"][0]["name"], "Ali");
        assert_eq!(list["sessions"][0]["model"], "Galaxy A55");
        let result = manage(
            &router,
            &first,
            json!({"action":"revoke_device","device_id":public}),
            StatusCode::OK,
        )
        .await;
        assert_eq!(result["current_revoked"], true);
        assert!(state.sessions.get(&first).await.is_err());
        assert!(state.sessions.get(&second).await.is_err());
        state.sessions.get(&legacy).await.unwrap();
    }
}

struct AdminPassword(Mutex<String>);
#[async_trait]
impl AdminAccessStateLookup for AdminPassword {
    async fn states_for_refs(
        &self,
        _: &[&str],
    ) -> Result<BTreeMap<String, AdminAccessState>, AuthPortError> {
        Ok(BTreeMap::from([(
            "admin".into(),
            AdminAccessState {
                custom_code: self.0.lock().await.clone(),
                blocked: false,
                removed: false,
            },
        )]))
    }
}

#[tokio::test]
async fn device_sessions_password_reset_invalidates_cached_bearer_digest_and_live_ticket() {
    use crate::core::{
        auth::password::hash_password_sync,
        session::{
            scoped_ticket::{TicketScope, issue_ticket},
            session_digest,
        },
    };
    let mut state = test_state();
    let password = Arc::new(AdminPassword(Mutex::new(
        hash_password_sync("old-test").unwrap(),
    )));
    let auth = state
        .auth
        .clone()
        .with_access_state_lookup(password.clone());
    state.sessions = state.sessions.with_admin_auth(auth);
    let token = session(&state, PrincipalRole::Admin).await;
    let ticket = issue_ticket(&token, TicketScope::Live { path: "/test" });
    let digest = session_digest(&token);
    let actor = state.sessions.get(&token).await.unwrap();
    state.sessions.get_by_digest(&digest).await.unwrap();
    *password.0.lock().await = hash_password_sync("new-test").unwrap();
    assert!(state.sessions.get(&token).await.is_err());
    assert!(state.sessions.get_by_digest(&digest).await.is_err());
    assert!(
        state
            .sessions
            .resolve_ticket(&ticket, TicketScope::Live { path: "/test" })
            .await
            .is_err()
    );
    assert!(
        state
            .sessions
            .create_with_device(actor.clone(), Default::default(), Some("old-test"))
            .await
            .is_err()
    );
    let fresh = state
        .sessions
        .create_with_device(actor, Default::default(), Some("new-test"))
        .await
        .unwrap();
    state.sessions.get(&fresh).await.unwrap();
}
