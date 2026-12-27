use super::*;

#[tokio::test]
async fn postgres_print_preflight_persists_common_status_and_restores_without_expiry() {
    use crate::core::production_map::{PrintPreflightHold, PrintPreflightStatus};
    use super::super::print_preflight;
    let pool = isolated_pool().await;
    sqlx::raw_sql("
        CREATE TABLE mini_apparatus (id TEXT PRIMARY KEY, name TEXT);
        ALTER TABLE mini_queue_states ADD COLUMN apparatus TEXT, ADD COLUMN updated_at TIMESTAMPTZ;
        ALTER TABLE mini_queue_states ADD PRIMARY KEY (canonical_apparatus_id, order_id);
        ALTER TABLE mini_queue_states ADD CONSTRAINT mini_queue_states_state_allowed
            CHECK (state IN ('pending', 'in_progress', 'paused', 'frozen', 'completed'));
        ALTER TABLE mini_queue_action_events ADD COLUMN from_state TEXT;
        ALTER TABLE mini_queue_action_events ADD CONSTRAINT mini_queue_action_events_from_state_allowed
            CHECK (from_state IN ('pending', 'in_progress', 'paused', 'frozen', 'completed'));
        ALTER TABLE mini_queue_action_events ADD CONSTRAINT mini_queue_action_events_to_state_allowed
            CHECK (to_state IN ('pending', 'in_progress', 'paused', 'frozen', 'completed'));
        ALTER TABLE mini_production_maps ADD CONSTRAINT mini_production_maps_operational_status_allowed
            CHECK (operational_status IN ('not_started', 'ready', 'in_progress', 'paused', 'frozen',
                'waiting_next_stage', 'partially_completed', 'completed', 'completed_with_issue'));
        ALTER TABLE mini_production_maps ADD CONSTRAINT mini_production_maps_flow_status_allowed
            CHECK (flow_status IN ('not_started', 'ready', 'in_progress', 'paused', 'frozen',
                'waiting_next_stage', 'partially_completed', 'completed', 'completed_with_issue',
                'free_wip', 'accepted_to_stock'));
    ").execute(&pool).await.unwrap();
    sqlx::raw_sql(include_str!("../../../migrations/postgres/0120_print_preflight_holds.sql"))
        .execute(&pool).await.unwrap();
    sqlx::raw_sql(include_str!("../../../migrations/postgres/0121_print_preflight_order_status.sql"))
        .execute(&pool).await.expect("migration accepts the new common status");
    sqlx::raw_sql(include_str!("../../../migrations/postgres/0157_print_preflight_revision.sql"))
        .execute(&pool).await.unwrap();
    let map = serde_json::json!({
        "id":"colour", "product_code":"COLOUR", "title":"Colour",
        "nodes":[{"id":"start","kind":"start","title":"Start"},
            {"id":"print","kind":"apparatus","title":"Print","apparatus_id":"apparatus:test:print"},
            {"id":"end","kind":"end","title":"End"}],
        "edges":[{"from":"start","to":"print"},{"from":"print","to":"end"}]
    });
    sqlx::query("INSERT INTO mini_production_maps (id, map_json, lifecycle_status, operational_status, flow_status)
        VALUES ('colour', $1, 'released', 'not_started', 'not_started')")
        .bind(map).execute(&pool).await.unwrap();
    let original = load_production_order_lifecycles(&pool, &["colour".into()]).await.unwrap();
    let mut hold = PrintPreflightHold {
        hold_id: "colour-trial".into(), idempotency_key: "colour-trial".into(),
        order_id: "colour".into(), apparatus: "apparatus:test:print".into(), stage_node_id: "print".into(),
        status: PrintPreflightStatus::Running,
        revision: 0,
        actor: QueueActionActor { role: "aparatchi".into(), ref_: "worker".into(), display_name: "Worker".into() },
        created_at_unix: 1, updated_at_unix: 1, expires_at_unix: 2, previous_queue_state: None,
    };
    print_preflight::put(&pool, &hold).await.unwrap();
    let restored = load_production_order_lifecycles(&pool, &["colour".into()]).await.unwrap();
    assert_eq!(restored["colour"].operational_status, ProductionOrderOperationalStatus::PrintPreflight);
    assert_eq!(restored["colour"].status, ProductionOrderLifecycleStatus::Released);
    assert_eq!(restored["colour"].flow_status, "print_preflight");
    assert_eq!(print_preflight::load_active(&pool).await.unwrap(), vec![hold.clone()],
        "the old expiry timestamp must not end the status");
    let queue: String = sqlx::query_scalar("SELECT state FROM mini_queue_states WHERE order_id = 'colour'")
        .fetch_one(&pool).await.unwrap();
    assert_eq!(queue, "print_preflight");
    hold.status = PrintPreflightStatus::Passed;
    hold.revision += 1;
    print_preflight::update(&pool, &hold).await.unwrap();
    let stale_pass = hold.clone();
    hold.status = PrintPreflightStatus::Running;
    hold.revision += 1;
    print_preflight::reopen_with_event(&pool, &hold).await.unwrap();
    assert_eq!(print_preflight::load_active(&pool).await.unwrap(), vec![hold.clone()]);
    assert!(matches!(print_preflight::update(&pool, &stale_pass).await,
        Err(ProductionMapError::PrintPreflightNotReady)));
    let stale_reopen = hold.clone();
    hold.status = PrintPreflightStatus::Passed;
    hold.revision += 1;
    print_preflight::update(&pool, &hold).await.unwrap();
    assert!(matches!(print_preflight::reopen_with_event(&pool, &stale_reopen).await,
        Err(ProductionMapError::PrintPreflightNotReady)));
    assert_eq!(print_preflight::load_active(&pool).await.unwrap(), vec![hold.clone()]);
    hold.status = PrintPreflightStatus::Running;
    hold.revision += 1;
    // A Start committed on another connection must make a stale reopen fail.
    sqlx::query("UPDATE mini_print_preflight_holds SET status = 'consumed' WHERE hold_id = $1")
        .bind(&hold.hold_id).execute(&pool).await.unwrap();
    assert!(matches!(print_preflight::reopen_with_event(&pool, &hold).await,
        Err(ProductionMapError::PrintPreflightNotReady)));
    sqlx::query("UPDATE mini_print_preflight_holds SET status = 'passed' WHERE hold_id = $1")
        .bind(&hold.hold_id).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO mini_order_control_states VALUES ('colour', 'freeze_requested')")
        .execute(&pool).await.unwrap();
    assert!(matches!(print_preflight::reopen_with_event(&pool, &hold).await,
        Err(ProductionMapError::PrintPreflightNotReady)));
    sqlx::query("DELETE FROM mini_order_control_states").execute(&pool).await.unwrap();
    hold.status = PrintPreflightStatus::Failed;
    print_preflight::update(&pool, &hold).await.unwrap();
    let reset = load_production_order_lifecycles(&pool, &["colour".into()]).await.unwrap();
    assert_eq!(reset["colour"].status, original["colour"].status);
    assert_eq!(reset["colour"].operational_status, original["colour"].operational_status);
    assert_eq!(reset["colour"].flow_status, original["colour"].flow_status);
    assert!(print_preflight::load_active(&pool).await.unwrap().is_empty());
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM mini_queue_states WHERE order_id = 'colour'")
        .fetch_one(&pool).await.unwrap();
    assert_eq!(count, 0, "missing queue row is restored exactly");
    close_isolated_pool(pool).await;
}

// Give each test its own namespace. PostgreSQL does not resolve unqualified
// function calls against pg_temp, even when the referenced tables are temporary.
async fn isolated_pool() -> PgPool {
    let url = std::env::var("MINI_ERP_TEST_ADMIN_DATABASE_URL")
        .expect("isolated PostgreSQL test database required");
    let schema = format!("test_lifecycle_{:016x}", rand::random::<u64>());
    let options = url
        .parse::<sqlx::postgres::PgConnectOptions>()
        .unwrap()
        .options([("search_path", schema.as_str())]);
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .unwrap();
    sqlx::query(&format!("CREATE SCHEMA {schema}"))
        .execute(&pool)
        .await
        .unwrap();
    sqlx::raw_sql("
        CREATE TABLE mini_production_maps (
            id TEXT PRIMARY KEY, map_json JSONB NOT NULL,
            lifecycle_status TEXT NOT NULL DEFAULT 'in_progress', lifecycle_version BIGINT NOT NULL DEFAULT 1,
            operational_status TEXT NOT NULL DEFAULT 'partially_completed',
            completed_with_issue_count BIGINT NOT NULL DEFAULT 0,
            completion_outcome TEXT NOT NULL DEFAULT '', flow_status TEXT NOT NULL DEFAULT '',
            stock_status TEXT NOT NULL DEFAULT '', lifecycle_changed_at TIMESTAMPTZ DEFAULT now(),
            operational_status_changed_at TIMESTAMPTZ DEFAULT now(), production_completed_at TIMESTAMPTZ,
            closed_at TIMESTAMPTZ
        );
        CREATE TABLE mini_queue_states (order_id TEXT, canonical_apparatus_id TEXT, state TEXT);
        CREATE TABLE mini_order_control_states (order_id TEXT PRIMARY KEY, state TEXT);
        CREATE TABLE mini_stage_order_controls (
            order_id TEXT, canonical_apparatus_id TEXT, record_json JSONB
        );
        CREATE TABLE mini_queue_action_events (
            id BIGSERIAL PRIMARY KEY, order_id TEXT, stage_node_id TEXT, action TEXT, to_state TEXT,
            payload_json JSONB DEFAULT '{}'::jsonb
        );
        CREATE TABLE mini_order_run_sessions (order_id TEXT, status TEXT,
            session_id TEXT, canonical_apparatus_id TEXT, stage_node_id TEXT,
            worker_role TEXT, worker_ref TEXT, worker_display_name TEXT,
            started_at TIMESTAMPTZ, updated_at TIMESTAMPTZ, payload_json JSONB);
        CREATE TABLE mini_progress_batches (
            batch_id TEXT, order_id TEXT, wip_status TEXT,
            canonical_next_apparatus_id TEXT, processed_by_apparatus TEXT,
            canonical_apparatus_id TEXT, payload_json JSONB,
            action TEXT DEFAULT 'complete', canonical_current_apparatus_id TEXT,
            canonical_used_by_apparatus_id TEXT, used_by_session_id TEXT,
            canonical_processed_by_apparatus_id TEXT, processed_by_session_id TEXT
        );
        CREATE TABLE mini_layer_remainder_operations (
            order_id TEXT, source_kind TEXT, response_json JSONB
        );
        CREATE TABLE mini_opening_wip_intakes (intake_id TEXT, order_id TEXT, status TEXT,
            source_apparatus TEXT, resume_apparatus TEXT, resume_stage_node_id TEXT);
        CREATE TABLE mini_opening_wip_batches (intake_id TEXT, wip_status TEXT);
        CREATE TABLE mini_production_order_lifecycle_events (
            event_id TEXT UNIQUE, order_id TEXT, from_status TEXT, to_status TEXT,
            completion_outcome TEXT, actor_role TEXT, actor_ref TEXT, actor_display_name TEXT,
            source_event_id TEXT, reason TEXT, lifecycle_version BIGINT, created_at TIMESTAMPTZ
        );
    ").execute(&pool).await.unwrap();
    sqlx::raw_sql(include_str!("../../../migrations/postgres/0138_incremental_wip_lifecycle.sql"))
        .execute(&pool)
        .await
        .unwrap();
    pool
}

async fn close_isolated_pool(pool: PgPool) {
    let schema: String = sqlx::query_scalar("SELECT current_schema()")
        .fetch_one(&pool)
        .await
        .unwrap();
    let suffix = schema.strip_prefix("test_lifecycle_").unwrap();
    assert_eq!(suffix.len(), 16);
    assert!(suffix.bytes().all(|byte| byte.is_ascii_hexdigit()));
    sqlx::query(&format!("DROP SCHEMA {schema} CASCADE"))
        .execute(&pool)
        .await
        .unwrap();
    pool.close().await;
}

async fn seed(pool: &PgPool) {
    let map = serde_json::json!({
        "id": "split", "product_code": "TEST", "title": "Split work",
        "nodes": [
            {"id": "start", "kind": "start", "title": "Start"},
            {"id": "before", "kind": "apparatus", "title": "Rezka", "apparatus_id": "apparatus:test:rezka"},
            {"id": "lam1", "kind": "apparatus", "title": "Lam1", "apparatus_id": "apparatus:test:lam1",
             "alternative_group_id": "lamination", "alternative_assigned_apparatus_id": "apparatus:test:lam2"},
            {"id": "lam2", "kind": "apparatus", "title": "Lam2", "apparatus_id": "apparatus:test:lam2",
             "alternative_group_id": "lamination", "alternative_assigned_apparatus_id": "apparatus:test:lam2"},
            {"id": "after", "kind": "apparatus", "title": "Rezka", "apparatus_id": "apparatus:test:rezka"},
            {"id": "end", "kind": "end", "title": "End"}
        ],
        "edges": [
            {"from": "start", "to": "before"}, {"from": "before", "to": "lam1"},
            {"from": "before", "to": "lam2"}, {"from": "lam1", "to": "after"},
            {"from": "lam2", "to": "after"}, {"from": "after", "to": "end"}
        ]
    });
    sqlx::query("INSERT INTO mini_production_maps (id, map_json) VALUES ('split', $1)")
        .bind(map)
        .execute(pool)
        .await
        .unwrap();
    sqlx::raw_sql(
        "
        INSERT INTO mini_queue_states VALUES
            ('split', 'apparatus:test:rezka', 'completed'),
            ('split', 'apparatus:test:lam1', 'pending'),
            ('split', 'apparatus:test:lam2', 'completed');
        INSERT INTO mini_queue_action_events (order_id, stage_node_id, action, to_state) VALUES
            ('split', 'before', 'complete', 'completed'),
            ('split', 'lam1', 'complete', 'pending'),
            ('split', 'lam2', 'start', 'in_progress'),
            ('split', 'lam2', 'complete', 'pending'),
            ('split', 'after', 'complete', 'completed');
    ",
    )
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn postgres_stage_lifecycle_split_work_and_reconciliation_are_idempotent() {
    let pool = isolated_pool().await;
    seed(&pool).await;
    reconcile_alternative_order_lifecycles(&pool).await.unwrap();
    let status: String =
        sqlx::query_scalar("SELECT lifecycle_status FROM mini_production_maps WHERE id='split'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        status, "in_progress",
        "individual completed rolls are not the operation's end"
    );
    sqlx::raw_sql("
        INSERT INTO mini_queue_action_events (order_id, stage_node_id, action, to_state) VALUES
            ('split', 'lam2', 'complete', 'completed');
        INSERT INTO mini_queue_action_events (order_id, stage_node_id, action, to_state, payload_json) VALUES
            ('split', 'lam1', 'complete', 'in_progress', '{\"completion_request\":true}');
    ").execute(&pool).await.unwrap();
    reconcile_alternative_order_lifecycles(&pool).await.unwrap();
    let after: (String, String, i64, bool) = sqlx::query_as(
        "SELECT lifecycle_status, operational_status, lifecycle_version, production_completed_at IS NOT NULL
         FROM mini_production_maps WHERE id='split'").fetch_one(&pool).await.unwrap();
    assert_eq!(
        after,
        ("production_completed".into(), "completed".into(), 2, true)
    );
    assert_eq!(
        reconcile_alternative_order_lifecycles(&pool).await.unwrap(),
        0
    );
    let event_count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM mini_production_order_lifecycle_events")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(event_count, 1);
    let old_state: String = sqlx::query_scalar(
        "SELECT state FROM mini_queue_states WHERE canonical_apparatus_id='apparatus:test:lam1'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        old_state, "pending",
        "repair must not rewrite individual apparatus history"
    );
    close_isolated_pool(pool).await;
}

#[tokio::test]
async fn lifecycle_counts_issues_once_across_local_holds_without_wip_totals() {
    let pool = isolated_pool().await;
    seed(&pool).await;
    sqlx::raw_sql(r#"
        UPDATE mini_queue_action_events SET payload_json = '{"completed_with_issue":true}'
        WHERE order_id = 'split' AND stage_node_id = 'lam2';
        INSERT INTO mini_stage_order_controls VALUES
            ('split', 'apparatus:test:lam1', '{"state":"frozen"}'),
            ('split', 'apparatus:test:lam2', '{"state":"frozen"}');
        INSERT INTO mini_order_control_states VALUES ('split', 'frozen');
    "#).execute(&pool).await.unwrap();
    reconcile_alternative_order_lifecycles(&pool).await.unwrap();
    let result: (i64, String) = sqlx::query_as(
        "SELECT completed_with_issue_count, operational_status
         FROM mini_production_maps WHERE id = 'split'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(result, (2, "frozen".into()));
    close_isolated_pool(pool).await;
}

#[tokio::test]
async fn postgres_stage_lifecycle_latest_partial_event_blocks_old_completion() {
    let pool = isolated_pool().await;
    seed(&pool).await;
    sqlx::raw_sql(
        "
        INSERT INTO mini_queue_action_events (order_id, stage_node_id, action, to_state) VALUES
            ('split', 'lam1', 'complete', 'completed'),
            ('split', 'lam2', 'complete', 'pending');
    ",
    )
    .execute(&pool)
    .await
    .unwrap();
    reconcile_alternative_order_lifecycles(&pool).await.unwrap();
    let status: String =
        sqlx::query_scalar("SELECT lifecycle_status FROM mini_production_maps WHERE id='split'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(status, "in_progress");
    close_isolated_pool(pool).await;
}

#[tokio::test]
async fn incremental_wip_projection_preserves_routes_counts_and_rollback() {
    let pool = isolated_pool().await;
    seed(&pool).await;
    sqlx::raw_sql("INSERT INTO mini_progress_batches (batch_id, order_id, action, wip_status,
            canonical_apparatus_id, canonical_next_apparatus_id, payload_json)
        SELECT n::text, 'split', 'roll_complete', 'waiting', 'apparatus:test:rezka',
            'apparatus:test:lam1', '{\"stage_node_id\":\"before\",\"next_stage_node_id\":\"lam1\"}'::jsonb
        FROM generate_series(1, 2500) n;").execute(&pool).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    let inputs = super::super::stage_execution::inputs_tx(&mut tx, "split").await.unwrap();
    assert_eq!(inputs.len(), 1, "roll count does not expand lifecycle inputs");
    assert_eq!(inputs[0].target_node, "lam1");
    assert!(inputs[0].available);
    let count: (i64, i64) = sqlx::query_as("SELECT waiting_next_stage_count,
        (SELECT sum(batch_count)::bigint FROM mini_progress_batch_work_inputs WHERE order_id='split')
        FROM mini_progress_batch_lifecycle_totals WHERE order_id='split'")
        .fetch_one(&mut *tx).await.unwrap();
    assert_eq!(count, (2500, 2500));
    sqlx::raw_sql("UPDATE mini_progress_batches SET wip_status='in_use',
        canonical_current_apparatus_id='apparatus:test:lam2', canonical_used_by_apparatus_id='apparatus:test:lam2',
        used_by_session_id='session-distinct-for-each-roll',
        payload_json=payload_json || '{\"wip_route_binding\":{\"source_stage_node_id\":\"before\",\"stage_node_id\":\"lam2\",\"consumer_apparatus_ids\":[\"apparatus:test:lam1\",\"apparatus:test:lam2\"],\"map_fingerprint\":\"test\",\"remapped\":false}}'::jsonb
        WHERE batch_id IN ('1','2');
        UPDATE mini_progress_batches SET wip_status='processed', processed_by_apparatus='warehouse:fg'
        WHERE batch_id='3';
        DELETE FROM mini_progress_batches WHERE batch_id='4';")
        .execute(&mut *tx).await.unwrap();
    let inputs = super::super::stage_execution::inputs_tx(&mut tx, "split").await.unwrap();
    assert_eq!(inputs.len(), 2);
    assert!(inputs.iter().any(|i| i.target_node == "lam2" && !i.available));
    let counts: (i64, i64, i64, i64) = sqlx::query_as("SELECT free_wip_count,
        waiting_next_stage_count, in_use_wip_count, accepted_wip_count
        FROM mini_progress_batch_lifecycle_totals WHERE order_id='split'")
        .fetch_one(&mut *tx).await.unwrap();
    assert_eq!(counts, (0, 2496, 2, 1));
    tx.rollback().await.unwrap();
    let restored: i64 = sqlx::query_scalar("SELECT waiting_next_stage_count
        FROM mini_progress_batch_lifecycle_totals WHERE order_id='split'").fetch_one(&pool).await.unwrap();
    assert_eq!(restored, 2500);
    sqlx::query("DELETE FROM mini_progress_batches WHERE order_id='split'").execute(&pool).await.unwrap();
    let empty: i64 = sqlx::query_scalar("SELECT count(*) FROM mini_progress_batch_work_inputs WHERE order_id='split'")
        .fetch_one(&pool).await.unwrap();
    assert_eq!(empty, 0, "reset removes obsolete route classes");
    close_isolated_pool(pool).await;
}

#[tokio::test]
async fn recorded_card_refresh_uses_counts_without_reading_roll_history() {
    use crate::core::production_map::{QueueActionProgressWrite, OrderRunSession, OrderProgressEvent};
    let pool = isolated_pool().await;
    seed(&pool).await;
    sqlx::query("UPDATE mini_production_maps SET operational_status='in_progress', flow_status='in_progress'
        WHERE id='split'").execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO mini_progress_batches (order_id, action, wip_status, canonical_apparatus_id, payload_json)
        VALUES ('split','roll_complete','waiting','apparatus:test:rezka','{\"stage_node_id\":\"after\"}')")
        .execute(&pool).await.unwrap();
    let actor = QueueActionActor {role:"aparatchi".into(),ref_:"worker".into(),display_name:"Worker".into()};
    let session: OrderRunSession = serde_json::from_value(serde_json::json!({
        "session_id":"active", "apparatus":"apparatus:test:rezka", "order_id":"split", "stage_node_id":"after",
        "status":"active", "worker_role":"aparatchi", "worker_ref":"worker", "worker_display_name":"Worker",
        "started_at_unix":1, "updated_at_unix":2, "payload_json":{}
    })).unwrap();
    let progress: OrderProgressEvent = serde_json::from_value(serde_json::json!({
        "event_id":"card", "session_id":"active", "apparatus":"apparatus:test:rezka", "order_id":"split",
        "action":"roll_complete", "produced_qty":1.0, "uom":"m", "worker_role":"aparatchi",
        "worker_ref":"worker", "worker_display_name":"Worker", "payload_json":{"rezka_record_frame_index":1}
    })).unwrap();
    let mut write = QueueActionProgressWrite {
        apparatus:"apparatus:test:rezka".into(), map_update:None, states:BTreeMap::new(), sequence_updates:BTreeMap::new(),
        event: serde_json::from_value(serde_json::json!({"event_id":"card", "apparatus":"apparatus:test:rezka",
            "order_id":"split", "action":"roll_complete", "from_state":"in_progress", "to_state":"in_progress",
            "policy":"free_pick", "actor":actor, "payload_json":{"rezka_expected_output_revision":1}})).unwrap(),
        session:Some(session), progress_event:Some(progress), progress_batch:None, progress_batches:vec![],
        progress_batch_updates:vec![], opening_wip_batch_updates:vec![], raw_material_stock_transitions:vec![],
        qolip_checkouts:vec![], returned_paint_report:None, order_control_update:None, schedule_reservation_status:None,
        print_preflight_hold_id:None, print_preflight_cancel_hold_id:None,
    };
    // The hot path must remain independent of unbounded event/session history.
    sqlx::raw_sql("DROP TABLE mini_order_run_sessions; DROP TABLE mini_queue_action_events")
        .execute(&pool).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    assert!(refresh_recorded_rezka_output_tx(&mut tx, &write).await.unwrap());
    let projection: (String, String, String, i64) = sqlx::query_as("SELECT lifecycle_status,
        operational_status, flow_status, lifecycle_version FROM mini_production_maps WHERE id='split'")
        .fetch_one(&mut *tx).await.unwrap();
    assert_eq!(projection, ("in_progress".into(), "in_progress".into(), "free_wip".into(), 1));
    write.event.action = ApparatusQueueAction::Complete;
    assert!(!refresh_recorded_rezka_output_tx(&mut tx, &write).await.unwrap(), "closure needs full lifecycle validation");
    write.event.action = ApparatusQueueAction::RollComplete;
    sqlx::query("UPDATE mini_production_maps SET operational_status='frozen' WHERE id='split'")
        .execute(&mut *tx).await.unwrap();
    assert!(!refresh_recorded_rezka_output_tx(&mut tx, &write).await.unwrap(), "non-running projections use normal derivation");
    tx.rollback().await.unwrap();
    close_isolated_pool(pool).await;
}
