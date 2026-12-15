use super::*;
use crate::core::production_map::cancel_start;

// Exercise the same projection that feeds the queue. Only PostgreSQL actually
// issues and consumes a Cancel Start checkpoint. The stored token is a fixture.
#[tokio::test]
async fn a_returning_owner_cannot_recover_an_old_start_grant_after_handoff() {
    for (id, second) in [("CR-CANCEL-010", A2), ("CR-CANCEL-011", R1)] {
        let f = CutRun::new(A1).await;
        let mut initial = f.original.clone();
        initial.status = OrderRunStatus::Active;
        initial.updated_at_unix = initial.started_at_unix;
        initial.payload_json = json!({
            "input_progress_batch_id":f.input.batch_id,"input_progress_qr_payload":f.input.qr_payload,
            "stage_work_protocol":1,"wip_started_at_unix":100,"last_action":"start"});
        let grant = CancelStartControl {
            session_id: SESSION.into(),
            worker_ref: A1.1.into(),
            token: cancel_start::fingerprint(&initial),
            previous_state: State::Pending,
        };
        initial.payload_json["_cancel_start"] = json!({"control":grant});
        assert_eq!(
            cancel_start::control(&initial),
            Some(grant.clone()),
            "{id}: valid untouched grant"
        );
        // Seed each measured stop, then use the real ordinary Cut Resume.
        // This makes no assumption about ownership after a temporary stop.
        for (from, to) in [(A1, second), (second, A1)] {
            let mut measured = f.original.clone();
            measured.worker_role = from.0.into();
            measured.worker_ref = from.1.into();
            measured.worker_display_name = actor(from).display_name;
            measured.payload_json["_cancel_start"] = json!({"control":grant});
            f.store.data.put_order_run_session(measured).await.unwrap();
            f.store
                .put_apparatus_queue_states(CUT, [(ORDER.into(), "paused".into())].into())
                .await
                .unwrap();
            let mut current = f.resume(to, &[CUT.into()]).await.unwrap().session.unwrap();
            assert_eq!(current.session_id, SESSION, "{id}");
            assert_eq!(current.worker_ref, to.1, "{id}");
            assert_eq!(current.worker_role, to.0, "{id}");
            assert_eq!(
                current.payload_json["input_progress_batch_id"], f.input.batch_id,
                "{id}"
            );
            assert_eq!(current.status, OrderRunStatus::Active, "{id}");
            assert!(
                cancel_start::control(&current).is_none(),
                "{id}: stale Start grant for {to:?}"
            );
            // Also reject a client retaining the complete original grant
            // when both the current ref and the session ID match again.
            current.payload_json["_cancel_start"] = json!({"control":grant});
            assert!(
                cancel_start::control(&current).is_none(),
                "{id}: fingerprint after return"
            );
            assert_eq!(
                f.store
                    .progress_batch(&f.input.batch_id)
                    .await
                    .unwrap()
                    .unwrap(),
                f.input,
                "{id}"
            );
        }
    }
}
