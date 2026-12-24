use super::*;

#[tokio::test]
async fn director_reads_plans_without_operational_or_account_writes() {
    let state = test_state();
    let token = session_for(&state, PrincipalRole::Director, "director_1").await;
    let app = build_router(state.clone());
    for path in ["admin/apparatus", "admin/production-maps/sequence",
        "admin/production-maps/order-page?view=orders&limit=20"] {
        let res = app.clone().oneshot(request("GET", &format!("/v1/mobile/{path}"), &token)).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK, "{path}: {}", json_body(res).await);
    }
    for path in ["admin/users/list?role=worker", "qolip/blocks", "qolip/locations?block=A"] {
        let res = app.clone().oneshot(request("GET", &format!("/v1/mobile/{path}"), &token)).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK, "{path}: {}", json_body(res).await);
    }
    let before = state.production_maps.live_snapshot_shared().await.unwrap();
    for (method, path) in [
        ("POST", "admin/production-maps/queue-action"), ("PUT", "admin/production-maps"),
        ("GET", "admin/roles"), ("POST", "admin/system-users"),
        ("POST", "admin/workers/code/regenerate"), ("PUT", "admin/warehouses"),
        ("POST", "qolip/locations"), ("POST", "preparation/production/order/note"),
        ("GET", "admin/users/list?role=customer"),
    ] {
        let res = app.clone().oneshot(request(method, &format!("/v1/mobile/{path}"), &token)).await.unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN, "{path}");
    }
    let other = session_for(&state, PrincipalRole::SalesManager, "sales_2").await;
    for path in ["director/stock", "director/preparation?master_ref=other", "preparation/production/orders?master_ref=other"] {
        let res = app.clone().oneshot(request("GET", &format!("/v1/mobile/{path}"), &other)).await.unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN, "{path}");
    }
    let after = state.production_maps.live_snapshot_shared().await.unwrap();
    assert_eq!(before.queue_states, after.queue_states);
    assert_eq!(before.sequences, after.sequences);
}
