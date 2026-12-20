use super::*;

fn window(value: Value, version: &str) -> Window {
    Window {
        order_stamp: None,
        pages: vec![value],
        version: version.into(),
        epoch: "epoch".into(),
        revision: 1,
        bytes: 1,
        created: Instant::now(),
        prepared: Mutex::new(BTreeMap::new()),
        prepared_bytes: AtomicUsize::new(0),
    }
}

#[test]
fn sparse_colour_patch_keeps_maps_and_explicit_nulls() {
    let before = json!({"maps":[{"id":"a","program":"x".repeat(10000)}],
        "queue_states":{"press":{"a":"pending"}},"optional":"old","removed":true});
    let after = json!({"maps":[{"id":"a","program":"x".repeat(10000)}],
        "queue_states":{"press":{"a":"paused"}},"optional":null});
    let mut ops = Vec::new();
    diff(&before, &after, &mut Vec::new(), &mut ops);
    assert_eq!(ops.len(), 3);
    assert!(ops.iter().all(|op| op["path"][0] != "maps"));
    assert!(
        ops.iter()
            .any(|op| op["op"] == "set" && op["value"].is_null())
    );
    assert!(ops.iter().any(|op| op["op"] == "remove"));
    assert!(json!(ops).to_string().len() < 512);
}

#[tokio::test]
async fn checkpoint_advances_cursors_without_repeating_content() {
    let a = window(
        json!({"maps":[],"version":"old","rev":1,"epoch":"epoch","next_cursor":"a"}),
        "old",
    );
    let b = window(
        json!({"maps":[],"version":"new","rev":2,"epoch":"epoch","next_cursor":"b"}),
        "new",
    );
    let first = prepared(&a, &b, "1").await;
    let second = prepared(&a, &b, "1").await;
    assert_eq!(first.as_bytes().as_ptr(), second.as_bytes().as_ptr());
    let wire: sockudo_ws::Message = Message::Text(second).into();
    let sockudo_ws::Message::Text(bytes) = wire else { panic!("expected text") };
    assert_eq!(first.as_bytes().as_ptr(), bytes.as_ptr());
    let value: Value = serde_json::from_str(&first).unwrap();
    assert_eq!(value["type"], "page_window_checkpoint");
    assert_eq!(value["next_cursors"], json!(["b"]));
    assert!(value.get("changes").is_none());
}

