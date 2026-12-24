use mini_rs_erp::{
    core::{
        auth::models::{Principal, PrincipalRole},
        preparation::*,
    },
    db::{
        postgres::{apply_postgres_migrations_through_version, canonical_apparatus_service},
        postgres_preparation::PostgresPreparationStore,
    },
};
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};

fn create(name: &str, request: &str) -> FormulaVariantCreate {
    FormulaVariantCreate {
        product_code: "P".into(),
        material_id: "mat-a".into(),
        name: name.into(),
        request_id: request.into(),
    }
}
fn allocation(values: &[(&str, &str)]) -> FormulaSharesUpdate {
    FormulaSharesUpdate {
        product_code: "P".into(),
        material_id: "mat-a".into(),
        shares: values
            .iter()
            .map(|(name, p)| FormulaShare {
                name: (*name).into(),
                percent: (*p).into(),
            })
            .collect(),
    }
}

#[test]
fn variant_names_are_required_and_normalized() {
    assert_eq!(
        create("  Yangi   qatlam  ", "one")
            .normalized_name()
            .unwrap(),
        "Yangi qatlam"
    );
    for name in ["", "  ", &"x".repeat(161)] {
        assert!(create(name, "one").normalized_name().is_err());
    }
    let mut invalid = create("Name", "");
    assert!(invalid.normalized_name().is_err());
    invalid.request_id = "one".into();
    invalid.material_id = "".into();
    assert!(invalid.normalized_name().is_err());
}

#[test]
fn formula_reuse_requires_source_and_target_scope() {
    for (product, material, source) in [
        ("", "mat-a", "fv-source"),
        ("P", "", "fv-source"),
        ("P", "mat-a", " "),
        ("P", "mat-a", &"x".repeat(161)),
    ] {
        assert!(FormulaVariantReuse {
            product_code: product.into(), material_id: material.into(),
            source_variant_id: source.into(),
        }.validate().is_err());
    }
}

#[tokio::test]
#[ignore = "requires MINI_ERP_TEST_ADMIN_DATABASE_URL; creates an isolated database"]
async fn named_variants_persist_empty_and_isolate_screws_and_shares() {
    let url = std::env::var("MINI_ERP_TEST_ADMIN_DATABASE_URL").unwrap();
    let admin = PgPool::connect(&url).await.unwrap();
    let database = format!("mini_test_formula_variants_{:016x}", rand::random::<u64>());
    sqlx::query(&format!("CREATE DATABASE {database}"))
        .execute(&admin)
        .await
        .unwrap();
    let options = url.parse::<PgConnectOptions>().unwrap().database(&database);
    let pool = PgPool::connect_with(options.clone()).await.unwrap();
    let checks = pool.clone();
    let result = tokio::task::LocalSet::new()
        .run_until(async move {
            tokio::task::spawn_local(async move { run_checks(&checks, options).await }).await
        })
        .await;
    pool.close().await;
    sqlx::query(&format!("DROP DATABASE {database} WITH (FORCE)"))
        .execute(&admin)
        .await
        .unwrap();
    admin.close().await;
    result.unwrap();
}

