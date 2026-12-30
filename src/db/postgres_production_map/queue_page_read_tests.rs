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

#[tokio::test]
async fn claim_inputs_keep_competing_orders_and_exclude_peer_stations() {
    let (pool, store, admin, name) = fixture().await;
    store.put_map(alternative_map()).await.unwrap();
    let mut peer = alternative_map();
    peer.id = "zakaz-other-claim".into();
    store.put_map(peer.clone()).await.unwrap();
    store.put_apparatus_sequence(CUT, vec![peer.id.clone(), ORDER.into()]).await.unwrap();
    store.put_apparatus_sequence(LAM, vec![ORDER.into()]).await.unwrap();
    sqlx::query("INSERT INTO mini_queue_states
        (apparatus, canonical_apparatus_id, order_id, state)
        VALUES ($1,$1,$3,'pending'),($1,$1,$4,'in_progress'),($2,$2,$3,'paused')")
        .bind(CUT).bind(LAM).bind(ORDER).bind(&peer.id).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO mini_order_control_states (order_id,state,frozen_at_unix)
                 VALUES ($1,'frozen',1)").bind(&peer.id).execute(&pool).await.unwrap();

    let (sequences, states, frozen) = store.queue_claim_inputs(CUT).await.unwrap().unwrap();
    assert_eq!(sequences.len(), 1);
    assert_eq!(states.len(), 1);
    assert_eq!(sequences[CUT], store.apparatus_sequences().await.unwrap()[CUT]);
    assert_eq!(states[CUT], store.apparatus_queue_states().await.unwrap()[CUT]);
    assert_eq!(states[CUT][&peer.id], "in_progress");
    assert_eq!(frozen, BTreeSet::from([peer.id]));
    let (empty_sequence, empty_states, _) = store.queue_claim_inputs(CUT2).await.unwrap().unwrap();
    assert!(empty_sequence.is_empty() && empty_states.is_empty());
    cleanup(pool, store, admin, name).await;
}

#[tokio::test]
async fn queue_claim_session_stage_matches_live_reads_on_status_changes() {
    let (pool, store, admin, name) = fixture().await;
    store.put_map(alternative_map()).await.unwrap();
    assert_eq!(store.active_queue_stage(CUT, ORDER).await.unwrap(), None);
    sqlx::query(
        "INSERT INTO mini_order_run_sessions
        (session_id,apparatus,canonical_apparatus_id,order_id,status,stage_node_id,payload_json)
        VALUES ('scope-session',$1,$1,$2,'active','apparatus_6',jsonb_build_object('history', repeat('x',65536)))",
    )
    .bind(CUT).bind(ORDER).execute(&pool).await.unwrap();
    for status in ["active", "paused", "roll_detached", "frozen", "completed"] {
        sqlx::query("UPDATE mini_order_run_sessions SET status=$1 WHERE session_id='scope-session'")
            .bind(status).execute(&pool).await.unwrap();
        let actual = store.active_queue_stage(CUT, ORDER).await.unwrap();
        let full = store.active_order_run_session(CUT, ORDER).await.unwrap();
        assert_eq!(actual, full.map(|s| s.stage_node_id), "{status}");
        assert_eq!(store.active_queue_stage(CUT2, ORDER).await.unwrap(), None);
    }
    cleanup(pool, store, admin, name).await;
}

async fn seed_opening_inputs(pool: &PgPool, count: i32) {
    sqlx::query(
        "INSERT INTO mini_opening_wip_intakes
         (intake_id,idempotency_key,request_fingerprint,order_id,entry_apparatus,
          source_operation,current_location,resume_apparatus,resume_stage_node_id,status)
         SELECT 'i-'||n,'ik-'||n,'fp',$1,$2,'cut','stock',$2,'apparatus_6',
                CASE WHEN n=3 THEN 'cancelled' ELSE 'confirmed' END
         FROM generate_series(1,3) n",
    )
    .bind(ORDER).bind(CUT).execute(pool).await.unwrap();
    sqlx::query(
        "INSERT INTO mini_opening_wip_batches
         (batch_id,intake_id,order_id,sequence_no,qr_payload,quantity_basis,
          label_item_code,label_item_name,wip_status)
         SELECT 'b-'||n,'i-'||((n-1)%3+1),$1,n,left(md5(n::text),24),'unknown',
                'code','label',CASE WHEN n%3=2 THEN 'processed' ELSE 'waiting' END
         FROM generate_series(1,$2::int) n",
    )
    .bind(ORDER).bind(count).execute(pool).await.unwrap();
}

#[tokio::test]
async fn opening_candidates_exclude_cancelled_consumed_and_claimed_inputs() {
    let (pool, store, admin, name) = fixture().await;
    store.put_map(alternative_map()).await.unwrap();
    seed_opening_inputs(&pool, 6).await;
    let waiting = store.waiting_opening_intakes(ORDER).await.unwrap();
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].intake_id, "i-1");
    assert!(store.waiting_opening_intakes("zakaz-other").await.unwrap().is_empty());
    sqlx::query("UPDATE mini_opening_wip_batches SET wip_status='in_use' WHERE intake_id='i-1'")
        .execute(&pool).await.unwrap();
    assert!(store.waiting_opening_intakes(ORDER).await.unwrap().is_empty());
    cleanup(pool, store, admin, name).await;
}

