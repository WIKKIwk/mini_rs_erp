use super::*;
async fn supplier(state: &AppState, name: &str, group: &str) -> String {
    state
        .admin
        .upsert_role_assignment(RoleAssignmentUpsert {
            principal_role: PrincipalRole::MaterialTaminotchi,
            principal_ref: name.into(),
            role_id: "material_taminotchi".into(),
            assigned_apparatus: vec![],
            assigned_item_groups: vec![group.into()],
        })
        .await
        .unwrap();
    state
        .sessions
        .create(Principal {
            role: PrincipalRole::MaterialTaminotchi,
            ref_: name.into(),
            display_name: name.into(),
            legal_name: String::new(),
            avatar_url: String::new(),
            phone: String::new(),
        })
        .await
        .unwrap()
}

async fn scenario(pool: sqlx::PgPool, station: &'static str, same: bool) {
    let canonical = postgres::canonical_apparatus_service(pool.clone());
    let id = ApparatusId::new(station).unwrap();
    let current = canonical.current_configuration(&id).await.unwrap().unwrap();
    canonical
        .patch(
            id,
            current.runtime.source_revision,
            CanonicalApparatusPatch {
                policies: Some(ApparatusOperationalPolicies {
                    worker_material_assignment_allowed: false,
                    queue: QueueDiscipline::StrictSequence,
                    material: MaterialExecutionPolicy::AllRequired {
                        item_group_ids: vec!["Film".into()],
                    },
                    tooling: ToolingExecutionPolicy::NotRequired,
                }),
                ..Default::default()
            },
            CanonicalCommandMetadata::new("test", "print-handoff"),
        )
        .await
        .unwrap();
    let f = Fixture::with_seed_pool(pool.clone(), station, false, actor()).await;
    let dir = tempfile::tempdir().unwrap();
    let mut config = AppConfig::from_env().unwrap();
    config.session_store_path = dir.path().join("sessions");
    config.profile_store_path = dir.path().join("profiles");
    config.push_token_store_path = dir.path().join("push");
    let mut state = AppState::verification(config);

    state.admin = state.admin.with_read_port(Arc::new(
        mini_rs_erp::db::postgres_admin_catalog::PostgresAdminCatalogStore::new(pool.clone()),
    ));
    state.apparatus = canonical;
    state.production_maps = f.runtime_service().await;
    let a = worker(&state, &actor().ref_, station).await;
    let b = worker(&state, "next-operator", station).await;
    let supply = supplier(&state, "mt-1", "Film").await;
    let other = supplier(&state, "wrong-group", "Ink").await;
    let router = build_router(state);
    let mut completed = f.store.progress_batches_for_order(&f.order).await.unwrap();
    let (_, preview) = call(&router, &a, "reactivation/preview", json!(f.selector())).await;
    assert_eq!(
        call(&router, &a, "reactivation", preview["target"].clone())
            .await
            .0,
        StatusCode::OK
    );
    let mut close = json!(f.reclose_target().await);
    let opener = actor();
    receive_extra_roll(&f, if same { &opener.ref_ } else { "next-operator" }).await;
    if !same {
        sqlx::query("INSERT INTO mini_raw_material_stock(id,warehouse,item_code,item_name,barcode,qty,uom,status,source_receipt_id) VALUES ('film-2','Raw','FILM','Film','ROLL-2',8,'kg','available','receipt-2')")
            .execute(&pool).await.unwrap();
        receive_assigned_roll(&f, "next-operator", "ROLL-2").await;
    }
    let path = format!(
        "order-scan-bootstrap?apparatus={station}&order_id={}",
        f.order
    );
    let (_, detail) = call(&router, &a, &path, Value::Null).await;
    let rolls = &detail["control_state"]["control"]["reclose"]["return_materials"];
    assert_eq!(
        rolls.as_array().map(Vec::len),
        Some(if same { 1 } else { 2 }),
        "{detail}"
    );
    assert_eq!(rolls[0]["barcode"], "PRINT-ROLL");
    assert_eq!(rolls[0]["source_qty"], 11.0);
    let before = cross_role_db::execution_rows(&pool, &f.order).await;
    let post = |token, body| call(&router, token, "reactivation/reclose", body);
    assert!(post(&a, close.clone()).await.0.is_client_error());
    close["return_confirmation"] =
        json!({"materials":rolls,"comment":if same {""}else{"Unused film"}});
    assert!(post(&b, close.clone()).await.0.is_client_error());
    if !same {
        let mut partial = close.clone();
        partial["return_confirmation"]["materials"]
            .as_array_mut()
            .unwrap()
            .pop();
        assert!(post(&a, partial).await.0.is_client_error());
        // The second roll fails after the first update. Both must roll back.
        sqlx::query("UPDATE mini_raw_material_stock SET qty=7 WHERE id='film-2'")
            .execute(&pool)
            .await
            .unwrap();
        assert!(post(&a, close.clone()).await.0.is_client_error());
        let unchanged:i64=sqlx::query_scalar("SELECT count(*) FROM mini_raw_material_stock WHERE status='in_use' AND reserved_order_id=$1").bind(&f.order).fetch_one(&pool).await.unwrap();
        assert_eq!(unchanged, 2);
        sqlx::query("UPDATE mini_raw_material_stock SET qty=8 WHERE id='film-2'")
            .execute(&pool)
            .await
            .unwrap();
    }
    let mut stale = close.clone();
    stale["return_confirmation"]["materials"][0]["source_qty"] = json!(10.0);
    assert!(post(&a, stale).await.0.is_client_error());
    sqlx::query("UPDATE mini_raw_material_stock SET qty=10 WHERE id='film-1'")
        .execute(&pool)
        .await
        .unwrap();
    assert!(post(&a, close.clone()).await.0.is_client_error());
    sqlx::query("UPDATE mini_raw_material_stock SET qty=11 WHERE id='film-1'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(before, cross_role_db::execution_rows(&pool, &f.order).await);
    let (x, y) = tokio::join!(post(&a, close.clone()), post(&a, close.clone()));
    assert_eq!(x.0, StatusCode::OK, "{x:?}");
    assert_eq!(y.0, StatusCode::OK, "{y:?}");
    let status = || {
        sqlx::query_scalar::<_, String>(
            "SELECT status FROM mini_raw_material_stock WHERE id='film-1' AND qty=11",
        )
        .fetch_one(&pool)
    };
    assert_eq!(status().await.unwrap(), "return_pending");
    assert_eq!(
        f.store
            .order_run_session(close["session_id"].as_str().unwrap())
            .await
            .unwrap()
            .unwrap()
            .status,
        OrderRunStatus::Completed
    );
    let mut edited = close.clone();
    edited["return_confirmation"]["comment"] = json!("different");
    assert!(post(&a, edited).await.0.is_client_error());
    let assign = f
        .service
        .assign_raw_material_to_order(
            RawMaterialAssignmentInput {
                order_id: f.order.clone(),
                apparatus: station.into(),
                barcode: "PRINT-ROLL".into(),
                item_code: "FILM".into(),
                item_name: "Film".into(),
                item_group: "Film".into(),
                ..Default::default()
            },
            &QueueActionActor {
                role: "material_taminotchi".into(),
                ref_: "mt-1".into(),
                display_name: "Supplier".into(),
            },
        )
        .await;
    assert!(assign.is_err());
    let after = cross_role_db::execution_rows(&pool, &f.order).await;
    // Incoming WIP is held while reopened and restored on closing.
    let mut restored = f.store.progress_batches_for_order(&f.order).await.unwrap();
    completed.sort_by(|a, b| a.batch_id.cmp(&b.batch_id));
    restored.sort_by(|a, b| a.batch_id.cmp(&b.batch_id));
    assert_eq!(completed, restored);
    assert_eq!(before["history"], after["history"]);
    let list = "material-returns";
    let accept = "material-returns/accept";
    assert!(
        call(&router, &a, list, Value::Null)
            .await
            .0
            .is_client_error()
    );
    let (code, rows) = call(&router, &supply, list, Value::Null).await;
    assert_eq!(code, StatusCode::OK, "{rows}");
    let row = &rows["returns"][0];
    assert_eq!(row["barcode"], "PRINT-ROLL");
    assert_eq!(row["comment"], close["return_confirmation"]["comment"]);
    let req = json!({"return_id":row["return_id"]});
    assert!(
        call(&router, &other, accept, req.clone())
            .await
            .0
            .is_client_error()
    );
    assert!(
        call(&router, &a, accept, req.clone())
            .await
            .0
            .is_client_error()
    );
    assert_eq!(status().await.unwrap(), "return_pending");
    let (x, y) = tokio::join!(
        call(&router, &supply, accept, req.clone()),
        call(&router, &supply, accept, req)
    );
    assert_eq!(x.0, StatusCode::OK, "{x:?}");
    assert_eq!(y.0, StatusCode::OK, "{y:?}");
    assert_eq!(post(&a, close).await.0, StatusCode::OK);
    assert_eq!(status().await.unwrap(), "available");
    if !same {
        let (_, rest) = call(&router, &supply, list, Value::Null).await;
        assert_eq!(rest["returns"].as_array().unwrap().len(), 1);
        assert_eq!(rest["returns"][0]["barcode"], "ROLL-2");
        let second = json!({"return_id":rest["returns"][0]["return_id"]});
        assert_eq!(
            call(&router, &supply, accept, second).await.0,
            StatusCode::OK
        );
    }
    assert_eq!(
        call(&router, &supply, list, Value::Null).await.1["returns"],
        json!([])
    );
    let events:Vec<String>=sqlx::query_scalar("SELECT event_type FROM mini_raw_material_events WHERE barcode='PRINT-ROLL' AND event_type like 'return_%' ORDER BY id").fetch_all(&pool).await.unwrap();
    assert_eq!(events, ["return_requested", "return_accepted"]);
    if same {
        // A second handoff of the same roll must not spend the first receipt again.
        let (_, preview) = call(&router, &a, "reactivation/preview", json!(f.selector())).await;
        assert_eq!(
            call(&router, &a, "reactivation", preview["target"].clone())
                .await
                .0,
            StatusCode::OK,
            "{preview}"
        );
        receive_assigned_roll(&f, &opener.ref_, "PRINT-ROLL").await;
        let mut again = json!(f.reclose_target().await);
        again["return_confirmation"] = json!({"materials":rolls,"comment":""});
        let uses: i64 = sqlx::query_scalar("SELECT count(*) FROM mini_raw_material_events WHERE barcode='PRINT-ROLL' AND event_type='usage_started'").fetch_one(&pool).await.unwrap();
        assert_eq!(uses,2);
        let result = post(&a, again).await;
        assert_eq!(result.0, StatusCode::OK, "{result:?}");
        let (_, next) = call(&router, &supply, list, Value::Null).await;
        let new_id = &next["returns"][0]["return_id"];
        assert_ne!(new_id, &row["return_id"]);
        assert_eq!(
            call(
                &router,
                &supply,
                accept,
                json!({"return_id":row["return_id"]})
            )
            .await
            .0,
            StatusCode::OK
        );
        assert_eq!(status().await.unwrap(), "return_pending");
        assert_eq!(
            call(&router, &supply, accept, json!({"return_id":new_id}))
                .await
                .0,
            StatusCode::OK
        );
        assert_eq!(status().await.unwrap(), "available");
    }
}
#[tokio::test]
#[ignore = "isolated REACTIVATION_TEST_DATABASE_URL required"]
async fn unused_material_returns_after_reclose() {
    for station in [PRESS, LAM, CUT] {
        for same in [false, true] {
            cross_role_db::isolated("REACTIVATION_TEST_DATABASE_URL", move |pool| {
                scenario(pool, station, same)
            })
            .await;
        }
    }
}
