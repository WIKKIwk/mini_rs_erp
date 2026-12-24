# Tayyorlov ishlab chiqarishi · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-prep) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/prep.md) · [Kirish va SQL](../trace/prep.md) · [Sinovlar](../coverage/prep.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-PREP-001

[BR-PREP-001](../rules/prep.md#br-prep-001) Material mas’ulini tayinlash va yechish · **IMPLEMENTED** · qisman

- [Admin API](../../../src/http/admin_route_tests/director.rs) `admin_material_responsibilities_are_read_only` — POST va DELETE yopiq, Admin direktor bo‘limini o‘zgartira olmaydi. O‘tdi.
- [Bo‘limlar](../../../src/http/admin_route_tests/preparation_orders.rs) `section_materials_union_for_master_and_single_section_for_director` — ikki bo‘lim, boshqa bo‘lim buyurtmasi, master almashuvi, arxiv va bo‘sh ro‘yxat. PostgreSQL sinovidan o‘tdi.
- [Material filtri](../../../src/db/tests/preparation.rs) `preparation_order_catalog_filters_each_assigned_material` — PostgreSQL sinovidan o‘tdi.
- [`src/core/preparation_tests.rs:3`](../../../src/core/preparation_tests.rs#L3) `preparation_material_responsibility_keys_are_trimmed_and_bounded` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/handlers/preparation/orders_tests.rs:189`](../../../src/http/handlers/preparation/orders_tests.rs#L189) `preparation_order_material_selection_uses_only_assigned_ids` — o‘tdi [E24](../test-runs.md#e24)

**Given** masterda ochiq buyurtma bor, direktor oxirgi mos materialni bo‘limdan olib tashladi

**When** eski ekrandan sarf yuboriladi

**Then** Forbidden, allocation qo‘shilmaydi

## BR-PREP-002

[BR-PREP-002](../rules/prep.md#br-prep-002) Tayyorlov buyurtmasini tanlash · **VERIFIED** · qisman

- [`src/http/admin_route_tests/preparation_orders.rs:1627`](../../../src/http/admin_route_tests/preparation_orders.rs#L1627) `preparation_orders_detail_and_reassignment_recheck_current_master_scope` — DB testi bajarilmadi
- [`tests/preparation_material_estimates.rs:41`](../../../tests/preparation_material_estimates.rs#L41) `repeated_material_layers_are_summed_and_actual_gsm_overrides_density` — o‘tdi [E05](../test-runs.md#e05)
- [`tests/preparation_material_estimates.rs:72`](../../../tests/preparation_material_estimates.rs#L72) `incomplete_or_ambiguous_inputs_never_fall_back_to_entire_order_mass` — o‘tdi [E05](../test-runs.md#e05)
- **Tayanch** [`src/http/handlers/preparation/orders_tests.rs:147`](../../../src/http/handlers/preparation/orders_tests.rs#L147) `preparation_order_cursor_rejects_scope_and_revision_reuse` — o‘tdi [E24](../test-runs.md#e24)
- [`test/preparation_orders_list_test.dart:1577`](../../../../accord_mobile_v2/test/preparation_orders_list_test.dart#L1577) `master permission rejection withdraws previously visible rows` — o‘tdi [V03](../test-runs.md#v03)
- [`src/http/handlers/preparation/orders_tests.rs:23`](../../../src/http/handlers/preparation/orders_tests.rs#L23) `preparation_cache_validates_metadata_and_shares_concurrent_forced_refreshes` — o‘tdi [E24](../test-runs.md#e24)
- [`src/http/handlers/preparation/orders_tests.rs:115`](../../../src/http/handlers/preparation/orders_tests.rs#L115) `preparation_conditional_response_updates_metadata_without_resending_rows` — o‘tdi [E24](../test-runs.md#e24)
- [`src/http/handlers/preparation/orders_tests.rs:63`](../../../src/http/handlers/preparation/orders_tests.rs#L63) `preparation_live_delta_retains_exact_prefix_order_and_changed_positions` — o‘tdi [E24](../test-runs.md#e24)
- [`src/http/handlers/preparation/orders_tests.rs:98`](../../../src/http/handlers/preparation/orders_tests.rs#L98) `preparation_live_replaces_baselines_after_scope_or_server_changes` — o‘tdi [E24](../test-runs.md#e24)
- [`src/http/handlers/preparation/orders_tests.rs:43`](../../../src/http/handlers/preparation/orders_tests.rs#L43) `preparation_live_uses_checkpoints_for_unrelated_production_revisions` — o‘tdi [E24](../test-runs.md#e24)
- [`src/http/handlers/preparation/orders_tests.rs:161`](../../../src/http/handlers/preparation/orders_tests.rs#L161) `preparation_order_query_is_bounded_and_responsibility_scope_is_stable` — o‘tdi [E24](../test-runs.md#e24)

**Tayanch natijasi** Amaldagi kursor 30 dan davom etadi, boshqa versiya 409, yaroqsiz format 400. [`tekshiruv`:149](../../../src/http/handlers/preparation/orders_tests.rs#L149) · [`tekshiruv`:150](../../../src/http/handlers/preparation/orders_tests.rs#L150) · [`tekshiruv`:154](../../../src/http/handlers/preparation/orders_tests.rs#L154)

**Given** mas’uliyat mos va ro‘yxat ochiq

**When** order_kg satrga aylandi va detail so‘raldi

**Then** detail uchun active false, eski kattalikdan sarf hisoblanmaydi

## BR-PREP-003

[BR-PREP-003](../rules/prep.md#br-prep-003) Apparat sozlamasini saqlash · **IMPLEMENTED** · qisman

- [`src/http/admin_route_tests/preparation_apparatus_settings.rs:14`](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14) `preparation_apparatus_settings_persist_for_the_authenticated_master` — ishga tushirilmadi, ignore
- [`src/core/preparation_parts/apparatus_settings.rs:116`](../../../src/core/preparation_parts/apparatus_settings.rs#L116) `preparation_variant_limit_accepts_zero_and_rejects_negative_values` — o‘tdi [E04](../test-runs.md#e04)
- [`test/preparation_apparatus_width_range_test.dart:17`](../../../../accord_mobile_v2/test/preparation_apparatus_width_range_test.dart#L17) `configures the dedicated Rezka widths without an apparatus list` — o‘tdi [V03](../test-runs.md#v03)

**Given** diapazon mavjud, eski mijoz boshqa bitta en jo‘natadi

**When** PUT

**Then** conflict, saqlangan diapazon saqlanadi

## BR-PREP-004

[BR-PREP-004](../rules/prep.md#br-prep-004) Ishchi ochish va tahrirlash · **IMPLEMENTED** · faqat ijobiy misol · ijobiy

- [`src/http/admin_route_tests/preparation_apparatus_settings.rs:14`](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14) `preparation_apparatus_settings_persist_for_the_authenticated_master` — ishga tushirilmadi, ignore
- [`test/preparation_workers_screen_test.dart:23`](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L23) `preparation creates a worker and sets up login from the profile` — o‘tdi [V02](../test-runs.md#v02)

**Given** bir xil request_id va boshqa ism

**When** ikkinchi POST

**Then** conflict, ikkinchi membership yo‘q

## BR-PREP-005

[BR-PREP-005](../rules/prep.md#br-prep-005) Ishchi loginini boshqarish · **IMPLEMENTED** · qisman

- [`src/http/admin_route_tests/preparation_apparatus_settings.rs:14`](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14) `preparation_apparatus_settings_persist_for_the_authenticated_master` — ishga tushirilmadi, ignore
- [`test/preparation_workers_screen_test.dart:23`](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L23) `preparation creates a worker and sets up login from the profile` — o‘tdi [V02](../test-runs.md#v02)

**Given** telefon o‘zgardi, sessiya saqlagichi xato qaytaradi

**When** PATCH qayta yuboriladi

**Then** credential va kod o‘chgan, telefon yangi qiymatda, takror PATCH no-op. UNKNOWN — eski token haqiqiy qoladimi. Izolyatsiyalangan testda avvalgi tokenning faqat shu akkauntga tegishli o‘qish natijasi qayd etiladi

## BR-PREP-006

[BR-PREP-006](../rules/prep.md#br-prep-006) Ishchini kesimga o‘tkazish · **IMPLEMENTED** · qisman

- [`test/preparation_workers_screen_test.dart:23`](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L23) `preparation creates a worker and sets up login from the profile` — o‘tdi [V02](../test-runs.md#v02)

**Given** faol kesim bor, master bir xil qiymatni ikki marta yubordi

**When** so‘ng boshqa apparatni tanladi

**Then** birinchilari no-op, o‘zgarish conflict

## BR-PREP-007

[BR-PREP-007](../rules/prep.md#br-prep-007) Jamoa ishchisi va masterini almashtirish · **IMPLEMENTED** · qisman · parallel holat yo‘q

- [`src/http/admin_route_tests/preparation_apparatus_settings.rs:14`](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L14) `preparation_apparatus_settings_persist_for_the_authenticated_master` — ishga tushirilmadi, ignore
- [`test/preparation_workers_screen_test.dart:250`](../../../../accord_mobile_v2/test/preparation_workers_screen_test.dart#L250) `admin attaches an existing worker from the preparation teams tab` — o‘tdi [V02](../test-runs.md#v02)

**Given** ikkita admin eski master X ni turli masterga almashtirmoqchi

**When** bir xil expected_master bilan parallel PUT

**Then** lockdan keyin bittasi conflict, birinchi yozuv qoladi

## BR-PREP-008

[BR-PREP-008](../rules/prep.md#br-prep-008) Seriyo ochish, nomlash va o‘chirish · **IMPLEMENTED** · qisman

- [`tests/preparation_material_management.rs:57`](../../../tests/preparation_material_management.rs#L57) `own_material_list_rename_and_safe_delete` — ishga tushirilmadi, ignore
- [`test/preparation_material_management_test.dart:135`](../../../../accord_mobile_v2/test/preparation_material_management_test.dart#L135) `new seriyo is created in an assigned warehouse $assigned` — o‘tdi [V02](../test-runs.md#v02)
- [`test/preparation_material_management_test.dart:212`](../../../../accord_mobile_v2/test/preparation_material_management_test.dart#L212) `rename prefilled own material, duplicate=$duplicate` — o‘tdi [V02](../test-runs.md#v02)
- [`test/preparation_material_management_test.dart:464`](../../../../accord_mobile_v2/test/preparation_material_management_test.dart#L464) `other role cannot list or mutate Tayyorlov materials: $role` — o‘tdi [V02](../test-runs.md#v02)

**Given** egasi bir vaqtda nomni almashtiradi va formula saqlaydi

**When** ikkala transaction tugaydi

**Then** yakunda bir item_code, ombordagi miqdor o‘zgarmaydi. UNKNOWN — parallel saqlash eski nomni qayta kirita oladimi. mini_items va yangi retseptdagi nomlar har ikki commit tartibida qayd etiladi

## BR-PREP-009

[BR-PREP-009](../rules/prep.md#br-prep-009) Material omborlarini tanlash · **IMPLEMENTED** · qisman

- [`tests/preparation_material_management.rs:57`](../../../tests/preparation_material_management.rs#L57) `own_material_list_rename_and_safe_delete` — ishga tushirilmadi, ignore
- [`src/db/tests/preparation.rs:98`](../../../src/db/tests/preparation.rs#L98) `preparation_material_warehouse_options_are_fresh_and_owner_scoped` — DB testi bajarilmadi
- [`test/preparation_material_management_test.dart:351`](../../../../accord_mobile_v2/test/preparation_material_management_test.dart#L351) `three-dot warehouse editing uses exclusive choices, blocked=$blocked` — o‘tdi [V02](../test-runs.md#v02)

**Given** ombor biriktiruvi bekor qilingan

**When** eski kalit bilan va kalitsiz bir xil PATCH solishtiriladi

**Then** mos request_id birinchi javobni qaytaradi, yangi ombor biriktirmaydi. Kalitsiz urinish joriy doiradan tashqaridagi yangi tanlovni qabul qilmaydi, avvalgi qoldiqlar o‘zgarmaydi

## BR-PREP-010

[BR-PREP-010](../rules/prep.md#br-prep-010) Ichki omborni boshqarish · **IMPLEMENTED** · qisman

- [`src/core/preparation_tests.rs:47`](../../../src/core/preparation_tests.rs#L47) `preparation_child_warehouse_names_are_validated` — o‘tdi [E04](../test-runs.md#e04)
- [`tests/preparation_warehouse_management.rs:40`](../../../tests/preparation_warehouse_management.rs#L40) `preparation_warehouse_ownership_atomicity_stock_and_rename` — ishga tushirilmadi, ignore
- [`test/preparation_warehouse_management_test.dart:89`](../../../../accord_mobile_v2/test/preparation_warehouse_management_test.dart#L89) `long press renames own child and refreshes selected warehouse` — o‘tdi [V02](../test-runs.md#v02)

**Given** qolip mavjud ichki ombor

**When** nomi almashtiriladi

**Then** conflict, parent va assignment eski nomda

## BR-PREP-011

[BR-PREP-011](../rules/prep.md#br-prep-011) Kirim va GScale oddiy kirimi · **IMPLEMENTED** · qisman · istisno qisman

- [`src/db/tests/preparation.rs:1375`](../../../src/db/tests/preparation.rs#L1375) `preparation_child_warehouse_receipt_lands_in_child` — DB testi bajarilmadi
- [`test/preparation_test.dart:143`](../../../../accord_mobile_v2/test/preparation_test.dart#L143) `GScale simple receipt uses its isolated endpoint` — o‘tdi [V03](../test-runs.md#v03)
- [`test/preparation_scale_receipt_test.dart:128`](../../../../accord_mobile_v2/test/preparation_scale_receipt_test.dart#L128) `explicit scale destination overrides saved default warehouse` — o‘tdi [V03](../test-runs.md#v03)

**Given** kirim muvaffaqiyatli, javob yo‘qoldi, ombor biriktiruvi olib tashlandi

**When** ikki yo‘lga o‘zining avvalgi kaliti qaytariladi

**Then** oddiy yo‘l amaldagi tayinlov yo‘qligi bilan rad etiladi, GScale yo‘li avvalgi receipt ni qaytaradi. Ikkala omborda ham miqdor ikkinchi marta oshmaydi

## BR-PREP-012

[BR-PREP-012](../rules/prep.md#br-prep-012) Transferni tayyorlovga qabul qilish · **IMPLEMENTED** · qisman

- [`tests/raw_material_paddons.rs:52`](../../../tests/raw_material_paddons.rs#L52) `both_roles_receive_only_their_paddons_and_read_live_stock` — ishga tushirilmadi, ignore
- [`src/db/postgres_preparation/history_tests.rs:6`](../../../src/db/postgres_preparation/history_tests.rs#L6) `preparation_history_pages_scoped_movements_and_groups_transfer_receipts` — DB testi bajarilmadi

**Given** qulfni kutganda bitta lot band qilindi, boshqa biri pending

**When** accept

**Then** qayta o‘qishda ham pending qolgan lot uchun bir receipt va operation yoziladi, band bo‘lgan lot qayta qabul qilinmaydi, transfer ID o‘zgarmaydi

## BR-PREP-013

[BR-PREP-013](../rules/prep.md#br-prep-013) Kirimni qaytarish · **IMPLEMENTED** · qisman

- [`src/db/tests/preparation.rs:662`](../../../src/db/tests/preparation.rs#L662) `preparation_receipt_reversal_is_append_only_and_guarded` — DB testi bajarilmadi
- [`tests/preparation_warehouse_management.rs:40`](../../../tests/preparation_warehouse_management.rs#L40) `preparation_warehouse_ownership_atomicity_stock_and_rename` — ishga tushirilmadi, ignore
- [`test/preparation_test.dart:161`](../../../../accord_mobile_v2/test/preparation_test.dart#L161) `receipt reversal uses its dedicated preparation endpoint` — o‘tdi [V03](../test-runs.md#v03)
- [`test/preparation_test.dart:184`](../../../../accord_mobile_v2/test/preparation_test.dart#L184) `receipt history long press exposes cancellation action` — o‘tdi [V03](../test-runs.md#v03)

**Given** bo‘lingan stock yana asl kg ga tenglashgan

**When** master kirimni qaytaradi

**Then** split izi bloklaydi, reversal qo‘shilmaydi

## BR-PREP-014

[BR-PREP-014](../rules/prep.md#br-prep-014) Tayyorlov sarfini ajratish · **IMPLEMENTED** · qisman · istisno qisman

- [`src/core/preparation_tests.rs:23`](../../../src/core/preparation_tests.rs#L23) `preparation_decimal_and_rounding_are_exact` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/preparation_tests.rs:66`](../../../src/core/preparation_tests.rs#L66) `preparation_recipe_rejects_duplicate_and_invalid_percent` — o‘tdi [E04](../test-runs.md#e04)
- [`src/db/tests/preparation.rs:289`](../../../src/db/tests/preparation.rs#L289) `preparation_postgres_partial_fifo_atomic_retry_concurrency_and_scope` — DB testi bajarilmadi
- [`test/preparation_order_consumption_test.dart:28`](../../../../accord_mobile_v2/test/preparation_order_consumption_test.dart#L28) `order consumption reviews only spendable Seriyo and retries the same command` — o‘tdi [V01](../test-runs.md#v01)
- [`test/preparation_test.dart:104`](../../../../accord_mobile_v2/test/preparation_test.dart#L104) `exact KG calculation shares ERP precision and rounding` — o‘tdi [V03](../test-runs.md#v03)

**Given** 100 kg li released buyurtma, ikkita turli kod, yetarli qoldiq, oldingi sarf yo‘q

**When** 70% va 60% bilan quantities va mos expected_order_kg li saqlash chaqiriladi

**Then** validator 70 kg va 60 kg ni alohida hisoblaydi, jami 130% bo‘lgani uchun o‘zi rad etmaydi. Umumiy limit talabi UNKNOWN

## BR-PREP-015

[BR-PREP-015](../rules/prep.md#br-prep-015) Tayyorlov so‘rovini tiklash · **VERIFIED** · qisman

- [`src/db/tests/preparation.rs:289`](../../../src/db/tests/preparation.rs#L289) `preparation_postgres_partial_fifo_atomic_retry_concurrency_and_scope` — DB testi bajarilmadi
- **Tayanch** [`test/preparation_test.dart:116`](../../../../accord_mobile_v2/test/preparation_test.dart#L116) `receipt retry survives lost response and keeps request id` — o‘tdi [V03](../test-runs.md#v03)
- [`test/preparation_test.dart:210`](../../../../accord_mobile_v2/test/preparation_test.dart#L210) `insufficient stock response is displayed and is not left pending` — o‘tdi [V03](../test-runs.md#v03)
- [`test/preparation_test.dart:228`](../../../../accord_mobile_v2/test/preparation_test.dart#L228) `pending commands are isolated by account` — o‘tdi [V03](../test-runs.md#v03)
- [`test/preparation_test.dart:472`](../../../../accord_mobile_v2/test/preparation_test.dart#L472) `parallel client saves are blocked and auth errors preserve retry state` — o‘tdi [V03](../test-runs.md#v03)

**Tayanch natijasi** Javob yo‘qolganda pending saqlanadi. Takrorning body si oldingiga teng, muvaffaqiyatdan so‘ng pending tozalanadi. [`tekshiruv`:131](../../../../accord_mobile_v2/test/preparation_test.dart#L131) · [`tekshiruv`:138](../../../../accord_mobile_v2/test/preparation_test.dart#L138) · [`tekshiruv`:139](../../../../accord_mobile_v2/test/preparation_test.dart#L139)

**Given** server commit qildi, qurilma pendingni o‘chira olmadi

**When** akkaunt o‘zgarmasdan qayta yuboriladi

**Then** response qaytadi, ikkinchi allocation yo‘q

## BR-PREP-016

[BR-PREP-016](../rules/prep.md#br-prep-016) Tayyorlov zaxirasi va harakatlarini ko‘rish · **IMPLEMENTED** · qisman

- [`src/db/tests/preparation.rs:143`](../../../src/db/tests/preparation.rs#L143) `preparation_material_stock_lists_scoped_lots_and_untruncated_ledger_totals` — DB testi bajarilmadi
- [`src/db/tests/preparation.rs:872`](../../../src/db/tests/preparation.rs#L872) `preparation_snapshot_lists_shared_raw_catalog_and_balances` — DB testi bajarilmadi
- [`src/db/postgres_preparation/history_tests.rs:6`](../../../src/db/postgres_preparation/history_tests.rs#L6) `preparation_history_pages_scoped_movements_and_groups_transfer_receipts` — DB testi bajarilmadi
- [`test/preparation_test.dart:357`](../../../../accord_mobile_v2/test/preparation_test.dart#L357) `warehouse list and detail refresh automatically after kirim` — o‘tdi [V03](../test-runs.md#v03)

**Given** birinchi sahifadan keyin ombor umumiyga aylandi

**When** keyingi offset so‘raladi

**Then** scope qayta hisoblanadi, oldingi huquq yetarli emas
