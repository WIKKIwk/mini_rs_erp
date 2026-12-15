# Retsept va reja · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-formula) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/formula.md) · [Kirish va SQL](../trace/formula.md) · [Sinovlar](../coverage/formula.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-FORMULA-001

[BR-FORMULA-001](../rules/formula.md#br-formula-001) Retsept kutubxonasi va buyurtma doirasi · **IMPLEMENTED** · qisman

- [`tests/preparation_formula_orders.rs:52`](../../../tests/preparation_formula_orders.rs#L52) `formula_orders_scope_edit_delete_and_shared_product` — kompilyatsiya to‘xtadi, E0063 [E12](../test-runs.md#e12)
- [`src/db/postgres_preparation/formula_live.rs:196`](../../../src/db/postgres_preparation/formula_live.rs#L196) `resumes_only_the_owners_changed_products_and_resets_after_a_gap` — o‘tdi [E06](../test-runs.md#e06)
- [`src/db/postgres_preparation/formula_live_postgres_tests.rs:27`](../../../src/db/postgres_preparation/formula_live_postgres_tests.rs#L27) `formula_library_commit_patches_both_lists_and_tracks_shared_recipe_orders` — ishga tushirilmadi, ignore
- [`test/preparation_formula_library_test.dart:43`](../../../../accord_mobile_v2/test/preparation_formula_library_test.dart#L43) `both tabs reuse one snapshot and apply live patches across reconnects` — o‘tdi [V02](../test-runs.md#v02)
- [`test/preparation_formula_catalog_test.dart:732`](../../../../accord_mobile_v2/test/preparation_formula_catalog_test.dart#L732) `an account change clears formulas and discards an in-flight read` — o‘tdi [V02](../test-runs.md#v02)

**Given** orderda joriy qatlam bor, eski andoza boshqa materialga mos

**When** formula-orders qayta olinadi

**Then** andoza joriy qatlamni almashtirmaydi, saved satri alohida

## BR-FORMULA-002

[BR-FORMULA-002](../rules/formula.md#br-formula-002) Shnek tarkibini yozish va o‘chirish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/core/preparation_tests.rs:84`](../../../src/core/preparation_tests.rs#L84) `preparation_formula_sorts_alphabetically_and_validates` — o‘tdi [E04](../test-runs.md#e04)
- [`tests/preparation_formula_orders.rs:52`](../../../tests/preparation_formula_orders.rs#L52) `formula_orders_scope_edit_delete_and_shared_product` — kompilyatsiya to‘xtadi, E0063 [E12](../test-runs.md#e12)
- [`test/preparation_formula_orders_test.dart:456`](../../../../accord_mobile_v2/test/preparation_formula_orders_test.dart#L456) `same formula name in two material scopes deletes only selected scope` — o‘tdi [V02](../test-runs.md#v02)
- [`test/preparation_formula_orders_test.dart:500`](../../../../accord_mobile_v2/test/preparation_formula_orders_test.dart#L500) `orphan legacy formulas can be viewed, edited and deleted by exact identity` — o‘tdi [V02](../test-runs.md#v02)

**Tayanch natijasi** Tasdiqlangan tarkibdagi material kodlari A, keyin B tartibiga keladi. [`tekshiruv`:104](../../../src/core/preparation_tests.rs#L104) · [`tekshiruv`:105](../../../src/core/preparation_tests.rs#L105)

**Given** bitta kod asosda va additive sifatida, har ikkala foiz chegarada

**When** normalizatsiya

**Then** turli juftlar alohida, bir tur ichidagi takror rad

## BR-FORMULA-003

[BR-FORMULA-003](../rules/formula.md#br-formula-003) Komplekt va variantni nomlash · **IMPLEMENTED** · qisman

- [`tests/preparation_formula_sets.rs:47`](../../../tests/preparation_formula_sets.rs#L47) `formula_sets_backfill_identity_names_scopes_and_concurrent_creation` — kompilyatsiya to‘xtadi, E0063 [E12](../test-runs.md#e12)
- [`tests/preparation_formula_variants.rs:39`](../../../tests/preparation_formula_variants.rs#L39) `variant_names_are_required_and_normalized` — kompilyatsiya to‘xtadi, E0063 [E07](../test-runs.md#e07)
- [`tests/preparation_formula_variants.rs:73`](../../../tests/preparation_formula_variants.rs#L73) `named_variants_persist_empty_and_isolate_screws_and_shares` — kompilyatsiya to‘xtadi, E0063 [E07](../test-runs.md#e07)
- [`test/preparation_formula_variants_test.dart:195`](../../../../accord_mobile_v2/test/preparation_formula_variants_test.dart#L195) `cancel creates nothing and uncertain creation retries the same request` — o‘tdi [V02](../test-runs.md#v02)
- [`test/preparation_formula_variant_actions_test.dart:159`](../../../../accord_mobile_v2/test/preparation_formula_variant_actions_test.dart#L159) `long press renames the same variant for this order` — o‘tdi [V02](../test-runs.md#v02)

**Given** create javobi yo‘qoldi, shu variant boshqa telefonda qayta nomlandi

**When** asl request_id va ilk nom bilan takror

**Then** request_name mos bo‘lsa yangi variant yaratilmaydi

## BR-FORMULA-004

[BR-FORMULA-004](../rules/formula.md#br-formula-004) Variantni tanlash va orderdan olib tashlash · **IMPLEMENTED** · qisman

- [`tests/preparation_formula_variants.rs:73`](../../../tests/preparation_formula_variants.rs#L73) `named_variants_persist_empty_and_isolate_screws_and_shares` — kompilyatsiya to‘xtadi, E0063 [E07](../test-runs.md#e07)
- [`test/preparation_formula_variant_actions_test.dart:191`](../../../../accord_mobile_v2/test/preparation_formula_variant_actions_test.dart#L191) `deletion persists only for the selected order` — o‘tdi [V02](../test-runs.md#v02)
- [`test/preparation_formula_variant_actions_test.dart:248`](../../../../accord_mobile_v2/test/preparation_formula_variant_actions_test.dart#L248) `account switch cannot remove a formula from the previous order` — o‘tdi [V02](../test-runs.md#v02)

**Given** tarkib o‘zgargan, eski recipe_key saqlangan

**When** variant yangidan tanlanadi

**Then** conflict, transaction eski tanlovni bosmaydi

## BR-FORMULA-005

[BR-FORMULA-005](../rules/formula.md#br-formula-005) Shnek ulushi va qo‘shimchalarni taqsimlash · **IMPLEMENTED** · qisman · istisno qisman

- [`tests/preparation_screw_shares.rs:32`](../../../tests/preparation_screw_shares.rs#L32) `screw_shares_require_exact_hundred_and_unique_names` — kompilyatsiya to‘xtadi, E0063 [E07](../test-runs.md#e07)
- [`tests/preparation_screw_shares.rs:61`](../../../tests/preparation_screw_shares.rs#L61) `screw_shares_migrate_persist_scope_and_update_atomically` — kompilyatsiya to‘xtadi, E0063 [E07](../test-runs.md#e07)
- [`test/preparation_screw_shares_test.dart:87`](../../../../accord_mobile_v2/test/preparation_screw_shares_test.dart#L87) `three screw shares save as one recipe and survive reload (saved=$savedOnly)` — o‘tdi [V01](../test-runs.md#v01)
- [`test/preparation_screw_shares_test.dart:202`](../../../../accord_mobile_v2/test/preparation_screw_shares_test.dart#L202) `incomplete allocation hides every screw kg and failed save keeps the editor` — o‘tdi [V01](../test-runs.md#v01)

**Given** pinned va katalogda bir xil variant, qo‘shimchalar bor

**When** orderga bo‘sh additives yuboriladi

**Then** faqat order qo‘shimchasi tozalanadi, katalog o‘zgarmaydi

## BR-FORMULA-006

[BR-FORMULA-006](../rules/formula.md#br-formula-006) Boshqa retseptdan foydalanish · **IMPLEMENTED** · qisman

- [`tests/preparation_formula_variants.rs:57`](../../../tests/preparation_formula_variants.rs#L57) `formula_reuse_requires_source_and_target_scope` — kompilyatsiya to‘xtadi, E0063 [E07](../test-runs.md#e07)
- [`tests/preparation_formula_variants.rs:73`](../../../tests/preparation_formula_variants.rs#L73) `named_variants_persist_empty_and_isolate_screws_and_shares` — kompilyatsiya to‘xtadi, E0063 [E07](../test-runs.md#e07)
- [`test/preparation_formula_reuse_test.dart:156`](../../../../accord_mobile_v2/test/preparation_formula_reuse_test.dart#L156) `shared product picker searches complete recipes and reuses one in the target scope` — o‘tdi [V02](../test-runs.md#v02)
- [`test/preparation_formula_reuse_test.dart:236`](../../../../accord_mobile_v2/test/preparation_formula_reuse_test.dart#L236) `selection from an old account cannot be reused in the new account` — o‘tdi [V02](../test-runs.md#v02)

**Given** ikki oynadan bir xil source va target, biri orderli, ikkinchisi ordersiz

**When** parallel reuse

**Then** bir targetga bitta katalog nusxasi, manbaga deterministik kalit. Orderda avvalgi tanlov yoki mos variant tiklanadi, ro‘yxatda ayni nusxa ikki marta chiqmaydi

## BR-FORMULA-007

[BR-FORMULA-007](../rules/formula.md#br-formula-007) Retseptning hisobiy kg qiymatini ko‘rsatish · **VERIFIED** · qisman

- **Tayanch** [`test/preparation_formula_estimates_test.dart:83`](../../../../accord_mobile_v2/test/preparation_formula_estimates_test.dart#L83) `estimated kg display rounds hundredths without a false zero` — o‘tdi [V01](../test-runs.md#v01)
- [`test/preparation_formula_estimates_test.dart:90`](../../../../accord_mobile_v2/test/preparation_formula_estimates_test.dart#L90) `additives take their share of the finished mixture` — o‘tdi [V01](../test-runs.md#v01)
- [`test/preparation_formula_estimates_test.dart:114`](../../../../accord_mobile_v2/test/preparation_formula_estimates_test.dart#L114) `master recipe apportions the residual mass to all screws` — o‘tdi [V01](../test-runs.md#v01)
- [`test/preparation_formula_estimates_test.dart:173`](../../../../accord_mobile_v2/test/preparation_formula_estimates_test.dart#L173) `unavailable estimate keeps percentages and does not use overall order kg ($failed)` — o‘tdi [V01](../test-runs.md#v01)
- [`test/preparation_screw_shares_test.dart:72`](../../../../accord_mobile_v2/test/preparation_screw_shares_test.dart#L72) `nested shares round once and require both levels to be valid` — o‘tdi [V01](../test-runs.md#v01)

**Tayanch natijasi** 82.496400 ko‘rsatishda 82.50 ga yaxlitlanadi, 0.000001 uchun < 0.01 chiqadi. [`tekshiruv`:85](../../../../accord_mobile_v2/test/preparation_formula_estimates_test.dart#L85) · [`tekshiruv`:87](../../../../accord_mobile_v2/test/preparation_formula_estimates_test.dart#L87)

**Given** qo‘shimchasiz asos 0.000001 kg, ikkita shnekning har biri 50%

**When** V2 hisoblash funksiyasi massa va musbat ulushning ko‘rinishini chiqaradi

**Then** qoldiqlar teng bo‘lgani uchun birinchi shnekka 0.000001 kg, ikkinchisiga 0 kg, jami 0.000001 kg. Musbat qiymat ekranda < 0.01

## BR-FORMULA-008

[BR-FORMULA-008](../rules/formula.md#br-formula-008) Rulon retseptini tarixga bog‘lash · **IMPLEMENTED** · qisman

- [`tests/preparation_formula_traceability.rs:22`](../../../tests/preparation_formula_traceability.rs#L22) `preparation_formula_recipe_survives_edits_and_follows_each_roll_and_history` — kompilyatsiya to‘xtadi, E0063 [E12](../test-runs.md#e12)
- [`test/preparation_formula_start_test.dart:132`](../../../../accord_mobile_v2/test/preparation_formula_start_test.dart#L132) `formula library management does not offer order receipt start` — o‘tdi [V02](../test-runs.md#v02)
- [`test/preparation_formula_traceability_test.dart:46`](../../../../accord_mobile_v2/test/preparation_formula_traceability_test.dart#L46) `formula receipt sends its recipe identity with the batch start` — o‘tdi [V02](../test-runs.md#v02)
- [`test/preparation_formula_traceability_test.dart:69`](../../../../accord_mobile_v2/test/preparation_formula_traceability_test.dart#L69) `print history displays the recipe frozen for the printed roll` — o‘tdi [V02](../test-runs.md#v02)

**Given** snapshot olindi, faol batch to‘qnashuvi yuz berdi

**When** start rad etiladi

**Then** formula selection tranzaksiyasi avval saqlanadi, yangi batch yozilmaydi va faol batchning order_assignment nusxasi o‘zgarmaydi
