use super::*;

#[path = "map_snapshot_tests.rs"]
mod map_snapshot_tests;
#[path = "queue_history_tests.rs"]
mod queue_history_tests;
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
            batch.payload_json["unrelated_history"] = serde_json::json!("not a control input");
            batch.payload_json["contained_kadr_count"] = serde_json::json!(index);
            if index == 1 {
                batch.payload_json["origin"] = serde_json::json!("layer_remainder");
                batch.payload_json["layer_remainder_operation_id"] = serde_json::Value::Null;
            }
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
    let ids = [peer.id.clone(), visible.id.clone()];
    let complete = store.queue_batch_snapshot(&ids, &[]).await.unwrap();
    let scoped = store
        .queue_batch_snapshot(&ids[1..], &ids[..1])
        .await
        .unwrap();
    assert_eq!(scoped[&peer.id].as_ref(), &page[&peer.id]);
    assert_eq!(complete[&peer.id].as_ref(), &all[&peer.id]);
    assert_eq!(
        store.queue_batch_snapshot(&ids, &[]).await.unwrap(),
        complete
    );
    // Exercise both the journaled and direct peer projections. The ordinary
    // read must still retain QR, label and full history after both cache hits.
    for (details, peers, expected) in [
        (&ids[..], &ids[..0], &all),
        (&ids[1..], &ids[..1], &page),
    ] {
        let controls = store.queue_control_snapshot(details, peers).await.unwrap();
        for (id, full) in expected {
            let projected = &controls[id];
            assert_eq!(projected.len(), full.len());
            for (row, source) in projected.iter().zip(full) {
                assert_eq!(row.batch_id, source.batch_id);
                assert_eq!(row.session_id, source.session_id);
                assert_eq!(row.completed_at_unix, source.completed_at_unix);
                assert_eq!(row.status, source.status);
                assert_eq!(row.action, source.action);
                assert_eq!(row.wip_status, source.wip_status);
                assert!(row.qr_payload.is_empty());
                let mut payload = source.payload_json.clone();
                payload.as_object_mut().unwrap().remove("unrelated_history");
                assert_eq!(row.payload_json, payload);
                let map = if *id == peer.id { &peer } else { &visible };
                assert_eq!(
                    resolve_wip_input_route(map, row).ok(),
                    resolve_wip_input_route(map, source).ok()
                );
            }
        }
    }
    assert_eq!(store.queue_batch_snapshot(&ids, &[]).await.unwrap(), complete);
    assert_eq!(all[&visible.id], page[&visible.id]);
    assert_eq!(all[&peer.id].len(), 4);
    assert_eq!(page[&peer.id].len(), 3);
    let routes = |rows: &[OrderProgressBatch]| {
        rows.iter()
            .map(|batch| format!("{:?}", resolve_wip_input_route(&peer, batch)))
            .collect::<BTreeSet<_>>()
    };
    assert_eq!(routes(&all[&peer.id]), routes(&page[&peer.id]));
    // Two otherwise identical unpinned inputs must not share a route
    // representative when one claims its own producing session.
    for (index, producer) in ["cut-run", "print-run"].iter().enumerate() {
        let mut roll = original_batch();
        roll.batch_id = format!("legacy-{index}");
        roll.qr_payload = format!("{:024X}", 200 + index);
        roll.session_id = (*producer).into();
        roll.wip_status = OrderProgressBatchWipStatus::InUse;
        roll.used_by_session_id = "cut-run".into();
        roll.used_by_apparatus = CUT.into();
        roll.next_apparatus.clear();
        roll.payload_json["next_stage_node_id"] = serde_json::json!("");
        store.put_order_progress_batch(roll).await.unwrap();
    }
    let page = store
        .queue_control_batches(
            std::slice::from_ref(&visible.id),
            std::slice::from_ref(&peer.id),
        )
        .await
        .unwrap();
    let legacy = page[&peer.id]
        .iter()
        .filter(|row| row.batch_id.starts_with("legacy-"))
        .collect::<Vec<_>>();
    assert_eq!(legacy.len(), 2);
    for row in legacy {
        assert_eq!(
            resolve_wip_input_route(&peer, row).is_ok(),
            row.session_id != row.used_by_session_id
        );
    }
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

