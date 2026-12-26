use super::*;
use crate::core::auth::google::{GoogleAuth, GoogleError, GoogleVerifier, Link, Links};
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode, jwk::Jwk};
use serde_json::{Value, json};

#[derive(Default)]
struct MemoryLinks(Mutex<Vec<Link>>);
#[async_trait]
impl Links for MemoryLinks {
    async fn for_subject(&self, sub: &str) -> Result<Vec<Link>, GoogleError> {
        Ok(self
            .0
            .lock()
            .await
            .iter()
            .filter(|l| l.subject == sub)
            .cloned()
            .collect())
    }
    async fn for_profile(
        &self,
        role: PrincipalRole,
        id: &str,
    ) -> Result<Option<Link>, GoogleError> {
        Ok(self
            .0
            .lock()
            .await
            .iter()
            .find(|l| l.role == role && l.id == id)
            .cloned())
    }
    async fn save(&self, link: &Link, expected: Option<&str>) -> Result<bool, GoogleError> {
        let mut entries = self.0.lock().await;
        let index = entries
            .iter()
            .position(|l| l.role == link.role && l.id == link.id);
        if index.map(|i| entries[i].revision.as_str()) != expected {
            return Ok(false);
        }
        if let Some(i) = index {
            entries.remove(i);
        }
        entries.push(link.clone());
        Ok(true)
    }
    async fn remove(&self, role: PrincipalRole, id: &str, rev: &str) -> Result<bool, GoogleError> {
        let mut entries = self.0.lock().await;
        let n = entries.len();
        entries.retain(|l| l.role != role || l.id != id || l.revision != rev);
        Ok(n != entries.len())
    }
}

const LOGIN: &str = "/v1/mobile/auth/google";
const PROFILE: &str = "/v1/mobile/profile/google";
const LEGACY: &str = "/v1/mobile/auth/login";

async fn call(
    router: &axum::Router,
    verb: &str,
    path: &str,
    token: &str,
    input: Value,
    status: u16,
) -> Value {
    let response = router
        .clone()
        .oneshot(request_with_body(verb, path, token, &input.to_string()))
        .await
        .unwrap();
    let actual = response.status().as_u16();
    let body = json_body(response).await;
    assert_eq!(actual, status, "{verb} {path} error={}", body["error"]);
    body
}

#[tokio::test]
async fn google_disabled_preserves_phone_login() {
    let state = test_state();
    let creds = json!({"phone":state.config.admin_phone,"code":state.config.admin_code});
    let router = build_router(state);
    call(&router, "POST", LOGIN, "", json!({}), 503).await;
    assert!(call(&router, "POST", LEGACY, "", creds, 200).await["token"].is_string());
}