/// Run in separate processes with and without QUEUE_PROFILE_FULL for comparable RSS.
#[tokio::test]
#[ignore = "requires disposable PostgreSQL for the opening WIP read benchmark"]
async fn profile_opening_start_inputs() {
    let (pool, store, admin, name) = fixture().await;
    store.put_map(alternative_map()).await.unwrap();
    seed_opening_inputs(&pool, 60_000).await;
    let full = std::env::var_os("QUEUE_PROFILE_FULL").is_some();
    for round in 0..6 {
        let began = std::time::Instant::now();
        let intakes = if full {
            store.opening_wip_records(OpeningWipQuery {
                order_id: ORDER.into(), wip_status: None, limit: 10_000,
            }).await.unwrap().into_iter()
              .filter(|r| r.intake.status == OpeningWipIntakeStatus::Confirmed
                  && r.batches.iter().any(|b| b.wip_status == OpeningWipBatchStatus::Waiting))
              .map(|r| r.intake).collect::<Vec<_>>()
        } else {
            store.waiting_opening_intakes(ORDER).await.unwrap()
        };
        assert_eq!(intakes.len(), 1);
        assert_eq!(intakes[0].intake_id, "i-1");
        eprintln!("opening full={full} round={round} ms={:.3}", began.elapsed().as_secs_f64()*1000.);
    }
    cleanup(pool, store, admin, name).await;
}

#[tokio::test]
#[ignore = "requires disposable PostgreSQL for the station read benchmark"]
async fn profile_station_claim_inputs() {
    let (pool, store, admin, name) = fixture().await;
    sqlx::query(
        "INSERT INTO mini_production_maps (id, product_code, title, order_number, map_json)
         SELECT 'zakaz-b-'||n, 'item', 'order', n::text, jsonb_build_object('id','zakaz-b-'||n)
         FROM generate_series(1,1000) n",
    ).execute(&pool).await.unwrap();
    sqlx::query(
        "INSERT INTO mini_queue_states (apparatus, canonical_apparatus_id, order_id, state)
         SELECT a.id,a.id,m.id,'pending' FROM
             (SELECT id FROM mini_apparatus ORDER BY id=$1 DESC, id LIMIT 8) a
             CROSS JOIN mini_production_maps m WHERE m.id LIKE 'zakaz-b-%'",
    ).bind(CUT).execute(&pool).await.unwrap();
    let full = std::env::var_os("QUEUE_PROFILE_FULL").is_some();
    for round in 0..11 {
        let began = std::time::Instant::now();
        let count = if full {
            let (_, states, _) = tokio::try_join!(
                store.apparatus_sequences(),
                store.apparatus_queue_states(),
                store.order_control_states(),
            ).unwrap();
            assert_eq!(states.len(), 8);
            states[CUT].len()
        } else {
            store.queue_claim_inputs(CUT).await.unwrap().unwrap().1[CUT].len()
        };
        assert_eq!(count, 1000);
        eprintln!("station full={full} round={round} ms={:.3}", began.elapsed().as_secs_f64()*1000.);
    }
    cleanup(pool, store, admin, name).await;
}

