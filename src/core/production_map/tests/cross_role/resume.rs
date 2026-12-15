use super::*;

impl CutRun {
    async fn active(&self, id: &str, who: Worker) -> String {
        assert_eq!(
            self.current().await,
            self.original,
            "{id} wrong starting operator"
        );
        let resumed = self
            .resume(who, &[CUT.into()])
            .await
            .unwrap_or_else(|error| panic!("{id}: Resume {error:?}"));
        let run = self.current().await;
        assert_eq!(resumed.session.as_ref(), Some(&run), "{id}");
        assert_eq!(run.status, OrderRunStatus::Active, "{id}");
        assert_eq!(run.session_id, SESSION, "{id}");
        assert_eq!(run.apparatus, CUT, "{id}");
        assert_eq!(run.order_id, ORDER, "{id}");
        assert_eq!(run.stage_node_id, "cut", "{id}");
        assert_eq!(run.worker_role, who.0, "{id} current role");
        assert_eq!(run.worker_ref, who.1, "{id} current employee");
        assert_eq!(run.worker_display_name, actor(who).display_name, "{id}");
        assert_eq!(
            run.payload_json["input_progress_batch_id"], self.input.batch_id,
            "{id}"
        );
        assert_eq!(
            self.store.apparatus_queue_states().await.unwrap()[CUT][ORDER],
            "in_progress",
            "{id}"
        );
        let control = re_pause::control(&run).unwrap_or_else(|| {
            panic!("{id}: ordinary Cut Resume must issue a checkpoint for {who:?}")
        });
        assert_eq!(control.worker_role, who.0, "{id}");
        assert_eq!(control.worker_ref, who.1, "{id}");
        assert!(!control.resume_id.is_empty(), "{id}");
        let writes = self.store.writes.lock().unwrap();
        assert_eq!(writes.len(), 1, "{id}");
        let event = &writes[0].event;
        assert_eq!(event.action, Action::Resume, "{id}");
        assert_eq!(event.from_state, State::Paused, "{id}");
        assert_eq!(event.to_state, State::InProgress, "{id}");
        assert_eq!(event.actor, actor(who), "{id}");
        assert_eq!(event.event_id, control.resume_id, "{id}");
        assert_eq!(
            event.payload_json["resume_pause_expected_session"],
            json!(self.original),
            "{id}: original snapshot"
        );
        control.resume_id
    }

    async fn rejected(
        &self,
        id: &str,
        by: Worker,
        token: &str,
        assigned: &[String],
        reaches_store: bool,
    ) {
        let before = self.snapshot().await;
        let attempts = self.store.re_pause_calls.load(Ordering::Relaxed);
        let result = self
            .service
            .re_pause_resumed_work(CUT, ORDER, token, assigned, actor(by))
            .await;
        assert_eq!(
            result,
            Err(ProductionMapError::QueueActionNotAllowed),
            "{id}: {by:?}"
        );
        assert_eq!(
            self.store.re_pause_calls.load(Ordering::Relaxed),
            attempts + usize::from(reaches_store),
            "{id}: wrong guard"
        );
        assert_eq!(
            self.snapshot().await,
            before,
            "{id}: rejected request wrote data"
        );
    }

