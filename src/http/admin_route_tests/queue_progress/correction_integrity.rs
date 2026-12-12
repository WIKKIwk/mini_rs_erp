use super::*;
use crate::core::apparatus_standard::test_support::standard_revisions;
use crate::core::production_map::ProductionQrReport;
use crate::db::{postgres, postgres_production_map::PostgresProductionMapStore};
use serde_json::{Value, json};

const CUT: &str = "apparatus:default:asset-010";
const ORDER: &str = "zakaz-rezka-corrections";
const WORKER: &str = "correction-worker";

// Exercise the same HTTP contract in the default in-memory suite and against
// migrated PostgreSQL when an explicit disposable test server is supplied.
async fn exercise<F: Future<Output = ()> + Send + 'static>(scenario: impl FnOnce(AppState) -> F) {
    let mut state = test_state();
    let Ok(url) = std::env::var("MINI_ERP_TEST_ADMIN_DATABASE_URL") else {
        return scenario(state).await;
    };
    let admin = sqlx::PgPool::connect(&url).await.unwrap();
    let name = format!("correction_test_{:032x}", rand::random::<u128>());
    sqlx::query(&format!("CREATE DATABASE {name}"))
        .execute(&admin)
        .await
        .unwrap();
    let pool = sqlx::PgPool::connect_with(postgres::postgres_test_database_options(&url, &name))
        .await
        .unwrap();
    postgres::apply_postgres_migrations_through_version(&pool, "0121")
        .await
        .unwrap();
    state.apparatus = postgres::canonical_apparatus_service(pool.clone());
    for revision in standard_revisions() {
        state
            .apparatus
            .seed_for_test(revision.apparatus_id.clone(), revision.to_draft())
            .await
            .unwrap();
    }
    postgres::apply_foundation_migration(&pool).await.unwrap();
    state.production_maps = ProductionMapService::new(
        Arc::new(PostgresProductionMapStore::new(pool.clone())),
        Arc::new(CanonicalServiceApparatusResolver::new(
            state.apparatus.clone(),
        )),
    );
    let result = tokio::spawn(scenario(state)).await;
    pool.close().await;
    sqlx::query(&format!("DROP DATABASE {name} WITH (FORCE)"))
        .execute(&admin)
        .await
        .unwrap();
    result.unwrap();
}

struct Cycle {
    router: axum::Router,
    worker: String,
    service: ProductionMapService,
    id: Value,
}

fn frame() -> Value {
    json!({"produced_qty":100.0, "finished_goods_meter":100.0, "gross_qty":12.0,
        "finished_goods_kg":11.0, "bobina_kg":0.5, "diameter":45.0})
}

fn replacement(batch: &Value) -> Value {
    let mut input = batch.clone();
    input["expected_revision"] = batch["revision"].clone();
    input["reason"] = json!("Label correction");
    input["description"] = json!("Updated description");
    input
}

