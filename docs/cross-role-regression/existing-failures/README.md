# Yangi sinovlardan avvalgi xatolar

## F3 · CR-DETAIL-003

**Holat CONFLICT.** E02 va alohida E02R da ayni natija. Cut biriktirilgan aparatchi boshqa texnologiyadagi buyurtma tafsilotini `show_all` yoqilgan holda so‘raganda [testdagi 301-qator](../../../tests/worker_queue_window/worker_list.rs#L301) 200 kutadi, router 403 va `{"error":"forbidden"}` qaytaradi. Avvalgi o‘z apparati va `show_all` o‘chiq holatidagi assertlar o‘tgan. Keyingi assertlar bajarilmagan.

```sh
MOBILE_API_CALCULATE_ORDER_STORE_PATH=:memory: MOBILE_API_CALCULATE_MATERIAL_STORE_PATH=:memory: \
  accord-ssd erp cargo test --offline --locked --features verification --test worker_queue_window -- page_stream::worker_list::worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order --exact
```

```text
tests/worker_queue_window/worker_list.rs:301:5
assertion left == right failed: {"error":"forbidden"}
  left: 403
 right: 200
```

Ishlab chiqarish ruxsati ham, eski test kutgan qiymat ham saqlandi. [Q9](../../cross-role-matrix/open-questions/README.md#q9) hal qilinmaguncha qaysi tomonni o‘zgartirish noma’lum.

## E03 · SQLite

`http::admin_route_tests::rezka_master::rezka_master_login_grants_only_cut_apparatus_and_scoped_routes` dastlab `src/store/calculate_order_store.rs:30` dagi `calculate order sqlite store unavailable: store failed` bilan to‘xtadi. Birinchi tanlovda 9/10. Xuddi shu binar va filtrlar bitta oqimda 10/10. Ikkala tanlovda ham hisoblashning SQLite yo‘llari `:memory:` edi. Bu takrorlanmagan fixture xatosi. Ildiz sababi tasdiqlanmagan. Dastlabki va takroriy ijrolar [alohida qayd etilgan](../test-execution.csv).
