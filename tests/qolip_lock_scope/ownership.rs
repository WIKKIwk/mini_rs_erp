use super::*;
use mini_rs_erp::core::auth::models::{Principal, PrincipalRole};
use mini_rs_erp::core::qolip::{QolipCheckoutReturn, QolipError, QolipService, QolipStorePort};
use mini_rs_erp::db::postgres_qolip::PostgresQolipStore;

const SET: &str = "950100880123";
const ONE: &str = "22091058-1";
const TWO: &str = "22091058-2";

fn worker(id: &str) -> Principal {
    Principal {
        role: PrincipalRole::Aparatchi,
        ref_: id.into(),
        display_name: id.into(),
        legal_name: String::new(),
        phone: String::new(),
        avatar_url: String::new(),
    }
}

async fn stock(f: &Fixture) -> QolipService {
    sqlx::raw_sql(r#"
    INSERT INTO mini_item_groups(name,parent_item_group,is_group) VALUES ('Tayyor mahsulot','All Item Groups',false) ON CONFLICT DO NOTHING;
    INSERT INTO mini_items(code,name,item_group) VALUES ('PRODUCT','Printed product','Tayyor mahsulot'),('OTHER','Other product','Tayyor mahsulot');
    INSERT INTO mini_qolip_product_specs(item_code,item_name,item_group,qolip_code,size,payload_json)
    SELECT 'PRODUCT','Printed product','Tayyor mahsulot','22091058-'||n,40,'{"qolip_set_id":"950100880123","warehouse":"Qolip ombori"}' FROM generate_series(1,2)n;
    INSERT INTO mini_qolip_locations(id,block,warehouse,item_code,item_name,qolip_code,size,quantity,row_letter,column_number,location_label)
    SELECT 'qolip:a:product:22091058_'||n||':40:a:1','A','Qolip ombori','PRODUCT','Printed product','22091058-'||n,40,1,'A',1,'A1' FROM generate_series(1,2)n;
    "#).execute(&f.pool).await.unwrap();
    QolipService::new(Arc::new(PostgresQolipStore::new(f.pool.clone())))
}

async fn prepare(
    service: &QolipService,
    code: &str,
    id: &str,
) -> Result<mini_rs_erp::core::qolip::QolipOrderStartPreparation, QolipError> {
    service
        .prepare_qolip_code_for_order_start(code, "PRODUCT", "Printed product", id, id, &worker(id))
        .await
}

async fn start(service: &QolipService) -> QueueActionProgressWrite {
    let mut session = print_session("start", PRINT, ORDER, OrderRunStatus::Active, SET);
    session.payload_json["qolip_codes"] = json!([ONE, TWO]);
    let mut write = print_start_write(session);
    write.event.actor = actor("print-worker");
    for code in [ONE, TWO] {
        if let Some(checkout) = prepare(service, code, "print-worker")
            .await
            .unwrap()
            .checkout
        {
            write.qolip_checkouts.push(checkout);
        }
    }
    write
}

async fn assert_rolled_back(f: &Fixture) {
    let counts: (i64, i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM mini_order_run_sessions),
                (SELECT count(*) FROM mini_queue_action_events),
                (SELECT count(*) FROM mini_queue_states),
                (SELECT count(*) FROM mini_qolip_checkouts WHERE status='open' AND qolip_code=$1)",
    )
    .bind(ONE)
    .fetch_one(&f.pool)
    .await
    .unwrap();
    assert_eq!(counts, (0, 0, 0, 0));
    let qty: i32 =
        sqlx::query_scalar("SELECT quantity FROM mini_qolip_locations WHERE qolip_code=$1")
            .bind(ONE)
            .fetch_one(&f.pool)
            .await
            .unwrap();
    assert_eq!(qty, 1);
}

async fn transfer(f: &Fixture) {
    sqlx::query(
        "UPDATE mini_qolip_locations SET inventory_transfer_id='pending-transfer' WHERE qolip_code=$1",
    )
    .bind(TWO).execute(&f.pool).await.unwrap();
}

#[tokio::test]
#[ignore = "requires disposable MINI_ERP_TEST_ADMIN_DATABASE_URL"]
async fn inventory_transfer_is_not_catalog_only() {
    let f = Fixture::new().await;
    let svc = stock(&f).await;
    transfer(&f).await;
    let states = PostgresQolipStore::new(f.pool.clone())
        .unavailable_molds(&[TWO.into()])
        .await
        .unwrap();
    assert_eq!(states[TWO], "qolip_in_transfer");
    let result = prepare(&svc, TWO, "print-worker").await;
    assert!(
        matches!(result, Err(QolipError::QolipInTransfer)),
        "{result:?}"
    );
    assert_rolled_back(&f).await;
    f.cleanup().await;
}