#[tokio::test]
async fn queue_histories_match_fresh_reads_across_commit_order_and_scope_changes() {
    let (pool, store, admin, name) = fixture().await;
    let first = alternative_map();
    let mut second = first.clone();
    second.id = "zakaz-batch-peer".into();
    let ids = vec![first.id.clone(), second.id.clone()];
    store.put_map(first).await.unwrap();
    store.put_map(second).await.unwrap();
    let empty = store.queue_batch_snapshot(&ids, &[]).await.unwrap();
    assert!(empty.is_empty());
    for (i, id) in ids.iter().enumerate() {
        let mut row = original_batch();
        row.batch_id = format!("batch-{i}");
        row.qr_payload = format!("{:024X}", 200 + i);
        row.order_id = id.clone();
        store.put_order_progress_batch(row).await.unwrap();
    }
    let original = store.queue_batch_snapshot(&ids, &[]).await.unwrap();
    assert_eq!(original.len(), 2);
    let change = "UPDATE mini_progress_batches SET description=$1 WHERE batch_id=$2";
    let mut late = pool.begin().await.unwrap();
    sqlx::query(change)
        .bind("late")
        .bind("batch-0")
        .execute(&mut *late)
        .await
        .unwrap();
    sqlx::query(change)
        .bind("early")
        .bind("batch-1")
        .execute(&pool)
        .await
        .unwrap();
    let early = store.queue_batch_snapshot(&ids, &[]).await.unwrap();
    assert!(Arc::ptr_eq(&early[&ids[0]], &original[&ids[0]]));
    assert_eq!(early[&ids[1]][0].description, "early");
    late.commit().await.unwrap();
    let both = store.queue_batch_snapshot(&ids, &[]).await.unwrap();
    assert_eq!(both[&ids[0]][0].description, "late");
    assert!(Arc::ptr_eq(&early[&ids[1]], &both[&ids[1]]));
    let mut rollback = pool.begin().await.unwrap();
    sqlx::query(change)
        .bind("never")
        .bind("batch-0")
        .execute(&mut *rollback)
        .await
        .unwrap();
    rollback.rollback().await.unwrap();
    let unchanged = store.queue_batch_snapshot(&ids, &[]).await.unwrap();
    assert!(ids.iter().all(|id| Arc::ptr_eq(&both[id], &unchanged[id])));

    sqlx::query(
        "INSERT INTO mini_progress_batch_changes(order_id)
                 SELECT 'other' FROM generate_series(1,2049)",
    )
    .execute(&pool)
    .await
    .unwrap();
    let reset = store.queue_batch_snapshot(&ids, &[]).await.unwrap();
    assert_eq!(reset, both);
    assert!(!Arc::ptr_eq(&both[&ids[0]], &reset[&ids[0]]));

    let subset = vec![ids[1].clone(), "zakaz-missing".into()];
    let scoped = store.queue_batch_snapshot(&subset, &[]).await.unwrap();
    assert_eq!(scoped.len(), 1);
    assert!(scoped.contains_key(&ids[1]));
    let restored = store.queue_batch_snapshot(&ids, &[]).await.unwrap();
    assert_eq!(restored, both);
    sqlx::query("UPDATE mini_progress_batches SET order_id=$1 WHERE batch_id='batch-1'")
        .bind(&ids[0])
        .execute(&pool)
        .await
        .unwrap();
    let moved = store.queue_batch_snapshot(&ids, &[]).await.unwrap();
    let fresh = store.progress_batches_for_orders(&ids).await.unwrap();
    assert_eq!(moved.len(), 1);
    assert_eq!(moved[&ids[0]].as_ref(), &fresh[&ids[0]]);
    assert_eq!(fresh[&ids[0]].len(), 2);
    sqlx::query("DELETE FROM mini_progress_batches WHERE batch_id='batch-1'")
        .execute(&pool)
        .await
        .unwrap();
    let deleted = store.queue_batch_snapshot(&ids, &[]).await.unwrap();
    assert_eq!(deleted[&ids[0]].len(), 1);
    sqlx::query("TRUNCATE mini_progress_batches CASCADE")
        .execute(&pool)
        .await
        .unwrap();
    assert!(
        store
            .queue_batch_snapshot(&ids, &[])
            .await
            .unwrap()
            .is_empty()
    );
    cleanup(pool, store, admin, name).await;
}

async fn seed_control_histories(
    pool: &PgPool,
    store: &PostgresProductionMapStore,
    count: i32,
) -> i32 {
    let orders = 100;
    for i in 0..orders {
        let mut map = alternative_map();
        map.id = format!("zakaz-profile-{i}");
        store.put_map(map).await.unwrap();
    }
    sqlx::query(
        "INSERT INTO mini_progress_batches
        (batch_id,session_id,apparatus,canonical_apparatus_id,order_id,action,status,
         produced_qty,uom,qr_payload,label_item_code,label_item_name,executor_name,
         worker_role,worker_ref,worker_display_name,wip_status,current_apparatus,
         canonical_current_apparatus_id,next_apparatus,canonical_next_apparatus_id,
         payload_json,production_completed_at)
         SELECT 'profile-'||n,'session-'||n,$1,$1,'zakaz-profile-'||(n%$2),
                'detach_roll','roll_detached',100,'m',lpad(to_hex(n),24,'0'),'item','roll',
                'operator','aparatchi','worker','operator',
                CASE WHEN n%7=0 THEN 'waiting' ELSE 'processed' END,$1,$1,$3,$3,
                jsonb_build_object('stage_node_id','lamination_1','next_stage_node_id','apparatus_6',
                  'contained_kadr_count',1,'history',repeat(md5(n::text),32)), now()
         FROM generate_series(1,$4::int) n",
    )
    .bind(LAM).bind(orders).bind(CUT).bind(count).execute(pool).await.unwrap();
    sqlx::query("ANALYZE mini_progress_batches")
        .execute(pool)
        .await
        .unwrap();
    orders
}

