use super::*;
use crate::core::production_map::{chain, wip_route::resolve_wip_input_route};
use std::collections::BTreeSet;

#[tokio::test]
async fn queue_page_batches_keep_visible_rows_and_all_distinct_peer_routes() {
    let (pool, store, admin, name) = fixture().await;
    let peer = alternative_map();
    let mut visible = peer.clone();
    visible.id = "zakaz-visible-queue".into();
    store.put_map(peer.clone()).await.unwrap();
    store.put_map(visible.clone()).await.unwrap();
    for (order, offset) in [(&peer, 0), (&visible, 4)] {
        for index in 0..4 {
            let mut batch = original_batch();
            batch.batch_id = format!("queue-batch-{}", index + offset);
            batch.order_id = order.id.clone();
            batch.qr_payload = format!("{:024X}", 100 + index + offset);
            batch.produced_qty += f64::from(index);
            if index == 2 {
                batch.next_apparatus = CUT2.into();
                batch.payload_json["next_stage_node_id"] = "apparatus_7".into();
            }
            if index == 3 {
                // Explicit JSON null is a malformed persisted binding. A missing
                // binding on an older QR still uses the canonical legacy resolver.
                batch.payload_json["wip_route_binding"] = serde_json::Value::Null;
            }
            store.put_order_progress_batch(batch).await.unwrap();
        }
    }
    let all = store
        .progress_batches_for_orders(&[peer.id.clone(), visible.id.clone()])
        .await
        .unwrap();
    let page = store
        .queue_control_batches(
            std::slice::from_ref(&visible.id),
            std::slice::from_ref(&peer.id),
        )
        .await
        .unwrap();
    assert_eq!(all[&visible.id], page[&visible.id]);
    assert_eq!(all[&peer.id].len(), 4);
    assert_eq!(page[&peer.id].len(), 3);
    let routes = |rows: &[OrderProgressBatch]| {
        rows.iter()
            .map(|batch| format!("{:?}", resolve_wip_input_route(&peer, batch)))
            .collect::<BTreeSet<_>>()
    };
    assert_eq!(routes(&all[&peer.id]), routes(&page[&peer.id]));
    cleanup(pool, store, admin, name).await;
}

#[tokio::test]
async fn order_snapshot_maps_match_two_reads_with_alternatives_and_missing_node_index() {
    let (pool, store, admin, name) = fixture().await;
    let seed = alternative_map();
    let mut peer = old_map();
    peer.id = "zakaz-queue-peer".into();
    store.put_map(peer.clone()).await.unwrap();
    store.put_map(seed.clone()).await.unwrap();
    let ids = vec![seed.id.clone()];
    for missing in [false, true] {
        if missing {
            sqlx::query("DELETE FROM mini_production_map_nodes WHERE map_id=$1")
                .bind(&seed.id)
                .execute(&pool)
                .await
                .unwrap();
        }
        let initial = store.maps_for_snapshot_scope(&[], &ids).await.unwrap();
        let expected_stations = chain::work_apparatus_ids(initial.iter()).collect::<BTreeSet<_>>();
        let stations: Vec<_> = expected_stations.iter().cloned().collect();
        let expected = store
            .maps_for_snapshot_scope(&stations, &ids)
            .await
            .unwrap();
        let (maps, actual_stations) = store.order_snapshot_maps(&ids).await.unwrap().unwrap();
        assert!(expected.iter().any(|map| map.id == peer.id));
        assert_eq!(maps, expected);
        assert_eq!(actual_stations, expected_stations);
    }
    cleanup(pool, store, admin, name).await;
}
