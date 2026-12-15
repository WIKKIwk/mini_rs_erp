use super::*;
use cross_role_db::execution_rows;
const URL: &str = "CANCEL_START_TEST_DATABASE_URL";
const CUT: &str = MACHINES[0];

fn worker(role: &str, id: &str) -> QueueActionActor {
    QueueActionActor {
        role: role.into(),
        ref_: id.into(),
        display_name: format!("Cut {id}"),
    }
}

async fn deny(f: &Fixture, id: &str, session: &str, token: &str, by: QueueActionActor) {
    let before = execution_rows(&f.pool, &f.order).await;
    assert!(
        before["sessions"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|s| s["session_id"] == session)),
        "{id}"
    );
    assert_eq!(token.len(), 64, "{id}");
    assert!(token.bytes().all(|c| c.is_ascii_hexdigit()), "{id}");
    let rejected = f
        .service
        .cancel_started_work(CUT, &f.order, session, token, &[CUT.into()], by)
        .await;
    assert_eq!(
        rejected,
        Err(ProductionMapError::QueueActionNotAllowed),
        "{id}"
    );
    assert_eq!(
        execution_rows(&f.pool, &f.order).await,
        before,
        "{id}: invalid undo changed production rows"
    );
}

#[tokio::test]
#[ignore = "isolated CANCEL_START_TEST_DATABASE_URL required"]
async fn another_operator_cannot_undo_a_cut_start_or_take_the_original_wip() {
    cross_role_db::isolated(URL, |pool| async move {
        let f = Fixture::with_pool(CUT, pool.clone()).await;
        let c = f.start().await;
        let held = f.batch().await;
        assert_eq!(held.used_by_session_id, c.session_id);
        assert_eq!(held.wip_status, OrderProgressBatchWipStatus::InUse);
        assert_eq!(c.worker_ref, actor().ref_);
        deny(
            &f,
            "CR-CANCEL-003",
            &c.session_id,
            &c.token,
            worker("rezka_master", "master-1"),
        )
        .await;
        assert_eq!(f.control().await, Some(c.clone()));
        f.cancel(&c).await.unwrap();
        let returned = f.batch().await;
        assert_eq!(returned.wip_status, OrderProgressBatchWipStatus::Waiting);
        assert_eq!(returned.qr_payload, f.original.qr_payload);
        assert_eq!(returned.produced_qty, f.original.produced_qty);
        assert_eq!(returned.payload_json, f.original.payload_json);

        let master = worker("rezka_master", "master-1");
        let start = f
            .service
            .apply_apparatus_queue_action_with_progress(
                CUT,
                &f.order,
                Action::Start,
                &[CUT.into()],
                master.clone(),
                QueueProgressInput {
                    qr_payload: f.original.qr_payload.clone(),
                    ..Default::default()
                },
            )
            .await
            .unwrap()
            .session
            .unwrap();
        assert_eq!(start.worker_role, master.role);
        assert_eq!(start.worker_ref, master.ref_);
        assert_ne!(start.session_id, c.session_id);
        assert_eq!(f.batch().await.used_by_session_id, start.session_id);
        // Legacy master Starts may lack a checkpoint. Use an unissued, well-formed
        // token then. Never replay the previous successful cancellation receipt.
        let token = f
            .control()
            .await
            .map(|control| {
                assert_eq!(control.session_id, start.session_id);
                assert_eq!(control.worker_ref, master.ref_);
                control.token
            })
            .unwrap_or_else(|| "f".repeat(64));
        for (id, other) in [
            ("CR-CANCEL-004", actor()),
            ("CR-CANCEL-005", worker("rezka_master", "master-2")),
        ] {
            deny(&f, id, &start.session_id, &token, other).await;
            assert_eq!(f.batch().await.used_by_session_id, start.session_id, "{id}");
        }
    })
    .await;
}