#[test]
fn subscriptions_are_bounded_and_ids_unique() {
    assert!(requests("[]").is_err());
    assert!(requests(r#"[{"id":"x","view":"orders","length":10001}]"#).is_err());
    assert!(
        requests(
            r#"[{"id":"x","view":"orders","length":20},{"id":"x","view":"closed","length":20}]"#
        )
        .is_err()
    );
    assert!(
        requests(r#"[{"id":"1","view":"sequence","apparatus":"apparatus:a","length":40}]"#)
            .is_ok()
    );
}

#[tokio::test]
async fn oversized_patches_require_resync_and_cached_variants_are_bounded() {
    let a = window(json!({"maps":[]}), "old");
    let b = window(
        json!({"maps":[{"program":"x".repeat(MAX_DELTA_BYTES)}]}),
        "new",
    );
    let frame = prepared(&a, &b, "1").await;
    let message: Value = serde_json::from_str(&frame).unwrap();
    assert_eq!(message["type"], "page_window_resync");
    assert!(frame.len() < 1024);
    for id in 0..100 {
        prepared(&a, &b, &id.to_string()).await;
    }
    let variants = b.prepared.lock().await;
    assert!(variants.len() <= 8);
    assert!(variants.values().map(|value| value.len()).sum::<usize>() <= MAX_DELTA_BYTES);
    assert_eq!(
        b.retained_bytes(),
        b.bytes + variants.values().map(|value| value.len()).sum::<usize>()
    );
}

#[tokio::test]
async fn active_subscription_registry_and_expired_recovery_are_bounded() {
    let hub = PageLiveHub::default();
    let mut active = Vec::new();
    for index in 0..MAX_FEEDS + 16 {
        active.push(hub.subscribe(index.to_string()).await);
    }
    assert_eq!(hub.feeds.lock().await.len(), MAX_FEEDS);
    assert!(Arc::ptr_eq(&active[0], &hub.subscribe("0".into()).await));
    let mut expired = window(json!({}), "expired");
    expired.created = Instant::now() - HISTORY_TTL * 2;
    let feed = Feed {
        current: Some(Arc::new(expired)),
        history: VecDeque::new(),
    };
    assert!(feed.version("expired").is_none());
    assert!(feed.version("unknown").is_none());
    assert!(feed.version("").is_none());
}

#[tokio::test]
async fn stalled_shared_projection_releases_its_lock_for_safe_retry() {
    let lock = Mutex::new(());
    let guard = lock.lock().await;
    let error = read_before_deadline(
        tokio::time::Instant::now() + Duration::from_millis(5),
        async move {
            let _guard = guard;
            std::future::pending::<Result<(), AdminError>>().await
        },
    )
    .await
    .unwrap_err();
    assert_eq!(error.0, StatusCode::CONFLICT);
    assert_eq!(json!(error.1.0)["error"], "order_page_changed");
    assert!(lock.try_lock().is_ok());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires a private erp_opt_clone PostgreSQL database"]
async fn whole_order_window_uses_one_snapshot_during_intake_commit_on_clone() {
    use crate::http::admin_route_tests::order_read_benchmark::clone_read_state;
    let state = clone_read_state(16, Duration::from_secs(5)).await;
    let pool = sqlx::PgPool::connect(&std::env::var("ERP_ORDER_BENCH_URL").unwrap()).await.unwrap();
    let principal: Principal = serde_json::from_value(json!({"role":"admin","display_name":"Test","ref":"snapshot-test"})).unwrap();
    let request = requests(r#"[{"id":"test","view":"orders","projection":"orders_list_v1","length":40}]"#).unwrap().remove(0);
    let baseline = read_window(&state, &principal, &request).await.unwrap();
    assert_eq!(baseline.pages.len(), 2);

    let mut write = pool.begin().await.unwrap();
    let writer: i32 = sqlx::query_scalar("SELECT pg_backend_pid()").fetch_one(&mut *write).await.unwrap();
    sqlx::query("LOCK TABLE mini_pending_orders IN ACCESS EXCLUSIVE MODE").execute(&mut *write).await.unwrap();
    let number: String = sqlx::query_scalar("SELECT n::text FROM generate_series(8000,9999)n
        WHERE NOT EXISTS(SELECT FROM mini_production_maps WHERE id='zakaz-'||n::text)
          AND NOT EXISTS(SELECT FROM mini_pending_orders WHERE order_number=n::text) LIMIT 1")
        .fetch_one(&mut *write).await.unwrap();
    let id = format!("zakaz-{number}");
    let payload = json!({"id":id, "telegram_user_id":"trial", "manager_name":"Snapshot", "created_at":17,
                         "template":{"product":"Snapshot test","order_number":number}});
    sqlx::query("INSERT INTO mini_pending_orders(id,order_number,telegram_user_id,payload_json,image_body)
                 VALUES ($1,$2,'trial',$3,'')")
        .bind(&id).bind(&number).bind(payload).execute(&mut *write).await.unwrap();
    let stage = read_window(&state, &principal, &request);
    let commit = async {
        tokio::time::timeout(Duration::from_secs(10), async {
            while !sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT FROM pg_stat_activity
                WHERE application_name='mini_erp_order_page' AND $1=ANY(pg_blocking_pids(pid)))")
                .bind(writer).fetch_one(&pool).await.unwrap() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }).await.expect("reader must have pinned its revision and reached pending intake");
        write.commit().await.unwrap();
        state.production_maps.notify_live();
    };
    let (staged, ()) = tokio::join!(stage, commit);
    let fresh = read_window(&state, &principal, &request).await;
    sqlx::query("DELETE FROM mini_pending_orders WHERE id=$1").bind(&id).execute(&pool).await.unwrap();
    let staged = staged.unwrap();
    assert_eq!(staged.order_stamp, baseline.order_stamp);
    assert_eq!(staged.pages, baseline.pages);
    let fresh = fresh.unwrap();
    assert_ne!(fresh.order_stamp, staged.order_stamp);
    assert_eq!(fresh.pages.len(), 2);
    assert!(fresh.pages[0]["pending_ids"].as_array().unwrap().contains(&json!(id)));
    for page in &fresh.pages {
        assert_eq!(page["total"].as_u64(), baseline.pages[0]["total"].as_u64().map(|n| n+1));
        assert_eq!(page["version"], fresh.pages[0]["version"]);
    }
}