#[tokio::test]
async fn mixed_control_snapshot_reuses_only_clean_details_and_reloads_peers() {
    use crate::db::postgres_production_map::order_query_helpers::load_batch_histories;
    let (pool, store, admin, name) = fixture().await;
    seed_control_histories(&pool, &store, 1500).await;
    let ids: Vec<_> = (0..4).map(|i| format!("zakaz-profile-{i}")).collect();
    let details = &ids[..2];
    let peers = &ids[2..];
    let check = |detail: Vec<String>, peer: Vec<String>| {
        let pool = pool.clone();
        let store = store.clone();
        async move {
            let result = store.queue_control_snapshot(&detail, &peer).await.unwrap();
            // Match the legacy controls projection. The uncached full-history
            // helper includes fields that were never part of a control row.
            let expected = load_batch_histories(&pool, &detail, &peer, true)
                .await
                .unwrap()
                .into_iter()
                .map(|(id, rows)| (id, Arc::new(rows)))
                .collect::<BTreeMap<_, _>>();
            assert_eq!(result, expected);
            result
        }
    };
    let first = check(details.to_vec(), peers.to_vec()).await;
    let warm = check(details.to_vec(), peers.to_vec()).await;
    for id in details {
        assert_eq!(warm[id].len(), 15);
        assert!(Arc::ptr_eq(&first[id], &warm[id]));
    }
    for id in peers {
        assert!(warm[id].len() < 15);
        assert!(!Arc::ptr_eq(&first[id], &warm[id]));
    }
    // Non-control readers still return complete fields, including the QR.
    let full = store.queue_batch_snapshot(details, peers).await.unwrap();
    assert!(!full[&ids[0]][0].qr_payload.is_empty());
    assert!(warm[&ids[0]][0].qr_payload.is_empty());

    let change = "UPDATE mini_progress_batches SET payload_json =
        jsonb_set(payload_json, '{contained_kadr_count}', '9') WHERE order_id = $1";
    let mut later = pool.begin().await.unwrap();
    sqlx::query(change)
        .bind(&ids[0])
        .execute(&mut *later)
        .await
        .unwrap();
    sqlx::query(change)
        .bind(&ids[2])
        .execute(&pool)
        .await
        .unwrap();
    let early = check(details.to_vec(), peers.to_vec()).await;
    assert!(Arc::ptr_eq(&warm[&ids[0]], &early[&ids[0]]));
    assert_ne!(early[&ids[2]], warm[&ids[2]]);
    later.commit().await.unwrap();
    let late = check(details.to_vec(), peers.to_vec()).await;
    assert!(!Arc::ptr_eq(&early[&ids[0]], &late[&ids[0]]));
    assert!(Arc::ptr_eq(&early[&ids[1]], &late[&ids[1]]));
    let mut cancelled = pool.begin().await.unwrap();
    sqlx::query(change)
        .bind(&ids[1])
        .execute(&mut *cancelled)
        .await
        .unwrap();
    cancelled.rollback().await.unwrap();
    let stable = check(details.to_vec(), peers.to_vec()).await;
    assert!(Arc::ptr_eq(&late[&ids[1]], &stable[&ids[1]]));

    // Promote a former peer to detail. Request one ID in both sets.
    let promoted = check(ids[..3].to_vec(), ids[1..].to_vec()).await;
    assert!(ids[..3].iter().all(|id| promoted[id].len() == 15));
    check(peers.to_vec(), details.to_vec()).await;
    check(details.to_vec(), peers.to_vec()).await;
    check(vec![format!(" {} ", ids[0]), ids[1].clone()], ids.clone()).await;
    check(vec![ids[0].clone()], peers.to_vec()).await;
    check(Vec::new(), peers.to_vec()).await;
    sqlx::query("DELETE FROM mini_progress_batches WHERE order_id = $1")
        .bind(&ids[0])
        .execute(&pool)
        .await
        .unwrap();
    let removed = check(details.to_vec(), peers.to_vec()).await;
    assert!(!removed.contains_key(&ids[0]));
    cleanup(pool, store, admin, name).await;
}

/// Compare in separate processes with and without QUEUE_PROFILE_UNCACHED.
#[tokio::test]
#[ignore = "isolated PostgreSQL mixed queue control memory and latency benchmark"]
async fn mixed_queue_control_profile() {
    use crate::db::postgres_production_map::order_query_helpers::load_batch_histories;

    let (pool, store, admin, name) = fixture().await;
    let orders = seed_control_histories(&pool, &store, 60_000).await;
    let ids: Vec<_> = (0..orders).map(|i| format!("zakaz-profile-{i}")).collect();
    let (details, peers) = ids.split_at(ids.len() - 1);
    let uncached = std::env::var_os("QUEUE_PROFILE_UNCACHED").is_some();
    for round in 0..8 {
        if round > 0 {
            sqlx::query(
                "UPDATE mini_progress_batches SET payload_json =
                 jsonb_set(payload_json, '{contained_kadr_count}', to_jsonb($1::int))
                 WHERE batch_id = 'profile-1'",
            )
            .bind(round + 1)
            .execute(&pool)
            .await
            .unwrap();
        }
        let start = std::time::Instant::now();
        let rows = if uncached {
            load_batch_histories(&pool, details, peers, true)
                .await
                .unwrap()
                .into_iter()
                .map(|(id, rows)| (id, Arc::new(rows)))
                .collect()
        } else {
            store.queue_control_snapshot(details, peers).await.unwrap()
        };
        let elapsed = start.elapsed();
        assert_eq!(rows.len(), ids.len());
        assert!(details.iter().all(|id| rows[id].len() == 600));
        assert_eq!(rows[&peers[0]].len(), 2);
        let changed = rows[&ids[1]]
            .iter()
            .find(|b| b.batch_id == "profile-1")
            .unwrap();
        assert_eq!(changed.payload_json["contained_kadr_count"], round + 1);
        eprintln!(
            "uncached={uncached} round={round} us={}",
            elapsed.as_micros()
        );
    }
    cleanup(pool, store, admin, name).await;
}