    async fn round_trip(&self, id: &str, who: Worker) {
        let token = self.active(id, who).await;
        let prior_event = json!(self.store.writes.lock().unwrap()[0].event);
        self.stop(who, &token)
            .await
            .unwrap_or_else(|e| panic!("{id}: Re-pause {e:?}"));
        let paused = self.current().await;
        let mut expected = self.original.clone();
        expected.worker_role = who.0.into();
        expected.worker_ref = who.1.into();
        expected.worker_display_name = actor(who).display_name;
        expected.updated_at_unix = paused.updated_at_unix;
        expected.payload_json["rezka_output_revision"] = json!(9);
        assert_eq!(
            paused, expected,
            "{id}: keep operator, restore reason and WIP"
        );
        assert!(re_pause::control(&paused).is_none(), "{id}");
        assert_eq!(
            self.store.apparatus_queue_states().await.unwrap()[CUT][ORDER],
            "paused",
            "{id}"
        );
        let batches = self.store.progress_batches_for_order(ORDER).await.unwrap();
        assert_eq!(
            batches.as_slice(),
            std::slice::from_ref(&self.input),
            "{id}: original producer, QR, quantity and claim"
        );
        {
            let writes = self.store.writes.lock().unwrap();
            assert_eq!(writes.len(), 2, "{id}");
            assert_eq!(json!(writes[0].event), prior_event, "{id}");
            let write = &writes[1];
            assert_eq!(write.event.event_id, format!("re-pause:{token}"), "{id}");
            assert_eq!(write.event.actor, actor(who), "{id}");
            assert_eq!(write.event.assigned_apparatus, [CUT], "{id}");
            assert_eq!(write.event.from_state, State::InProgress, "{id}");
            assert_eq!(write.event.to_state, State::Paused, "{id}");
            assert_eq!(
                write.event.payload_json,
                json!({"event":"re_pause","resume_id":token}),
                "{id}"
            );
            assert_eq!(
                write.schedule_reservation_status,
                Some(ApparatusScheduleStatus::Paused),
                "{id}"
            );
            let history = write
                .progress_event
                .as_ref()
                .unwrap_or_else(|| panic!("{id}: pause history missing"));
            assert_eq!(history.action, Action::Pause, "{id}");
            assert_eq!(history.session_id, SESSION, "{id}");
            assert_eq!(history.worker_role, who.0, "{id}");
            assert_eq!(history.worker_ref, who.1, "{id}");
            assert_eq!(history.produced_qty, 0.0, "{id}");
            assert_eq!(history.payload_json["resume_id"], token, "{id}");
            assert!(
                history.batch_id.is_empty() && history.qr_payload.is_empty(),
                "{id}"
            );
            for w in writes.iter() {
                assert!(
                    w.progress_batch.is_none() && w.progress_batches.is_empty(),
                    "{id}"
                );
                assert!(
                    w.progress_batch_updates.is_empty() && w.opening_wip_batch_updates.is_empty(),
                    "{id}"
                );
                assert!(
                    w.raw_material_stock_transitions.is_empty() && w.qolip_checkouts.is_empty(),
                    "{id}"
                );
            }
        }
        let same_worker = if who.0 == R1.0 {
            "CR-REPAUSE-005"
        } else {
            "CR-REPAUSE-002"
        };
        self.resume(who, &[CUT.into()])
            .await
            .unwrap_or_else(|err| panic!("{same_worker} after {id}: Resume {err:?}"));
        let next = re_pause::control(&self.current().await).unwrap_or_else(|| {
            panic!("{same_worker} after {id}: ordinary Cut Resume must issue a new checkpoint for {who:?}")
        });
        assert_eq!(
            (next.worker_role.as_str(), next.worker_ref.as_str()),
            who,
            "{same_worker} after {id}"
        );
        assert_ne!(next.resume_id, token, "{same_worker} after {id}");
    }
}

#[tokio::test]
async fn cut_resume_re_pause_keeps_original_wip_and_credits_resumer() {
    for (id, from, to) in [
        ("CR-REPAUSE-001 / CR-RESUME-001", A1, R1),
        ("CR-REPAUSE-002 / CR-RESUME-002", A1, A1),
        ("CR-REPAUSE-003 / CR-RESUME-003", A1, A2),
        ("CR-REPAUSE-004 / CR-RESUME-004", R1, A1),
        ("CR-REPAUSE-005 / CR-RESUME-005", R1, R1),
        ("CR-REPAUSE-006 / CR-RESUME-006", R1, R2),
    ] {
        CutRun::new(from).await.round_trip(id, to).await;
    }
}

