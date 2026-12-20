use super::*;
use crate::core::production_map::{self as pm, service_queue_support::*};
use std::sync::Arc;

#[test]
fn index_matches_scans_for_claims_alternatives_first_matches_and_invalid_routes() {
    let map = map();
    let view = chain::ProjectionMap::new(&map);
    let reference = chain::ProjectionMap::reference(&map);
    let mut claimed = batch();
    claimed.used_by_session_id = "claimed".into();
    claimed.payload_json["next_stage_node_id"] = json!("apparatus_6");
    claimed.payload_json["contained_kadr_count"] = json!(0);
    let mut other = batch();
    other.next_apparatus = CUT2.into();
    other.payload_json["next_stage_node_id"] = json!("apparatus_7");
    let mut historical = batch();
    historical.wip_status = OrderProgressBatchWipStatus::Processed;
    historical.payload_json["wip_route_binding"] = json!({"stage_node_id":" apparatus_6 "});
    historical.payload_json["contained_kadr_count"] = json!(3);
    let mut later = historical.clone();
    later.payload_json["contained_kadr_count"] = json!(9);
    let mut invalid = batch();
    invalid.payload_json["wip_route_binding"] = json!(null);
    let mut foreign = batch();
    foreign.order_id = "different".into();
    let rows = vec![invalid, foreign, claimed, historical, later, other];
    for order in [rows.clone(), rows.into_iter().rev().collect()] {
        for end in 0..=order.len() {
            let rows = &order[..end];
            let index = QueueBatchIndex::build(&view, rows).unwrap();
            for apparatus in [CUT, CUT2, LAM, ""] {
                let indexed = queue_control_order_input(
                    &map.id,
                    &view,
                    apparatus,
                    rows,
                    Some(&index),
                    &[],
                    None,
                );
                let scan = queue_control_order_input(
                    &map.id,
                    &reference,
                    apparatus,
                    rows,
                    None,
                    &[],
                    None,
                );
                assert_eq!(
                    indexed.waiting_reentry_stage_node_id,
                    scan.waiting_reentry_stage_node_id
                );
                for stage in ["apparatus_6", "apparatus_7", "lam1", "missing"] {
                    for previous in [None, Some(" "), Some(LAM)] {
                        let a =
                            queue_control_stage_projection(&indexed, previous, apparatus, stage);
                        let b = queue_control_stage_projection(&scan, previous, apparatus, stage);
                        assert_eq!(
                            a.has_waiting_previous_stage_wip,
                            b.has_waiting_previous_stage_wip
                        );
                        assert_eq!(a.input_contained_kadr_count, b.input_contained_kadr_count);
                    }
                }
            }
        }
    }
}

#[test]
fn reuses_only_equal_map_and_history_even_when_work_or_queue_state_changes() {
    let service =
        pm::ProductionMapService::new_for_test(Arc::new(pm::MemoryProductionMapStore::new()));
    let mut map = map();
    let mut rows = Arc::new(vec![batch()]);
    let read = |map: &ProductionMapDefinition,
                rows: &Arc<Vec<OrderProgressBatch>>,
                states: &BTreeMap<_, _>| {
        let view = service.snapshot_projection(map);
        let snapshot = service.snapshot_stage_work(&view, &[], Some(rows), &[], states);
        let input = queue_control_order_input(
            &map.id,
            &view,
            CUT,
            rows,
            snapshot.index.as_deref(),
            &[],
            None,
        );
        let target = input.waiting_reentry_stage_node_id;
        (snapshot.work, snapshot.index, target)
    };
    let (work, first, target) = read(&map, &rows, &BTreeMap::new());
    let first = first.unwrap();
    assert_eq!(target.as_deref(), Some("apparatus_6"));
    let states = BTreeMap::from([(
        CUT.to_string(),
        BTreeMap::from([(map.id.clone(), "completed".into())]),
    )]);
    let (changed, same, _) = read(&map, &rows, &states);
    assert!(!Arc::ptr_eq(&work, &changed));
    assert!(Arc::ptr_eq(&first, &same.unwrap()));
    assert!(Arc::ptr_eq(
        &first,
        &read(&map, &Arc::new((*rows).clone()), &states).1.unwrap()
    ));
    map.nodes[3].alternative_group_id.clear();
    let (_, ambiguous, target) = read(&map, &rows, &states);
    assert!(!Arc::ptr_eq(&first, &ambiguous.unwrap()));
    assert_eq!(target, None);
    map.nodes[3].alternative_group_id = "alt_cut_6".into();
    assert!(read(&map, &rows, &states).2.is_some());
    Arc::make_mut(&mut rows)[0].wip_status = OrderProgressBatchWipStatus::Processed;
    assert_eq!(read(&map, &rows, &states).2, None);
    assert!(read(&map, &Arc::new(Vec::new()), &states).1.is_none());
}

#[test]
fn oversized_keys_fall_back_to_scanning_without_losing_a_valid_roll() {
    let map = map();
    let view = chain::ProjectionMap::new(&map);
    let mut large = batch();
    large.payload_json["next_stage_node_id"] = json!("x".repeat(70_000));
    large.payload_json["contained_kadr_count"] = json!(2);
    let rows = [batch(), large];
    let index = QueueBatchIndex::build(&view, &rows);
    assert!(index.is_none());
    let input = queue_control_order_input(&map.id, &view, CUT, &rows, index.as_ref(), &[], None);
    assert_eq!(
        input.waiting_reentry_stage_node_id.as_deref(),
        Some("apparatus_6")
    );
}