#[tokio::test]
async fn google_signed_token_link_selection_replace_unlink_and_block() {
    // Ephemeral test key, never checked in. No Google endpoint or production DB.
    let pem = std::process::Command::new("openssl")
        .args(["genrsa", "2048"])
        .output()
        .unwrap();
    assert!(pem.status.success());
    let key = EncodingKey::from_rsa_pem(&pem.stdout).unwrap();
    let mut jwk = Jwk::from_encoding_key(&key, Algorithm::RS256).unwrap();
    jwk.common.key_id = Some("test".into());
    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some("test".into());
    let now = jsonwebtoken::get_current_timestamp();
    let claims = json!({"iss":"https://accounts.google.com","aud":"app","sub":"one","email":"worker@example.org","email_verified":true,"exp":now+3600,"iat":now});
    let sign = |c: &Value| encode(&header, c, &key).unwrap();
    let token = sign(&claims);
    let mut other = claims.clone();
    other["sub"] = json!("two");
    let second = sign(&other);
    let mut state = test_state();
    let accounts = Arc::new(FakeAdminStatePort::new());
    state.auth = state
        .auth
        .with_worker_dependencies(Arc::new(state.workers.clone()), accounts.clone());
    state.google_auth = Some(GoogleAuth {
        verifier: GoogleVerifier::offline("app", jwk),
        links: Arc::new(MemoryLinks::default()),
    });
    for (id, phone) in [("one", "901112233"), ("two", "901112234")] {
        state
            .workers
            .upsert_worker(WorkerUpsert {
                id: id.into(),
                phone: phone.into(),
                name: id.into(),
                level: "Master".into(),
            })
            .await
            .unwrap();
        accounts
            .put_state(
                id,
                AdminState {
                    custom_code: crate::core::auth::password::hash_password_sync("40123").unwrap(),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
    }
    let router = build_router(state);
    for (field, value) in [
        ("iss", json!("wrong")),
        ("aud", json!("wrong")),
        ("sub", json!("")),
        ("exp", json!(now - 60)),
        ("email_verified", json!(false)),
    ] {
        let mut bad = claims.clone();
        bad[field] = value;
        call(
            &router,
            "POST",
            LOGIN,
            "",
            json!({"id_token":sign(&bad)}),
            401,
        )
        .await;
    }
    let mut bad = token.clone();
    let i = bad.rfind('.').unwrap() + 1;
    bad.replace_range(i..i + 1, if &token[i..i + 1] == "A" { "B" } else { "A" });
    call(&router, "POST", LOGIN, "", json!({"id_token":bad}), 401).await;
    let login = json!({"id_token":token});
    call(&router, "POST", LOGIN, "", login.clone(), 403).await;
    let legacy = json!({"phone":"901112233","code":"40123"});
    let original = call(&router, "POST", LEGACY, "", legacy.clone(), 200).await;
    let bearer = original["token"].as_str().unwrap();
    let link = json!({"action":"link","id_token":token,"code":"40123"});
    call(&router, "PUT", PROFILE, "", link.clone(), 401).await;
    let mut wrong = link.clone();
    wrong["code"] = json!("40000");
    call(&router, "PUT", PROFILE, bearer, wrong, 403).await;
    let linked = call(&router, "PUT", PROFILE, bearer, link.clone(), 200).await;
    assert_eq!(
        linked,
        call(&router, "GET", PROFILE, bearer, Value::Null, 200).await
    );
    call(&router, "PUT", PROFILE, bearer, link.clone(), 409).await;
    let google = call(&router, "POST", LOGIN, "", login.clone(), 200).await;
    assert_eq!(google["profile"]["ref"], "one");
    assert_eq!(google["google_link_id"], linked["revision"]);
    assert_eq!(google["capabilities"], original["capabilities"]);
    call(&router, "POST", LOGIN, "", json!({"id_token":second}), 403).await;
    let another = call(
        &router,
        "POST",
        LEGACY,
        "",
        json!({"phone":"901112234","code":"40123"}),
        200,
    )
    .await;
    call(
        &router,
        "PUT",
        PROFILE,
        another["token"].as_str().unwrap(),
        link,
        200,
    )
    .await;
    let choose = call(&router, "POST", LOGIN, "", login.clone(), 200).await;
    assert!(choose.get("token").is_none());
    assert_eq!(choose["profiles"].as_array().unwrap().len(), 2);
    let pick = json!({"id_token":token,"link_id":linked["revision"]});
    assert_eq!(
        call(&router, "POST", LOGIN, "", pick.clone(), 200).await["profile"]["ref"],
        "one"
    );
    let replaced = call(
        &router,
        "PUT",
        PROFILE,
        bearer,
        json!({"action":"link","revision":linked["revision"],"id_token":second,"code":"40123"}),
        200,
    )
    .await;
    call(&router, "POST", LOGIN, "", pick, 403).await;
    call(
        &router,
        "PUT",
        PROFILE,
        bearer,
        json!({"action":"unlink","revision":replaced["revision"],"code":"40123"}),
        200,
    )
    .await;
    call(&router, "POST", LOGIN, "", json!({"id_token":second}), 403).await;
    call(&router, "POST", LEGACY, "", legacy, 200).await;
    accounts
        .put_state(
            "two",
            AdminState {
                blocked: true,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    call(&router, "POST", LOGIN, "", login, 403).await;
}