#[tokio::test]
async fn only_the_employee_and_role_that_resumed_can_re_pause() {
    for (id, from, to, other) in [
        ("CR-REPAUSE-009", A1, A2, A1),
        ("CR-REPAUSE-010", A1, R1, A1),
        ("CR-REPAUSE-011", R1, A1, R1),
        ("CR-REPAUSE-012", R1, R2, R1),
        ("CR-REPAUSE-013", A1, A1, A2),
        ("CR-REPAUSE-014", A1, A1, R1),
        ("CR-REPAUSE-015", A1, A2, A3),
        ("CR-REPAUSE-016", A1, A2, R1),
        ("CR-REPAUSE-017", A1, R1, A2),
        ("CR-REPAUSE-018", A1, R1, R2),
        ("CR-REPAUSE-019", R1, A1, A2),
        ("CR-REPAUSE-020", R1, A1, R2),
        ("CR-REPAUSE-021", R1, R1, A1),
        ("CR-REPAUSE-022", R1, R1, R2),
        ("CR-REPAUSE-023", R1, R2, A1),
        ("CR-REPAUSE-024", R1, R2, R3),
        ("CR-REPAUSE-025", A1, R1, (A1.0, R1.1)),
        ("CR-REPAUSE-025 reverse", R1, A1, (R1.0, A1.1)),
    ] {
        let f = CutRun::new(from).await;
        let token = f.active(id, to).await;
        f.rejected(id, other, &token, &[CUT.into()], true).await;
        f.stop(to, &token)
            .await
            .unwrap_or_else(|e| panic!("{id}: rightful resumer {e:?}"));
    }
}

#[tokio::test]
async fn stale_token_changed_inputs_and_revoked_scope_do_not_undo_work() {
    for (from, to, changed, stale, revoked, brigade, admin) in [
        (
            A1,
            A1,
            "CR-REPAUSE-027",
            "CR-REPAUSE-033",
            "CR-REPAUSE-039",
            "CR-REPAUSE-052",
            "CR-REPAUSE-053",
        ),
        (
            A1,
            A2,
            "CR-REPAUSE-028",
            "CR-REPAUSE-034",
            "CR-REPAUSE-040",
            "CR-REPAUSE-054",
            "CR-REPAUSE-055",
        ),
        (
            A1,
            R1,
            "CR-REPAUSE-029",
            "CR-REPAUSE-035",
            "CR-REPAUSE-041",
            "CR-REPAUSE-056",
            "CR-REPAUSE-057",
        ),
        (
            R1,
            A1,
            "CR-REPAUSE-030",
            "CR-REPAUSE-036",
            "CR-REPAUSE-042",
            "CR-REPAUSE-058",
            "CR-REPAUSE-059",
        ),
        (
            R1,
            R1,
            "CR-REPAUSE-031",
            "CR-REPAUSE-037",
            "CR-REPAUSE-043",
            "CR-REPAUSE-060",
            "CR-REPAUSE-061",
        ),
        (
            R1,
            R2,
            "CR-REPAUSE-032",
            "CR-REPAUSE-038",
            "CR-REPAUSE-044",
            "CR-REPAUSE-062",
            "CR-REPAUSE-063",
        ),
    ] {
        let f = CutRun::new(from).await;
        let token = f.active(stale, to).await;
        let assigned = [CUT.to_owned()];
        f.rejected(stale, to, "unspent-earlier-resume", &assigned, true)
            .await;
        f.rejected(revoked, to, &token, &[], false).await;
        f.rejected(revoked, to, &token, &[PRESS.into()], false)
            .await;
        f.rejected(brigade, ("brigader", "lead"), &token, &assigned, false)
            .await;
        f.rejected(admin, ("admin", "admin"), &token, &assigned, false)
            .await;
        let mut active = f.current().await;
        active.payload_json["input_progress_batch_id"] = json!("later-claim");
        f.store
            .data
            .put_order_run_session(active.clone())
            .await
            .unwrap();
        assert_eq!(f.current().await, active, "{changed}");
        f.rejected(changed, to, &token, &assigned, true).await;
        assert!(re_pause::control(&active).is_none(), "{changed}");
    }
}