#[tokio::test]
#[ignore = "requires disposable MINI_ERP_TEST_ADMIN_DATABASE_URL"]
async fn pending_transfer_blocks_a_prepared_checkout() {
    let f = Fixture::new().await;
    let svc = stock(&f).await;
    let checkout = prepare(&svc, TWO, "print-worker")
        .await
        .unwrap()
        .checkout
        .unwrap();
    transfer(&f).await;
    assert_eq!(
        svc.issue_prepared_checkout(checkout).await,
        Err(QolipError::QolipInTransfer)
    );
    assert_rolled_back(&f).await;
    f.cleanup().await;
}

#[tokio::test]
#[ignore = "requires disposable MINI_ERP_TEST_ADMIN_DATABASE_URL"]
async fn start_revalidates_a_previously_owned_checkout_after_a_return() {
    let f = Fixture::new().await;
    let svc = stock(&f).await;
    let issued = svc
        .issue_prepared_checkout(
            prepare(&svc, TWO, "print-worker")
                .await
                .unwrap()
                .checkout
                .unwrap(),
        )
        .await
        .unwrap();
    let pending = start(&svc).await;
    assert_eq!(pending.qolip_checkouts.len(), 1);
    svc.return_checkout(QolipCheckoutReturn {
        checkout_id: issued.id,
        row_letter: "A".into(),
        column_number: Some(1),
    })
    .await
    .unwrap();
    let other = svc
        .issue_prepared_checkout(prepare(&svc, TWO, "other").await.unwrap().checkout.unwrap())
        .await
        .unwrap();
    let result = f
        .store
        .put_apparatus_queue_states_with_event_and_progress(&pending)
        .await;
    assert_eq!(result, Err(ProductionMapError::QolipCodeMismatch));
    assert_rolled_back(&f).await;
    assert_eq!(
        svc.checkout_by_id(&other.id).await.unwrap().unwrap().status,
        "open"
    );
    f.cleanup().await;
}

#[tokio::test]
#[ignore = "requires disposable MINI_ERP_TEST_ADMIN_DATABASE_URL"]
async fn manual_start_rechecks_secondary_product_after_shared_link_change() {
    let f = Fixture::new().await;
    let svc = stock(&f).await;
    let mut layout = map(ORDER, PRINT);
    layout.products = ["PRODUCT", "OTHER"]
        .into_iter()
        .map(|code| mini_rs_erp::core::order_layout::OrderProduct {
            id: code.into(),
            item_code: code.into(),
            product: code.into(),
            frame_product_size_mm: 10.0,
            frame_count: 1,
        })
        .collect();
    f.store.put_map(layout.clone()).await.unwrap();
    sqlx::query(
        "INSERT INTO mini_qolip_set_products
        (set_id,item_code,created_by_role,created_by_ref,created_by_name)
        VALUES ($1,'OTHER','qolipchi','maker','Maker')",
    )
    .bind(SET)
    .execute(&f.pool)
    .await
    .unwrap();
    assert_eq!(
        svc.required_qolips_for_production_map(&layout)
            .await
            .unwrap()
            .len(),
        2
    );
    let pending = start(&svc).await;
    // Change just the effective composition through the same operation as
    // the catalog editor. The physical IDs and primary product stay intact.
    let editor = Principal {
        role: PrincipalRole::Admin,
        ..worker("editor")
    };
    let edit = serde_json::from_value(json!({
        "changes": [{"item_code":"OTHER", "remove":[ONE, TWO]}]
    }))
    .unwrap();
    svc.edit_product_molds(&edit, &editor, true).await.unwrap();
    assert_eq!(
        svc.required_qolips_for_production_map(&layout)
            .await
            .unwrap_err(),
        QolipError::QolipCodeMismatch
    );
    let result = f
        .store
        .put_apparatus_queue_states_with_event_and_progress(&pending)
        .await;
    assert_eq!(result, Err(ProductionMapError::QolipSetChanged));
    assert_rolled_back(&f).await;
    f.cleanup().await;
}

