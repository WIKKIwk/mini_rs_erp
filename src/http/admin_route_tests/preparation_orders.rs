use super::*;
use crate::core::apparatus_standard::CanonicalApparatusService;
use crate::core::preparation::{MaterialResponsibilityAssign, MaterialResponsibilityDelete};
use crate::core::production_map::{ProductionMapDefinition, QueueActionActor};
use crate::db::postgres::{
    apply_foundation_migration, apply_postgres_migrations_through_version,
    postgres_test_database_options,
};
use crate::db::postgres_canonical_apparatus::PostgresCanonicalApparatusRepository;
use crate::db::postgres_preparation::PostgresPreparationStore;
use crate::db::postgres_production_map::PostgresProductionMapStore;
use serde_json::{Value, json};
use sqlx::PgPool;
use std::collections::BTreeSet;

const PRINT: &str = "apparatus:default:bosma_7";
const LAMINATION: &str = "apparatus:default:asset-007";
const MASTER: &str = "preparation-list-master";
const OTHER_MASTER: &str = "preparation-list-other";
const LIST: &str = "/v1/mobile/preparation/orders";
static DATABASE_GATE: Mutex<()> = Mutex::const_new(());

#[tokio::test]
async fn split_live_ticket_is_private_to_preparation_workers() {
    let state = test_state();
    let app = build_router(state.clone());
    let path = "/v1/mobile/raw-material-split/live";
    let response = app.clone().oneshot(request("GET", path, "")).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    for (role, status) in [
        (PrincipalRole::TayyorlovIshchisi, StatusCode::OK),
        (PrincipalRole::HomashyoRezkachi, StatusCode::FORBIDDEN),
        (PrincipalRole::TayyorlovMasteri, StatusCode::FORBIDDEN),
    ] {
        let token = session_for(&state, role, "split-live").await;
        let response = app.clone().oneshot(request_with_body(
            "POST", "/v1/mobile/auth/live-ticket", &token, &json!({"path":path}).to_string(),
        )).await.unwrap();
        assert_eq!(response.status(), status);
        if status == StatusCode::OK {
            assert!(json_body(response).await["ticket"].as_str().is_some());
            let cutting = app.clone().oneshot(request_with_body(
                "POST", "/v1/mobile/auth/live-ticket", &token,
                r#"{"path":"/v1/mobile/preparation/cutting/live"}"#,
            )).await.unwrap();
            assert_eq!(cutting.status(), StatusCode::OK);
            assert!(json_body(cutting).await["ticket"].as_str().is_some());
            let outside = app.clone().oneshot(request_with_body(
                "POST", "/v1/mobile/auth/live-ticket", &token,
                r#"{"path":"/v1/mobile/admin/production-maps/live"}"#,
            )).await.unwrap();
            assert_eq!(outside.status(), StatusCode::FORBIDDEN);
        }
    }
}

struct Fixture {
    state: AppState,
    pool: PgPool,
    admin_pool: PgPool,
    database: String,
    master: String,
    other: String,
}

impl Fixture {
    async fn create() -> Self {
        // An explicit disposable admin URL is required. Never fall back to the
        // developer's runtime PostgreSQL database when running this suite.
        let url = std::env::var("MINI_ERP_TEST_ADMIN_DATABASE_URL")
            .expect("explicit isolated PostgreSQL test admin URL required");
        let admin_pool = PgPool::connect(&url).await.expect("test admin database");
        let database = format!("preparation_orders_{:016x}", rand::random::<u64>());
        sqlx::query(&format!("CREATE DATABASE \"{database}\""))
            .execute(&admin_pool)
            .await
            .expect("create isolated preparation orders database");
        let pool = PgPool::connect_with(postgres_test_database_options(&url, &database))
            .await
            .unwrap();
        apply_postgres_migrations_through_version(&pool, "0121")
            .await
            .unwrap();
        let apparatus = CanonicalApparatusService::new(Arc::new(
            PostgresCanonicalApparatusRepository::new(pool.clone()),
        ));
        apparatus.bootstrap_factory_defaults().await.unwrap();
        apply_foundation_migration(&pool).await.unwrap();

        sqlx::raw_sql(
            r#"
            INSERT INTO mini_system_users(id,role,name,phone) VALUES
                ('preparation-list-master','tayyorlov_masteri','Master','901234581'),
                ('preparation-list-other','tayyorlov_masteri','Other master','901234582');
            INSERT INTO mini_calculate_materials(id,lower_name,payload_json) VALUES
                ('list-film','list film','{"id":"list-film","name":"List film","active":true}'),
                ('list-foil','list foil','{"id":"list-foil","name":"List foil","active":true}');
            "#,
        )
        .execute(&pool)
        .await
        .unwrap();
        let preparation = PostgresPreparationStore::new(pool.clone());
        for (principal_ref, material_id) in [(MASTER, "list-film"), (OTHER_MASTER, "list-foil")] {
            preparation
                .assign_responsibility(MaterialResponsibilityAssign {
                    principal_ref: principal_ref.into(),
                    material_id: material_id.into(),
                })
                .await
                .unwrap();
        }
        let mut state = test_state();
        state.apparatus = apparatus;
        state.production_maps = ProductionMapService::new(
            Arc::new(PostgresProductionMapStore::new(pool.clone())),
            Arc::new(CanonicalServiceApparatusResolver::new(
                state.apparatus.clone(),
            )),
        );
        state.preparation = Some(preparation);
        let master = session_for(&state, PrincipalRole::TayyorlovMasteri, MASTER).await;
        let other = session_for(&state, PrincipalRole::TayyorlovMasteri, OTHER_MASTER).await;
        Self {
            state,
            pool,
            admin_pool,
            database,
            master,
            other,
        }
    }

    async fn seed_order(&self, number: &str, material: &str, cross_machine: bool) -> String {
        self.seed_order_for(number, material, cross_machine, PRINT)
            .await
    }

    async fn seed_order_for(
        &self,
        number: &str,
        material: &str,
        cross_machine: bool,
        apparatus: &str,
    ) -> String {
        let id = format!("zakaz-{number}");
        let source = if cross_machine {
            two_apparatus_order_map_json(
                &id,
                &format!("Master label {number}"),
                number,
                apparatus,
                LAMINATION,
            )
        } else {
            pechat_order_map_json_with_dims(
                &id,
                &format!("Master label {number}"),
                number,
                apparatus,
                7,
                700.0,
            )
        };
        let mut payload: Value = serde_json::from_str(&source).unwrap();
        payload["order_kg"] = json!(120.0);
        payload["base_length"] = json!(66000.0);
        payload["width_mm"] = json!(700.0);
        payload["roll_count"] = json!(7);
        payload["customer_name"] = json!(format!("Customer {number}"));
        payload["image_id"] = json!(format!("image-{number}"));
        let map: ProductionMapDefinition = serde_json::from_value(payload).unwrap();
        self.state.production_maps.upsert_map(map).await.unwrap();
        sqlx::query(
            "INSERT INTO mini_orders(id,code,order_number,product_name,kg)
             VALUES($1,$2,$2,$3,120)",
        )
        .bind(&id)
        .bind(number)
        .bind(format!("Master label {number}"))
        .execute(&self.pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO mini_order_products(id,order_id,product_name,layers_json)
             VALUES($1,$2,$3,$4)",
        )
        .bind(format!("product-{number}"))
        .bind(&id)
        .bind(format!("Master label {number}"))
        .bind(json!([{"material_id":material}]))
        .execute(&self.pool)
        .await
        .unwrap();
        id
    }

    async fn get(&self, path: &str, token: &str) -> axum::response::Response {
        build_router(self.state.clone())
            .oneshot(request("GET", path, token))
            .await
            .unwrap()
    }

    async fn page(&self, query: &str) -> Value {
        let response = self
            .get(&format!("{LIST}?apparatus={PRINT}&{query}"), &self.master)
            .await;
        let status = response.status();
        let value = json_body(response).await;
        assert_eq!(status, StatusCode::OK, "{value}");
        value
    }

    async fn close(self) {
        drop(self.state);
        self.pool.close().await;
        sqlx::query(&format!("DROP DATABASE \"{}\" WITH (FORCE)", self.database))
            .execute(&self.admin_pool)
            .await
            .unwrap();
        self.admin_pool.close().await;
    }
}