#[tokio::test]
async fn resume_rejects_unassigned_apparatus_and_completed_session() {
    for (from, to, unassigned, done) in [
        (A1, A1, "CR-RESUME-007", "CR-RESUME-013"),
        (A1, A2, "CR-RESUME-008", "CR-RESUME-014"),
        (A1, R1, "CR-RESUME-009", "CR-RESUME-015"),
        (R1, A1, "CR-RESUME-010", "CR-RESUME-016"),
        (R1, R1, "CR-RESUME-011", "CR-RESUME-017"),
        (R1, R2, "CR-RESUME-012", "CR-RESUME-018"),
    ] {
        let f = CutRun::new(from).await;
        let before = f.snapshot().await;
        assert_eq!(
            f.resume(to, &[PRESS.into()]).await.unwrap_err(),
            ProductionMapError::ApparatusNotAssigned,
            "{unassigned}"
        );
        assert_eq!(f.snapshot().await, before, "{unassigned}");
        let mut ended = f.original.clone();
        ended.status = OrderRunStatus::Completed;
        f.store.data.put_order_run_session(ended).await.unwrap();
        f.store
            .put_apparatus_queue_states(CUT, [(ORDER.into(), "completed".into())].into())
            .await
            .unwrap();
        let before = f.snapshot().await;
        assert_eq!(
            f.resume(to, &[CUT.into()]).await.unwrap_err(),
            ProductionMapError::QueueActionNotAllowed,
            "{done}"
        );
        assert_eq!(f.snapshot().await, before, "{done}");
    }
}

#[tokio::test]
async fn checkpoint_is_bound_to_the_order_machine_session_and_active_state() {
    let f = CutRun::new(R1).await;
    let id = "CR-REPAUSE-036";
    let token = f.active(id, A1).await;
    let run = f.current().await;
    for field in [
        "order",
        "apparatus",
        "session",
        "completed",
        "frozen",
        "paused",
        "output",
    ] {
        let mut invalid = run.clone();
        match field {
            "order" => invalid.order_id = "other-order".into(),
            "apparatus" => invalid.apparatus = PRESS.into(),
            "session" => invalid.session_id = "earlier-session".into(),
            "completed" => invalid.status = OrderRunStatus::Completed,
            "frozen" => invalid.status = OrderRunStatus::Frozen,
            "paused" => invalid.status = OrderRunStatus::Paused,
            "output" => invalid.payload_json["rezka_output_revision"] = json!(10),
            _ => unreachable!(),
        }
        let before = invalid.clone();
        assert!(re_pause::control(&invalid).is_none(), "{id} {field}");
        assert_eq!(
            re_pause::restore(&invalid, &token, &actor(A1)),
            Err(ProductionMapError::QueueActionNotAllowed),
            "{id} {field}"
        );
        assert_eq!(invalid, before, "{field}");
    }
    assert_eq!(f.current().await, run);
    f.stop(A1, &token).await.unwrap();
}

#[tokio::test]
async fn explicit_handoff_freeze_temporary_and_new_claim_never_get_an_ordinary_token() {
    let f = CutRun::new(A1).await;
    for flag in [
        "worker_handoff",
        "frozen_order",
        "freeze_with_issue",
        "requeued_at_tail",
        "temporary",
        "new_input",
        "completed",
    ] {
        let mut prepared = f
            .service
            .prepare_apparatus_queue_action_with_progress(
                CUT,
                ORDER,
                Action::Resume,
                &[CUT.into()],
                actor(R1),
                Default::default(),
            )
            .await
            .unwrap();
        assert!(
            re_pause::control(prepared.session.as_ref().unwrap()).is_some(),
            "CR-REPAUSE-001 {flag}"
        );
        prepared
            .session
            .as_mut()
            .unwrap()
            .payload_json
            .as_object_mut()
            .unwrap()
            .remove("_resume_pause");
        prepared
            .event
            .payload_json
            .as_object_mut()
            .unwrap()
            .remove("resume_pause_expected_session");
        let mut previous = f.original.clone();
        match flag {
            "temporary" => {
                previous.status = OrderRunStatus::Paused;
                previous.payload_json["_temporary_pause_revision"] = json!(2);
                previous.payload_json["_temporary_pause"] =
                    json!({"revision":2, "paused_at_unix":100});
            }
            "new_input" => prepared.progress_batch_updates.push(f.input.clone()),
            "completed" => previous.status = OrderRunStatus::Completed,
            key => previous.payload_json[key] = json!(true),
        }
        re_pause::attach_checkpoint(&previous, &mut prepared);
        assert!(
            re_pause::control(prepared.session.as_ref().unwrap()).is_none(),
            "CR-REPAUSE-001 {flag}"
        );
        assert!(
            prepared
                .event
                .payload_json
                .get("resume_pause_expected_session")
                .is_none(),
            "{flag}"
        );
    }
}