impl Cycle {
    async fn start(state: AppState, intermediate: bool, include_tare: Option<bool>) -> Self {
        state
            .admin
            .upsert_role_assignment(crate::core::authz::RoleAssignmentUpsert {
                principal_role: PrincipalRole::Aparatchi,
                principal_ref: WORKER.into(),
                role_id: "aparatchi".into(),
                assigned_apparatus: vec![CUT.into()],
                assigned_item_groups: vec![],
            })
            .await
            .unwrap();
        let worker = session_for(&state, PrincipalRole::Aparatchi, WORKER).await;
        let service = state.production_maps.clone();
        let router = build_router(state);
        let mut map = json!({
            "id":ORDER,"product_code":"ROLL","title":"Corrections","order_number":"9582",
            "include_bobina_in_net":include_tare,
            "nodes":[{"id":"start","kind":"start","title":"Start"},
                {"id":"cut","kind":"apparatus","title":"Rezka","apparatus_id":CUT,"rezka_kadr_count":1},
                {"id":"end","kind":"end","title":"End"}],
            "edges":[{"from":"start","to":"cut"},{"from":"cut","to":"end"}]
        });
        if intermediate {
            map["nodes"].as_array_mut().unwrap().insert(
                2,
                json!({"id":"lam","kind":"apparatus",
                "title":"Laminatsiya","apparatus_id":"apparatus:default:asset-007"}),
            );
            map["edges"][1]["to"] = json!("lam");
            map["edges"]
                .as_array_mut()
                .unwrap()
                .push(json!({"from":"lam","to":"end"}));
        }
        service
            .upsert_map(serde_json::from_value(map).unwrap())
            .await
            .unwrap();
        let (status, body) = super::rezka::queue_action_json(
            &router,
            &worker,
            json!({"apparatus":CUT,"order_id":ORDER,"action":"start"}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        Self {
            router,
            worker,
            service,
            id: body["session"]["session_id"].clone(),
        }
    }

    async fn record(&self, data: Value) -> Value {
        let (status,body) = super::rezka::queue_action_json(&self.router,&self.worker,json!({
            "apparatus":CUT,"order_id":ORDER,"action":"roll_complete","rezka_output_cycle":self.id,
            "rezka_record_frame_index":1,"rezka_expected_kadr_counts":[1],"uom":"m",
            "rezka_frames":[data],"print_transport":"offline","printer":"zebra"
        })).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let expected = if data["peremotka_reason"].is_string() {
            "peremotka"
        } else {
            "waiting"
        };
        assert_eq!(body["progress_batch"]["wip_status"], expected);
        body["progress_batch"].clone()
    }

    async fn complete(&self, data: Value, waste: f64) -> (StatusCode, Value) {
        super::rezka::queue_action_json(&self.router,&self.worker,json!({
            "apparatus":CUT,"order_id":ORDER,"action":"complete","rezka_output_cycle":self.id,
            "rezka_frames":[data],"total_waste":waste,"uom":"m","print_transport":"offline","printer":"zebra"
        })).await
    }

    async fn correct(&self, input: &Value) -> (StatusCode, Value) {
        let response = self
            .router
            .clone()
            .oneshot(request_with_body(
                "POST",
                "/v1/mobile/admin/production-maps/progress-qr/correct",
                &self.worker,
                &input.to_string(),
            ))
            .await
            .unwrap();
        (response.status(), json_body(response).await)
    }

    async fn slot(&self) -> Value {
        self.service
            .current_rezka_output_report(CUT, ORDER)
            .await
            .unwrap()
            .report["frames"][0]
            .clone()
    }

    async fn history(&self, batch: &Value) -> ProductionQrReport {
        self.service
            .progress_qr_report(
                batch["batch_id"].as_str().unwrap(),
                batch["qr_payload"].as_str().unwrap(),
            )
            .await
            .unwrap()
    }
}

async fn reject_missing_measurement(key: &'static str) {
    exercise(move |state| async move {
        let cycle = Cycle::start(state, false, Some(false)).await;
        let batch = cycle.record(frame()).await;
        let original = cycle.slot().await;

        let mut input = replacement(&batch);
        if key == "finished_goods_meter" {
            input["uom"] = json!("kg");
        }
        input.as_object_mut().unwrap().remove(key);
        for explicit_null in [false, true] {
            if explicit_null {
                input[key] = Value::Null;
            }
            let (status, body) = cycle.correct(&input).await;
            if status == StatusCode::OK {
                let slot = cycle.slot().await;
                let (close, error) = cycle.complete(slot["input"].clone(), 1.0).await;
                panic!(
                    "accepted removal of {key}, saved {}, completion {close} {}",
                    slot["input"], error["error"]
                );
            }
            assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
            assert_eq!(body["error"], "rezka_progress_metrics_required");
        }
        assert_eq!(cycle.slot().await, original);
        let history = cycle.history(&batch).await;
        assert_eq!(history.scanned_batch.revision, 1);
        assert!(history.corrections.is_empty());
        let (status, body) = cycle.complete(frame(), 1.0).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    })
    .await;
}

#[tokio::test]
async fn recorded_diameter_cannot_be_cleared_by_omission_or_null() {
    reject_missing_measurement("diameter").await;
}

#[tokio::test]
async fn recorded_gross_cannot_be_cleared_by_omission_or_null() {
    reject_missing_measurement("finished_goods_kg").await;
}

#[tokio::test]
async fn recorded_length_cannot_be_replaced_by_kilograms_alone() {
    reject_missing_measurement("finished_goods_meter").await;
}

#[tokio::test]
async fn final_frame_keeps_its_measured_tare() {
    exercise(|state| async move {
        let cycle = Cycle::start(state, false, Some(false)).await;
        let batch = cycle.record(frame()).await;
        let mut input = replacement(&batch);
        input.as_object_mut().unwrap().remove("bobina_kg");
        let (status, body) = cycle.correct(&input).await;
        assert_eq!(
            status,
            StatusCode::BAD_REQUEST,
            "tare after correction: {}",
            body["batch"]["bobina_kg"]
        );
        assert!(cycle.history(&batch).await.corrections.is_empty());
    })
    .await;
}

#[tokio::test]
async fn final_frame_keeps_its_measured_tare_after_the_cycle_closes() {
    exercise(|state| async move {
        let cycle = Cycle::start(state, false, Some(false)).await;
        let batch = cycle.record(frame()).await;
        let (status, body) = cycle.complete(frame(), 1.0).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let history = cycle.history(&batch).await;
        let mut input = replacement(&serde_json::to_value(history.scanned_batch).unwrap());
        input["bobina_kg"] = Value::Null;
        assert_eq!(cycle.correct(&input).await.0, StatusCode::BAD_REQUEST);
        assert!(cycle.history(&batch).await.corrections.is_empty());
    })
    .await;
}

#[tokio::test]
async fn intermediate_zero_waste_survives_description_replacement_as_a_known_zero() {
    exercise(|state| async move {
        let cycle = Cycle::start(state, true, None).await;
        let (status, body) = cycle.complete(frame(), 0.0).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let batch = &body["progress_batches"][0];
        assert_eq!(batch["total_waste"], 0.0);
        let mut input = replacement(batch);
        input["total_waste"] = json!(-0.1);
        assert_eq!(cycle.correct(&input).await.0, StatusCode::BAD_REQUEST);
        input["total_waste"] = json!(0.0);
        let (status, result) = cycle.correct(&input).await;
        assert_eq!(status, StatusCode::OK, "{result}");
        let history = cycle.history(batch).await;
        assert_eq!(history.scanned_batch.total_waste, Some(0.0));
        assert_eq!(history.scanned_batch.payload_json["total_waste"], 0.0);
        assert_eq!(history.corrections[0].new_values["total_waste"], 0.0);
        let mut clear = replacement(&result["batch"]);
        clear["total_waste"] = Value::Null;
        assert_eq!(cycle.correct(&clear).await.0, StatusCode::OK);
        assert_eq!(cycle.history(batch).await.scanned_batch.total_waste, None);
    })
    .await;
}

#[tokio::test]
async fn meter_aliases_keep_the_saved_frame_closeable_and_preserve_the_measured_gross() {
    exercise(|state| async move {
        let cycle = Cycle::start(state, false, Some(false)).await;
        let mut batch = cycle.record(frame()).await;
        for unit in ["m", " METER ", "metr"] {
            let mut input = replacement(&batch);
            input["uom"] = json!(unit);
            input["produced_qty"] = json!(125.0);
            input["finished_goods_meter"] = Value::Null;
            let (status, body) = cycle.correct(&input).await;
            assert_eq!(status, StatusCode::OK, "{body}");
            batch = body["batch"].clone();
            let slot = cycle.slot().await;
            assert_eq!(slot["input"]["produced_qty"], 125.0, "{unit}");
            assert_eq!(slot["input"]["finished_goods_meter"], 125.0);
            assert_eq!(slot["input"]["gross_qty"], 12.0);
            assert_eq!(slot["input"]["finished_goods_kg"], 11.0);
            assert_eq!(slot["qr_payload"], batch["qr_payload"]);
            assert_eq!(slot["batch_id"], batch["batch_id"]);
        }
        let (status, body) = cycle
            .complete(cycle.slot().await["input"].clone(), 1.0)
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["progress_batches"], json!([]));
    })
    .await;
}

#[tokio::test]
async fn concurrent_description_replacements_keep_the_original_card_and_one_audit_record() {
    exercise(|state| async move {
        let cycle = Cycle::start(state, false, Some(true)).await;
        let minimal = json!({"produced_qty":100.0,"gross_qty":12.0,"diameter":45.0});
        let batch = cycle.record(minimal.clone()).await;
        let original = cycle.slot().await;
        let a = replacement(&batch);
        let mut b = a.clone();
        b["description"] = json!("Second writer");
        let (x, y) = tokio::join!(cycle.correct(&a), cycle.correct(&b));
        let (win, lose) = if x.0 == StatusCode::OK {
            (x, y)
        } else {
            (y, x)
        };
        assert_eq!(win.0, StatusCode::OK, "{}", win.1);
        assert_eq!(lose.0, StatusCode::CONFLICT);
        assert_eq!(lose.1["error"], "progress_batch_correction_conflict");
        assert_eq!(cycle.correct(&a).await.0, StatusCode::CONFLICT);
        let history = cycle.history(&batch).await;
        assert_eq!(history.corrections.len(), 1);
        assert_eq!(history.corrections[0].previous_revision, 1);
        assert_eq!(history.corrections[0].new_revision, 2);
        assert_eq!(history.corrections[0].actor.ref_, WORKER);
        assert_eq!(history.scanned_batch.bobina_kg, None);
        assert_eq!(
            history.scanned_batch.description,
            win.1["batch"]["description"]
        );
        let after = cycle.slot().await;
        let (status, body) = cycle.complete(minimal, 1.0).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(after, original);
    })
    .await;
}

#[tokio::test]
async fn historical_final_frame_without_a_tare_remains_correctable() {
    exercise(|state| async move {
        let cycle = Cycle::start(state, false, None).await;
        let mut legacy = frame();
        legacy.as_object_mut().unwrap().remove("bobina_kg");
        let (status, body) = cycle.complete(legacy, 1.0).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let batch = &body["progress_batches"][0];
        assert!(batch["bobina_kg"].is_null());
        // A known zero can round-trip, but this final report required positive waste.
        let mut invalid = replacement(batch);
        invalid["total_waste"] = json!(0.0);
        assert_eq!(cycle.correct(&invalid).await.0, StatusCode::BAD_REQUEST);
        let (status, body) = cycle.correct(&replacement(batch)).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let history = cycle.history(batch).await;
        assert_eq!(history.scanned_batch.bobina_kg, None);
        assert!(history.corrections[0].new_values["bobina_kg"].is_null());
    })
    .await;
}

#[tokio::test]
async fn peremotka_card_stays_locked_and_out_of_the_healthy_reference() {
    exercise(|state| async move {
        let cycle = Cycle::start(state, false, Some(false)).await;
        let mut data = frame();
        data["peremotka_reason"] = json!("Uneven roll");
        let batch = cycle.record(data.clone()).await;
        assert_eq!(batch["wip_status"], "peremotka");
        let (status, body) = cycle.correct(&replacement(&batch)).await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert_eq!(body["error"], "progress_batch_correction_locked");
        let report = cycle
            .service
            .current_rezka_output_report(CUT, ORDER)
            .await
            .unwrap()
            .report;
        assert!(report["reference_frame_index"].is_null());
        let (status, body) = cycle.complete(data, 1.0).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    })
    .await;
}
