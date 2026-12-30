use std::sync::Arc;

use std::collections::BTreeMap;

use crate::core::production_map::*;

use super::fixtures::service_with_default_apparatus;

const PECHAT_ID: &str = "apparatus:default:bosma_7";
const LAMINATION_ID: &str = "apparatus:default:asset-007";

#[tokio::test]
async fn production_workflow_audit_reports_duplicate_qr_and_unknown_order_batch() {
    let store = Arc::new(MemoryProductionMapStore::new());
    let service = service_with_default_apparatus(store.clone()).await;
    store
        .put_map(super::fixtures::canonical_apparatus_stage_map(
            "zakaz-audit-ok",
            PECHAT_ID,
            "7 ta rangli pechat",
        ))
        .await
        .expect("map");

    let first = audit_test_batch("batch-1", "zakaz-audit-ok", "DUPLICATE-QR");
    let second = audit_test_batch("batch-2", "zakaz-audit-ok", "DUPLICATE-QR");
    let orphan = audit_test_batch("batch-3", "missing-order", "ORPHAN-QR");
    store
        .put_order_progress_batch(first)
        .await
        .expect("first batch");
    store
        .put_order_progress_batch(second)
        .await
        .expect("second batch");
    store
        .put_order_progress_batch(orphan)
        .await
        .expect("orphan batch");

    let report = service.audit_production_workflow().await.expect("audit");
    assert!(!report.ok);
    assert!(
        report
            .violations
            .iter()
            .any(|violation| violation.code == "duplicate_qr_payload"
                && violation.order_id == "zakaz-audit-ok"
                && violation.subject == "DUPLICATE-QR")
    );
    assert!(
        report
            .violations
            .iter()
            .any(|violation| violation.code == "unknown_order_progress_batch"
                && violation.order_id == "missing-order"
                && violation.subject == "batch-3")
    );
}

#[tokio::test]
async fn production_workflow_audit_reports_queue_and_lineage_invariants() {
    let store = Arc::new(MemoryProductionMapStore::new());
    let service = service_with_default_apparatus(store.clone()).await;
    let order_id = "zakaz-audit-invariants";
    let apparatus = PECHAT_ID;
    store
        .put_map(super::fixtures::canonical_apparatus_stage_map(
            order_id,
            apparatus,
            "7 ta rangli pechat",
        ))
        .await
        .expect("map");
    store
        .put_apparatus_queue_states(
            apparatus,
            BTreeMap::from([(order_id.to_string(), "corrupt_state".to_string())]),
        )
        .await
        .expect("queue states");
    store
        .put_apparatus_sequence(
            apparatus,
            vec![
                order_id.to_string(),
                order_id.to_string(),
                "missing-order".to_string(),
            ],
        )
        .await
        .expect("sequence");

    let report = service.audit_production_workflow().await.expect("audit");
    assert!(!report.ok);
    assert!(report.violations.iter().any(|violation| {
        violation.code == "invalid_queue_state" && violation.order_id == order_id
    }));
    assert!(report.violations.iter().any(|violation| {
        violation.code == "duplicate_queue_sequence_order" && violation.order_id == order_id
    }));
    assert!(report.violations.iter().any(|violation| {
        violation.code == "unknown_order_queue_sequence" && violation.order_id == "missing-order"
    }));
}

fn audit_test_batch(batch_id: &str, order_id: &str, qr_payload: &str) -> OrderProgressBatch {
    OrderProgressBatch {
        batch_id: batch_id.to_string(),
        revision: 1,
        session_id: format!("session-{batch_id}"),
        started_at_unix: 0,
        completed_at_unix: 0,
        apparatus: PECHAT_ID.to_string(),
        order_id: order_id.to_string(),
        action: queue_state::ApparatusQueueAction::Pause,
        status: OrderProgressBatchStatus::Paused,
        produced_qty: 1.0,
        uom: "m".to_string(),
        qr_payload: qr_payload.to_string(),
        label_item_code: order_id.to_string(),
        label_item_name: order_id.to_string(),
        executor_name: "Worker".to_string(),
        worker_role: "aparatchi".to_string(),
        worker_ref: "worker-audit".to_string(),
        worker_display_name: "Worker Audit".to_string(),
        wip_status: OrderProgressBatchWipStatus::Waiting,
        status_detail: OrderProgressBatchStatusDetail::default(),
        current_apparatus: PECHAT_ID.to_string(),
        current_location: PECHAT_ID.to_string(),
        next_apparatus: LAMINATION_ID.to_string(),
        parent_batch_id: String::new(),
        used_by_session_id: String::new(),
        used_by_apparatus: String::new(),
        processed_by_session_id: String::new(),
        processed_by_apparatus: String::new(),
        return_ink_kg: None,
        lamination_print_leftover_rolls: None,
        lamination_film_leftover_rolls: None,
        rezka_bosma_waste: None,
        rezka_lamination_waste: None,
        rezka_edge_waste: None,
        total_waste: None,
        finished_goods_kg: None,
        bobina_kg: None,
        finished_goods_meter: None,
        diameter: None,
        description: String::new(),
        payload_json: serde_json::json!({}),
    }
}

