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
