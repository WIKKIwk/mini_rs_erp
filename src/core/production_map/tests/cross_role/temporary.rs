use super::*;
use crate::core::production_map::temporary_pause;

#[tokio::test]
async fn temporary_continuation_cannot_replay_an_ordinary_resume_checkpoint() {
    for (id, owner, by) in [
        ("CR-TEMPRESUME-031", A1, A1),
        ("CR-TEMPRESUME-032", A1, A2),
        ("CR-TEMPRESUME-033", A1, R1),
        ("CR-TEMPRESUME-034", R1, A1),
        ("CR-TEMPRESUME-035", R1, R1),
        ("CR-TEMPRESUME-036", R1, R2),
    ] {
        let f = CutRun::new(owner).await;
        f.resume(owner, &[CUT.into()])
            .await
            .unwrap_or_else(|e| panic!("{id}: ordinary resume {e:?}"));
        let running = f.current().await;
        let old = re_pause::control(&running).unwrap();
        assert_eq!(old.worker_ref, owner.1, "{id}");
        let stop = temporary_pause::control(&running).unwrap();
        f.service
            .temporarily_pause_work(
                CUT,
                ORDER,
                SESSION,
                &stop.token,
                &[CUT.into()],
                actor(owner),
            )
            .await
            .unwrap_or_else(|e| panic!("{id}: temporary stop {e:?}"));
        let paused = f.current().await;
        assert!(temporary_pause::is_temporarily_paused(&paused), "{id}");
        assert!(
            paused.payload_json.get("_resume_pause").is_none(),
            "{id}: old grant survived stop"
        );
        // The scenario assumes a continuation has already occurred. No
        // expectation about attribution of subsequent labor or waste (Q1).
        f.resume(by, &[CUT.into()])
            .await
            .unwrap_or_else(|e| panic!("{id}: prepare temporary continuation {e:?}"));
        let active = f.current().await;
        assert_eq!(active.status, OrderRunStatus::Active, "{id}");
        assert_eq!(active.session_id, SESSION, "{id}");
        assert!(!temporary_pause::is_temporarily_paused(&active), "{id}");
        assert!(
            re_pause::control(&active).is_none(),
            "{id}: temporary continuation issued ordinary authority"
        );
        assert!(
            active.payload_json.get("_resume_pause").is_none(),
            "{id}: unexpected ordinary checkpoint"
        );
        let before = f.snapshot().await;
        let attempts = f.store.re_pause_calls.load(Ordering::Relaxed);
        assert_eq!(
            f.stop(by, &old.resume_id).await,
            Err(ProductionMapError::QueueActionNotAllowed),
            "{id}: stale Re-pause"
        );
        assert_eq!(
            f.store.re_pause_calls.load(Ordering::Relaxed),
            attempts + 1,
            "{id}: must reach checkpoint guard"
        );
        assert_eq!(
            f.snapshot().await,
            before,
            "{id}: rejected token changed the cycle"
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
        assert!(
            temporary_pause::control(&active).is_some(),
            "{id}: compatible stop"
        );
    }
}