fn ids(page: &Value) -> Vec<&str> {
    page["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["id"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn material_recipe_is_saved_without_a_product_order() {
    let _serial = DATABASE_GATE.lock().await;
    let fixture = Fixture::create().await;
    sqlx::query(
        "INSERT INTO mini_items(code,name,item_group) VALUES
            ('List-PE','PE','All Item Groups'), ('List-Add','Qo‘shimcha','All Item Groups')",
    )
    .execute(&fixture.pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO mini_preparation_materials(item_code,owner_ref,name_key)
        VALUES ('List-PE',$1,'pe'), ('List-Add',$1,'add')",
    )
    .bind(MASTER)
    .execute(&fixture.pool)
    .await
    .unwrap();

    let call = |method: &str, path: &str, body: Value| {
        let app = build_router(fixture.state.clone());
        let request = request_with_body(method, path, &fixture.master, &body.to_string());
        async move {
            let response = app.oneshot(request).await.unwrap();
            (response.status(), json_body(response).await)
        }
    };
    let prefix = "/v1/mobile/preparation";
    let scope = "@preparation/material/list-film";
    let (status, variant) = call("POST", &format!("{prefix}/formula-variants"), json!({
        "product_code":scope,"material_id":"list-film","request_id":"material-recipe-1","name":"Asosiy"
    })).await;
    assert_eq!(status, StatusCode::OK, "{variant}");
    let id = variant["id"].as_str().unwrap();
    let additives_url = format!(
        "{prefix}/formula-variants/additives?product_code={scope}&material_id=list-film&variant_id={id}"
    );
    let (status, invalid) = call("PATCH", &additives_url, json!({
        "additives":[{"item_code":"List-Add","percent":"100"}]
    })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{invalid}");
    let (status, addons) = call("PATCH", &additives_url, json!({
        "additives":[{"item_code":"List-Add","percent":"2"}]
    })).await;
    assert_eq!(status, StatusCode::OK, "{addons}");
    assert_eq!(addons["additives"][0]["percent"], "2.000000");
    let (status, formula) = call(
        "POST",
        &format!("{prefix}/formulas?variant_id={id}"),
        json!({
            "product_code":scope,"material_id":"list-film","name":"A",
            "lines":[
                {"item_code":"List-PE","percent":"100"},
                {"item_code":"List-Add","percent":"2","additive":true}
            ]
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{formula}");
    assert_eq!(formula["lines"][1]["additive"], true);
    let (status, updated) = call(
        "PATCH",
        &format!("{prefix}/formulas/saved?variant_id={id}"),
        json!({
            "product_code":scope,"material_id":"list-film","name":"A",
            "lines":[
                {"item_code":"List-PE","percent":"100"},
                {"item_code":"List-Add","percent":"1","additive":true}
            ]
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{updated}");
    let (status, saved) = call(
        "GET",
        &format!("{prefix}/formulas/saved?product_code={scope}&material_id=list-film&variant_id={id}"),
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["additives"], addons["additives"]);
    let line = &saved["formulas"][0]["lines"][1];
    assert_eq!(line["additive"], true);
    assert_eq!(line["percent"], "1.000000");
    let (status, cleared) = call("PATCH", &additives_url, json!({"additives":[]})).await;
    assert_eq!(status, StatusCode::OK, "{cleared}");
    assert_eq!(cleared["additives"], json!([]));
    let (status, catalog) = call("GET", &format!("{prefix}/formula-catalog"), Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{catalog}");
    let entry = &catalog["formulas"][0];
    assert_eq!(entry["id"], id);
    assert_eq!(entry["product_title"], "");
    assert_eq!(entry["additional_materials"], json!([]));
    let materials = format!("{prefix}/formula-variants/materials");
    let share = json!({"variant_id":id,"additional_material_ids":["list-foil"]});
    let (status, _) = call("PATCH", &materials, share.clone()).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let store = PostgresPreparationStore::new(fixture.pool.clone());
    store.assign_responsibility(MaterialResponsibilityAssign {
        principal_ref: MASTER.into(),
        material_id: "list-foil".into(),
    }).await.unwrap();
    let (status, shared) = call("PATCH", &materials, share).await;
    assert_eq!(status, StatusCode::OK, "{shared}");
    assert_eq!(shared["additional_material_ids"], json!(["list-foil"]));
    assert!(store.update_formula_materials(OTHER_MASTER, id, &[]).await.is_err());
    let catalog = store.formula_catalog(MASTER).await.unwrap();
    assert_eq!(catalog["formulas"].as_array().unwrap().len(), 1);
    assert_eq!(catalog["formulas"][0]["id"], id);
    assert_eq!(catalog["formulas"][0]["additional_materials"][0]["material_id"], "list-foil");
    let (status, _) = call("PATCH", &materials, json!({
        "variant_id":id,"additional_material_ids":[]
    })).await;
    assert_eq!(status, StatusCode::OK);
    let restored = store.formula_catalog(MASTER).await.unwrap();
    assert_eq!(restored["formulas"][0]["additional_materials"], json!([]));
    assert_eq!(entry["order_codes"], json!([]));
    assert_eq!(entry["shares_complete"], true);
    let (status, sets) = call("GET", &format!("{prefix}/formula-sets"), Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{sets}");
    assert_eq!(sets["sets"], json!([]));

    // Edits and catalog revisions alone do not make a recipe used.
    let delete = format!("{prefix}/formula-variants?variant_id={id}");
    assert!(store.delete_catalog_variant(OTHER_MASTER, id).await.is_err());
    assert_eq!(store.formula_catalog(MASTER).await.unwrap(), restored);
    let (status, result) = call("DELETE", &delete, Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result, json!({"variant_id":id,"archived":false,"deleted":true}));
    assert!(!sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM mini_preparation_formula_variants WHERE id=$1)"
    ).bind(id).fetch_one(&fixture.pool).await.unwrap());
    assert!(store.delete_catalog_variant(MASTER, id).await.is_err());
    fixture.close().await;
}

#[tokio::test]
async fn preparation_cutting_handoff_serializes_claims_and_records_actual_rolls() {
    let _serial = DATABASE_GATE.lock().await;
    let mut fixture = Fixture::create().await;
    fixture.state.inventory_movements = crate::core::inventory_movements::InventoryMovementService::new(
        Arc::new(crate::db::postgres_inventory_movements::PostgresInventoryMovementStore::new(fixture.pool.clone())),
    );
    sqlx::raw_sql(
        "INSERT INTO mini_item_groups(name,parent_item_group,is_group) VALUES ('Rulon','All Item Groups',true) ON CONFLICT DO NOTHING;
         INSERT INTO mini_items(code,name,uom,item_group) VALUES ('list-film','List film','Kg','Rulon');
         INSERT INTO mini_warehouses(id,name) VALUES ('cut-ready','Tayyor rulon ombori'),
             ('cut-selected','Ishchi tanlagan ombor'),('cut-foreign','Boshqa master ombori');
         INSERT INTO mini_warehouse_assignments(assignment_kind,warehouse,warehouse_name,principal_role,principal_ref)
         VALUES ('warehouse','Tayyor rulon ombori','Tayyor rulon ombori','tayyorlov_masteri','preparation-list-master'),
             ('warehouse','Ishchi tanlagan ombor','Ishchi tanlagan ombor','tayyorlov_masteri','preparation-list-master'),
             ('warehouse','Boshqa master ombori','Boshqa master ombori','tayyorlov_masteri','preparation-list-other');",
    )
    .execute(&fixture.pool)
    .await
    .unwrap();
    let first = fixture.seed_order("8970", "list-film", false).await;
    let second = fixture.seed_order("8971", "list-film", false).await;
    sqlx::query("UPDATE mini_order_products SET layers_json=$1 WHERE order_id=ANY($2)")
        .bind(json!([{"material_id":"list-film","micron":"30"}]))
        .bind(vec![first.clone(), second.clone()])
        .execute(&fixture.pool).await.unwrap();
    sqlx::query("INSERT INTO mini_preparation_apparatus_settings(owner_ref, settings_json)
        VALUES ($1, $3), ($2, $3)")
        .bind(MASTER).bind(OTHER_MASTER)
        .bind(json!({"worker_required":true, "mouth_width_min_m":2.1,
            "mouth_width_max_m":2.5,"width_rules":[]}))
        .execute(&fixture.pool).await.unwrap();
    let store = fixture.state.preparation.as_ref().unwrap();
    sqlx::query(
        "INSERT INTO mini_preparation_formula_variants(id, owner_ref, product_code, material_id, name)
         VALUES ('fv-cutting', $1, 'cut-product', 'list-film', 'Asosiy'),
                ('fv-foreign', $2, 'cut-product', 'list-film', 'Boshqa master')",
    )
    .bind(MASTER)
    .bind(OTHER_MASTER)
    .execute(&fixture.pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO mini_preparation_formulas
            (variant_id, owner_ref, product_code, material_id, name, lines, share_percent)
         VALUES ('fv-cutting', $1, 'cut-product', 'list-film', 'A', $2, 100)",
    )
    .bind(MASTER)
    .bind(json!([
        {"item_code":"PE-1","name":"Polietilen","percent":"100"},
        {"item_code":"ADD-1","name":"Qo‘shimcha","percent":"4","additive":true}
    ]))
    .execute(&fixture.pool)
    .await
    .unwrap();
    sqlx::query("UPDATE mini_preparation_formula_variants SET additives=$1 WHERE id='fv-cutting'")
        .bind(json!([{"item_code":"ADD-2","name":"Umumiy qo‘shimcha","percent":"2","additive":true}]))
        .execute(&fixture.pool)
        .await
        .unwrap();
    let mut workers = Vec::new();
    for (i, owner) in [MASTER, MASTER, OTHER_MASTER].into_iter().enumerate() {
        let worker = store.create_worker(owner, &format!("cut-worker-{i}"), "Cut worker", "Master")
            .await.unwrap();
        store.set_worker_apparatus(
            owner, &worker.id, crate::db::postgres_preparation::workers::WorkerApparatus::Preparation,
        ).await.unwrap();
        sqlx::query("INSERT INTO mini_preparation_worker_credentials(worker_id, phone, credential_hash)
            VALUES ($1,$2,'fixture-hash')")
            .bind(&worker.id).bind(format!("+99890123000{i}"))
            .execute(&fixture.pool).await.unwrap();
        workers.push((session_for(&fixture.state, PrincipalRole::TayyorlovIshchisi, &worker.id).await,
            worker.id));
    }

    const CUT: &str = "/v1/mobile/preparation/cutting";
    let call = |method: &str, path: &str, token: &str, body: Value| {
        let app = build_router(fixture.state.clone());
        let request = request_with_body(method, path, token, &body.to_string());
        async move {
            let response = app.oneshot(request).await.unwrap();
            (response.status(), json_body(response).await)
        }
    };
    let plan = json!({
        "request_id":"test-cut-first", "material_id":"list-film", "micron":30,
        "width_mm":2100.0, "parent_metres":10000.0, "warehouse":"Tayyor rulon ombori",
        "orders":[
            {"order_id":first, "lanes":2, "width_mm":700.0, "metres":20000.0},
            {"order_id":second, "lanes":1, "width_mm":700.0, "metres":10000.0}
        ]
    });
    let submit = format!("{CUT}/submit");
    let queue = format!("{CUT}/queue");
    let old = fixture.seed_order("8972", "list-film", false).await;
    sqlx::query("UPDATE mini_order_products SET layers_json=$1 WHERE order_id=$2")
        .bind(json!([{"material_id":"list-film","micron":"30"}]))
        .bind(&old).execute(&fixture.pool).await.unwrap();
    let before = json_body(fixture.get(&format!("{LIST}?all_apparatus=true&phase=free&material_id=list-film"),
        &fixture.master).await).await;
    let key = |id: &str| before["rows"].as_array().unwrap().iter()
        .find(|row| row["id"] == id).unwrap()["cut_key"].as_str().unwrap();
    let mark = format!("{LIST}/mark-cut");
    let confirm = |id: &str| json!({"request_id":format!("already-{id}"),
        "material_id":"list-film", "orders":{(id):key(id)}});
    assert_eq!(call("POST", &mark, &fixture.master, confirm(&old)).await.0, StatusCode::OK);
    let mut stale = plan.clone();
    stale["orders"][0]["order_id"] = json!(old);
    stale["request_id"] = json!("test-already-cut");
    stale["formula_variant_id"] = json!("fv-cutting");
    assert_eq!(call("POST", &submit, &fixture.master, stale).await.0, StatusCode::CONFLICT);
    let mut legacy = plan.clone();
    legacy["request_id"] = json!("test-cut-legacy");
    legacy["variants"] = json!([]);
    let legacy_id: i64 = sqlx::query_scalar(
        "INSERT INTO mini_preparation_cutting_jobs(team_id, submitted_by, request_id, request_json, plan)
         SELECT id, master_ref, $2::jsonb->>'request_id', $2,
                $2 || '{\"material_name\":\"List film\",\"extra_width_mm\":0}'::jsonb ||
                jsonb_build_object('orders', (
                    SELECT jsonb_agg(item || '{\"code\":\"\",\"title\":\"\"}'::jsonb)
                    FROM jsonb_array_elements($2->'orders') AS item))
         FROM mini_preparation_teams WHERE master_ref=$1 RETURNING id",
    )
    .bind(MASTER)
    .bind(&legacy)
    .fetch_one(&fixture.pool)
    .await
    .unwrap();
    // One shared plan changes both allocations. The acknowledged third order
    // must not reappear when the same index is used for another phase.
    let active = json_body(fixture.get(&format!("{LIST}?all_apparatus=true&phase=active&material_id=list-film"),
        &fixture.master).await).await;
    assert_eq!(ids(&active).into_iter().collect::<BTreeSet<_>>(),
        BTreeSet::from([first.as_str(),second.as_str()]));
    assert_eq!(json_body(fixture.get(&format!("{LIST}?all_apparatus=true&phase=free&material_id=list-film"),
        &fixture.master).await).await["total"], 0);
    // The list was free before another device submitted its plan.
    assert_eq!(call("POST", &mark, &fixture.master, confirm(&first)).await.0, StatusCode::CONFLICT);
    let legacy_action = format!("{queue}/{legacy_id}/action");
    let blocked = call("POST", &legacy_action, &workers[0].0,
        json!({"request_id":"legacy-start","revision":0,"action":"start"})).await;
    assert_eq!(blocked.0, StatusCode::CONFLICT);
    assert_eq!(blocked.1["error"], "Shnek formulasi biriktirilmagan.");

    assert_eq!(call("POST", &submit, &fixture.master, plan.clone()).await.0, StatusCode::BAD_REQUEST);
    let mut plan = plan;
    plan["formula_variant_id"] = json!("fv-foreign");
    assert_eq!(call("POST", &submit, &fixture.master, plan.clone()).await.0, StatusCode::BAD_REQUEST);
    plan["formula_variant_id"] = json!("fv-cutting");
    let (status, saved) = call("POST", &submit, &fixture.master, plan.clone()).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let first_id = saved["job"]["id"].as_i64().unwrap();
    assert_eq!(saved["job"]["plan"]["orders"][1]["metres"], json!(10000.0));
    let recipe = &saved["job"]["plan"]["preparation_formula"];
    assert_eq!(recipe["variant_name"], "Asosiy");
    assert_eq!(recipe["formulas"][0]["lines"][0]["name"], "Polietilen");
    assert_eq!(recipe["formulas"][0]["lines"][1]["additive"], true);
    assert_eq!(recipe["additives"][0]["item_code"], "ADD-2");
    assert_eq!(recipe["additives"][0]["percent"], "2");
    sqlx::query("UPDATE mini_preparation_formula_variants SET name='Yangi nom',additives='[]' WHERE id='fv-cutting'")
        .execute(&fixture.pool)
        .await
        .unwrap();
    let (_, queued) = call("GET", &queue, &workers[0].0, Value::Null).await;
    assert_eq!(&queued["jobs"][0]["plan"]["preparation_formula"], recipe);
    assert_eq!(queued["warehouses"], json!([
        {"id":"cut-selected","name":"Ishchi tanlagan ombor"},
        {"id":"cut-ready","name":"Tayyor rulon ombori"},
    ]));
    let (_, foreign_queue) = call("GET", &queue, &workers[2].0, Value::Null).await;
    assert_eq!(foreign_queue["warehouses"], json!([
        {"id":"cut-foreign","name":"Boshqa master ombori"},
    ]));
    assert_eq!(call("POST", &submit, &fixture.master, plan.clone()).await, (status, saved));
    assert_eq!(call("POST", &submit, &workers[0].0, plan.clone()).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call("GET", &queue, &workers[2].0, Value::Null).await.1["jobs"], json!([]));

    let mut next = plan;
    next["request_id"] = json!("test-cut-second");
    next["parent_metres"] = json!(9000.0);
    next["orders"][0]["metres"] = json!(18000.0);
    next["orders"][1]["metres"] = json!(9000.0);
    let (status, second_job) = call("POST", &submit, &fixture.master, next).await;
    assert_eq!(status, StatusCode::OK, "{second_job}");
    let second_id = second_job["job"]["id"].as_i64().unwrap();
    let action = format!("{queue}/{first_id}/action");
    let start = json!({"request_id":"test-start-1","revision":0,"action":"start"});
    let next_action = format!("{queue}/{second_id}/action");
    assert_eq!(call("POST", &next_action, &workers[0].0, start.clone()).await.0, StatusCode::CONFLICT);
    assert_eq!(call("POST", &action, &workers[2].0, start.clone()).await.0, StatusCode::FORBIDDEN);
    let (a, b) = tokio::join!(
        call("POST", &action, &workers[0].0, start.clone()),
        call("POST", &action, &workers[1].0, start.clone()),
    );
    assert!(matches!((a.0, b.0), (StatusCode::OK, StatusCode::FORBIDDEN)
        | (StatusCode::FORBIDDEN, StatusCode::OK)), "{a:?} {b:?}");
    let winner = usize::from(b.0 == StatusCode::OK);
    let token = &workers[winner].0;
    assert_eq!(call("POST", &action, token, start).await.1["job"]["worker_id"],
        json!(workers[winner].1));
    legacy["formula_variant_id"] = json!("fv-cutting");
    let (status, repaired) = call("POST", &submit, &fixture.master, legacy).await;
    assert_eq!(status, StatusCode::OK, "{repaired}");
    assert_eq!(repaired["job"]["id"], legacy_id);
    assert_eq!(repaired["job"]["plan"]["preparation_formula"]["variant_name"], "Yangi nom");
    let (_, queued) = call("GET", &queue, token, Value::Null).await;
    assert_eq!(queued["jobs"][0]["id"], first_id);
    assert_eq!(queued["jobs"][1]["id"], legacy_id);

    let work_map = format!("{CUT}/work-map");
    let sequence = format!("{work_map}/sequence");
    let (status, master_view) = call("GET", &work_map, &fixture.master, Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{master_view}");
    // The worker queue adds start permissions. An occupied machine blocks every new start.
    let occupied_queue = |jobs: &Value| {
        let mut jobs = jobs.clone();
        for job in jobs.as_array_mut().unwrap() {
            job["queue_allowed"] = json!(false);
        }
        jobs
    };
    assert_eq!(occupied_queue(&master_view["jobs"]), queued["jobs"]);
    assert_eq!(call("GET", &work_map, token, Value::Null).await.0, StatusCode::FORBIDDEN);
    let (status, other_view) = call("GET", &work_map, &fixture.other, Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{other_view}");
    assert_eq!(other_view["jobs"], json!([]));
    let command = json!({
        "sequence_version": master_view["sequence_version"], "job_id": second_id,
        "before_id": legacy_id,
    });
    let foreign_command = json!({
        "sequence_version": other_view["sequence_version"], "job_id": second_id,
        "before_id": legacy_id,
    });
    assert_eq!(call("POST", &sequence, &fixture.other, foreign_command).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(call("POST", &sequence, token, command.clone()).await.0, StatusCode::FORBIDDEN);
    let active_command = json!({
        "sequence_version": master_view["sequence_version"], "job_id": first_id,
        "before_id": legacy_id,
    });
    assert_eq!(call("POST", &sequence, &fixture.master, active_command).await.0, StatusCode::BAD_REQUEST);
    let (status, moved) = call("POST", &sequence, &fixture.master, command.clone()).await;
    assert_eq!(status, StatusCode::OK, "{moved}");
    assert_eq!(moved["jobs"][0]["id"], first_id);
    assert_eq!(moved["jobs"][1]["id"], second_id);
    assert_eq!(moved["jobs"][2]["id"], legacy_id);
    assert_eq!(call("POST", &sequence, &fixture.master, command).await.0, StatusCode::CONFLICT);
    let (_, worker_view) = call("GET", &queue, token, Value::Null).await;
    assert_eq!(worker_view["jobs"], occupied_queue(&moved["jobs"]));

    let edit_route = format!("{work_map}/{second_id}/edit");
    let (status, source) = call("GET", &edit_route, &fixture.master, Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{source}");
    assert_eq!(source, second_job);
    assert_eq!(call("GET", &edit_route, &fixture.other, Value::Null).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call("GET", &edit_route, token, Value::Null).await.0, StatusCode::FORBIDDEN);
    let edit = json!({"revision":0,"plan":{
        "request_id":"test-cut-edit", "material_id":"list-film", "micron":30,
        "width_mm":2100.0, "parent_metres":8500.0,
        "orders":[
            {"order_id":first, "lanes":2, "width_mm":700.0, "metres":17000.0},
            {"order_id":second, "lanes":1, "width_mm":700.0, "metres":8500.0}
        ]
    }});
    let mut invalid = edit.clone();
    invalid["plan"]["width_mm"] = json!(2499.0);
    assert_eq!(call("PUT", &edit_route, &fixture.master, invalid).await.0, StatusCode::CONFLICT);
    let active_edit = format!("{work_map}/{first_id}/edit");
    assert_eq!(call("PUT", &active_edit, &fixture.master, edit.clone()).await.0, StatusCode::CONFLICT);
    let (status, edited) = call("PUT", &edit_route, &fixture.master, edit.clone()).await;
    assert_eq!(status, StatusCode::OK, "{edited}");
    assert_eq!(edited["job"]["id"], second_id);
    assert_eq!(edited["job"]["revision"], 1);
    assert_eq!(edited["job"]["plan"]["parent_metres"], 8500.0);
    assert_eq!(edited["job"]["plan"]["preparation_formula"], source["job"]["plan"]["preparation_formula"]);
    assert_eq!(call("PUT", &edit_route, &fixture.master, edit.clone()).await.1, edited);
    let mut stale = edit;
    stale["plan"]["request_id"] = json!("test-cut-edit-stale");
    assert_eq!(call("PUT", &edit_route, &fixture.master, stale).await.0, StatusCode::CONFLICT);
    let audit: (String, Value, Value) = sqlx::query_as(
        "SELECT master_ref, before_plan, after_plan FROM mini_preparation_cutting_plan_edits WHERE job_id=$1",
    ).bind(second_id).fetch_one(&fixture.pool).await.unwrap();
    assert_eq!(audit, (MASTER.into(), source["job"]["plan"].clone(), edited["job"]["plan"].clone()));
    let (_, worker_view) = call("GET", &queue, token, Value::Null).await;
    assert_eq!(worker_view["jobs"][1], occupied_queue(&json!([edited["job"]]))[0]);

    let (code, paused) = call("POST", &action, token,
        json!({"request_id":"test-pause-1","revision":1,"action":"pause"})).await;
    assert_eq!(code, StatusCode::OK, "{paused}");
    assert_eq!(paused["job"]["roll_detached"], false);
    let (_, paused_map) = call("GET", &work_map, &fixture.master, Value::Null).await;
    let (status, moved_pause) = call("POST", &sequence, &fixture.master, json!({
        "sequence_version":paused_map["sequence_version"], "job_id":first_id
    })).await;
    assert_eq!(status, StatusCode::OK, "{moved_pause}");
    assert_eq!(moved_pause["jobs"][0]["id"], second_id);
    assert_eq!(moved_pause["jobs"][2]["id"], first_id);
    assert_eq!(call("POST", &next_action, token, json!({
        "request_id":"blocked-while-attached","revision":1,"action":"start"
    })).await.0, StatusCode::CONFLICT);
    let (status, restored) = call("POST", &sequence, &fixture.master, json!({
        "sequence_version":moved_pause["sequence_version"], "job_id":first_id,"before_id":second_id
    })).await;
    assert_eq!(status, StatusCode::OK, "{restored}");
    assert_eq!(restored["jobs"][0]["id"], first_id);
    let rolls = json!([
        {"width_mm":2096.0,"metres":750.0,"kg":23.4},
        {"width_mm":2100.0,"metres":750.0,"kg":24.1}
    ]);
    let bluetooth_printer = json!({"printer":"xp-p323b","print_mode":"label"});
    let detach = json!({"request_id":"test-detach-1","revision":2,"action":"detach_roll",
        "warehouse_id":"cut-selected","rolls":[rolls[0].clone()],"bluetooth_printer":bluetooth_printer});
    let mut foreign_warehouse = detach.clone();
    foreign_warehouse["warehouse_id"] = json!("cut-foreign");
    assert_eq!(call("POST", &action, token, foreign_warehouse).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call("POST", &action, &workers[1-winner].0, detach.clone()).await.0, StatusCode::FORBIDDEN);
    let mut invalid = detach.clone();
    invalid["rolls"][0]["kg"] = Value::Null;
    assert_eq!(call("POST", &action, token, invalid.clone()).await.0, StatusCode::BAD_REQUEST);
    invalid["rolls"][0]["kg"] = json!(23.4);
    invalid["rolls"][0]["order_id"] = json!("zakaz-other");
    assert_eq!(call("POST", &action, token, invalid).await.0, StatusCode::BAD_REQUEST);
    let (code, detached) = call("POST", &action, token, detach.clone()).await;
    assert_eq!(code, StatusCode::OK, "{detached}");
    assert_eq!(detached["job"]["status"], "paused");
    assert_eq!(detached["job"]["roll_detached"], true);
    let saved_rolls = detached["job"]["detached_rolls"].clone();
    let barcode = saved_rolls[0]["barcode"].as_str().unwrap();
    assert_eq!(saved_rolls[0]["width_mm"], 2096.0);
    assert!(saved_rolls[0]["order_id"].is_null());
    assert!(saved_rolls[0].get("variant_index").is_none());
    assert_eq!(saved_rolls[0]["metres"], 750.0);
    assert_eq!(saved_rolls[0]["kg"], 23.4);
    assert_eq!(saved_rolls.as_array().unwrap().len(), 1);
    assert_eq!(detached["print"]["epc"], barcode);
    assert_eq!(detached["print"]["status"], "prepared");
    assert_eq!(call("POST", &action, token, detach.clone()).await.1, detached);

    let (status, assets) = call("GET",
        "/v1/mobile/admin/inventory/assets?warehouse_id=cut-selected&asset_kind=raw_material&stock_use=prepared_roll",
        &fixture.master, Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{assets}");
    assert_eq!(assets.as_array().unwrap().len(), 1);
    assert_eq!(assets[0]["identifier"], barcode);
    let stock: (f64, String) = sqlx::query_as(
        "SELECT width_mm::float8, reserved_order_id FROM mini_raw_material_stock WHERE barcode=$1",
    )
    .bind(barcode)
    .fetch_one(&fixture.pool)
    .await
    .unwrap();
    assert_eq!(stock, (2096.0, String::new()));
    let label_path = format!("{CUT}/queue/{first_id}/label");
    let label_request = json!({"barcode":barcode,"printer":"xp-p323b","print_mode":"label"});
    assert_eq!(call("POST", &label_path, &workers[1-winner].0, label_request.clone()).await.0,
        StatusCode::FORBIDDEN);
    let foreign = format!("{CUT}/queue/{second_id}/label");
    assert_eq!(call("POST", &foreign, token, label_request.clone()).await.0, StatusCode::FORBIDDEN);
    let (status, label) = call("POST", &label_path, token, label_request.clone()).await;
    assert_eq!(status, StatusCode::OK, "{label}");
    assert_eq!(label["epc"], barcode);
    assert_eq!(label["item_code"], "list-film");
    assert_eq!(label["item_name"], "List film 2096/30");
    assert_eq!(label["width_mm"], 2096.0);
    assert_eq!(label["warehouse"], "Ishchi tanlagan ombor");
    assert_eq!(label["length_m"], 750.0);
    assert_eq!(label["net_qty"], 23.4);
    assert_eq!(detached["print"], label);
    assert_eq!(call("POST", &label_path, token, label_request).await.1, label);
    assert_eq!(call("POST", &next_action, token,
        json!({"request_id":"test-start-next","revision":1,"action":"start"})).await.0, StatusCode::CONFLICT);
    let (code, remainder) = call("POST", &action, token,
        json!({"request_id":"test-remainder-1","revision":3,"action":"remainder","remainder_m":125.0,"remainder_order_id":first})).await;
    assert_eq!(code, StatusCode::OK, "{remainder}");
    assert_eq!(remainder["job"]["roll_detached"], true);
    let mut again = detach.clone();
    again["request_id"] = json!("test-detach-again");
    again["revision"] = json!(4);
    assert_eq!(call("POST", &action, token, again).await.0, StatusCode::CONFLICT);
    let mut complete = json!({"request_id":"test-complete-1","revision":4,"action":"complete",
        "rolls":[{"width_mm":2100.0,"metres":9650.0,"kg":120.5}]});
    assert_eq!(call("POST", &action, token, complete.clone()).await.0, StatusCode::BAD_REQUEST);
    complete["remainder_m"] = json!(0.0);
    assert_eq!(call("POST", &action, token, complete.clone()).await.0, StatusCode::CONFLICT);
    let (code, resumed) = call("POST", &action, token,
        json!({"request_id":"test-resume-1","revision":4,"action":"resume"})).await;
    assert_eq!(code, StatusCode::OK, "{resumed}");
    assert_eq!(resumed["job"]["status"], "in_progress");
    assert_eq!(resumed["job"]["roll_detached"], false);
    assert_eq!(resumed["job"]["detached_rolls"], saved_rolls);
    complete["revision"] = json!(5);
    complete["remainder_m"] = json!(20.5);
    complete["remainder_order_id"] = json!(second);
    complete["bluetooth_printer"] = bluetooth_printer;
    let (status, finished) = call("POST", &action, token, complete).await;
    assert_eq!(status, StatusCode::OK, "{finished}");
    assert_eq!(finished["job"]["reported_remainder_m"], json!(125.0));
    let all_rolls = finished["job"]["completion"]["rolls"].clone();
    assert_eq!(all_rolls.as_array().unwrap().len(), 2);
    assert_eq!(all_rolls[0], saved_rolls[0]);
    assert_eq!(all_rolls[1]["metres"], 9650.0);
    assert_eq!(all_rolls[1]["kg"], 120.5);
    assert_eq!(finished["print"]["epc"], all_rolls[1]["barcode"]);

    let (status, replayed) = call("POST", &action, token, detach).await;
    assert_eq!(status, StatusCode::OK, "{replayed}");
    assert_eq!(replayed["job"], finished["job"]);
    assert_eq!(replayed["print"], label);
    let stock_count: i64 = sqlx::query_scalar("SELECT count(*) FROM mini_raw_material_stock")
        .fetch_one(&fixture.pool).await.unwrap();
    assert_eq!(stock_count, 2);
    let (status, daily) = call("GET", &format!("{CUT}/daily"), token, Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{daily}");
    assert_eq!(daily["jobs"][0]["completion"]["rolls"], all_rolls);
    sqlx::query(
        "UPDATE mini_preparation_cutting_events SET created_at=CASE action
            WHEN 'remainder' THEN '2026-12-08 18:59:59+00'::timestamptz
            ELSE '2026-12-08 19:00:00+00'::timestamptz END
         WHERE job_id=$1 AND action IN ('remainder', 'complete')",
    )
    .bind(first_id)
    .execute(&fixture.pool)
    .await
    .unwrap();
    // The worker's scoped cutting routes do not include the general waste
    // endpoint. Verify the same per-worker and business-date bounds in its store.
    for (day, expected) in [(8, 125.0), (9, 20.5)] {
        let date = chrono::NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
        let entries = store.daily_cutting_remainders(&workers[winner].1, date).await.unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0]["quantity"].as_f64(), Some(expected));
        assert_eq!(entries[0]["order_id"], if day == 8 { first.as_str() } else { second.as_str() });
        assert!(store.daily_cutting_remainders(&workers[1-winner].1, date)
            .await.unwrap().is_empty());
    }
    let waste = "/v1/mobile/waste/daily?date=2026-12-08";
    assert_eq!(call("GET", waste, token, Value::Null).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call("GET", waste, &fixture.master, Value::Null).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call("GET", &format!("{CUT}/daily"), &workers[1-winner].0, Value::Null)
        .await.1["jobs"], json!([]));
    let (_, next) = call("GET", &queue, token, Value::Null).await;
    assert_eq!(next["jobs"][0]["id"], second_id);
    let completed = format!("{work_map}/completed?q=List%20film");
    let (status, history) = call("GET", &completed, &fixture.master, Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{history}");
    assert_eq!(history["jobs"][0]["id"], first_id);
    assert_eq!(history["jobs"][0]["completion"]["rolls"], all_rolls);
    assert_eq!(call("GET", &completed, &fixture.other, Value::Null).await.1["jobs"], json!([]));
    // Older jobs without a planned warehouse can use the worker's selection.
    sqlx::query("UPDATE mini_preparation_cutting_jobs SET plan=plan-'warehouse' WHERE id=$1")
        .bind(second_id).execute(&fixture.pool).await.unwrap();
    let (status, started) = call("POST", &next_action, token,
        json!({"request_id":"test-next-start","revision":1,"action":"start"})).await;
    assert_eq!(status, StatusCode::OK, "{started}");
    let mut startup = fixture.state.warehouse_events.subscribe_preparation_cutting();
    let feed = crate::db::postgres_inventory_live::start_listener(
        fixture.pool.clone(), fixture.state.warehouse_events.clone(),
    ).unwrap();
    assert_eq!(tokio::time::timeout(Duration::from_secs(5), startup.recv()).await.unwrap().unwrap(), None);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let router = build_router(fixture.state.clone());
    let server = tokio::spawn(async move { axum::serve(listener, router).await.unwrap(); });
    let live = format!("{CUT}/live");
    let mut master_live = connect_preparation_live(address, &live, &fixture.master).await;
    let mut worker_live = connect_preparation_live(address, &live, token).await;
    for socket in [&mut master_live, &mut worker_live] {
        let frame = preparation_live_frame(socket).await;
        assert_eq!(frame["type"], "snapshot");
        assert_eq!(frame["jobs"][0]["id"], second_id);
    }
    let control = format!("{work_map}/{second_id}/control");
    let freeze = json!({"revision":2,"action":"freeze"});
    assert_eq!(call("POST", &control, &fixture.other, freeze.clone()).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call("POST", &control, token, freeze.clone()).await.0, StatusCode::FORBIDDEN);
    let (status, requested) = call("POST", &control, &fixture.master, freeze).await;
    assert_eq!(status, StatusCode::OK, "{requested}");
    assert_eq!(requested["job"]["control_state"], "freeze_requested");
    for socket in [&mut master_live, &mut worker_live] {
        let frame = preparation_live_frame(socket).await;
        assert_eq!(frame["type"], "delta");
        assert_eq!(frame["base_revision"], 1);
        assert_eq!(frame["jobs"], json!([requested["job"]]));
        assert!(frame.get("sequence_edit").is_none() && frame.get("ids").is_none());
    }
    drop((master_live, worker_live));
    server.abort();
    feed.abort();
    let (status, held) = call("POST", &next_action, token, json!({
        "request_id":"test-next-detach","revision":3,"action":"detach_roll",
        "warehouse_id":"cut-selected","rolls":rolls
    })).await;
    assert_eq!(status, StatusCode::OK, "{held}");
    assert_eq!(held["job"]["control_state"], "frozen");
    assert_eq!(held["job"]["roll_detached"], true);
    let outputs = &held["job"]["detached_rolls"];
    assert_eq!(outputs.as_array().unwrap().len(), 2);
    assert!(outputs.as_array().unwrap().iter().all(|roll| roll["barcode"].is_string()));
    let (_, thawed) = call("POST", &control, &fixture.master,
        json!({"revision":4,"action":"unfreeze"})).await;
    assert_eq!(thawed["job"]["control_state"], "active");
    let (status, early) = call("POST", &control, &fixture.master,
        json!({"revision":5,"action":"close_early","reason":"Apparat nosoz"})).await;
    assert_eq!(status, StatusCode::OK, "{early}");
    assert_eq!(early["job"]["status"], "completed");
    assert_eq!(early["job"]["control_state"], "early_closed");
    assert_eq!(early["job"]["completion"]["note"], "Apparat nosoz");
    assert_eq!(&early["job"]["completion"]["rolls"], outputs);
    // Simulate work that had already been paused by an older client.
    sqlx::query("UPDATE mini_preparation_cutting_jobs
        SET status='paused', worker_id=$2, started_at=now(), plan=plan-'preparation_formula'-'warehouse'
        WHERE id=$1")
        .bind(legacy_id)
        .bind(&workers[winner].1)
        .execute(&fixture.pool)
        .await
        .unwrap();
    let legacy_edit = format!("{work_map}/{legacy_id}/edit");
    let warehouse = json!({"revision":1,"warehouse":"Tayyor rulon ombori"});
    assert_eq!(call("PATCH", &legacy_edit, token, warehouse.clone()).await.0, StatusCode::FORBIDDEN);
    let (status, updated) = call("PATCH", &legacy_edit, &fixture.master, warehouse.clone()).await;
    assert_eq!(status, StatusCode::OK, "{updated}");
    assert_eq!(updated["job"]["plan"]["warehouse"], "Tayyor rulon ombori");
    assert_eq!(call("PATCH", &legacy_edit, &fixture.master, warehouse).await.1, updated);
    for command in [
        json!({"request_id":"legacy-resume","revision":2,"action":"resume"}),
        json!({"request_id":"legacy-complete","revision":2,"action":"complete",
            "remainder_m":0,"rolls":[{"width_mm":2100,"metres":1000,"kg":24}]}),
    ] {
        let (status, response) = call("POST", &legacy_action, token, command).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(response["error"], "Shnek formulasi biriktirilmagan.");
    }
    let (status, closed) = call("POST", &legacy_action, token,
        json!({"request_id":"legacy-close","revision":2,"action":"complete",
            "remainder_m":0,"note":"Formula biriktirilmagan"})).await;
    assert_eq!(status, StatusCode::OK, "{closed}");
    assert_eq!(closed["job"]["completion"]["rolls"], json!([]));
    // Replacing a seriyo changes only this pending job's captured recipe.
    sqlx::query("INSERT INTO mini_items(code,name,item_group) VALUES ('CUT-PE-ALT','Yangi PE','All Item Groups')")
        .execute(&fixture.pool).await.unwrap();
    sqlx::query("INSERT INTO mini_preparation_materials(item_code,owner_ref,name_key)
            VALUES ('CUT-PE-ALT',$1,'yangi pe')")
        .bind(MASTER).execute(&fixture.pool).await.unwrap();
    let editable: i64 = sqlx::query_scalar(
        "INSERT INTO mini_preparation_cutting_jobs (team_id,submitted_by,request_id,request_json,plan)
         SELECT team_id,submitted_by,'test-cut-seriyo',request_json,plan FROM mini_preparation_cutting_jobs
         WHERE id=$1 RETURNING id",
    ).bind(first_id).fetch_one(&fixture.pool).await.unwrap();
    let seriyo_route = format!("{work_map}/{editable}/seriyo");
    let (status, changed) = call("POST", &seriyo_route, &fixture.master,
        json!({"revision":0,"from":"PE-1","to":"CUT-PE-ALT"})).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    let ingredient = &changed["job"]["plan"]["preparation_formula"]["formulas"][0]["lines"][0];
    assert_eq!(ingredient, &json!({"item_code":"CUT-PE-ALT","name":"Yangi PE","percent":"100"}));
    let saved: Value = sqlx::query_scalar(
        "SELECT plan#>'{preparation_formula,formulas,0,lines,0}' FROM mini_preparation_cutting_jobs WHERE id=$1"
    ).bind(first_id).fetch_one(&fixture.pool).await.unwrap();
    assert_eq!(saved["item_code"], "PE-1");
    let cancelled = format!("{work_map}/{editable}/control");
    let (status, job) = call("POST", &cancelled, &fixture.master,
        json!({"revision":1,"action":"cancel"})).await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert_eq!(job["job"]["control_state"], "cancelled");
    assert_eq!(call("GET", &work_map, &fixture.master, Value::Null).await.1["jobs"], json!([]));
    fixture.close().await;
}

#[tokio::test]
async fn preparation_cpp_apparatus_combines_orders_only_in_the_all_tab() {
    let _serial = DATABASE_GATE.lock().await;
    let fixture = Fixture::create().await;
    let film = fixture.seed_order("8981", "list-film", false).await;
    let foil = fixture.seed_order("8982", "list-foil", false).await;
    let preparation = fixture.state.preparation.as_ref().unwrap();
    preparation.assign_responsibility(MaterialResponsibilityAssign {
        principal_ref: MASTER.into(),
        material_id: "list-foil".into(),
    }).await.unwrap();
    for (id, material) in [(&film, "list-film"), (&foil, "list-foil")] {
        sqlx::query("UPDATE mini_order_products SET layers_json=$2 WHERE order_id=$1")
            .bind(id)
            .bind(json!([{"material_id":material,"micron":"30"}]))
            .execute(&fixture.pool).await.unwrap();
    }
    sqlx::raw_sql(
        "INSERT INTO mini_item_groups(name,parent_item_group,is_group)
            VALUES ('Rulon','All Item Groups',true) ON CONFLICT DO NOTHING;
         INSERT INTO mini_items(code,name,uom,item_group) VALUES ('list-foil','List foil','Kg','Rulon');
         INSERT INTO mini_warehouses(id,name) VALUES ('cpp-ready','CPP ombori');
         INSERT INTO mini_warehouse_assignments(assignment_kind,warehouse,warehouse_name,principal_role,principal_ref)
            VALUES ('warehouse','CPP ombori','CPP ombori','tayyorlov_masteri','preparation-list-master');
         INSERT INTO mini_preparation_teams(master_ref) VALUES ('preparation-list-master');
         INSERT INTO mini_preparation_apparatus_settings(owner_ref,settings_json)
            VALUES ('preparation-list-master','{\"worker_required\":true,\"mouth_width_min_m\":2.1,\"mouth_width_max_m\":2.5}');
         INSERT INTO mini_preparation_formula_variants(id,owner_ref,product_code,material_id,name)
            VALUES ('cpp-foil-formula','preparation-list-master','cut-product','list-film','Foil recipe');
         INSERT INTO mini_preparation_formulas(variant_id,owner_ref,product_code,material_id,name,lines,share_percent)
            VALUES ('cpp-foil-formula','preparation-list-master','cut-product','list-film','A',
                    '[{\"item_code\":\"FOIL\",\"name\":\"Foil\",\"percent\":\"100\"}]',100);",
    ).execute(&fixture.pool).await.unwrap();
    let call = |method: &str, path: &str, body: Value| {
        let app = build_router(fixture.state.clone());
        let request = request_with_body(method, path, &fixture.master, &body.to_string());
        async move {
            let response = app.oneshot(request).await.unwrap();
            (response.status(), json_body(response).await)
        }
    };
    let all = format!("{LIST}?all_apparatus=true&cpp_cutting=true");
    let material_tab = format!("{LIST}?all_apparatus=true&material_id=list-foil");
    let settings = "/v1/mobile/preparation/apparatus-settings";
    let submit = "/v1/mobile/preparation/cutting/submit";
    let plan = json!({
        "request_id":"cpp-mixed-test", "material_id":"list-foil", "mixed_materials":true,
        "micron":30, "width_mm":2100.0, "parent_metres":10000.0, "warehouse":"CPP ombori",
        "formula_variant_id":"cpp-foil-formula",
        "orders":[
            {"order_id":film,"lanes":2,"width_mm":700.0,"metres":20000.0},
            {"order_id":foil,"lanes":1,"width_mm":700.0,"metres":10000.0}
        ]
    });
    let (status, disabled) = call("GET", &all, Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{disabled}");
    assert!(disabled.get("mixed_cutting").is_none());
    assert_eq!(call("POST", submit, plan.clone()).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(call("PATCH", settings, json!({"cpp_apparatus_enabled":true})).await.0, StatusCode::OK);

    let (status, combined) = call("GET", &all, Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{combined}");
    assert_eq!(combined["mixed_cutting"], true);
    assert_eq!(combined["micron_counts"], json!({"30":2}));
    let (_, scoped) = call("GET", &material_tab, Value::Null).await;
    assert!(scoped.get("mixed_cutting").is_none());
    assert_eq!(scoped["rows"].as_array().unwrap().len(), 1);
    assert_eq!(scoped["rows"][0]["id"], foil);
    let mut scoped_plan = plan.clone();
    scoped_plan.as_object_mut().unwrap().remove("mixed_materials");
    assert_eq!(call("POST", submit, scoped_plan).await.0, StatusCode::CONFLICT);

    // The recipe keeps its source identity while the plan records the selected target.
    assert_eq!(call("POST", submit, plan.clone()).await.0, StatusCode::BAD_REQUEST);
    preparation.update_formula_materials(MASTER, "cpp-foil-formula", &["list-foil".into()])
        .await.unwrap();
    let (status, saved) = call("POST", submit, plan).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let saved = &saved["job"]["plan"];
    assert_eq!(saved["preparation_formula"]["material_id"], "list-foil");
    assert_eq!(saved["mixed_materials"], true);
    assert_eq!(saved["orders"].as_array().unwrap().len(), 2);
    assert_eq!(saved["preparation_formula"]["variant_id"], "cpp-foil-formula");
    let (status, result) = call("DELETE",
        "/v1/mobile/preparation/formula-variants?variant_id=cpp-foil-formula", Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result, json!({"variant_id":"cpp-foil-formula","archived":true,"deleted":false}));
    assert_eq!(preparation.formula_catalog(MASTER).await.unwrap()["formulas"], json!([]));
    assert!(preparation.update_formula_materials(MASTER, "cpp-foil-formula", &[]).await.is_err());
    let current: Value = sqlx::query_scalar(
        "SELECT plan FROM mini_preparation_cutting_jobs WHERE plan #>> '{preparation_formula,variant_id}'='cpp-foil-formula'"
    ).fetch_one(&fixture.pool).await.unwrap();
    assert_eq!(current["preparation_formula"], saved["preparation_formula"]);
    fixture.close().await;
}

fn assert_compact(page: &Value) {
    assert_eq!(page["materials"].is_array(), page["all_apparatus"] == true);
    for excluded in [
        "maps",
        "program",
        "queue_states",
        "queue_action_controls",
        "stage_states",
        "order_controls",
        "calculation_templates",
        "warehouses",
        "history",
    ] {
        assert!(
            page.get(excluded).is_none(),
            "unexpected initial field {excluded}"
        );
    }
    let expected = [
        "id",
        "code",
        "order_number",
        "title",
        "customer_name",
        "image_id",
        "position",
    ]
    .into_iter()
    .collect::<BTreeSet<_>>();
    for row in page["rows"].as_array().unwrap() {
        assert_eq!(
            row.as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect::<BTreeSet<_>>(),
            expected
        );
    }
    for apparatus in page["apparatus"].as_array().unwrap() {
        assert_eq!(
            apparatus
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect::<BTreeSet<_>>(),
            BTreeSet::from(["id", "name"])
        );
    }
}

#[tokio::test]
async fn preparation_orders_all_apparatus_keeps_material_scope_and_legacy_pages() {
    let _serial = DATABASE_GATE.lock().await;
    let fixture = Fixture::create().await;
    let print = fixture.seed_order("8901", "list-film", false).await;
    let lamination = fixture
        .seed_order_for("8902", "list-film", false, LAMINATION)
        .await;
    let both = fixture.seed_order("8903", "list-film", true).await;
    let other_material = fixture.seed_order("8904", "list-foil", false).await;
    let no_apparatus = fixture.seed_order("8905", "list-film", false).await;
    sqlx::query("DELETE FROM mini_production_map_nodes WHERE map_id=$1")
        .bind(&no_apparatus)
        .execute(&fixture.pool)
        .await
        .unwrap();
    fixture
        .state
        .production_maps
        .set_apparatus_sequence(
            PRINT,
            vec![print.clone(), both.clone(), other_material.clone()],
        )
        .await
        .unwrap();

    let legacy = fixture.page("limit=30").await;
    assert!(ids(&legacy).contains(&print.as_str()));
    assert!(!ids(&legacy).contains(&lamination.as_str()));
    assert!(legacy.get("all_apparatus").is_none());

    let first_response = fixture
        .get(
            &format!("{LIST}?all_apparatus=true&limit=2"),
            &fixture.master,
        )
        .await;
    assert_eq!(first_response.status(), StatusCode::OK);
    let first = json_body(first_response).await;
    assert_eq!(first["all_apparatus"], true);
    assert_eq!(first["apparatus_id"], "");
    assert_eq!(first["apparatus"], json!([]));
    assert_eq!(first["total"], 4);
    assert_eq!(first["materials"][0]["material_id"], "list-film");
    assert!(first.get("material_id").is_none());
    let cursor = first["next_cursor"].as_str().unwrap();
    let second = fixture
        .get(
            &format!(
                "{LIST}?all_apparatus=true&limit=2&cursor={}",
                urlencoding::encode(cursor)
            ),
            &fixture.master,
        )
        .await;
    assert_eq!(second.status(), StatusCode::OK);
    let second = json_body(second).await;
    let all_ids = ids(&first)
        .into_iter()
        .chain(ids(&second))
        .collect::<BTreeSet<_>>();
    assert_eq!(
        all_ids,
        BTreeSet::from([
            print.as_str(),
            lamination.as_str(),
            both.as_str(),
            no_apparatus.as_str()
        ])
    );
    assert!(second["next_cursor"].is_null());
    assert_compact(&first);

    let searched = fixture
        .get(
            &format!("{LIST}?all_apparatus=true&search=8902"),
            &fixture.master,
        )
        .await;
    assert_eq!(ids(&json_body(searched).await), vec![lamination.as_str()]);
    let other = fixture
        .get(&format!("{LIST}?all_apparatus=true"), &fixture.other)
        .await;
    assert_eq!(ids(&json_body(other).await), vec![other_material.as_str()]);
    let invalid = fixture
        .get(
            &format!("{LIST}?all_apparatus=true&apparatus={PRINT}"),
            &fixture.master,
        )
        .await;
    assert_eq!(invalid.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        fixture
            .get(&format!("{LIST}?all_apparatus=true"), "")
            .await
            .status(),
        StatusCode::UNAUTHORIZED
    );

    sqlx::query("UPDATE mini_order_products SET layers_json=$1 WHERE order_id=$2")
        .bind(json!([{"material_id":"list-foil"}]))
        .bind(&lamination)
        .execute(&fixture.pool)
        .await
        .unwrap();
    let changed = fixture
        .get(
            &format!(
                "{LIST}?all_apparatus=true&limit=2&if_version={}",
                first["version"].as_str().unwrap()
            ),
            &fixture.master,
        )
        .await;
    assert_eq!(changed.status(), StatusCode::OK);
    let changed = json_body(changed).await;
    assert_eq!(changed["total"], 3);
    assert_ne!(changed["version"], first["version"]);
    let removed = fixture
        .get(
            &format!("{LIST}?all_apparatus=true&search=8902"),
            &fixture.master,
        )
        .await;
    assert!(ids(&json_body(removed).await).is_empty());

    let preparation = fixture.state.preparation.as_ref().unwrap();
    preparation
        .assign_responsibility(MaterialResponsibilityAssign {
            principal_ref: MASTER.into(),
            material_id: "list-foil".into(),
        })
        .await
        .unwrap();
    sqlx::query("UPDATE mini_order_products SET layers_json=$1 WHERE order_id=$2")
        .bind(json!([{"material_id":"list-film"}, {"material_id":"list-foil"}]))
        .bind(&both)
        .execute(&fixture.pool)
        .await
        .unwrap();
    let combined = fixture
        .get(&format!("{LIST}?all_apparatus=true"), &fixture.master)
        .await;
    assert_eq!(combined.status(), StatusCode::OK);
    let combined = json_body(combined).await;
    assert_eq!(combined["materials"].as_array().unwrap().len(), 2);
    assert_eq!(combined["total"], 5);
    assert_eq!(
        ids(&combined).into_iter().collect::<BTreeSet<_>>(),
        BTreeSet::from([
            print.as_str(),
            lamination.as_str(),
            both.as_str(),
            other_material.as_str(),
            no_apparatus.as_str(),
        ])
    );

    preparation
        .unassign_responsibility(MaterialResponsibilityDelete {
            principal_ref: MASTER.into(),
            material_id: "list-film".into(),
        })
        .await
        .unwrap();
    let reassigned = fixture
        .get(&format!("{LIST}?all_apparatus=true"), &fixture.master)
        .await;
    assert_eq!(
        ids(&json_body(reassigned).await)
            .into_iter()
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([other_material.as_str(), lamination.as_str(), both.as_str()])
    );
    fixture.close().await;
}

#[tokio::test]
async fn preparation_orders_micron_counts_cover_all_pages_and_planned_layers() {
    let _serial = DATABASE_GATE.lock().await;
    let fixture = Fixture::create().await;
    let first = fixture.seed_order("8910", "list-film", false).await;
    let shared = fixture.seed_order("8911", "list-film", false).await;
    let last = fixture.seed_order("8912", "list-film", false).await;
    fixture.seed_order("8913", "list-foil", false).await;
    for (id, layers) in [
        (&first, json!([{"material_id":"list-film","micron":"12"},
                        {"material_id":"list-film","micron":"12"}])),
        (&shared, json!([{"material_id":"list-film","micron":"12"},
                         {"material_id":"list-film","micron":"12","planned_micron":14}])),
        (&last, json!([{"material_id":"list-film","micron":"10"}])),
    ] {
        sqlx::query("UPDATE mini_order_products SET layers_json=$1 WHERE order_id=$2")
            .bind(layers)
            .bind(id)
            .execute(&fixture.pool)
            .await
            .unwrap();
    }
    sqlx::query("UPDATE mini_orders SET calculation_json=$1 WHERE id=$2")
        .bind(json!({"layers":[{"material_id":"list-foil","micron":"40",
          "planned_alternative":{"material_id":"list-film","micron":14}}]}))
        .bind(&last)
        .execute(&fixture.pool)
        .await
        .unwrap();

    let base = format!("{LIST}?all_apparatus=true&material_id=list-film&limit=1");
    let response = fixture.get(&format!("{base}&micron=12"), &fixture.master).await;
    assert_eq!(response.status(), StatusCode::OK);
    let page = json_body(response).await;
    assert_eq!(page["micron"], 12);
    assert_eq!(page["micron_counts"], json!({"12":2,"14":2}));
    assert_eq!(page["total"], 2);
    let cursor = page["next_cursor"].as_str().unwrap();
    let next = json_body(fixture.get(
        &format!("{base}&micron=12&cursor={}", urlencoding::encode(cursor)),
        &fixture.master,
    ).await).await;
    assert_eq!(ids(&page).into_iter().chain(ids(&next)).collect::<BTreeSet<_>>(),
        BTreeSet::from([first.as_str(), shared.as_str()]));
    let searched = json_body(fixture.get(
        &format!("{base}&micron=14&search=8912"),
        &fixture.master,
    ).await).await;
    assert_eq!(ids(&searched), vec![last.as_str()]);
    assert_eq!(searched["micron_counts"], page["micron_counts"]);
    assert_eq!(searched["rows"][0]["cutting"], json!({
        "width_mm":700.0, "length_m":66000.0, "microns":[14]
    }));
    assert_eq!(fixture.get(
        &format!("{base}&micron=14&cursor={}", urlencoding::encode(cursor)),
        &fixture.master,
    ).await.status(), StatusCode::CONFLICT);
    fixture.close().await;
}

#[tokio::test]
async fn preparation_orders_compact_pages_preserve_scope_position_and_cached_pagination() {
    let _serial = DATABASE_GATE.lock().await;
    let fixture = Fixture::create().await;
    let unrelated = fixture.seed_order("8101", "list-foil", false).await;
    let own = fixture.seed_order("8102", "list-film", false).await;
    let last = fixture.seed_order("8103", "list-film", false).await;
    fixture
        .state
        .production_maps
        .set_apparatus_sequence(PRINT, vec![unrelated.clone(), own.clone(), last.clone()])
        .await
        .unwrap();

    let first = fixture.page("limit=1").await;
    assert_eq!(first["projection"], "preparation_order_list_v1");
    assert_eq!(first["total"], 2);
    assert_eq!(ids(&first), vec![own.as_str()]);
    assert_eq!(first["rows"][0]["position"], 2);
    assert_eq!(first["rows"][0]["title"], "Master label 8102");
    assert_eq!(first["rows"][0]["order_number"], "8102");
    assert_eq!(first["rows"][0]["customer_name"], "Customer 8102");
    assert_eq!(first["rows"][0]["image_id"], "image-8102");
    assert_compact(&first);
    let cursor = first["next_cursor"].as_str().expect("second compact page");
    let second_path = format!(
        "{LIST}?apparatus={PRINT}&limit=1&cursor={}",
        urlencoding::encode(cursor)
    );

    // A cached page must not rebuild production maps just to advance its
    // cursor. Hold the table unavailable while requesting the next row.
    let mut blocked = fixture.pool.begin().await.unwrap();
    sqlx::query("LOCK TABLE mini_production_maps IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *blocked)
        .await
        .unwrap();
    let second = tokio::time::timeout(
        Duration::from_secs(1),
        fixture.get(&second_path, &fixture.master),
    )
    .await
    .expect("cached pagination must not reread production maps");
    assert_eq!(second.status(), StatusCode::OK);
    let second = json_body(second).await;
    blocked.rollback().await.unwrap();
    assert_eq!(ids(&second), vec![last.as_str()]);
    assert_eq!(second["rows"][0]["position"], 3);
    assert_eq!(second["version"], first["version"]);
    assert!(second["next_cursor"].is_null());
    assert_compact(&second);

    let searched = fixture.page("search=8103").await;
    assert_eq!(ids(&searched), vec![last.as_str()]);
    assert_eq!(
        searched["rows"][0]["position"], 3,
        "search must retain the full apparatus queue rank"
    );
    assert_eq!(
        fixture.get(&second_path, &fixture.other).await.status(),
        StatusCode::CONFLICT,
        "another master's scope cannot reuse the cursor"
    );

    fixture
        .state
        .production_maps
        .request_order_freeze(
            &last,
            QueueActionActor {
                role: "admin".into(),
                ref_: "admin".into(),
                display_name: "Admin".into(),
            },
        )
        .await
        .unwrap();
    let frozen = fixture.page("limit=30").await;
    assert!(
        ids(&frozen).contains(&last.as_str()),
        "frozen orders stay visible without status colors"
    );
    let canonical = fixture
        .state
        .production_maps
        .live_snapshot_shared()
        .await
        .unwrap();
    let canonical_ids =
        crate::http::handlers::admin::production_maps::order_page::ordered_ids(&canonical, PRINT);
    for row in frozen["rows"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        assert_eq!(
            row["position"].as_u64().unwrap() as usize,
            canonical_ids
                .iter()
                .position(|candidate| candidate == id)
                .unwrap()
                + 1,
            "frozen display rows must preserve the canonical full queue rank"
        );
    }
    assert_compact(&frozen);
    // A cursor belongs to display content, rather than every unrelated global
    // revision. Freezing the final row may leave its labels/positions intact.
    let same_query = fixture.page("limit=1").await;
    assert_eq!(
        fixture.get(&second_path, &fixture.master).await.status(),
        if same_query["version"] == first["version"] {
            StatusCode::OK
        } else {
            StatusCode::CONFLICT
        }
    );
    fixture
        .state
        .production_maps
        .set_apparatus_sequence(PRINT, vec![own.clone(), unrelated.clone(), last.clone()])
        .await
        .unwrap();
    assert_eq!(
        fixture.get(&second_path, &fixture.master).await.status(),
        StatusCode::CONFLICT,
        "a changed canonical queue position must invalidate the old content cursor"
    );

    let admin = session(&fixture.state, PrincipalRole::Admin).await;
    for (token, status) in [
        ("", StatusCode::UNAUTHORIZED),
        (admin.as_str(), StatusCode::FORBIDDEN),
    ] {
        assert_eq!(fixture.get(LIST, token).await.status(), status);
    }
    assert_eq!(
        fixture
            .get(&format!("{LIST}?limit=0"), &fixture.master)
            .await
            .status(),
        StatusCode::BAD_REQUEST
    );
    fixture.close().await;
}

#[tokio::test]
async fn preparation_orders_conditional_cache_rechecks_independent_label_and_material_changes() {
    let _serial = DATABASE_GATE.lock().await;
    let fixture = Fixture::create().await;
    let own = fixture.seed_order("8301", "list-film", false).await;
    fixture
        .state
        .production_maps
        .set_apparatus_sequence(PRINT, vec![own.clone()])
        .await
        .unwrap();
    sqlx::query("UPDATE mini_production_maps SET map_json=jsonb_set(map_json,'{customer_name}','\"\"') WHERE id=$1")
        .bind(&own).execute(&fixture.pool).await.unwrap();
    sqlx::query("INSERT INTO mini_quick_order_templates(id,owner_key,code,name,product_name,payload_json,quick_key)
        VALUES('master-customer-template','master-label-test','8301','Master label','Master label',$1,'customer-test')")
        .bind(json!({"source_map_id":own,"customer":"Original customer"})).execute(&fixture.pool).await.unwrap();
    let first = fixture.page("limit=30").await;
    assert_eq!(first["rows"][0]["customer_name"], "Original customer");
    let conditional = format!(
        "{LIST}?apparatus={PRINT}&limit=30&if_version={}",
        first["version"].as_str().unwrap()
    );
    // Catalog construction touches run sessions; metadata validation does not.
    // Hold that table unavailable to prove a first-page304 reuses compact rows.
    let mut blocked = fixture.pool.begin().await.unwrap();
    sqlx::query("LOCK TABLE mini_order_run_sessions IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *blocked)
        .await
        .unwrap();
    let cached = tokio::time::timeout(
        Duration::from_secs(2),
        fixture.get(&conditional, &fixture.master),
    )
    .await
    .expect("conditional first page must not rebuild production authority");
    assert_eq!(cached.status(), StatusCode::NOT_MODIFIED);
    assert_eq!(
        cached.headers()["x-preparation-version"],
        first["version"].as_str().unwrap()
    );
    blocked.rollback().await.unwrap();
    let revision = fixture.state.production_maps.snapshot_revision();
    sqlx::query("UPDATE mini_quick_order_templates SET payload_json=jsonb_set(payload_json,'{customer}','\"Renamed customer\"') WHERE id='master-customer-template'")
        .execute(&fixture.pool).await.unwrap();
    let renamed = fixture.get(&conditional, &fixture.master).await;
    assert_eq!(renamed.status(), StatusCode::OK);
    let renamed = json_body(renamed).await;
    assert_eq!(renamed["rows"][0]["customer_name"], "Renamed customer");
    assert_ne!(renamed["version"], first["version"]);
    assert_eq!(fixture.state.production_maps.snapshot_revision(), revision);
    sqlx::query("UPDATE mini_order_products SET layers_json=$1 WHERE order_id=$2")
        .bind(json!([{"material_id":"list-foil"}]))
        .bind(&own)
        .execute(&fixture.pool)
        .await
        .unwrap();
    let withdrawn = fixture.page("limit=30").await;
    assert!(
        ids(&withdrawn).is_empty(),
        "independent product material edits must retire cached membership"
    );
    let other = fixture.get(&conditional, &fixture.other).await;
    assert_eq!(
        other.status(),
        StatusCode::OK,
        "another account cannot reuse304"
    );
    fixture.close().await;
}

#[tokio::test]
async fn preparation_orders_live_updates_keep_one_socket_for_checkpoints_deltas_and_reassignment() {
    let _serial = DATABASE_GATE.lock().await;
    assert_preparation_orders_live(false, false).await;
    assert_preparation_orders_live(true, false).await;
    assert_preparation_orders_live(true, true).await;
}

async fn connect_preparation_live(
    address: std::net::SocketAddr,
    path: &str,
    token: &str,
) -> tokio::net::TcpStream {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut stream = tokio::net::TcpStream::connect(address).await.unwrap();
    stream.write_all(format!("GET {path} HTTP/1.1\r\nHost: {address}\r\nAuthorization: Bearer {}\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n", token).as_bytes()).await.unwrap();
    let mut headers = Vec::new();
    tokio::time::timeout(Duration::from_secs(5), async {
        while !headers.ends_with(b"\r\n\r\n") {
            headers.push(stream.read_u8().await.unwrap());
            assert!(headers.len() < 8192);
        }
    })
    .await
    .unwrap();
    assert!(
        String::from_utf8(headers)
            .unwrap()
            .starts_with("HTTP/1.1 101 ")
    );
    stream
}

async fn preparation_live_frame(stream: &mut tokio::net::TcpStream) -> Value {
    use tokio::io::AsyncReadExt;
    tokio::time::timeout(Duration::from_secs(5), async {
        let first = stream.read_u8().await.unwrap();
        let second = stream.read_u8().await.unwrap();
        assert_eq!(first & 15, 1, "expected uncompressed server text");
        assert_eq!(first & 0x40, 0);
        assert_eq!(second & 0x80, 0);
        let size = match second & 127 {
            126 => stream.read_u16().await.unwrap() as usize,
            127 => stream.read_u64().await.unwrap() as usize,
            size => size as usize,
        };
        assert!(size < 128 * 1024);
        let mut bytes = vec![0; size];
        stream.read_exact(&mut bytes).await.unwrap();
        serde_json::from_slice(&bytes).unwrap()
    })
    .await
    .expect("preparation live frame")
}

async fn assert_preparation_orders_live(all_apparatus: bool, fields: bool) {
    let fixture = Fixture::create().await;
    let own = fixture.seed_order("8401", "list-film", false).await;
    fixture
        .state
        .production_maps
        .set_apparatus_sequence(PRINT, vec![own.clone()])
        .await
        .unwrap();
    let scope_query = if fields {
        "all_apparatus=true&phase=free&field_delta=true".to_string()
    } else if all_apparatus {
        "all_apparatus=true".to_string()
    } else {
        format!("apparatus={PRINT}")
    };
    let first = json_body(
        fixture
            .get(&format!("{LIST}?{scope_query}&limit=30"), &fixture.master)
            .await,
    )
    .await;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let router = build_router(fixture.state.clone());
    let server = tokio::spawn(async move {
        axum::serve(listener, router).await.unwrap();
    });
    let path = format!(
        "{LIST}/live?{scope_query}&limit=30&length=30&epoch={}&rev={}&scope={}&version={}",
        first["epoch"].as_str().unwrap(),
        first["rev"],
        first["scope"].as_str().unwrap(),
        first["version"].as_str().unwrap()
    );
    let mut stream = connect_preparation_live(address, &path, &fixture.master).await;
    let ready = preparation_live_frame(&mut stream).await;
    assert_eq!(ready["type"], "ready");
    if all_apparatus {
        assert_eq!(ready["all_apparatus"], true);
    }
    fixture.state.production_maps.notify_live();
    let checkpoint = preparation_live_frame(&mut stream).await;
    assert_eq!(checkpoint["type"], "checkpoint");
    assert_eq!(checkpoint["version"], first["version"]);
    sqlx::query("UPDATE mini_production_maps SET map_json=jsonb_set(map_json,'{title}','\"Renamed live order\"') WHERE id=$1")
        .bind(&own).execute(&fixture.pool).await.unwrap();
    fixture.state.production_maps.notify_live();
    let delta = preparation_live_frame(&mut stream).await;
    assert_eq!(delta["type"], "list_delta");
    assert_eq!(delta["base_version"], first["version"]);
    if fields {
        assert_eq!(delta["same_order"], true);
        assert!(delta.get("order_ids").is_none());
        assert_eq!(delta["upserts"], json!([]));
        assert_eq!(delta["patches"], json!([{"id":own,"ops":[
            {"op":"set","path":["title"],"value":"Renamed live order"}
        ]}]));
    } else {
        assert_eq!(delta["order_ids"], json!([own]));
        assert_eq!(delta["upserts"][0]["title"], "Renamed live order");
    }
    fixture
        .state
        .preparation
        .as_ref()
        .unwrap()
        .unassign_responsibility(MaterialResponsibilityDelete {
            principal_ref: MASTER.into(),
            material_id: "list-film".into(),
        })
        .await
        .unwrap();
    fixture.state.production_maps.notify_live();
    let reassigned = preparation_live_frame(&mut stream).await;
    assert_eq!(reassigned["type"], "list_snapshot");
    if all_apparatus {
        assert_eq!(reassigned["all_apparatus"], true);
    }
    assert_eq!(reassigned["rows"], json!([]));
    assert_ne!(reassigned["scope"], first["scope"]);
    drop(stream);
    server.abort();
    fixture.close().await;
}

#[tokio::test]
async fn preparation_order_detail_returns_only_assigned_planned_material_layers() {
    let _serial = DATABASE_GATE.lock().await;
    let mut fixture = Fixture::create().await;
    fixture.state.production_orders = Arc::new(
        crate::db::postgres_mini_order::PostgresMiniOrderSink::new(fixture.pool.clone()),
    );
    let order = fixture.seed_order("8402", "list-film", false).await;
    let layers = json!([
        {"material_id":"list-film","material":"List film","micron":"12"},
        {"material_id":"list-foil","material":"List foil","micron":"18"},
        {"material_id":"list-foil","material":"List foil","micron":"20",
         "alternatives":[{"material_id":"list-film","material":"List film","micron":14}],
         "planned_alternative":{"material_id":"list-film","material":"List film","micron":14}},
        {"material":"List film","micron":""}
    ]);
    sqlx::query("UPDATE mini_order_products SET layers_json = $2 WHERE order_id = $1")
        .bind(&order)
        .bind(&layers)
        .execute(&fixture.pool)
        .await
        .unwrap();

    let path = format!("{LIST}/{order}");
    let response = fixture.get(&path, &fixture.master).await;
    let status = response.status();
    let detail = json_body(response).await;
    assert_eq!(status, StatusCode::OK, "{detail}");
    let free_layer = |name: &str, micron: Option<u32>| json!({
        "material_name":name, "micron":micron, "status":"free",
        "queued_m":0.0, "ready_m":0.0, "remaining_m":66000.0
    });
    assert_eq!(
        detail["preparation_material_layers"],
        json!([
            free_layer("List film", Some(12)),
            free_layer("List film", Some(14)),
            free_layer("List film", None)
        ])
    );
    let detail = json_body(fixture.get(&path, &fixture.other).await).await;
    assert_eq!(
        detail["preparation_material_layers"],
        json!([free_layer("List foil", Some(18))])
    );

    sqlx::query("UPDATE mini_orders SET calculation_json = $2 WHERE id = $1")
        .bind(&order)
        .bind(json!({"layers":[{"material_id":"list-film","material":"List film",
            "micron":"12","planned_micron":16}]}))
        .execute(&fixture.pool)
        .await
        .unwrap();
    let detail = json_body(fixture.get(&path, &fixture.master).await).await;
    assert_eq!(
        detail["preparation_material_layers"],
        json!([free_layer("List film", Some(16))])
    );

    let legacy = fixture.seed_order("8403", "list-film", false).await;
    sqlx::query("DELETE FROM mini_order_products WHERE order_id = $1")
        .bind(&legacy)
        .execute(&fixture.pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO mini_quick_order_templates
         (id, owner_key, code, name, product_name, payload_json, quick_key)
         VALUES ('preparation-legacy-layer-template', 'master', '8403',
                 'Legacy layers', 'Master label 8403', $1, 'preparation-legacy-layers')",
    )
        .bind(json!({"source_map_id":legacy,"first_layer_material":"List film",
            "first_layer_micron":"25"}))
        .execute(&fixture.pool)
        .await
        .unwrap();
    let detail = json_body(fixture.get(&format!("{LIST}/{legacy}"), &fixture.master).await).await;
    assert_eq!(
        detail["preparation_material_layers"],
        json!([free_layer("List film", Some(25))])
    );
    fixture.close().await;
}

#[tokio::test]
async fn preparation_orders_detail_and_reassignment_recheck_current_master_scope() {
    let _serial = DATABASE_GATE.lock().await;
    let mut fixture = Fixture::create().await;
    fixture.state.production_orders = Arc::new(
        crate::db::postgres_mini_order::PostgresMiniOrderSink::new(fixture.pool.clone()),
    );
    let own = fixture.seed_order("8201", "list-film", true).await;
    let unrelated = fixture.seed_order("8202", "list-foil", false).await;
    let own_second = fixture.seed_order("8203", "list-film", false).await;
    fixture
        .state
        .production_maps
        .set_apparatus_sequence(PRINT, vec![own.clone(), unrelated.clone(), own_second])
        .await
        .unwrap();
    let first = fixture.page("limit=1").await;
    let stale_cursor = first["next_cursor"].as_str().unwrap().to_string();

    sqlx::query("UPDATE mini_production_maps SET created_at = to_timestamp(1793083020) WHERE id = $1")
        .bind(&own)
        .execute(&fixture.pool)
        .await
        .unwrap();
    let detail_path = format!("{LIST}/{own}");
    let response = fixture.get(&detail_path, &fixture.master).await;
    let status = response.status();
    let detail = json_body(response).await;
    assert_eq!(status, StatusCode::OK, "{detail}");
    assert_eq!(detail["projection"], "order_detail_v1");
    assert_eq!(detail["maps"].as_array().unwrap().len(), 1);
    assert_eq!(detail["maps"][0]["map"]["id"], own);
    assert_eq!(detail["maps"][0]["created_at_unix"], 1_793_083_020_i64);
    assert!(detail["maps"][0].get("created_by").is_none());
    assert_eq!(detail["maps"][0]["map"]["order_kg"], 120.0);
    let apparatus_ids = detail["maps"][0]["map"]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|node| node["apparatus_id"].as_str())
        .collect::<BTreeSet<_>>();
    assert!(apparatus_ids.contains(PRINT));
    assert!(
        apparatus_ids.contains(LAMINATION),
        "one order's full cross-machine map survives detail loading"
    );
    assert!(
        detail["maps"][0]["program"]["operations"]
            .as_array()
            .is_some_and(|ops| !ops.is_empty())
    );
    assert!(
        detail["queue_action_controls"]
            .as_object()
            .unwrap()
            .is_empty(),
        "master summary detail must not construct hidden worker action authority"
    );
    assert!(detail["queue_states"].as_object().unwrap().is_empty());
    assert_eq!(
        fixture
            .get(&format!("{LIST}/{unrelated}"), &fixture.master)
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        fixture.get(&detail_path, &fixture.other).await.status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        fixture.get(&detail_path, "").await.status(),
        StatusCode::UNAUTHORIZED
    );

    let revision = fixture.state.production_maps.snapshot_revision();
    let preparation = fixture.state.preparation.as_ref().unwrap();
    preparation
        .unassign_responsibility(MaterialResponsibilityDelete {
            principal_ref: MASTER.into(),
            material_id: "list-film".into(),
        })
        .await
        .unwrap();
    preparation
        .assign_responsibility(MaterialResponsibilityAssign {
            principal_ref: MASTER.into(),
            material_id: "list-foil".into(),
        })
        .await
        .unwrap();
    assert_eq!(
        fixture.state.production_maps.snapshot_revision(),
        revision,
        "responsibility changes have independent authority from queue revisions"
    );
    let changed = fixture.page("limit=1").await;
    assert_ne!(changed["scope"], first["scope"]);
    assert_eq!(ids(&changed), vec![unrelated.as_str()]);
    assert_eq!(changed["rows"][0]["position"], 2);
    let stale_path = format!(
        "{LIST}?apparatus={PRINT}&limit=1&cursor={}",
        urlencoding::encode(&stale_cursor)
    );
    assert_eq!(
        fixture.get(&stale_path, &fixture.master).await.status(),
        StatusCode::CONFLICT
    );
    assert_eq!(
        fixture.get(&detail_path, &fixture.master).await.status(),
        StatusCode::NOT_FOUND,
        "previously loaded order details must not survive responsibility withdrawal"
    );
    assert_eq!(
        fixture
            .get(&format!("{LIST}/{unrelated}"), &fixture.master)
            .await
            .status(),
        StatusCode::OK
    );

    preparation
        .unassign_responsibility(MaterialResponsibilityDelete {
            principal_ref: MASTER.into(),
            material_id: "list-foil".into(),
        })
        .await
        .unwrap();
    let empty = fixture.page("limit=30").await;
    assert_eq!(empty["total"], 0);
    assert!(ids(&empty).is_empty());
    assert_eq!(
        fixture
            .get(&format!("{LIST}/{unrelated}"), &fixture.master)
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
    fixture.close().await;
}

#[tokio::test]
async fn mark_cut_denies_non_masters_and_empty_selections() {
    let state = test_state();
    let app = build_router(state.clone());
    for role in [PrincipalRole::Admin, PrincipalRole::TayyorlovIshchisi, PrincipalRole::TayyorlovMasteri] {
        let token = session_for(&state, role, "master").await;
        for action in ["mark-cut", "unmark-cut"] {
            let response = app.clone().oneshot(request_with_body("POST", &format!("{LIST}/{action}"),
                &token, r#"{"orders":{},"request_id":"empty-selection"}"#)).await.unwrap();
            assert_eq!(response.status(), if role == PrincipalRole::TayyorlovMasteri {
                StatusCode::BAD_REQUEST
            } else { StatusCode::FORBIDDEN });
        }
    }
}

#[tokio::test]
async fn mark_cut_is_atomic_scoped_replayable_and_preserves_other_materials() {
    let _serial = DATABASE_GATE.lock().await;
    let f = Fixture::create().await;
    let first = f.seed_order("9901", "list-film", false).await;
    let second = f.seed_order("9902", "list-film", false).await;
    let other = f.seed_order("9903", "list-foil", false).await;
    sqlx::query("UPDATE mini_order_products SET layers_json=layers_json || $2::jsonb WHERE order_id=$1")
        .bind(&first).bind(json!([{"material_id":"list-foil","micron":"22"}])).execute(&f.pool).await.unwrap();
    let list = format!("{LIST}?all_apparatus=true&phase=free");
    let read = |token| f.get(&list, token);
    let page = json_body(read(&f.master).await).await;
    let keys: std::collections::BTreeMap<_,_> = page["rows"].as_array().unwrap().iter()
        .map(|r| (r["id"].as_str().unwrap(), r["cut_key"].as_str().unwrap())).collect();
    assert_eq!(keys.len(), 2);
    let post = |value: Value| build_router(f.state.clone()).oneshot(request_with_body(
        "POST", &format!("{LIST}/mark-cut"), &f.master, &value.to_string()));
    let bad = json!({"request_id":"wrong-scope","orders":{(first.clone()):keys[first.as_str()],(other.clone()):keys[second.as_str()]}});
    assert_eq!(post(bad).await.unwrap().status(), StatusCode::FORBIDDEN);
    assert_eq!(json_body(read(&f.master).await).await["total"], 2);
    let body = json!({"request_id":"confirm-9901","orders":keys});
    for _ in 0..2 {
        let response = post(body.clone()).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(json_body(response).await["confirmed_order_ids"], json!([first,second]));
    }
    assert_eq!(json_body(read(&f.master).await).await["total"], 0);
    assert_eq!(json_body(read(&f.other).await).await["total"], 2);
    assert_eq!(f.get(&format!("{LIST}/{first}"), &f.master).await.status(), StatusCode::NOT_FOUND);
    assert_eq!(f.get(&format!("{LIST}/{first}"), &f.other).await.status(), StatusCode::OK);
    assert_eq!(json_body(f.get(&format!("{LIST}?all_apparatus=true&material_id=list-film"), &f.master).await).await["total"], 0);
    for table in ["mini_preparation_cutting_jobs","mini_preparation_operations","mini_gscale_receipts"] {
        assert_eq!(sqlx::query_scalar::<_,i64>(&format!("SELECT count(*) FROM {table}")).fetch_one(&f.pool).await.unwrap(),0);
    }
    f.state.preparation.as_ref().unwrap().assign_responsibility(MaterialResponsibilityAssign {
        principal_ref: OTHER_MASTER.into(), material_id: "list-film".into(),
    }).await.unwrap();
    assert_eq!(json_body(read(&f.other).await).await["total"], 2);
    sqlx::query("UPDATE mini_production_maps SET map_json=jsonb_set(map_json,'{base_length}','77000') WHERE id=$1")
        .bind(&second).execute(&f.pool).await.unwrap();
    assert_eq!(json_body(read(&f.master).await).await["total"], 1);
    let stale = json!({"request_id":"outdated-9902","orders":{(second.clone()):keys[second.as_str()]}});
    assert_eq!(post(stale).await.unwrap().status(), StatusCode::CONFLICT);

    // A single tab confirms only that material, even for a master responsible for both.
    f.state.preparation.as_ref().unwrap().assign_responsibility(MaterialResponsibilityAssign {
        principal_ref: MASTER.into(), material_id: "list-foil".into(),
    }).await.unwrap();
    sqlx::query("UPDATE mini_order_products SET layers_json=layers_json || $2::jsonb WHERE order_id=$1")
        .bind(&second).bind(json!([{"material_id":"list-foil","micron":"22"}])).execute(&f.pool).await.unwrap();
    let film = json_body(f.get(&format!("{list}&material_id=list-film"), &f.master).await).await;
    let single = json!({"request_id":"only-film","material_id":"list-film",
        "orders":{(second.clone()):film["rows"][0]["cut_key"]}});
    assert_eq!(post(single).await.unwrap().status(), StatusCode::OK);
    let remaining = json_body(read(&f.master).await).await;
    let row = remaining["rows"].as_array().unwrap().iter().find(|r| r["id"] == second).unwrap();
    assert_eq!(row["material_layers"].as_array().unwrap().len(), 1);
    assert_eq!(row["material_layers"][0]["micron"], 22);
    assert_eq!(json_body(f.get(&format!("{list}&material_id=list-film"), &f.master).await).await["total"], 0);
    f.close().await;
}

#[tokio::test]
async fn preparation_search_finds_assigned_document_numbers_and_refreshes_after_edits() {
    let _serial = DATABASE_GATE.lock().await;
    let mut f = Fixture::create().await;
    f.state.production_orders = Arc::new(
        crate::db::postgres_mini_order::PostgresMiniOrderSink::new(f.pool.clone()),
    );
    let own = f.seed_order("0276", "list-film", false).await;
    let other = f.seed_order("0277", "list-foil", false).await;
    for id in [&own, &other] {
        sqlx::query(
            "INSERT INTO mini_order_document_numbers(order_id,number,updated_by_role,updated_by_ref)
             VALUES ($1,'12334','admin','admin')",
        ).bind(id).execute(&f.pool).await.unwrap();
    }
    for phase in ["&phase=free", ""] {
        let path = format!("{LIST}?all_apparatus=true{phase}&search=12334");
        let page = json_body(f.get(&path, &f.master).await).await;
        assert_eq!(ids(&page), vec![own.as_str()]);
        assert_eq!(page["rows"][0]["document_order_number"], "12334");
        assert_eq!(ids(&json_body(f.get(&path, &f.other).await).await), vec![other.as_str()]);
    }
    sqlx::query("UPDATE mini_order_document_numbers SET number='AB-0042' WHERE order_id=$1")
        .bind(&own).execute(&f.pool).await.unwrap();
    for phase in ["&phase=free", ""] {
        let path = format!("{LIST}?all_apparatus=true{phase}&search=");
        let old = json_body(f.get(&format!("{path}12334"), &f.master).await).await;
        assert_eq!(old["total"], 0);
        let new = json_body(f.get(&format!("{path}ab-004"), &f.master).await).await;
        assert_eq!(ids(&new), vec![own.as_str()]);
    }
    f.close().await;
}

#[tokio::test]
async fn preparation_orders_incremental_refresh_is_scoped_and_handles_removal() {
    let _serial = DATABASE_GATE.lock().await;
    let f = Fixture::create().await;
    let a = f.seed_order("9911", "list-film", false).await;
    let b = f.seed_order("9912", "list-film", false).await;
    let store = f.state.preparation.as_ref().unwrap();
    let list = format!("{LIST}?all_apparatus=true&phase=free");
    let read = || f.get(&list, &f.master);
    let first = json_body(read().await).await;
    assert_eq!(first["total"], 2);
    let initial = store.list_calculations.load(std::sync::atomic::Ordering::Relaxed);
    assert_eq!(initial, 2);
    f.state.production_maps.notify_live();
    assert_eq!(json_body(read().await).await["version"], first["version"]);
    assert_eq!(store.list_calculations.load(std::sync::atomic::Ordering::Relaxed), initial);
    let filtered = json_body(f.get(&format!("{list}&search=9912"), &f.master).await).await;
    assert_eq!(ids(&filtered), vec![b.as_str()]);
    let active = json_body(f.get(&list.replace("free","active"), &f.master).await).await;
    assert_eq!(active["total"], 0);
    assert_eq!(store.list_calculations.load(std::sync::atomic::Ordering::Relaxed), initial);
    let mut tx = f.pool.begin().await.unwrap();
    sqlx::query("UPDATE mini_production_maps SET map_json=jsonb_set(map_json,'{title}','\"Late commit\"') WHERE id=$1")
        .bind(&a).execute(&mut *tx).await.unwrap();
    sqlx::query("UPDATE mini_order_products SET layers_json=$2 WHERE order_id=$1")
        .bind(&b).bind(json!([{"material_id":"list-film","micron":45}]))
        .execute(&f.pool).await.unwrap();
    let changed = json_body(read().await).await;
    assert_eq!(changed["rows"].as_array().unwrap().iter().find(|r| r["id"] == b).unwrap()["material_layers"][0]["micron"],45);
    assert_eq!(store.list_calculations.load(std::sync::atomic::Ordering::Relaxed), initial+1);
    tx.commit().await.unwrap();
    let late = json_body(read().await).await;
    assert_eq!(late["rows"].as_array().unwrap().iter().find(|r| r["id"] == a).unwrap()["title"],"Late commit");
    assert_eq!(store.list_calculations.load(std::sync::atomic::Ordering::Relaxed), initial+2);
    sqlx::query("UPDATE mini_order_products SET layers_json=$2 WHERE order_id=$1")
        .bind(&b).bind(json!([{"material_id":"list-foil","micron":45}]))
        .execute(&f.pool).await.unwrap();
    assert_eq!(ids(&json_body(read().await).await),vec![a.as_str()]);
    assert_eq!(ids(&json_body(f.get(&list,&f.other).await).await),vec![b.as_str()]);
    f.close().await;
}

#[tokio::test]
async fn preparation_orders_restore_only_own_marked_material_and_keep_history() {
    let _serial = DATABASE_GATE.lock().await;
    let f = Fixture::create().await;
    let a = f.seed_order("9921", "list-film", false).await;
    let b = f.seed_order("9922", "list-film", false).await;
    let store = f.state.preparation.as_ref().unwrap();
    store.assign_responsibility(MaterialResponsibilityAssign {
        principal_ref: MASTER.into(), material_id: "list-foil".into(),
    }).await.unwrap();
    sqlx::query("UPDATE mini_order_products SET layers_json=layers_json || $2::jsonb WHERE order_id=$1")
        .bind(&a).bind(json!([{"material_id":"list-foil","micron":"22"}]))
        .execute(&f.pool).await.unwrap();
    let page = |phase: &str, material: &str| format!("{LIST}?all_apparatus=true&phase={phase}{material}");
    let film = "&material_id=list-film";
    let foil = "&material_id=list-foil";
    let keys = |list: &Value| list["rows"].as_array().unwrap().iter()
        .map(|r| (r["id"].as_str().unwrap().to_owned(), r["cut_key"].clone()))
        .collect::<serde_json::Map<_,_>>();
    let post = |action: &str, token: &str, value: Value| build_router(f.state.clone())
        .oneshot(request_with_body("POST", &format!("{LIST}/{action}"), token, &value.to_string()));
    let before = json_body(f.get(&page("free",""), &f.master).await).await;
    let mark = json!({"request_id":"confirm-two","orders":keys(&before)});
    assert_eq!(post("mark-cut",&f.master,mark.clone()).await.unwrap().status(), StatusCode::OK);
    assert_eq!(json_body(f.get(&page("ready",""),&f.master).await).await["total"],0);
    assert_eq!(json_body(f.get(&page("marked",""),&f.other).await).await["total"],0);
    let marked = json_body(f.get(&page("marked",film),&f.master).await).await;
    assert_eq!(marked["total"],2);
    let undo = json!({"request_id":"undo-films","material_id":"list-film","orders":keys(&marked)});
    let mut invalid = undo.clone();
    invalid["orders"][&b] = json!("a".repeat(64));
    assert_eq!(post("unmark-cut",&f.master,invalid).await.unwrap().status(),StatusCode::CONFLICT);
    assert_eq!(json_body(f.get(&page("marked",film),&f.master).await).await["total"],2);
    let marked_foil = json_body(f.get(&page("marked",foil),&f.master).await).await;
    let foreign = json!({"request_id":"other-undo","material_id":"list-foil","orders":keys(&marked_foil)});
    assert_eq!(post("unmark-cut",&f.other,foreign).await.unwrap().status(),StatusCode::FORBIDDEN);
    for _ in 0..2 {
        assert_eq!(post("unmark-cut",&f.master,undo.clone()).await.unwrap().status(),StatusCode::OK);
    }
    assert_eq!(json_body(f.get(&page("marked",film),&f.master).await).await["total"],0);
    assert_eq!(ids(&json_body(f.get(&page("marked",""),&f.master).await).await),vec![a.as_str()]);
    assert_eq!(json_body(f.get(&page("free",foil),&f.master).await).await["total"],0);
    let restored = json_body(f.get(&page("free",film),&f.master).await).await;
    assert_eq!(restored["total"],2);
    assert_ne!(keys(&restored)[&b],keys(&before)[&b]);
    assert_eq!(post("mark-cut",&f.master,mark).await.unwrap().status(), StatusCode::CONFLICT);
    let again = json!({"request_id":"new-mark","material_id":"list-film","orders":keys(&restored)});
    assert_eq!(post("mark-cut",&f.master,again).await.unwrap().status(),StatusCode::OK);
    let mut stale = undo;
    stale["request_id"] = json!("stale-undo");
    assert_eq!(post("unmark-cut",&f.master,stale).await.unwrap().status(),StatusCode::CONFLICT);
    assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM mini_preparation_cut_acknowledgements
        WHERE confirmed_by=$1 AND reversed_by=$1 AND reversed_at IS NOT NULL AND material_id='list-film'")
        .bind(MASTER).fetch_one(&f.pool).await.unwrap(),2);
    let all = json_body(f.get(&page("marked",""),&f.master).await).await;
    assert_eq!(post("unmark-cut",&f.master,json!({"request_id":"undo-all","orders":keys(&all)}))
        .await.unwrap().status(),StatusCode::OK);
    assert_eq!(json_body(f.get(&page("free",foil),&f.master).await).await["total"],1);
    assert_eq!(json_body(f.get(&page("marked",""),&f.master).await).await["total"],0);
    f.close().await;
}

#[tokio::test]
async fn preparation_opening_live_ticket_and_committed_limit_wakeup() {
    let _serial = DATABASE_GATE.lock().await;
    let fixture = Fixture::create().await;
    let path = "/v1/mobile/preparation/opening-wip/live";
    let app = build_router(fixture.state.clone());
    let worker = session_for(&fixture.state, PrincipalRole::TayyorlovIshchisi, "opening-worker").await;
    for (token, status) in [(&fixture.master, StatusCode::OK), (&worker, StatusCode::FORBIDDEN)] {
        let response = app.clone().oneshot(request_with_body(
            "POST", "/v1/mobile/auth/live-ticket", token, &json!({"path":path}).to_string(),
        )).await.unwrap();
        assert_eq!(response.status(), status);
    }
    let order = fixture.seed_order("8493", "list-film", false).await;
    sqlx::query("UPDATE mini_order_products SET layers_json=$2 WHERE order_id=$1")
        .bind(order).bind(json!([{"material_id":"list-film","micron":50}]))
        .execute(&fixture.pool).await.unwrap();
    let rest = fixture.get("/v1/mobile/preparation/opening-wip", &fixture.master).await;
    assert_eq!(rest.status(),StatusCode::OK);
    let first = json_body(rest).await;
    assert_eq!(first["type"],"snapshot");
    let hub = &fixture.state.warehouse_events;
    let mut events = hub.subscribe_workers();
    let feed = crate::db::postgres_inventory_live::start_listener(fixture.pool.clone(),hub.clone()).unwrap();
    let wait = Duration::from_secs(5);
    tokio::time::timeout(wait,events.recv()).await.unwrap().unwrap();
    let topics = ["preparation_opening".to_owned()];
    let initial = hub.worker_version(&topics);
    sqlx::query("INSERT INTO mini_preparation_apparatus_settings(owner_ref,settings_json) VALUES ($1,$2)")
        .bind(MASTER).bind(json!({"roll_limits":[{"micron":50,"max_metres":4321}]}))
        .execute(&fixture.pool).await.unwrap();
    tokio::time::timeout(wait,async {
        while hub.worker_version(&topics)==initial { events.recv().await.unwrap(); }
    }).await.unwrap();
    let resume = format!("/v1/mobile/preparation/opening-wip?cursor={}",first["cursor"].as_str().unwrap());
    let frame = json_body(fixture.get(&resume, &fixture.master).await).await;
    assert_eq!(frame["type"],"delta");
    assert_eq!(frame["base_cursor"],first["cursor"]);
    assert_eq!(frame["orders"]["upserts"][0]["roll_limit_m"].as_f64(),Some(4321.),"{frame}");
    feed.abort();
    fixture.close().await;
}

#[tokio::test]
#[ignore = "requires MINI_ERP_TEST_ADMIN_DATABASE_URL for a disposable database"]
async fn director_assigned_master_operations_and_revocation() {
    let _serial = DATABASE_GATE.lock().await;
    let mut fixture = Fixture::create().await;
    fixture.state.system_users = crate::core::system_users::SystemUserService::new(Arc::new(
        crate::db::postgres_system_user::PostgresSystemUserStore::new(fixture.pool.clone()),
    ));
    let token = session_for(&fixture.state, PrincipalRole::Director, "director_1").await;
    sqlx::query("UPDATE mini_production_sections SET archived=true WHERE masters ? $1")
        .bind(MASTER).execute(&fixture.pool).await.unwrap();
    sqlx::query(
        "INSERT INTO mini_production_sections(id,name,masters,materials,editor)
         VALUES ('s','Test',jsonb_build_array($1::text),'{\"list-film\":\"Film\"}','director_1')",
    )
    .bind(MASTER)
    .execute(&fixture.pool)
    .await
    .unwrap();
    let app = build_router(fixture.state.clone());
    let call = |master: &str, name: &str| {
        let mut req = request_with_body(
            "POST",
            "/v1/mobile/preparation/formula-variants",
            &token,
            &json!({"product_code":"@preparation/material/list-film",
                "material_id":"list-film","request_id":name,"name":name}).to_string(),
        );
        req.headers_mut().insert("x-preparation-section", "s".parse().unwrap());
        req.headers_mut().insert("x-preparation-master", master.parse().unwrap());
        app.clone().oneshot(req)
    };
    let profile = fixture.get(&format!(
        "/v1/mobile/director/preparation/workspace?section_id=s&master_ref={MASTER}"), &token).await;
    assert_eq!(profile.status(), StatusCode::OK);
    assert_eq!(json_body(profile).await["ref"], MASTER);
    assert_eq!(call(OTHER_MASTER, "wrong").await.unwrap().status(), StatusCode::FORBIDDEN);
    let saved = call(MASTER, "first").await.unwrap();
    assert_eq!(saved.status(), StatusCode::OK, "{}", json_body(saved).await);
    let ticket = || {
        let mut req = request_with_body("POST", "/v1/mobile/auth/live-ticket", &token,
            r#"{"path":"/v1/mobile/preparation/formulas/live"}"#);
        req.headers_mut().insert("x-preparation-section", "s".parse().unwrap());
        req.headers_mut().insert("x-preparation-master", MASTER.parse().unwrap());
        app.clone().oneshot(req)
    };
    assert_eq!(ticket().await.unwrap().status(), StatusCode::OK);
    sqlx::query("UPDATE mini_production_sections SET archived=true WHERE id='s'")
        .execute(&fixture.pool).await.unwrap();
    assert_eq!(call(MASTER, "revoked").await.unwrap().status(), StatusCode::FORBIDDEN);
    assert_eq!(ticket().await.unwrap().status(), StatusCode::FORBIDDEN);
    assert_eq!(fixture.state.sessions.get(&token).await.unwrap().role, PrincipalRole::Director);
    drop(app);
    fixture.close().await;
}

#[tokio::test]
#[ignore = "requires MINI_ERP_TEST_ADMIN_DATABASE_URL for a disposable database"]
async fn section_materials_union_for_master_and_single_section_for_director() {
    let _serial = DATABASE_GATE.lock().await;
    let mut f = Fixture::create().await;
    f.state.system_users = crate::core::system_users::SystemUserService::new(Arc::new(
        crate::db::postgres_system_user::PostgresSystemUserStore::new(f.pool.clone()),
    ));
    let director = session_for(&f.state, PrincipalRole::Director, "director_1").await;
    let admin = session(&f.state, PrincipalRole::Admin).await;
    let film = f.seed_order("8991", "list-film", false).await;
    let foil = f.seed_order("8992", "list-foil", false).await;
    let store = f.state.preparation.as_ref().unwrap();
    let catalog = [("list-foil".to_owned(), "List foil".to_owned())].into();
    let save = |id: &str, revision: i64, masters: Vec<&str>, archived: bool| {
        let mut input: crate::db::postgres_preparation::sections::SectionInput =
            serde_json::from_value(json!({"id":id,"name":"Foil","revision":revision,
                "masters":masters,"materials":["list-foil"],"locked":false,"archived":archived})).unwrap();
        input.validate().unwrap();
        store.save_section(input, "director_1", &catalog)
    };
    let section = save("", 0, vec![MASTER], false).await.unwrap();
    let id = section["id"].as_str().unwrap();
    let path = format!("{LIST}?all_apparatus=true&limit=30");
    let all = json_body(f.get(&path, &f.master).await).await;
    assert_eq!(all["materials"].as_array().unwrap().len(), 2);
    assert!(ids(&all).contains(&film.as_str()) && ids(&all).contains(&foil.as_str()));
    let admin_path = format!("/v1/mobile/admin/preparation/responsibilities?principal_ref={MASTER}");
    let assigned = json_body(f.get(&admin_path, &admin).await).await;
    assert_eq!(assigned["materials"], all["materials"]);
    let scoped = |path: &str| {
        let mut req = request("GET", path, &director);
        req.headers_mut().insert("x-preparation-section", id.parse().unwrap());
        req.headers_mut().insert("x-preparation-master", MASTER.parse().unwrap());
        build_router(f.state.clone()).oneshot(req)
    };
    let page = json_body(scoped(&path).await.unwrap()).await;
    assert_eq!(page["materials"].as_array().unwrap().len(), 1);
    assert_eq!(page["materials"][0]["material_id"], "list-foil");
    assert_eq!(ids(&page), vec![foil.as_str()]);
    assert_eq!(scoped(&format!("{LIST}/{film}")).await.unwrap().status(), StatusCode::NOT_FOUND);
    assert_eq!(ids(&json_body(f.get(&path, &f.master).await).await).len(), 2);
    save(id, 1, vec![], false).await.unwrap();
    assert_eq!(scoped(&path).await.unwrap().status(), StatusCode::FORBIDDEN);
    assert_eq!(ids(&json_body(f.get(&path, &f.master).await).await), vec![film.as_str()]);
    save(id, 2, vec![MASTER], false).await.unwrap();
    save(id, 3, vec![MASTER], true).await.unwrap();
    assert_eq!(scoped(&path).await.unwrap().status(), StatusCode::FORBIDDEN);
    assert_eq!(ids(&json_body(f.get(&path, &f.master).await).await), vec![film.as_str()]);
    sqlx::query("UPDATE mini_production_sections SET archived=true WHERE masters ? $1")
        .bind(MASTER).execute(&f.pool).await.unwrap();
    assert_eq!(store.list_responsibilities(MASTER).await.unwrap()["materials"], json!([]));
    assert_eq!(ids(&json_body(f.get(&path, &f.master).await).await).len(), 0);
    assert_eq!(ids(&json_body(f.get(&path, &f.other).await).await), vec![foil.as_str()]);
    f.close().await;
}
