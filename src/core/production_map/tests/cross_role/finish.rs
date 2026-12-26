use super::*;
use crate::core::production_map::reactivation::reclose_control;

#[tokio::test]
async fn beginning_the_reopened_cut_cycle_spends_its_reclose_authority() {
    for (id, owner, by) in [
        ("CR-RECLOSE-009", A1, A2),
        ("CR-RECLOSE-010", A1, R1),
        ("CR-RECLOSE-011", R1, A1),
        ("CR-RECLOSE-012", R1, R2),
    ] {
        let f = CutRun::new(owner).await;
        let mut ready = f.original.clone();
        ready.status = OrderRunStatus::Paused;
        let before = json!({
            "input_progress_batch_id": f.input.batch_id,
            "input_progress_qr_payload": f.input.qr_payload,
            "stage_work_protocol":1,"last_action":"reactivation",
            "_reactivation_of_session_id":"finished-cut",
            "reactivation_token":"a".repeat(64),
            "rezka_output_revision":0,"rezka_output_cycle":"progress:1:reactivation"
        });
        ready.payload_json = before.clone();
        ready.payload_json["_reactivation_reclose"] = json!({"payload":before});
        f.store
            .data
            .put_order_run_session(ready.clone())
            .await
            .unwrap();
        let grant =
            reclose_control(&f.current().await).unwrap_or_else(|| panic!("{id}: new continuation"));
        assert_eq!(grant.worker_ref, owner.1, "{id}: owner");
        assert_eq!(grant.worker_role, owner.0, "{id}: role");
        assert_eq!(grant.session_id, SESSION, "{id}");
        assert_eq!(grant.stage_node_id, "cut", "{id}");
        assert_eq!(grant.token, "a".repeat(64), "{id}");

        // Stale reads can carry the original payload. The persisted started
        // marker alone must then be enough to suppress the old command.
        let mut stale = ready.clone();
        stale.payload_json["_reactivation_started"] = json!(true);
        assert!(reclose_control(&stale).is_none(), "{id}: spent checkpoint");
        let mut changed = ready.clone();
        changed.payload_json["rezka_output_revision"] = json!(1);
        assert!(
            reclose_control(&changed).is_none(),
            "{id}: changed revision"
        );
        let mut running = ready;
        running.status = OrderRunStatus::Active;
        assert!(reclose_control(&running).is_none(), "{id}: active work");
        // Assignment is required even when the continuation is ready.
        let snapshot = f.snapshot().await;
        assert_eq!(
            f.resume(by, &[PRESS.into()]).await.unwrap_err(),
            ProductionMapError::ApparatusNotAssigned,
            "{id}: different apparatus"
        );
        assert_eq!(f.snapshot().await, snapshot, "{id}: rejected Resume");
        assert_eq!(
            reclose_control(&f.current().await),
            Some(grant.clone()),
            "{id}"
        );

        f.resume(by, &[CUT.into()])
            .await
            .unwrap_or_else(|e| panic!("{id}: first handoff Resume {e:?}"));
        let active = f.current().await;
        assert_eq!(active.status, OrderRunStatus::Active, "{id}");
        assert_eq!(active.session_id, grant.session_id, "{id}");
        assert_eq!(active.worker_role, by.0, "{id}");
        assert_eq!(active.worker_ref, by.1, "{id}");
        assert_eq!(
            active.payload_json["_reactivation_started"], true,
            "{id}: first Resume must consume Reclose"
        );
        assert!(
            active.payload_json.get("_reactivation_reclose").is_none(),
            "{id}: old reclose receipt"
        );
        assert!(reclose_control(&active).is_none(), "{id}");
        assert_eq!(re_pause::control(&active).unwrap().worker_ref, by.1, "{id}");

        // Record a real Cut output before handing the work to the next operator.
        let pause =
            f.service
                .apply_apparatus_queue_action_with_progress(
                    CUT,
                    ORDER,
                    Action::Pause,
                    &[CUT.into()],
                    actor(by),
                    QueueProgressInput {
                        rezka_frames: vec![serde_json::from_value(json!({
                    "produced_qty":25.0, "gross_qty":2.5, "bobina_kg":0.5, "diameter":45.0
                })).unwrap()],
                        rezka_output_cycle: active.payload_json["rezka_output_cycle"]
                            .as_str()
                            .unwrap()
                            .into(),
                        total_waste: Some(0.25),
                        rezka_bosma_waste: Some(0.25),
                        ..Default::default()
                    },
                )
                .await
                .unwrap_or_else(|e| panic!("{id}: measured Pause {e:?}"));
        assert_eq!(pause.progress_batches.len(), 1, "{id}");
        let measured = f.current().await;
        let output = &pause.progress_batches[0];
        assert_eq!(output.session_id, grant.session_id, "{id}");
        assert_eq!(output.worker_ref, by.1, "{id}");
        assert!(reclose_control(&measured).is_none(), "{id}");
        f.resume(owner, &[CUT.into()])
            .await
            .unwrap_or_else(|e| panic!("{id}: handoff Resume {e:?}"));
        let handed = f.current().await;
        assert_eq!(handed.session_id, grant.session_id, "{id}");
        assert_eq!(handed.status, OrderRunStatus::Active, "{id}");
        assert_eq!(handed.worker_role, owner.0, "{id}");
        assert_eq!(handed.worker_ref, owner.1, "{id}");
        let token = re_pause::control(&handed).expect("handoff Re-pause");
        assert_eq!(token.worker_ref, owner.1, "{id}");
        f.stop(owner, &token.resume_id)
            .await
            .unwrap_or_else(|e| panic!("{id}: Re-pause {e:?}"));
        let paused = f.current().await;
        // The durable _reactivation_started latch is reapplied by PostgreSQL.
        // The memory store can verify the control, operator and actual output.
        assert_eq!(paused.status, measured.status, "{id}: restored pause");
        assert_eq!(paused.session_id, grant.session_id, "{id}");
        assert_eq!(paused.worker_ref, owner.1, "{id}");
        assert_eq!(paused.worker_role, owner.0, "{id}");
        assert!(re_pause::control(&paused).is_none(), "{id}");
        assert_eq!(
            f.store
                .progress_batch(&output.batch_id)
                .await
                .unwrap()
                .as_ref(),
            Some(output),
            "{id}: measured output changed"
        );
        assert!(
            paused.payload_json.get("_reactivation_reclose").is_none(),
            "{id}"
        );
        assert!(reclose_control(&paused).is_none(), "{id}");
        assert_eq!(
            f.store
                .progress_batch(&f.input.batch_id)
                .await
                .unwrap()
                .unwrap(),
            f.input,
            "{id}: original WIP"
        );
    }
}