#[tokio::test]
async fn duplicate_qr_groups_match_full_audit_across_replacements_and_older_reads() {
    let service = service_with_default_apparatus(Arc::new(MemoryProductionMapStore::new())).await;
    let initial = BTreeMap::from([
        ("a".to_owned(), audit_test_batch(" a ", "order-2", " First ")),
        ("b".to_owned(), audit_test_batch("b", " order-1 ", "FIRST")),
        ("c".to_owned(), audit_test_batch("c", "order-3", "Other")),
        ("d".to_owned(), audit_test_batch("d", "order-3", " other ")),
    ]);
    let mut edited = initial.clone();
    edited.get_mut("a").unwrap().qr_payload = "FIRST".into();
    edited.get_mut("b").unwrap().order_id = "order-8".into();
    edited.remove("c");
    let mut cleared = edited.clone();
    cleared.get_mut("b").unwrap().qr_payload = " ".into();
    cleared.insert("x".into(), audit_test_batch("x", "order-x", "Other"));
    for rows in [&initial, &edited, &cleared, &initial, &BTreeMap::new(), &edited] {
        assert_eq!(service.audit_duplicate_qr_groups(rows).await, full_duplicate_qr_audit(rows));
    }
}

fn audit_session_row(
    id: &str,
    status: OrderRunStatus,
    payload_json: serde_json::Value,
) -> OrderRunSession {
    OrderRunSession {
        session_id: id.into(),
        apparatus: PECHAT_ID.into(),
        order_id: "order".into(),
        stage_node_id: "print".into(),
        status,
        worker_role: "aparatchi".into(),
        worker_ref: "worker-audit".into(),
        worker_display_name: "Worker Audit".into(),
        started_at_unix: 1,
        updated_at_unix: 2,
        payload_json,
    }
}

#[tokio::test]
async fn audit_winning_rows_determine_lineage_qr_and_paused_progress() {
    use serde_json::json;
    let store = Arc::new(MemoryProductionMapStore::new());
    let service = service_with_default_apparatus(store.clone()).await;
    store
        .put_map(super::fixtures::canonical_apparatus_stage_map(
            "order",
            PECHAT_ID,
            "7 ta rangli pechat",
        ))
        .await
        .unwrap();
    store
        .put_apparatus_queue_states(
            PECHAT_ID,
            BTreeMap::from([("order".into(), "paused".into())]),
        )
        .await
        .unwrap();
    let session = audit_session_row("session-a", OrderRunStatus::Paused, json!({}));
    let mut lost = audit_test_batch(" a ", "order", "lost");
    let mut winner = audit_test_batch("a", "order", " ÄBc ");
    winner.session_id = " session-a ".into();
    winner.status = OrderProgressBatchStatus::Resumed;
    let mut child = audit_test_batch("b", "order", "ÄbC");
    child.session_id = "session-a".into();
    child.status = OrderProgressBatchStatus::Resumed;
    child.parent_batch_id = " a ".into();
    child.payload_json = json!({"origin":"layer_remainder","finished_goods_stock_id":"  "});
    child.worker_ref.push(' ');
    child.wip_status = OrderProgressBatchWipStatus::Processed;
    child.processed_by_apparatus = "Warehouse:finished".into();
    child.processed_by_session_id = "receipt".into();
    let mut accepted = child.clone();
    accepted.batch_id = "c".into();
    accepted.qr_payload = "äbc".into();
    accepted.worker_ref = winner.worker_ref.clone();
    accepted.payload_json["finished_goods_stock_id"] = json!("valid");
    lost.session_id = "session-a".into();
    store
        .seed_audit_rows(
            [session],
            [
                lost,
                audit_test_batch(" ", " order ", "ÄBc"),
                winner,
                child,
                accepted,
            ],
        )
        .await;
    let expected = ProductionWorkflowAuditReport {
        ok: false,
        checked_order_count: 1,
        checked_session_count: 1,
        checked_batch_count: 3,
        violations: vec![
            ProductionWorkflowAuditViolation::new(
                "blank_progress_batch_id",
                "order",
                "",
                "every progress batch must have a stable batch_id",
            ),
            ProductionWorkflowAuditViolation::new(
                "duplicate_progress_batch_id",
                "",
                "a",
                "progress batch ids must be unique in the audit source",
            ),
            ProductionWorkflowAuditViolation::new(
                "accepted_wip_missing_stock_id",
                "order",
                "b",
                "warehouse-accepted WIP must reference finished_goods_stock_id",
            ),
            ProductionWorkflowAuditViolation::new(
                "layer_remainder_producer_mismatch",
                "order",
                "b",
                "returned input must retain the source roll's producer apparatus and worker",
            ),
            ProductionWorkflowAuditViolation::new(
                "paused_session_progress_mismatch",
                "order",
                "session-a",
                "an interrupted session must have a matching progress batch",
            ),
            ProductionWorkflowAuditViolation::new(
                "duplicate_qr_payload",
                "order",
                "ÄBc",
                "duplicate progress QR is used by batches: a,b",
            ),
        ],
    };
    for cached in [false, true, true] {
        assert_eq!(
            service.workflow_audit_with_qr_cache(cached).await.unwrap(),
            expected
        );
    }
}