async fn handoff(pool: sqlx::PgPool, id: &str, next: QueueActionActor) {
    let f = Fixture::with_pool(CUT, pool).await;
    let c = f.start().await;
    // Ordinary measured removal has a documented cross-worker Resume.
    // The separate temporary handoff policy is still an open decision.
    let first_frame: RezkaFrameProgressInput = serde_json::from_value(json!({
        "produced_qty":14.0,"gross_qty":2.0,"finished_goods_kg":1.75,
        "finished_goods_meter":14.0,"bobina_kg":0.25,"diameter":38.0
    }))
    .unwrap();
    let detached = f
        .service
        .apply_apparatus_queue_action_with_progress(
            CUT,
            &f.order,
            Action::DetachRoll,
            &[CUT.into()],
            actor(),
            QueueProgressInput {
                rezka_frames: vec![first_frame.clone(), first_frame],
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(
        detached.session.as_ref().unwrap().status,
        OrderRunStatus::RollDetached,
        "{id}"
    );
    let old = detached.progress_batch.unwrap();
    assert_eq!(old.worker_ref, actor().ref_, "{id}");
    let resumed = f
        .service
        .apply_apparatus_queue_action_with_progress(
            CUT,
            &f.order,
            Action::Resume,
            &[CUT.into()],
            next.clone(),
            Default::default(),
        )
        .await
        .unwrap()
        .session
        .unwrap();
    assert_eq!(resumed.session_id, c.session_id, "{id}");
    assert_eq!(resumed.worker_role, next.role, "{id}");
    assert_eq!(resumed.worker_ref, next.ref_, "{id}");
    let frame = serde_json::from_value(
        json!({"produced_qty":51.0,"gross_qty":7.25,"bobina_kg":0.5,"diameter":48.0}),
    )
    .unwrap();
    let progress = f
        .service
        .apply_apparatus_queue_action_with_progress(
            CUT,
            &f.order,
            Action::RollComplete,
            &[CUT.into()],
            next.clone(),
            QueueProgressInput {
                rezka_record_frame_index: Some(1),
                rezka_output_cycle: resumed.payload_json["rezka_output_cycle"]
                    .as_str()
                    .unwrap_or(&c.session_id)
                    .to_string(),
                rezka_frames: vec![frame],
                ..Default::default()
            },
        )
        .await
        .unwrap()
        .progress_batch
        .unwrap();
    assert_eq!(progress.worker_role, next.role, "{id}");
    assert_eq!(progress.worker_ref, next.ref_, "{id}");
    assert_eq!(progress.produced_qty, 51.0, "{id}");
    assert_ne!(progress.qr_payload, f.original.qr_payload, "{id}");
    assert!(f.control().await.is_none(), "{id}");
    let input = f.batch().await;
    assert_eq!(input.used_by_session_id, c.session_id, "{id}");
    deny(&f, id, &c.session_id, &c.token, actor()).await;
    assert_eq!(f.batch().await, input, "{id}");
    let retained = f
        .store
        .progress_batch(&progress.batch_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(retained.qr_payload, progress.qr_payload, "{id}");
    assert_eq!(retained.worker_ref, next.ref_, "{id}");
    assert_eq!(retained.produced_qty, 51.0, "{id}");
    let first = f
        .store
        .progress_batch(&old.batch_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(first.worker_ref, actor().ref_, "{id}");
    assert_eq!(first.qr_payload, old.qr_payload, "{id}");
    assert_eq!(first.produced_qty, 14.0, "{id}");
}

#[tokio::test]
#[ignore = "isolated CANCEL_START_TEST_DATABASE_URL required"]
async fn first_worker_cannot_undo_a_peer_frame_on_the_same_input() {
    cross_role_db::isolated(URL, |pool| {
        handoff(pool, "CR-CANCEL-010", worker("aparatchi", "cut-2"))
    })
    .await;
}

#[tokio::test]
#[ignore = "isolated CANCEL_START_TEST_DATABASE_URL required"]
async fn first_worker_cannot_undo_a_master_frame_on_the_same_input() {
    cross_role_db::isolated(URL, |pool| {
        handoff(pool, "CR-CANCEL-011", worker("rezka_master", "master-1"))
    })
    .await;
}
