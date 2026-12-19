use super::*;
use std::sync::atomic::Ordering::Relaxed;

async fn full(pool: &PgPool) -> Vec<ProductionMapDefinition> {
    sqlx::query_scalar::<_, serde_json::Value>(
        "SELECT map_json FROM mini_production_maps ORDER BY updated_at DESC, id ASC",
    )
    .fetch_all(pool)
    .await
    .unwrap()
    .into_iter()
    .filter_map(|json| serde_json::from_value(json).ok())
    .collect()
}

#[tokio::test]
async fn map_payloads_follow_versions_not_timestamps_or_scope_membership() {
    let (pool, store, admin, name) = fixture().await;
    let first = alternative_map();
    let mut peer = old_map();
    peer.id = "zakaz-peer".into();
    store.put_map(first.clone()).await.unwrap();
    store.put_map(peer.clone()).await.unwrap();
    let count = || store.map_snapshot.payloads.load(Relaxed);
    assert_eq!(store.maps().await.unwrap(), full(&pool).await);
    assert_eq!(count(), 2);
    let ids = [first.id.clone()];
    assert_eq!(
        store
            .maps_for_snapshot_scope(&[], &ids)
            .await
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        store.maps_for_apparatus(CUT2).await.unwrap()[0].id,
        first.id
    );
    assert_eq!(store.order_catalog_maps().await.unwrap(), full(&pool).await);
    // Ties, metadata-only writes, explicit attempts to stamp an old key.
    sqlx::query("UPDATE mini_production_maps SET updated_at = now(), map_json = map_json, map_payload_version = 0")
        .execute(&pool).await.unwrap();
    assert_eq!(store.maps().await.unwrap(), full(&pool).await);
    assert_eq!(count(), 2);
    let edit = "UPDATE mini_production_maps SET map_json = jsonb_set(map_json, '{title}', to_jsonb($2::text)) WHERE id=$1";
    let mut tx = pool.begin().await.unwrap();
    sqlx::query(edit)
        .bind(&first.id)
        .bind("rolled back")
        .execute(&mut *tx)
        .await
        .unwrap();
    assert_eq!(store.maps().await.unwrap(), full(&pool).await);
    tx.rollback().await.unwrap();
    assert_eq!(store.maps().await.unwrap(), full(&pool).await);
    assert_eq!(count(), 2);

    // The lower version commits later, on a different row.
    let mut tx = pool.begin().await.unwrap();
    sqlx::query(edit)
        .bind(&first.id)
        .bind("late")
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query(edit)
        .bind(&peer.id)
        .bind("early")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(store.maps().await.unwrap(), full(&pool).await);
    assert_eq!(count(), 3);
    tx.commit().await.unwrap();
    assert_eq!(store.maps().await.unwrap(), full(&pool).await);
    assert_eq!(count(), 4);
    store.delete_map(&peer.id).await.unwrap();
    assert_eq!(store.maps().await.unwrap(), full(&pool).await);
    assert_eq!(count(), 4);
    peer.title = "replacement".into();
    store.put_map(peer).await.unwrap();
    assert_eq!(store.maps().await.unwrap(), full(&pool).await);
    assert_eq!(count(), 5);
    let mut changed = old_map();
    changed.title = "new assignment".into();
    store.put_map(changed).await.unwrap();
    assert!(store.maps_for_apparatus(CUT2).await.unwrap().is_empty());
    assert_eq!(store.maps().await.unwrap(), full(&pool).await);
    assert_eq!(count(), 6);
    cleanup(pool, store, admin, name).await;
}

#[tokio::test]
async fn map_payloads_keep_pinned_page_and_peer_reads_independent_of_commit_order() {
    let (pool, store, admin, name) = fixture().await;
    let pages = crate::db::order_page_snapshot::OrderPageDatabase::new(&pool);
    let mut map = alternative_map();
    store.put_map(map.clone()).await.unwrap();
    let ids = [map.id.clone()];
    let older = pages.begin().await.unwrap();
    let reader = older.production_maps();
    let before = reader.order_catalog_maps().await.unwrap();
    let original = reader.order_snapshot_maps(&ids).await.unwrap().unwrap();
    assert_eq!(before[0].title, map.title);
    map.title = "edited while pinned".into();
    store.put_map(map.clone()).await.unwrap();
    let newer = pages.begin().await.unwrap();
    let second = newer.production_maps();
    assert_eq!(
        second.order_catalog_maps().await.unwrap()[0].title,
        map.title
    );
    assert_eq!(
        second.order_snapshot_maps(&ids).await.unwrap().unwrap().0[0].title,
        map.title
    );
    assert_eq!(reader.order_catalog_maps().await.unwrap(), before);
    assert_eq!(
        reader.order_snapshot_maps(&ids).await.unwrap().unwrap(),
        original
    );
    older.finish().await.unwrap();
    assert_eq!(
        second.order_catalog_maps().await.unwrap(),
        full(&pool).await
    );
    newer.finish().await.unwrap();
    let count = second.map_snapshot.payloads.load(Relaxed);
    let last = pages.begin().await.unwrap();
    assert_eq!(
        last.production_maps().order_catalog_maps().await.unwrap(),
        full(&pool).await
    );
    assert_eq!(second.map_snapshot.payloads.load(Relaxed), count);
    last.finish().await.unwrap();
    drop((reader, second, newer, older, last, pages));
    cleanup(pool, store, admin, name).await;
}