#[tokio::test]
async fn queue_controls_reload_only_changed_orders_above_old_cutoff() {
    let (pool, store, admin, name) = fixture().await;
    let orders = seed_control_histories(&pool, &store, 8193).await;
    let ids = (0..orders)
        .map(|i| format!("zakaz-profile-{i}"))
        .collect::<Vec<_>>();
    let before = store.queue_control_snapshot(&ids, &[]).await.unwrap();
    assert_eq!(before.values().map(|rows| rows.len()).sum::<usize>(), 8193);
    let warm = store.queue_control_snapshot(&ids, &[]).await.unwrap();
    assert!(ids.iter().all(|id| Arc::ptr_eq(&before[id], &warm[id])));

    // A fresh transaction changes an actual control input. Unrelated orders
    // stay shared. The full read remains authoritative for the changed order.
    sqlx::query(
        "UPDATE mini_progress_batches SET payload_json =
        jsonb_set(payload_json, '{contained_kadr_count}', '9') WHERE batch_id='profile-1'",
    )
    .execute(&pool)
    .await
    .unwrap();
    let after = store.queue_control_snapshot(&ids, &[]).await.unwrap();
    assert!(!Arc::ptr_eq(&warm[&ids[1]], &after[&ids[1]]));
    assert!(
        ids.iter()
            .filter(|id| **id != ids[1])
            .all(|id| Arc::ptr_eq(&warm[id], &after[id]))
    );
    let direct = store.queue_control_snapshot(&ids[1..2], &[]).await.unwrap();
    assert_eq!(direct[&ids[1]], after[&ids[1]]);
    let row = after[&ids[1]]
        .iter()
        .find(|r| r.batch_id == "profile-1")
        .unwrap();
    assert_eq!(row.payload_json["contained_kadr_count"], 9);
    assert!(row.payload_json.get("history").is_none());
    let full = store.progress_batch("profile-1").await.unwrap().unwrap();
    assert_eq!(full.payload_json["history"].as_str().unwrap().len(), 1024);
    assert_eq!(full.payload_json["contained_kadr_count"], 9);
    cleanup(pool, store, admin, name).await;
}

/// Runs only on the disposable database created by fixture(). Time the same
/// control calculation with a cold cache, warm history and one changed order.
#[tokio::test]
#[ignore = "isolated PostgreSQL queue memory and latency benchmark"]
async fn large_queue_control_profile() {
    let (pool, store, admin, name) = fixture().await;
    let count: i32 = std::env::var("QUEUE_PROFILE_ROWS")
        .unwrap_or_else(|_| "60000".into())
        .parse()
        .unwrap();
    let orders = seed_control_histories(&pool, &store, count).await;
    let canonical = CanonicalApparatusService::new(Arc::new(
        PostgresCanonicalApparatusRepository::new(pool.clone()),
    ));
    let service = ProductionMapService::new(
        store.clone(),
        Arc::new(CanonicalServiceApparatusResolver::new(canonical)),
    );
    let mut reference = None;
    for round in 0..11 {
        if round > 5 {
            sqlx::query(
                "UPDATE mini_progress_batches SET description=$1 WHERE batch_id='profile-1'",
            )
            .bind(round.to_string())
            .execute(&pool)
            .await
            .unwrap();
        }
        let start = std::time::Instant::now();
        let controls = service.queue_action_controls().await.unwrap();
        let elapsed = start.elapsed();
        assert_eq!(controls[CUT].len(), orders as usize);
        eprintln!(
            "queue rows={count} round={round} ms={:.3}",
            elapsed.as_secs_f64() * 1000.
        );
        if let Some(expected) = &reference {
            assert_eq!(expected, &controls);
        } else {
            use sha2::{Digest, Sha256};
            eprintln!(
                "controls={:x}",
                Sha256::digest(serde_json::to_vec(&controls).unwrap())
            );
            reference = Some(controls);
        }
    }
    drop(service);
    cleanup(pool, store, admin, name).await;
}
