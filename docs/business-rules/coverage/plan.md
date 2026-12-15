# Hisob andozasi va birgalikdagi bosma · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-plan) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/plan.md) · [Kirish va SQL](../trace/plan.md) · [Sinovlar](../coverage/plan.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-PLAN-001

[BR-PLAN-001](../rules/plan.md#br-plan-001) Hisob andozasini o‘qish va qayta ishlatish · **VERIFIED** · qisman · doira qisman

- **Tayanch** [`src/http/calculate_route_tests.rs:201`](../../../src/http/calculate_route_tests.rs#L201) `calculate_orders_round_trip_on_server_without_kg` — o‘tdi [E18](../test-runs.md#e18)
- [`src/http/calculate_route_tests.rs:398`](../../../src/http/calculate_route_tests.rs#L398) `calculate_orders_reject_supplier` — o‘tdi [E18](../test-runs.md#e18)
- [`src/store/calculate_order_store/tests.rs:524`](../../../src/store/calculate_order_store/tests.rs#L524) `sales_can_read_admin_templates_and_their_images_without_mutating_them` — o‘tdi [E18](../test-runs.md#e18)
- [`src/store/calculate_order_store/tests.rs:564`](../../../src/store/calculate_order_store/tests.rs#L564) `brigader_quick_orders_share_admin_telegram_and_staff_templates_without_reassigning_owners` — o‘tdi [E18](../test-runs.md#e18)
- [`src/db/tests/calculate_order.rs:8`](../../../src/db/tests/calculate_order.rs#L8) `postgres_calculate_reuse_follows_item_rename_and_recovers_only_linked_orders` — DB testi bajarilmadi
- [`test/admin_calculate_order_store_test.dart:118`](../../../../accord_mobile_v2/test/admin_calculate_order_store_test.dart#L118) `account switch reloads archive and ignores an older pending response` — o‘tdi [V07](../test-runs.md#v07)

**Tayanch natijasi** Ro‘yxatga qaytgan andozaning chiqindi foizi 3, mijoz kodi CUST-001 va kg qiymati 999. [`tekshiruv`:254](../../../src/http/calculate_route_tests.rs#L254) · [`tekshiruv`:256](../../../src/http/calculate_route_tests.rs#L256) · [`tekshiruv`:258](../../../src/http/calculate_route_tests.rs#L258)

**Given** ikki mijozda bir xil kod bor, tanlangan mijoz andozasining manbasi o‘chgan, shu mijozning bitta saqlangan oldingi order snapshoti mavjud

**When** customer_ref bilan reuse so‘raladi

**Then** begona mijoz va o‘chgan manba tanlanmaydi, mos order snapshoti va from_order belgisi qaytadi

## BR-PLAN-002

[BR-PLAN-002](../rules/plan.md#br-plan-002) Tezkor andozani saqlash · **VERIFIED** · qisman · parallel holat qisman

- **Tayanch** [`src/http/calculate_route_tests.rs:201`](../../../src/http/calculate_route_tests.rs#L201) `calculate_orders_round_trip_on_server_without_kg` — o‘tdi [E18](../test-runs.md#e18)
- [`src/core/calculate_orders_tests.rs:44`](../../../src/core/calculate_orders_tests.rs#L44) `print_val_size_must_be_finite_and_positive` — o‘tdi [E18](../test-runs.md#e18)
- [`src/core/calculate_orders_tests.rs:58`](../../../src/core/calculate_orders_tests.rs#L58) `rejects_partially_filled_optional_layer` — o‘tdi [E18](../test-runs.md#e18)
- [`src/store/calculate_order_store/tests.rs:564`](../../../src/store/calculate_order_store/tests.rs#L564) `brigader_quick_orders_share_admin_telegram_and_staff_templates_without_reassigning_owners` — o‘tdi [E18](../test-runs.md#e18)
- [`test/admin_calculate_order_store_test.dart:152`](../../../../accord_mobile_v2/test/admin_calculate_order_store_test.dart#L152) `save responses from the old account do not enter the new cache` — o‘tdi [V07](../test-runs.md#v07)
- [`tests/template_plan_contract.rs:174`](../../../tests/template_plan_contract.rs#L174) `template_identity_cannot_be_retargeted_by_id_or_code` — o‘tdi [E09](../test-runs.md#e09)
- [`tests/template_plan_contract.rs:181`](../../../tests/template_plan_contract.rs#L181) `sqlite_parallel_store_instances_cannot_replace_another_owner` — o‘tdi [E09](../test-runs.md#e09)

**Tayanch natijasi** CPP 600 andozasi 999 kg bilan yaratiladi, qayta o‘qishda item_code qiymati ITEM-001. [`tekshiruv`:241](../../../src/http/calculate_route_tests.rs#L241) · [`tekshiruv`:242](../../../src/http/calculate_route_tests.rs#L242) · [`tekshiruv`:257](../../../src/http/calculate_route_tests.rs#L257)

**Given** admin va brigader bir brigader andozasini bir vaqtda tahrirlaydi

**When** turli owner lock bilan bir ID yuboriladi

**Then** bitta ID, dastlabki owner va sku saqlanadi. UNKNOWN — qaysi tahrir oxirgi bo‘ladi. Ikkala javobdagi saved_at va payload yakuniy o‘qish bilan taqqoslanadi

## BR-PLAN-003

[BR-PLAN-003](../rules/plan.md#br-plan-003) Tezkor andozani o‘chirish · **VERIFIED** · qisman · SQL qisman

- [`src/store/calculate_order_store/tests.rs:524`](../../../src/store/calculate_order_store/tests.rs#L524) `sales_can_read_admin_templates_and_their_images_without_mutating_them` — o‘tdi [E18](../test-runs.md#e18)
- [`test/admin_calculate_order_store_test.dart:10`](../../../../accord_mobile_v2/test/admin_calculate_order_store_test.dart#L10) `loads and mutates calculate orders through the server client` — o‘tdi [V07](../test-runs.md#v07)
- **Tayanch** [`src/http/calculate_route_tests.rs:201`](../../../src/http/calculate_route_tests.rs#L201) `calculate_orders_round_trip_on_server_without_kg` — o‘tdi [E18](../test-runs.md#e18)

**Tayanch natijasi** O‘chirish ok qaytaradi va keyingi ro‘yxat bo‘sh. [`tekshiruv`:271](../../../src/http/calculate_route_tests.rs#L271) · [`tekshiruv`:277](../../../src/http/calculate_route_tests.rs#L277)

**Given** brigader ko‘rgan andozani boshqa brigader avval o‘chirdi

**When** birinchisi eski ID ni o‘chirib arxivni yangilaydi

**Then** ikkinchi DELETE nol qator bilan ham Ok, V2 va yangilangan server ro‘yxatida shu ID yo‘q, qo‘shni andoza saqlanadi

## BR-PLAN-004

[BR-PLAN-004](../rules/plan.md#br-plan-004) Hisob rasmini saqlash va ko‘rish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/calculate_route_tests.rs:287`](../../../src/http/calculate_route_tests.rs#L287) `calculate_order_image_upload_and_view_are_owner_scoped` — o‘tdi [E18](../test-runs.md#e18)
- [`src/http/calculate_route_tests.rs:367`](../../../src/http/calculate_route_tests.rs#L367) `calculate_order_image_upload_rejects_non_image_bytes` — o‘tdi [E18](../test-runs.md#e18)
- [`src/http/handlers/calculate_image.rs:154`](../../../src/http/handlers/calculate_image.rs#L154) `order_image_is_stored_as_bounded_webp` — o‘tdi [E18](../test-runs.md#e18)
- [`src/http/handlers/calculate_image.rs:170`](../../../src/http/handlers/calculate_image.rs#L170) `small_order_image_is_not_upscaled` — o‘tdi [E18](../test-runs.md#e18)
- [`src/http/handlers/calculate_image.rs:178`](../../../src/http/handlers/calculate_image.rs#L178) `corrupt_upload_is_rejected` — o‘tdi [E18](../test-runs.md#e18)
- [`src/store/calculate_order_store/tests.rs:524`](../../../src/store/calculate_order_store/tests.rs#L524) `sales_can_read_admin_templates_and_their_images_without_mutating_them` — o‘tdi [E18](../test-runs.md#e18)

**Tayanch natijasi** Yuklangan rasm WebP bo‘ladi. Kesh qayta tekshirilganda 304, autentifikatsiyasiz so‘rovga 401 qaytadi. [`tekshiruv`:307](../../../src/http/calculate_route_tests.rs#L307) · [`tekshiruv`:349](../../../src/http/calculate_route_tests.rs#L349) · [`tekshiruv`:355](../../../src/http/calculate_route_tests.rs#L355)

**Given** brigader yuklagan rasmni bitta admin andozasi ishlatadi

**When** andoza o‘chirilgach sales qayta so‘raydi

**Then** shu bog‘lanish orqali rasm olinmaydi

## BR-PLAN-005

[BR-PLAN-005](../rules/plan.md#br-plan-005) Ko‘p mahsulotli kadrni hisoblash · **VERIFIED** · qisman · chegara qisman

- **Tayanch** [`src/core/order_layout/tests.rs:24`](../../../src/core/order_layout/tests.rs#L24) `multi_product_width_adds_edge_only_once_and_preserves_order` — o‘tdi [E18](../test-runs.md#e18)
- [`src/core/order_layout/tests.rs:52`](../../../src/core/order_layout/tests.rs#L52) `multi_product_groups_use_real_widths` — o‘tdi [E18](../test-runs.md#e18)
- [`src/core/order_layout/tests.rs:64`](../../../src/core/order_layout/tests.rs#L64) `multi_product_rejects_invalid_or_duplicate_rows_but_allows_repeated_sku` — o‘tdi [E18](../test-runs.md#e18)
- [`src/core/order_layout/tests.rs:82`](../../../src/core/order_layout/tests.rs#L82) `multi_product_template_roundtrip_keeps_layout_dimensions` — o‘tdi [E18](../test-runs.md#e18)
- [`test/order_product_layout_test.dart:26`](../../../../accord_mobile_v2/test/order_product_layout_test.dart#L26) `frame limit applies to each product and to the entire layout` — o‘tdi [V08](../test-runs.md#v08)
- [`test/admin_calculate_screen_products_tests.dart:112`](../../../../accord_mobile_v2/test/admin_calculate_screen_products_tests.dart#L112) `multi-product calculation becomes stale when any product changes` — o‘tdi [V07](../test-runs.md#v07)

**Tayanch natijasi** Bir nechta mahsulotda foydali en 560 mm va kadrlar 6 ta. Hisoblangan asos uzunligi kutilgan qiymatga 0,00001 dan kichik farq bilan mos. [`tekshiruv`:27](../../../src/core/order_layout/tests.rs#L27) · [`tekshiruv`:28](../../../src/core/order_layout/tests.rs#L28) · [`tekshiruv`:48](../../../src/core/order_layout/tests.rs#L48)

**Given** 64 blok va jami 1024 kadr, mos mijoz

**When** 65-blok yoki 1025-kadr qo‘shib order saqlanadi

**Then** rad, buyurtma va komponentlar tartibi yozilmaydi

## BR-PLAN-006

[BR-PLAN-006](../rules/plan.md#br-plan-006) Combo yaratish yoki yangi revision ochish · **VERIFIED** · qisman · parallel holat qisman

- **Tayanch** [`src/http/admin_route_tests/combos.rs:230`](../../../src/http/admin_route_tests/combos.rs#L230) `combo_create_requires_catalog_creation_as_well_as_production_permission` — o‘tdi [E18](../test-runs.md#e18)
- [`src/core/combo/tests.rs:45`](../../../src/core/combo/tests.rs#L45) `layout_identity_ignores_quantities_notes_and_transient_row_ids` — o‘tdi [E18](../test-runs.md#e18)
- [`src/core/combo/tests.rs:60`](../../../src/core/combo/tests.rs#L60) `layout_identity_tracks_order_dimensions_customer_recipe_and_artwork` — o‘tdi [E18](../test-runs.md#e18)
- [`test/admin_calculate_screen_combo_tests.dart:4`](../../../../accord_mobile_v2/test/admin_calculate_screen_combo_tests.dart#L4) `planner recalculates an unchanged combo without a catalog create request` — o‘tdi [V07](../test-runs.md#v07)
- [`test/admin_calculate_screen_combo_tests.dart:242`](../../../../accord_mobile_v2/test/admin_calculate_screen_combo_tests.dart#L242) `combo prompt opens once and KG recalculation retains name and revision` — o‘tdi [V07](../test-runs.md#v07)
- [`test/production_combo_test.dart:154`](../../../../accord_mobile_v2/test/production_combo_test.dart#L154) `local combo freshness ignores quantity and row ids, preserves physical layout` — o‘tdi [V07](../test-runs.md#v07)
- [`src/db/postgres_combo/tests.rs:38`](../../../src/db/postgres_combo/tests.rs#L38) `combo_catalog_persists_revisions_and_runtime_guards` — ishga tushirilmadi, ignore

**Tayanch natijasi** Ishlab chiqarish huquqi bor, katalog yaratish huquqi yo‘q so‘rov 403 oladi. [`tekshiruv`:263](../../../src/http/admin_route_tests/combos.rs#L263)

**Given** bir mijoz va nom, bir maket, turli kg

**When** ikki bir vaqtdagi POST

**Then** ikkala javobda ham bir xil master ID, revision va item_code, faqat bitta yangi katalog elementi, kg farqi qo‘shimcha maket yaratmaydi

## BR-PLAN-007

[BR-PLAN-007](../rules/plan.md#br-plan-007) Combo tafsilotini olish · **VERIFIED** · qisman · rollar qisman

- [`src/http/admin_route_tests/combos.rs:5`](../../../src/http/admin_route_tests/combos.rs#L5) `combo_routes_reject_unauthorized_and_unassigned_tooling_readers` — o‘tdi [E18](../test-runs.md#e18)
- **Tayanch** [`src/http/handlers/admin/combos.rs:244`](../../../src/http/handlers/admin/combos.rs#L244) `combo_tooling_details_expose_layout_without_private_order_fields` — o‘tdi [E18](../test-runs.md#e18)
- [`test/admin_combo_item_detail_screen_test.dart:124`](../../../../accord_mobile_v2/test/admin_combo_item_detail_screen_test.dart#L124) `combo item shows its photo, product names and consolidated info` — o‘tdi [V07](../test-runs.md#v07)
- [`test/admin_combo_item_detail_screen_test.dart:264`](../../../../accord_mobile_v2/test/admin_combo_item_detail_screen_test.dart#L264) `combo item keeps its details and retries a failed catalog read` — o‘tdi [V07](../test-runs.md#v07)

**Tayanch natijasi** Ombor o‘quvchisi to‘rtta mahsulot va 575 mm enni oladi, tekshirilgan xususiy maydonlar javobga kirmaydi. [`tekshiruv`:265](../../../src/http/handlers/admin/combos.rs#L265) · [`tekshiruv`:266](../../../src/http/handlers/admin/combos.rs#L266) · [`tekshiruv`:277](../../../src/http/handlers/admin/combos.rs#L277)

**Given** faqat ProductionMapRead va qolip ombori bo‘lgan o‘quvchi

**When** Combo detail oladi

**Then** to‘liq orderning shaxsiy maydonlari chiqmaydi

## BR-PLAN-008

[BR-PLAN-008](../rules/plan.md#br-plan-008) Combo bilan orderni tekshirish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/combos.rs:30`](../../../src/http/admin_route_tests/combos.rs#L30) `combo_order_rejects_forged_primary_identity_before_hydration_without_writes` — o‘tdi [E18](../test-runs.md#e18)
- [`src/http/admin_route_tests/combos.rs:86`](../../../src/http/admin_route_tests/combos.rs#L86) `combo_cannot_be_installed_through_map_only_update` — o‘tdi [E18](../test-runs.md#e18)
- [`src/http/admin_route_tests/combos.rs:124`](../../../src/http/admin_route_tests/combos.rs#L124) `combo_order_waits_for_its_own_tooling_and_does_not_use_child_molds` — o‘tdi [E18](../test-runs.md#e18)
- [`src/http/admin_route_tests/combos.rs:267`](../../../src/http/admin_route_tests/combos.rs#L267) `combo_quick_template_rejects_forged_or_stale_reference_without_writes` — o‘tdi [E18](../test-runs.md#e18)
- [`src/http/handlers/admin/combos.rs:222`](../../../src/http/handlers/admin/combos.rs#L222) `combo_map_only_updates_preserve_typed_identity_and_physical_layout` — o‘tdi [E18](../test-runs.md#e18)
- [`test/production_combo_test.dart:130`](../../../../accord_mobile_v2/test/production_combo_test.dart#L130) `combo revision and ordered output SKUs survive template/map JSON and copies` — o‘tdi [V07](../test-runs.md#v07)

**Tayanch natijasi** Soxta combo havolasi 409 va combo_reference_mismatch beradi. Shu ID bilan yangi xarita saqlanmaydi. [`tekshiruv`:70](../../../src/http/admin_route_tests/combos.rs#L70) · [`tekshiruv`:71](../../../src/http/admin_route_tests/combos.rs#L71) · [`tekshiruv`:75](../../../src/http/admin_route_tests/combos.rs#L75)

**Given** mijoz bog‘lanishi Combo saqlangach olib tashlangan

**When** avvalgi haqiqiy revision bilan order ochish

**Then** komponent endi mijozga tegishli emasligi sababli order yaratish rad, Combo va avvalgi revision joyida, yangi ish xaritasi yozilmaydi

## BR-PLAN-009

[BR-PLAN-009](../rules/plan.md#br-plan-009) Bosma tomonini andozadan eslash · **IMPLEMENTED** · qisman · V2 chaqiruvi noma’lum

- [`src/db/tests/mini_order.rs:10`](../../../src/db/tests/mini_order.rs#L10) `postgres_print_side_updates_closed_order_and_remembers_its_layout` — DB testi bajarilmadi

**Given** bir mijoz va SKU, faqat artwork farqli, eski tomoni false

**When** yangi maket uchun preference so‘raladi

**Then** oldingi rasm tanlovi ko‘chirilmaydi
