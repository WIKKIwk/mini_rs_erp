use super::*;

#[tokio::test]
async fn otk_cannot_control_production_and_other_roles_cannot_create_samples() {
    let state = test_state();
    let app = build_router(state.clone());
    let otk = session_for(&state, PrincipalRole::Otk, "otk_1").await;
    for path in [
        "admin/production-maps/queue-action",
        "admin/production-maps",
        "admin/system-users",
    ] {
        let res = app
            .clone()
            .oneshot(request("POST", &format!("/v1/mobile/{path}"), &otk))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN, "{path}");
    }
    for role in [
        PrincipalRole::Admin,
        PrincipalRole::Aparatchi,
        PrincipalRole::Otk,
    ] {
        let token = session_for(&state, role, "test_actor").await;
        let res=app.clone().oneshot(request_with_body("POST","/v1/mobile/otk/samples",&token,
            r#"{"order_id":"zakaz-1","stage_node_id":"print","apparatus":"apparatus:print:1","request_id":"0000000000000001"}"#)).await.unwrap();
        // The isolated test state has no PostgreSQL store. Only OTK reaches it.
        assert_eq!(
            res.status(),
            if role == PrincipalRole::Otk {
                StatusCode::SERVICE_UNAVAILABLE
            } else {
                StatusCode::FORBIDDEN
            }
        );
    }
}
