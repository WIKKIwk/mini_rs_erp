use super::*;

const D2: Person = (PrincipalRole::Admin, "admin-2");
const G2: Person = (PrincipalRole::Brigader, "lead-2");

async fn decide(f: &Line, who: Person, id: &str, value: &str) -> (StatusCode, Value) {
    let reply = f
        .app
        .clone()
        .oneshot(request_with_body(
            "POST",
            "/v1/mobile/admin/production-maps/completion-requests/decision",
            &f.token(who).await,
            &json!({"event_id":id,"decision":value}).to_string(),
        ))
        .await
        .unwrap();
    (reply.status(), json_body(reply).await)
}

async fn completed(f: &Line, who: Person) -> Value {
    let service = &f.state.production_maps;
    json!({
        "business":f.snapshot().await,
        "history":service.queue_action_logs_for_order(ORDER).await.unwrap(),
        "pending":service.completion_requests(100).await.unwrap(),
        "decisions":service.completion_request_decisions_for_actor(who.1,100).await.unwrap(),
        "lifecycle":service.production_order_lifecycle(ORDER).await.unwrap(),
    })
}

#[tokio::test]
async fn a_second_reviewer_cannot_reverse_a_completed_cut_decision() {
    for (worker, first, rivals) in [
        (A, D, [("CR-APPROVE-015", D2), ("CR-APPROVE-016", G)]),
        (A, G, [("CR-APPROVE-017", D), ("CR-APPROVE-018", G2)]),
        (R, D, [("CR-APPROVE-019", D2), ("CR-APPROVE-020", G)]),
        (R, G, [("CR-APPROVE-021", D), ("CR-APPROVE-022", G2)]),
    ] {
        let id = rivals[0].0;
        let f = Line::new().await;
        f.plan(D, CUT, ORDER).await;
        let run = f.start(id, worker, ORDER).await;
        // Use a real zero metric. Other Cut dimensions stay valid, so the
        // request is not accidentally stopped by the missing-frames guard.
        let requested = f
            .ok(
                id,
                worker,
                json!({
                    "action":"complete","order_id":ORDER,"apparatus":CUT,
                    "produced_qty":92.0,"gross_qty":9.0,"bobina_kg":0.4,"diameter":46.0,
                    "total_waste":0.0,"completion_request_note":"Check zero waste"
                }),
            )
            .await;
        let request = &requested["completion_request"];
        assert_eq!(request["worker_ref"], worker.1, "{id}: submitter");
        assert_eq!(request["worker_role"], json!(worker.0), "{id}");
        assert_eq!(
            request["zero_metric_codes"],
            json!(["total_waste"]),
            "{id}: actual zero"
        );
        let event = request["event_id"].as_str().unwrap();
        assert!(!event.is_empty(), "{id}");
        let pending = completed(&f, worker).await;
        assert_eq!(pending["pending"].as_array().unwrap().len(), 1, "{id}");
        assert_eq!(pending["pending"][0]["event_id"], event, "{id}");
        assert_eq!(
            pending["business"]["states"][CUT][ORDER], "in_progress",
            "{id}"
        );
        assert_eq!(pending["decisions"], json!([]), "{id}");

        let (status, reply) = decide(&f, first, event, "approve").await;
        assert_eq!(status, StatusCode::OK, "{id}: approval {first:?} {reply}");
        assert_eq!(
            reply["order_status"]["order_status"], "completed_with_issue",
            "{id}"
        );
        assert_eq!(reply["decision"]["request_event_id"], event, "{id}");
        assert_eq!(reply["decision"]["decision"], "approved", "{id}");
        assert_eq!(
            reply["decision"]["decided_by_ref"], first.1,
            "{id}: reviewer"
        );
        assert_eq!(reply["decision"]["decided_by_role"], json!(first.0), "{id}");
        let closed = completed(&f, worker).await;
        assert_eq!(closed["pending"], json!([]), "{id}: pending after approval");
        assert_eq!(closed["decisions"].as_array().unwrap().len(), 1, "{id}");
        let notice = &closed["decisions"][0];
        assert_eq!(notice["request_event_id"], event, "{id}");
        assert_eq!(notice["decision"], "approved", "{id}");
        assert_eq!(
            notice["decided_by_ref"], first.1,
            "{id}: historical reviewer"
        );
        assert_eq!(notice["worker_ref"], worker.1, "{id}: historic worker");
        assert_eq!(
            closed["business"]["states"][CUT][ORDER], "completed",
            "{id}"
        );
        assert_eq!(
            closed["business"]["output"],
            json!([]),
            "{id}: no manufactured batch"
        );
        let sessions = f.store.order_run_sessions_for_order(ORDER).await.unwrap();
        assert_eq!(sessions.len(), 1, "{id}");
        assert_eq!(sessions[0].session_id, run["session_id"], "{id}");
        assert_eq!(sessions[0].worker_ref, worker.1, "{id}");
        assert_eq!(
            sessions[0].payload_json["completed_with_issue"], true,
            "{id}"
        );
        for (case, second) in rivals {
            let (status, body) = decide(&f, second, event, "reject").await;
            assert_eq!(
                status,
                StatusCode::BAD_REQUEST,
                "{case}: stale decision {body}"
            );
            assert_eq!(
                body["error"], "queue_action_not_allowed",
                "{case}: stale guard"
            );
            assert_eq!(
                completed(&f, worker).await,
                closed,
                "{case}: changed original decision"
            );
        }
    }
}