#[tokio::test]
#[ignore = "requires disposable MINI_ERP_TEST_ADMIN_DATABASE_URL"]
async fn concurrent_issues_and_returns_move_one_unit_exactly_once() {
    let f = Fixture::new().await;
    let svc = stock(&f).await;
    let first = prepare(&svc, ONE, "first").await.unwrap().checkout.unwrap();
    let second = prepare(&svc, ONE, "second")
        .await
        .unwrap()
        .checkout
        .unwrap();
    let other = QolipService::new(Arc::new(PostgresQolipStore::new(f.pool.clone())));
    let mut tx = f.pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))")
        .bind(format!("qolip:{ONE}"))
        .execute(&mut *tx)
        .await
        .unwrap();
    let (a, b, ()) = tokio::join!(
        svc.issue_prepared_checkout(first),
        other.issue_prepared_checkout(second),
        release_when_waiting(&f, tx)
    );
    let issued = match (a, b) {
        (Ok(v), Err(QolipError::LocationNotFound)) | (Err(QolipError::LocationNotFound), Ok(v)) => {
            v
        }
        results => panic!("{results:?}"),
    };
    let request = QolipCheckoutReturn {
        checkout_id: issued.id,
        row_letter: "A".into(),
        column_number: Some(1),
    };
    let mut tx = f.pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))")
        .bind(format!("qolip:{ONE}"))
        .execute(&mut *tx)
        .await
        .unwrap();
    let (a, b, ()) = tokio::join!(
        svc.return_checkout(request.clone()),
        other.return_checkout(request),
        release_when_waiting(&f, tx)
    );
    assert!(
        matches!(
            (&a, &b),
            (Ok(_), Err(QolipError::CheckoutNotReturnable))
                | (Err(QolipError::CheckoutNotReturnable), Ok(_))
        ),
        "{a:?} {b:?}"
    );
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM mini_qolip_checkouts WHERE qolip_code=$1 AND status='returned'",
    )
    .bind(ONE)
    .fetch_one(&f.pool)
    .await
    .unwrap();
    assert_eq!(count, 1);
    assert_rolled_back(&f).await;
    f.cleanup().await;
}

async fn release_when_waiting(f: &Fixture, tx: sqlx::Transaction<'_, sqlx::Postgres>) {
    tokio::time::timeout(std::time::Duration::from_secs(15), async {
        loop {
            let waiting: i64 = sqlx::query_scalar(
                "SELECT count(DISTINCT pid) FROM pg_locks
                 WHERE locktype='advisory' AND NOT granted
                   AND database=(SELECT oid FROM pg_database WHERE datname=current_database())",
            )
            .fetch_one(&f.pool)
            .await
            .unwrap();
            if waiting == 2 {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("both clients wait for the mold lock");
    tx.commit().await.unwrap();
}

#[tokio::test]
#[ignore = "requires disposable MINI_ERP_TEST_ADMIN_DATABASE_URL"]
async fn a_catalog_only_member_moved_to_transfer_cannot_be_claimed_at_commit() {
    let f = Fixture::new().await;
    let svc = stock(&f).await;
    sqlx::query("DELETE FROM mini_qolip_locations WHERE qolip_code=$1")
        .bind(TWO)
        .execute(&f.pool)
        .await
        .unwrap();
    let pending = start(&svc).await;
    assert_eq!(pending.qolip_checkouts.len(), 1);
    sqlx::query("INSERT INTO mini_qolip_locations
        (id,block,warehouse,item_code,item_name,qolip_code,size,quantity,
         row_letter,column_number,location_label,inventory_transfer_id)
        VALUES ('transfer','A','Qolip ombori','PRODUCT','Printed product',$1,40,1,'A',1,'A1','pending-transfer')").bind(TWO).execute(&f.pool).await.unwrap();
    let result = f
        .store
        .put_apparatus_queue_states_with_event_and_progress(&pending)
        .await;
    assert_eq!(result, Err(ProductionMapError::QolipInTransfer));
    assert_rolled_back(&f).await;
    f.cleanup().await;
}

#[tokio::test]
#[ignore = "requires disposable MINI_ERP_TEST_ADMIN_DATABASE_URL"]
async fn transfer_after_preparation_rolls_back_the_entire_start() {
    let f = Fixture::new().await;
    let svc = stock(&f).await;
    let pending = start(&svc).await;
    assert_eq!(pending.qolip_checkouts.len(), 2);
    transfer(&f).await;
    let result = f
        .store
        .put_apparatus_queue_states_with_event_and_progress(&pending)
        .await;
    assert_rolled_back(&f).await;
    assert_eq!(result, Err(ProductionMapError::QolipInTransfer));

    sqlx::query("UPDATE mini_qolip_locations SET inventory_transfer_id='' WHERE qolip_code=$1")
        .bind(TWO)
        .execute(&f.pool)
        .await
        .unwrap();
    for _ in 0..2 {
        f.store
            .put_apparatus_queue_states_with_event_and_progress(&pending)
            .await
            .unwrap();
    }
    let counts: (i64, i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM mini_order_run_sessions),
                (SELECT count(*) FROM mini_queue_action_events),
                count(*), count(DISTINCT qolip_code)
         FROM mini_qolip_checkouts WHERE status='open' AND issued_to_ref='print-worker'",
    )
    .fetch_one(&f.pool)
    .await
    .unwrap();
    assert_eq!(counts, (1, 1, 2, 2));
    f.cleanup().await;
}