#[tokio::test]
async fn reopened_print_accepts_assigned_replacement_without_a_new_roll() {
    let f = CutRun::new(A1).await;
    let order = "zakaz-print-handoff";
    f.service
        .upsert_map(three_stage_map(order, PRESS, LAMINATION_1_ID, CUT, 3))
        .await
        .unwrap();
    let baseline = json!({
        "stage_work_protocol": 1, "_reactivation_of_session_id": "completed-print",
        "reactivation_token": "b".repeat(64), "rezka_output_revision": 0
    });
    let mut ready = OrderRunSession {
        session_id: "new-print".into(),
        order_id: order.into(),
        apparatus: PRESS.into(),
        stage_node_id: "apparatus".into(),
        status: OrderRunStatus::Paused,
        worker_role: A1.0.into(),
        worker_ref: A1.1.into(),
        worker_display_name: actor(A1).display_name,
        started_at_unix: 100,
        updated_at_unix: 100,
        payload_json: baseline.clone(),
    };
    ready.payload_json["_reactivation_reclose"] = json!({"payload": baseline});
    f.store
        .put_apparatus_sequence(PRESS, vec![order.into()])
        .await
        .unwrap();
    f.store
        .put_apparatus_queue_states(PRESS, [(order.into(), "paused".into())].into())
        .await
        .unwrap();
    let resume = async |who, assigned: String| {
        f.service
            .apply_apparatus_queue_action_with_progress(
                PRESS,
                order,
                Action::Resume,
                &[assigned],
                actor(who),
                Default::default(),
            )
            .await
    };
    let mut stale = ready.clone();
    stale.payload_json["rezka_output_revision"] = json!(1);
    f.store.data.put_order_run_session(stale).await.unwrap();
    let blocked = &f.service.queue_action_controls().await.unwrap()[PRESS][order];
    assert!(!blocked.allowed_actions.contains(&Action::Resume));
    assert_eq!(
        blocked.interaction.blocking_reason_code,
        "reactivation_resume_unavailable"
    );
    assert_eq!(
        resume(A2, PRESS.into()).await.unwrap_err(),
        ProductionMapError::ReactivationDenied("resume_unavailable".into())
    );
    f.store
        .data
        .put_order_run_session(ready.clone())
        .await
        .unwrap();
    let card = &f.service.queue_action_controls().await.unwrap()[PRESS][order];
    assert!(card.allowed_actions.contains(&Action::Resume));
    assert!(!card.interaction.resume_input_required);
    for who in [R1, ("admin", "supervisor"), ("aparatchi", "")] {
        assert_eq!(
            resume(who, PRESS.into()).await.unwrap_err(),
            ProductionMapError::ReactivationDenied("worker_not_allowed".into())
        );
    }
    assert_eq!(
        resume(A2, CUT.into()).await.unwrap_err(),
        ProductionMapError::ApparatusNotAssigned
    );
    assert_eq!(
        f.store
            .active_order_run_session(PRESS, order)
            .await
            .unwrap(),
        Some(ready.clone())
    );

    let resumed = resume(A2, PRESS.into())
        .await
        .expect("assigned replacement may resume print");
    let active = resumed.session.unwrap();
    assert_eq!(active.session_id, ready.session_id);
    assert_eq!(active.status, OrderRunStatus::Active);
    assert_eq!(active.worker_ref, A2.1);
    assert_eq!(active.payload_json["_reactivation_started"], true);
    assert!(active.payload_json.get("_reactivation_reclose").is_none());
    assert!(resumed.progress_batch.is_none() && resumed.progress_batches.is_empty());
    assert!(resume(A1, PRESS.into()).await.is_err());
    assert_eq!(
        f.store
            .active_order_run_session(PRESS, order)
            .await
            .unwrap(),
        Some(active)
    );
    assert!(
        f.store
            .progress_batches_for_order(order)
            .await
            .unwrap()
            .is_empty()
    );
}