#[tokio::test]
async fn audit_distinguishes_pause_exceptions_and_requeue_state() {
    use OrderRunStatus::{Paused, RollDetached};
    use serde_json::json;
    let store = Arc::new(MemoryProductionMapStore::new());
    let service = service_with_default_apparatus(store.clone()).await;
    let transfer = json!({"_print_transfer":{"session_id":"transfer","apparatus":PECHAT_ID,"stage_node_id":"print","transfer_id":"t"}});
    let pause =
        json!({"_temporary_pause":{"revision":2,"paused_at_unix":3},"_temporary_pause_revision":2});
    let mut stale = pause.clone();
    stale["_temporary_pause_revision"] = json!(3);
    let sessions = [
        ("pause", Paused, pause),
        ("stale", Paused, stale),
        ("transfer", Paused, transfer.clone()),
        ("wrong", Paused, transfer),
        (
            "removed",
            RollDetached,
            json!({"roll_removed_from_apparatus":true}),
        ),
        ("handoff", Paused, json!({"worker_handoff":true})),
        ("requeue", Paused, json!({"requeued_at_tail":true})),
        ("detached", RollDetached, json!({"requeued_at_tail":true})),
        ("bad-type", Paused, json!({"worker_handoff":"true"})),
        ("matched", RollDetached, json!({})),
    ]
    .map(|(id, status, payload)| audit_session_row(id, status, payload));
    let mut batch = audit_test_batch("roll", "order", "");
    batch.session_id = " matched ".into();
    batch.action = queue_state::ApparatusQueueAction::DetachRoll;
    batch.status = OrderProgressBatchStatus::RollDetached;
    store.seed_audit_rows(sessions, [batch]).await;
    let report = service.audit_production_workflow().await.unwrap();
    assert_eq!(report.checked_session_count, 10);
    let missing: Vec<_> = report
        .violations
        .iter()
        .filter(|v| v.code == "paused_session_progress_mismatch")
        .map(|v| v.subject.as_str())
        .collect();
    assert_eq!(missing, ["stale", "wrong", "bad-type"]);
    assert_eq!(
        report.violations.last().unwrap().detail,
        "more than one active or paused session exists: pause,stale,transfer,wrong,removed,handoff,detached,bad-type,matched"
    );
}

#[tokio::test]
#[ignore = "run in isolation to measure peak RSS"]
async fn audit_large_fixture() {
    let store = Arc::new(MemoryProductionMapStore::new());
    let service = service_with_default_apparatus(store.clone()).await;
    store
        .put_map(super::fixtures::canonical_apparatus_stage_map(
            "order",
            PECHAT_ID,
            "7 ta rangli pechat",
        ))
        .await
        .unwrap();
    let sessions = (0..2381).map(|i| {
        audit_session_row(
            &format!("session-{i}"),
            OrderRunStatus::Completed,
            serde_json::json!({"large":"s".repeat(16384)}),
        )
    });
    let batches = (0..61209).map(|i| {
        let mut batch = audit_test_batch(&format!("{i}"), "order", &format!("qr-{i}"));
        batch.session_id = format!("session-{}", i % 2381);
        batch.payload_json = serde_json::json!({"large":"b".repeat(2048)});
        batch
    });
    store.seed_audit_rows(sessions, batches).await;
    let start = std::time::Instant::now();
    let report = service.audit_production_workflow().await.unwrap();
    eprintln!(
        "AUDIT {:?} {:?}",
        start.elapsed(),
        report.violations.first()
    );
    assert!(report.ok);
    assert_eq!(
        (report.checked_batch_count, report.checked_session_count),
        (61209, 2381)
    );
}