async fn run_checks(pool: &PgPool, options: PgConnectOptions) {
    apply_postgres_migrations_through_version(pool, "0121")
        .await
        .unwrap();
    canonical_apparatus_service(pool.clone())
        .bootstrap_factory_defaults()
        .await
        .unwrap();
    apply_postgres_migrations_through_version(pool, "0128")
        .await
        .unwrap();
    sqlx::raw_sql(concat!(
        include_str!("../migrations/postgres/0264_production_sections.sql"),
        include_str!("../migrations/postgres/0265_preparation_section_materials.sql"),
    )).execute(pool).await.unwrap();
    sqlx::raw_sql(r#"
        INSERT INTO mini_system_users(id,role,name,phone) VALUES
          ('prep-1','tayyorlov_masteri','Master','901234567'),('prep-2','tayyorlov_masteri','Other','901234568');
        INSERT INTO mini_warehouses(id,name) VALUES ('own','Own');
        INSERT INTO mini_warehouse_assignments(assignment_kind,warehouse,warehouse_name,principal_role,principal_ref)
          VALUES ('warehouse','Own','Own','tayyorlov_masteri','prep-1');
        INSERT INTO mini_calculate_materials(id,lower_name,payload_json) VALUES
          ('mat-a','mat a','{"id":"mat-a","name":"Mat A","active":true}');
        INSERT INTO mini_production_sections(name,masters,materials,editor) VALUES ('prep-1/mat-a',jsonb_build_array('prep-1'),jsonb_build_object('mat-a','Mat A'),'fixture'),
            ('prep-2/mat-a',jsonb_build_array('prep-2'),jsonb_build_object('mat-a','Mat A'),'fixture');
        INSERT INTO mini_orders(id,code,order_number,product_name)
          VALUES ('order-1','O1','O1','Product');
        INSERT INTO mini_production_maps(id,product_code,title,code,map_json)
          VALUES ('order-1','P','Product','O1','{}');
        INSERT INTO mini_order_products(id,order_id,product_name,layers_json)
          VALUES ('item-1','order-1','Product','[{"material_id":"mat-a"}]');
        INSERT INTO mini_preparation_formulas(owner_ref,product_code,material_id,material_name,name,lines) VALUES
          ('prep-1','P','mat-a','Mat A','A','[]'),('prep-1','P','mat-a','Mat A','B','[]'),
          ('prep-1','P','mat-a','Mat A','C','[]');
    "#).execute(pool).await.unwrap();
    for migration in [
        include_str!("../migrations/postgres/0158_preparation_formula_sets.sql"),
        include_str!("../migrations/postgres/0159_preparation_screw_shares.sql"),
    ] {
        sqlx::raw_sql(migration).execute(pool).await.unwrap();
    }
    sqlx::query("UPDATE mini_preparation_formulas SET share_percent=CASE name WHEN 'A' THEN 30 WHEN 'B' THEN 40 ELSE 30 END")
        .execute(pool).await.unwrap();
    sqlx::raw_sql(include_str!(
        "../migrations/postgres/0160_preparation_formula_variants.sql"
    ))
    .execute(pool)
    .await
    .unwrap();
    sqlx::raw_sql(include_str!("../migrations/postgres/0175_preparation_formula_codes.sql"))
        .execute(pool).await.unwrap();
    sqlx::raw_sql(include_str!("../migrations/postgres/0176_preparation_recipe_codes.sql"))
        .execute(pool).await.unwrap();
    sqlx::raw_sql(include_str!("../migrations/postgres/0181_preparation_order_formula_exclusions.sql"))
        .execute(pool).await.unwrap();
    sqlx::raw_sql(include_str!("../migrations/postgres/0188_preparation_formula_revisions.sql"))
        .execute(pool).await.unwrap();
    sqlx::raw_sql(include_str!("../migrations/postgres/0189_preparation_empty_recipe_drafts.sql"))
        .execute(pool).await.unwrap();
    sqlx::raw_sql(include_str!("../migrations/postgres/0190_preparation_shared_order_recipes.sql"))
        .execute(pool).await.unwrap();
    sqlx::raw_sql(r#"
        INSERT INTO mini_orders(id,code,order_number,product_name)
          VALUES ('order-2','O2','O2','Product'),('order-target','OT','OT','Target');
        INSERT INTO mini_production_maps(id,product_code,title,code,map_json)
          VALUES ('order-2','P','Product','O2','{}'),('order-target','TARGET','Target','OT','{}');
        INSERT INTO mini_order_products(id,order_id,product_name,layers_json)
          VALUES ('item-2','order-2','Product','[{"material_id":"mat-a"}]'),
                 ('item-target','order-target','Target','[{"material_id":"mat-a"}]');
    "#).execute(pool).await.unwrap();
    let runtime = PgPoolOptions::new()
        .after_connect(|c, _| {
            Box::pin(async move {
                sqlx::query("SET ROLE mini_rs_erp").execute(c).await?;
                Ok(())
            })
        })
        .connect_with(options)
        .await
        .unwrap();
    let store = PostgresPreparationStore::new(runtime.clone());
    let old = store
        .formula_variants("prep-1", "P", "mat-a", false)
        .await
        .unwrap();
    assert_eq!(old["variants"].as_array().unwrap().len(), 1);
    assert_eq!(old["variants"][0]["name"], "Asosiy");
    assert_eq!(old["variants"][0]["formula_count"], 3);
    assert_eq!(old["variants"][0]["shares_complete"], true);
    let old_id = old["variants"][0]["id"].as_str().unwrap().to_owned();
    let old_code = old["variants"][0]["formula_code"].as_str().unwrap().to_owned();
    assert!(old_code.starts_with("9504") && old_code.len() == 12);
    let initial_catalog = store.formula_catalog("prep-1").await.unwrap();
    assert_eq!(initial_catalog["formulas"].as_array().unwrap().len(), 1);
    assert_eq!(initial_catalog["formulas"][0]["formula_code"], old_code);
    assert_eq!(initial_catalog["formulas"][0]["formula_count"], 3);
    assert_eq!(initial_catalog["formulas"][0]["order_codes"], serde_json::json!(["O1", "O2"]));
    assert_eq!(initial_catalog["formulas"][0]["can_create"], true);
    assert!(store.formula_catalog("prep-2").await.unwrap()["formulas"].as_array().unwrap().is_empty());
    let old_formulas = store.list_formulas("prep-1", "P", "mat-a").await.unwrap();
    let created = store
        .create_formula_variant("prep-1", create("  Yangi   qatlam ", "one"))
        .await
        .unwrap();
    let id = created["id"].as_str().unwrap().to_owned();
    let recipe_code = created["formula_code"].as_str().unwrap().to_owned();
    assert_ne!(recipe_code, old_code);
    assert!(recipe_code.starts_with("9504") && recipe_code.len() == 12);
    assert!(sqlx::query("UPDATE mini_preparation_formula_variants SET formula_code='950499999999' WHERE id=$1")
        .bind(&id).execute(pool).await.is_err());
    assert_ne!(id, old_id);
    assert_eq!(created["name"], "Yangi qatlam");
    let retry = store
            .create_formula_variant("prep-1", create("Yangi qatlam", "one"))
            .await
            .unwrap();
    assert_eq!(retry["id"], id);
    assert_eq!(retry["formula_code"], recipe_code);
    assert!(
        store
            .create_formula_variant("prep-1", create("Other", "one"))
            .await
            .is_err()
    );
    assert!(
        store
            .create_formula_variant("prep-1", create("yangi qatlam", "two"))
            .await
            .is_err()
    );
    assert!(
        store
            .list_formulas_variant("prep-1", "P", "mat-a", &id)
            .await
            .unwrap()["formulas"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let variants = store
        .formula_variants("prep-1", "P", "mat-a", false)
        .await
        .unwrap();
    assert_eq!(variants["variants"].as_array().unwrap().len(), 2);
    assert_eq!(variants["variants"][1]["formula_count"], 0);
    let empty_catalog = store.formula_catalog("prep-1").await.unwrap();
    let empty = empty_catalog["formulas"].as_array().unwrap().iter().find(|f| f["id"] == id).unwrap();
    assert_eq!(empty["formula_code"], recipe_code);
    assert_eq!(empty["formula_count"], 0);
    let foreign_id = store
        .create_formula_variant("prep-2", create("Yangi qatlam", "one"))
        .await
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_ne!(foreign_id, id);
    let foreign_catalog = store.formula_catalog("prep-2").await.unwrap();
    assert_eq!(foreign_catalog["formulas"].as_array().unwrap().len(), 1);
    assert_ne!(foreign_catalog["formulas"][0]["formula_code"], recipe_code);
    let actor = Principal {
        role: PrincipalRole::TayyorlovMasteri,
        ref_: "prep-1".into(),
        display_name: "Master".into(),
        legal_name: String::new(),
        phone: String::new(),
        avatar_url: String::new(),
    };
    let item = store
        .create_material(
            &actor,
            MaterialCreate {
                request_id: "variant-series-1".into(),
                name: "0209".into(),
                warehouse: "Own".into(),
            },
        )
        .await
        .unwrap()["item_code"]
        .as_str()
        .unwrap()
        .to_owned();
    let formula = |name: &str| FormulaUpsert {
        product_code: "P".into(),
        material_id: "mat-a".into(),
        name: name.into(),
        lines: vec![FormulaLine {
            item_code: item.clone(),
            percent: "100".into(),
        }],
    };
    let order_target = || FormulaVariantTarget {
        order_id: "order-1".into(),
        product_code: "P".into(),
        material_id: "mat-a".into(),
        variant_id: id.clone(),
        recipe_key: String::new(),
    };
    store.rename_formula_variant("prep-1", order_target(), "Qoralama nomi")
        .await.unwrap();
    assert_eq!(
        store
            .upsert_formula_in_order(&actor, formula("A"), &id, "order-1")
            .await
            .unwrap()["share_percent"],
        "100.000000"
    );
    let renamed_draft = store.rename_formula_variant("prep-1", order_target(), "Buyurtmadagi shnek")
        .await.unwrap();
    assert_eq!(renamed_draft["formula_count"], 1);
    store
        .upsert_formula_in_order(&actor, formula("B"), &id, "order-1")
        .await
        .unwrap();
    store
        .upsert_formula_in_order(&actor, formula("C"), &id, "order-1")
        .await
        .unwrap();
    let updated = store
        .update_formula_shares_in_order(
            "prep-1",
            allocation(&[("A", "20"), ("B", "60"), ("C", "20")]),
            false,
            &id,
            "order-1",
        )
        .await
        .unwrap();
    let order_draft = store.list_order_formula_components("prep-1", "P", "mat-a", &id, "order-1")
        .await.unwrap();
    assert_eq!(order_draft["variant_name"], "Buyurtmadagi shnek");
    assert_eq!(order_draft["formulas"].as_array().unwrap().len(), 3);
    let selected = store.select_formula_variant("prep-1", order_target()).await.unwrap();
    assert_eq!(selected["name"], "Buyurtmadagi shnek");
    assert_eq!(selected["formula_count"], 3);
    assert_eq!(updated["formulas"][0]["share_percent"], "20.000000");
    let catalog = store.formula_catalog("prep-1").await.unwrap();
    let recipe = catalog["formulas"].as_array().unwrap().iter().find(|f| f["id"] == id).unwrap();
    assert_eq!(recipe["name"], "Yangi qatlam");
    assert_eq!(recipe["formula_code"], recipe_code);
    assert_eq!(recipe["formula_count"], 3);
    assert_eq!(recipe["shares_complete"], true);
    assert_eq!(
        store.list_formulas("prep-1", "P", "mat-a").await.unwrap(),
        old_formulas
    );
    assert_eq!(
        store
            .update_saved_formula_variant(&actor, formula("A"), &id)
            .await
            .unwrap()["share_percent"],
        "20.000000"
    );
    assert!(
        store
            .upsert_formula_variant(&actor, formula("A"), &foreign_id)
            .await
            .is_err()
    );
    assert!(
        store
            .delete_formula_variant("prep-1", "P", "A", "mat-a", &foreign_id)
            .await
            .is_err()
    );
    assert!(
        store
            .update_formula_variant_shares("prep-1", allocation(&[("A", "100")]), true, &foreign_id)
            .await
            .is_err()
    );
    store
        .delete_saved_formula_variant("prep-1", "P", "B", "mat-a", &id)
        .await
        .unwrap();
    let pinned = store.list_order_formula_components("prep-1", "P", "mat-a", &id, "order-1")
        .await.unwrap();
    assert_eq!(pinned, order_draft, "catalog edits must preserve the selected recipe");

    assert_eq!(
        store
            .list_saved_formulas_variant("prep-1", "P", "mat-a", &id)
            .await
            .unwrap()["formulas"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        store.list_formulas("prep-1", "P", "mat-a").await.unwrap(),
        old_formulas
    );
    let sets = store.formula_sets("prep-1").await.unwrap();
    assert_eq!(sets["sets"][0]["formulas"].as_array().unwrap().len(), 5);
    assert!(
        sets["sets"][0]["formulas"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["variant_id"] == id && f["variant_name"] == "Yangi qatlam")
    );
    let (first, second) = tokio::join!(
        store.create_formula_variant("prep-1", create("Concurrent", "parallel")),
        store.create_formula_variant("prep-1", create("Concurrent", "parallel"))
    );
    assert_eq!(first.unwrap()["id"], second.unwrap()["id"]);
    check_recipe_reuse(&store, &actor, &item, &foreign_id, &old_id).await;
    check_order_removal(&store, &id, &foreign_id).await;
    sqlx::query("UPDATE mini_production_sections SET archived=true WHERE masters ? 'prep-1'")
        .execute(pool).await.unwrap();
    let catalog = store.formula_catalog("prep-1").await.unwrap();
    let recipe = catalog["formulas"].as_array().unwrap().iter().find(|f| f["id"] == id).unwrap();
    assert_eq!(recipe["formula_code"], recipe_code);
    assert_eq!(recipe["material_name"], "Mat A");
    assert_eq!(recipe["order_codes"], serde_json::json!([]));
    assert_eq!(recipe["can_create"], false);
    runtime.close().await;
}

async fn check_recipe_reuse(
    store: &PostgresPreparationStore,
    actor: &Principal,
    item: &str,
    foreign: &str,
    invalid_recipe: &str,
) {
    let source = store.create_formula_variant("prep-1", FormulaVariantCreate {
        product_code: "SOURCE".into(), material_id: "mat-a".into(),
        name: "LG".into(), request_id: "reuse-source".into(),
    }).await.unwrap();
    let source_id = source["id"].as_str().unwrap();
    for name in ["A", "B", "C"] {
        store.upsert_formula_variant(actor, FormulaUpsert {
            product_code: "SOURCE".into(), material_id: "mat-a".into(), name: name.into(),
            lines: vec![FormulaLine { item_code: item.into(), percent: "100".into() }],
        }, source_id).await.unwrap();
    }
    store.update_formula_variant_shares("prep-1", FormulaSharesUpdate {
        product_code: "SOURCE".into(), material_id: "mat-a".into(),
        shares: [ ("A", "30"), ("B", "40"), ("C", "30") ].into_iter()
            .map(|(name, percent)| FormulaShare { name: name.into(), percent: percent.into() }).collect(),
    }, false, source_id).await.unwrap();
    let request = |source: &str, product: &str, material: &str| FormulaVariantReuse {
        source_variant_id: source.into(), product_code: product.into(), material_id: material.into(),
    };
    assert!(catalog_has_variant(&store.available_formula_variants("prep-1", "TARGET", "mat-a", "order-target")
        .await.unwrap(), source_id));
    let copied = store.reuse_formula_variant("prep-1", request(source_id, "TARGET", "mat-a")).await.unwrap();
    assert_ne!(copied["id"], source["id"]);
    assert_ne!(copied["formula_code"], source["formula_code"]);
    assert_eq!(copied["name"], "LG");
    assert_eq!(copied["formula_count"], 3);
    assert_eq!(copied["shares_complete"], true);
    let copied_id = copied["id"].as_str().unwrap();
    let available = store.available_formula_variants("prep-1", "TARGET", "mat-a", "order-target").await.unwrap();
    assert!(!catalog_has_variant(&available, source_id));
    assert!(!catalog_has_variant(&available, copied_id));
    assert!(catalog_has_variant(&available, invalid_recipe));
    store.remove_formula_variant_from_order("prep-1", FormulaVariantOrderRemove {
        order_id: "order-target".into(), product_code: "TARGET".into(),
        material_id: "mat-a".into(), variant_id: copied_id.into(),
    }).await.unwrap();
    let available = store.available_formula_variants("prep-1", "TARGET", "mat-a", "order-target").await.unwrap();
    assert!(catalog_has_variant(&available, source_id));
    assert!(catalog_has_variant(&available, copied_id));
    assert_eq!(store.reuse_formula_variant_in_order("prep-1",
        request(source_id, "TARGET", "mat-a"), "order-target").await.unwrap()["id"], copied["id"]);
    assert!(store.formula_variants_in_order("prep-1", "TARGET", "mat-a", false, "order-target")
        .await.unwrap()["variants"].as_array().unwrap().iter().any(|entry| entry["id"] == copied["id"]));
    let available = store.available_formula_variants("prep-1", "TARGET", "mat-a", "order-target").await.unwrap();
    assert!(!catalog_has_variant(&available, source_id));
    assert!(!catalog_has_variant(&available, copied_id));
    let original = store.list_formulas_variant("prep-1", "SOURCE", "mat-a", source_id).await.unwrap();
    let target = store.list_formulas_variant("prep-1", "TARGET", "mat-a", copied_id).await.unwrap();
    for (source, target) in original["formulas"].as_array().unwrap().iter()
        .zip(target["formulas"].as_array().unwrap()) {
        assert_eq!(target["name"], source["name"]);
        assert_eq!(target["lines"], source["lines"]);
        assert_eq!(target["share_percent"], source["share_percent"]);
        assert_ne!(target["formula_code"], source["formula_code"]);
    }
    let (retry, concurrent) = tokio::join!(
        store.reuse_formula_variant("prep-1", request(source_id, "TARGET", "mat-a")),
        store.reuse_formula_variant("prep-1", request(source_id, "TARGET", "mat-a")),
    );
    assert_eq!(retry.unwrap()["id"], copied["id"]);
    assert_eq!(concurrent.unwrap()["id"], copied["id"]);
    assert_eq!(store.reuse_formula_variant("prep-1", request(source_id, "SOURCE", "mat-a"))
        .await.unwrap()["id"], source["id"]);
    assert!(store.reuse_formula_variant("prep-1", request(foreign, "TARGET", "mat-a")).await.is_err());
    assert!(store.reuse_formula_variant("prep-2", request(source_id, "TARGET", "mat-a")).await.is_err());
    assert!(store.reuse_formula_variant("prep-1", request(source_id, "TARGET", "not-assigned")).await.is_err());
    assert!(store.reuse_formula_variant("prep-1", request(invalid_recipe, "ROLLBACK", "mat-a")).await.is_err());
    assert!(store.formula_variants("prep-1", "ROLLBACK", "mat-a", false)
        .await.unwrap()["variants"].as_array().unwrap().is_empty());

    let collision = store.create_formula_variant("prep-1", FormulaVariantCreate {
        product_code: "COLLISION".into(), material_id: "mat-a".into(),
        name: "LG".into(), request_id: "collision".into(),
    }).await.unwrap();
    let renamed = store.reuse_formula_variant("prep-1", request(source_id, "COLLISION", "mat-a")).await.unwrap();
    assert_eq!(renamed["name"], "LG (2)");
    assert_ne!(renamed["id"], collision["id"]);
    store.delete_formula_variant("prep-1", "TARGET", "A", "mat-a", copied_id).await.unwrap();
    assert_eq!(store.list_formulas_variant("prep-1", "SOURCE", "mat-a", source_id).await.unwrap(), original);
    assert_eq!(store.reuse_formula_variant("prep-1", request(source_id, "TARGET", "mat-a"))
        .await.unwrap()["formula_count"], 2);
}

async fn check_order_removal(store: &PostgresPreparationStore, id: &str, foreign: &str) {
    let remove = |order: &str, variant: &str| FormulaVariantOrderRemove {
        order_id: order.into(), product_code: "P".into(), material_id: "mat-a".into(),
        variant_id: variant.into(),
    };
    let before = store.list_saved_formulas_variant("prep-1", "P", "mat-a", id).await.unwrap();
    assert!(!catalog_has_variant(&store.available_formula_variants("prep-1", "P", "mat-a", "order-1")
        .await.unwrap(), id));
    for _ in 0..2 {
        assert_eq!(store.remove_formula_variant_from_order("prep-1", remove("order-1", id))
            .await.unwrap()["removed"], true);
    }
    let hidden = store.formula_variants_in_order("prep-1", "P", "mat-a", false, "order-1").await.unwrap();
    assert!(!hidden["variants"].as_array().unwrap().iter().any(|v| v["id"] == id));
    let other_order = store.formula_variants_in_order("prep-1", "P", "mat-a", false, "order-2").await.unwrap();
    assert!(other_order["variants"].as_array().unwrap().iter().any(|v| v["id"] == id));
    assert_eq!(store.list_saved_formulas_variant("prep-1", "P", "mat-a", id).await.unwrap(), before);
    let catalog = store.formula_catalog("prep-1").await.unwrap();
    let recipe = catalog["formulas"].as_array().unwrap().iter().find(|v| v["id"] == id).unwrap();
    assert_eq!(recipe["order_codes"], serde_json::json!(["O2"]));
    assert!(catalog_has_variant(&store.available_formula_variants("prep-1", "P", "mat-a", "order-1")
        .await.unwrap(), id));
    assert!(!catalog_has_variant(&store.available_formula_variants("prep-1", "P", "mat-a", "order-2")
        .await.unwrap(), id));
    assert!(store.available_formula_variants("prep-1", "P", "mat-a", "").await.is_err());
    assert!(store.available_formula_variants("prep-1", "P", "mat-a", "order-target").await.is_err());
    assert!(store.remove_formula_variant_from_order("prep-2", remove("order-1", id)).await.is_err());
    assert!(store.remove_formula_variant_from_order("prep-1", remove("order-1", foreign)).await.is_err());
    assert!(store.remove_formula_variant_from_order("prep-1", remove("order-target", id)).await.is_err());
    assert!(store.remove_formula_variant_from_order("prep-1", remove("", id)).await.is_err());
    let restored = store.reuse_formula_variant_in_order("prep-1", FormulaVariantReuse {
        product_code: "P".into(), material_id: "mat-a".into(), source_variant_id: id.into(),
    }, "order-1").await.unwrap();
    assert_eq!(restored["id"], id);
    assert!(store.formula_variants_in_order("prep-1", "P", "mat-a", false, "order-1")
        .await.unwrap()["variants"].as_array().unwrap().iter().any(|v| v["id"] == id));
    assert!(!catalog_has_variant(&store.available_formula_variants("prep-1", "P", "mat-a", "order-1")
        .await.unwrap(), id));
}

fn catalog_has_variant(catalog: &serde_json::Value, id: &str) -> bool {
    catalog["formulas"].as_array().unwrap().iter().any(|entry| entry["id"] == id)
}
