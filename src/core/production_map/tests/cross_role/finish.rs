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
        // A new continuation has no output of its own. A different worker
        // cannot supply the first Resume just by being assigned to Cut.
        let snapshot = f.snapshot().await;
        assert_eq!(
            f.resume(by, &[CUT.into()]).await.unwrap_err(),
            ProductionMapError::ProgressBatchNotResumable,
            "{id}: no continuation output"
        );
        assert_eq!(f.snapshot().await, snapshot, "{id}: rejected Resume");
        assert_eq!(
            reclose_control(&f.current().await),
            Some(grant.clone()),
            "{id}"
        );

        f.resume(owner, &[CUT.into()])
            .await
            .unwrap_or_else(|e| panic!("{id}: owner Resume {e:?}"));
        let active = f.current().await;
        assert_eq!(active.status, OrderRunStatus::Active, "{id}");
        assert_eq!(active.session_id, grant.session_id, "{id}");
        assert_eq!(active.worker_role, owner.0, "{id}");
        assert_eq!(active.worker_ref, owner.1, "{id}");
        assert_eq!(
            active.payload_json["_reactivation_started"], true,
            "{id}: first Resume must consume Reclose"
        );
        assert!(
            active.payload_json.get("_reactivation_reclose").is_none(),
            "{id}: old reclose receipt"
        );
        assert!(reclose_control(&active).is_none(), "{id}");
        assert_eq!(
            re_pause::control(&active).unwrap().worker_ref,
            owner.1,
            "{id}"
        );

        // Record a real Cut output before handing the work to the next operator.
        let pause =
            f.service
                .apply_apparatus_queue_action_with_progress(
                    CUT,
                    ORDER,
                    Action::Pause,
                    &[CUT.into()],
                    actor(owner),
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
        assert_eq!(output.worker_ref, owner.1, "{id}");
        assert!(reclose_control(&measured).is_none(), "{id}");
        f.resume(by, &[CUT.into()])
            .await
            .unwrap_or_else(|e| panic!("{id}: handoff Resume {e:?}"));
        let handed = f.current().await;
        assert_eq!(handed.session_id, grant.session_id, "{id}");
        assert_eq!(handed.status, OrderRunStatus::Active, "{id}");
        assert_eq!(handed.worker_role, by.0, "{id}");
        assert_eq!(handed.worker_ref, by.1, "{id}");
        let token = re_pause::control(&handed).expect("handoff Re-pause");
        assert_eq!(token.worker_ref, by.1, "{id}");
        f.stop(by, &token.resume_id)
            .await
            .unwrap_or_else(|e| panic!("{id}: Re-pause {e:?}"));
        let paused = f.current().await;
        // The durable _reactivation_started latch is reapplied by PostgreSQL.
        // The memory store can verify the control, operator and actual output.
        assert_eq!(paused.status, measured.status, "{id}: restored pause");
        assert_eq!(paused.session_id, grant.session_id, "{id}");
        assert_eq!(paused.worker_ref, by.1, "{id}");
        assert_eq!(paused.worker_role, by.0, "{id}");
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
