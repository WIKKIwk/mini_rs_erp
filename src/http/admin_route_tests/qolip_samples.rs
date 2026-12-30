use super::*;

#[tokio::test]
async fn qolip_samples_reject_other_roles_and_missing_warehouse() {
    let state = test_state();
    for role in [
        PrincipalRole::Admin,
        PrincipalRole::Otk,
        PrincipalRole::Aparatchi,
        PrincipalRole::Qolipchi,
    ] {
        let token = session_for(&state, role, "without-warehouse").await;
        for path in ["/products", "?item_code=ITEM", "/lookup?qr=QA-1", ""] {
            let uri = format!("/v1/mobile/qolip/samples{path}");
            let req = if path.is_empty() {
                request_with_body(
                    "POST",
                    &uri,
                    &token,
                    r#"{"item_code":"ITEM","warehouse":"A","request_id":"0123456789012345"}"#,
                )
            } else {
                request("GET", &uri, &token)
            };
            let res = build_router(state.clone()).oneshot(req).await.unwrap();
            assert_eq!(res.status(), StatusCode::FORBIDDEN, "{role:?} {uri}");
        }
    }
}