#[tokio::test]
async fn cut_re_pause_route_refuses_management_without_touching_the_active_run() {
    use crate::app::AppState;
    use crate::config::AppConfig;
    use crate::core::auth::models::{Principal, PrincipalRole};
    use crate::core::session::manager::SessionManager;
    use crate::http::router::build_router;
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;

    let dir = tempfile::tempdir().unwrap();
    let mut state = AppState::new(AppConfig {
        bind_addr: "127.0.0.1:0".parse().unwrap(),
        default_target_warehouse: String::new(),
        http_timeout: std::time::Duration::from_secs(5),
        session_store_path: dir.path().join("sessions"),
        profile_store_path: dir.path().join("profiles"),
        push_token_store_path: dir.path().join("push"),
        session_ttl_seconds: Some(3600),
        supplier_prefix: "10".into(),
        werka_prefix: "20".into(),
        werka_code: String::new(),
        werka_name: String::new(),
        werka_phone: String::new(),
        material_taminotchi_code: String::new(),
        material_taminotchi_name: String::new(),
        material_taminotchi_phone: String::new(),
        admin_phone: String::new(),
        admin_name: String::new(),
        admin_code: String::new(),
    });
    state.sessions = SessionManager::memory(Some(3600));
    state.apparatus.bootstrap_factory_defaults().await.unwrap();
    let mut tokens = Vec::new();
    for (role, who) in [
        (PrincipalRole::Brigader, "lead"),
        (PrincipalRole::Admin, "manager"),
        (PrincipalRole::RezkaMaster, R1.1),
    ] {
        tokens.push(
            state
                .sessions
                .create(Principal {
                    role,
                    ref_: who.into(),
                    display_name: who.into(),
                    legal_name: String::new(),
                    avatar_url: String::new(),
                    phone: String::new(),
                })
                .await
                .unwrap(),
        );
    }
    for (from, to, ids) in [
        (A1, A1, ["CR-REPAUSE-052", "CR-REPAUSE-053"]),
        (A1, A2, ["CR-REPAUSE-054", "CR-REPAUSE-055"]),
        (A1, R1, ["CR-REPAUSE-056", "CR-REPAUSE-057"]),
        (R1, A1, ["CR-REPAUSE-058", "CR-REPAUSE-059"]),
        (R1, R1, ["CR-REPAUSE-060", "CR-REPAUSE-061"]),
        (R1, R2, ["CR-REPAUSE-062", "CR-REPAUSE-063"]),
    ] {
        let f = CutRun::new(from).await;
        let token = f.active(ids[0], to).await;
        state.production_maps = f.service.clone();
        let router = build_router(state.clone());
        let request = |auth: &str| {
            Request::builder()
                .uri("/v1/mobile/admin/production-maps/re-pause")
                .method("POST")
                .header("authorization", format!("Bearer {auth}"))
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"apparatus":CUT,"order_id":ORDER,"resume_id":token}).to_string(),
                ))
                .unwrap()
        };
        for (id, credential) in ids.into_iter().zip(&tokens) {
            let before = f.snapshot().await;
            let response = router.clone().oneshot(request(credential)).await.unwrap();
            assert_eq!(response.status(), StatusCode::FORBIDDEN, "{id}");
            let body: Value =
                serde_json::from_slice(&to_bytes(response.into_body(), 4096).await.unwrap())
                    .unwrap();
            assert_eq!(body["error"], "forbidden", "{id}");
            assert_eq!(f.store.re_pause_calls.load(Ordering::Relaxed), 0, "{id}");
            assert_eq!(f.snapshot().await, before, "{id}");
        }
        if to == R1 {
            let response = router.oneshot(request(&tokens[2])).await.unwrap();
            assert_eq!(
                response.status(),
                StatusCode::OK,
                "same route, body and active resume"
            );
            assert_eq!(f.current().await.status, OrderRunStatus::RollDetached);
        } else {
            f.stop(to, &token).await.unwrap();
        }
    }
}
