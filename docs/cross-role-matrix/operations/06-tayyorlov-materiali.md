# Tayyorlov materiali

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

| Amal | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| [Material oilasi mas’uliyati va order ko‘rinishi](../operations/06-tayyorlov-materiali.md#resp) | 11 | 0 | 5 | 6 | 0 | 0 | 0 |
| [Seriyo katalogi, ombor doirasi va xavfsiz o‘chirish](../operations/06-tayyorlov-materiali.md#seriyo) | 7 | 2 | 3 | 2 | 0 | 0 | 0 |
| [Kirim, GScale va transferni qabul qilish](../operations/06-tayyorlov-materiali.md#preceipt) | 12 | 4 | 1 | 7 | 0 | 0 | 0 |
| [Orderga tayyorlov sarfi va FIFO](../operations/06-tayyorlov-materiali.md#pconsume) | 14 | 4 | 3 | 7 | 0 | 0 | 0 |
| [Tayyorlov kirimini orqaga qaytarish](../operations/06-tayyorlov-materiali.md#preverse) | 11 | 1 | 1 | 9 | 0 | 0 | 0 |
| [Retsept, shnek, variant va buyurtma nusxasi](../operations/06-tayyorlov-materiali.md#formula) | 10 | 4 | 3 | 3 | 0 | 0 | 0 |
| [Retseptni rulon va chop tarixiga bog‘lash](../operations/06-tayyorlov-materiali.md#fprint) | 5 | 0 | 4 | 1 | 0 | 0 | 0 |
| [Tayyorlov jurnali, tarixiy vazn va partiya](../operations/06-tayyorlov-materiali.md#pjournal) | 9 | 1 | 4 | 4 | 0 | 0 | 0 |
| [Jurnal izohi, auditoriya va QR orqali ko‘rish](../operations/06-tayyorlov-materiali.md#notes) | 11 | 5 | 4 | 2 | 0 | 0 | 0 |

Har bir ID shu bo‘limdagi yo‘l va dalillarga tegishli. Jadvaldagi ID ostida shart, amal, saqlash natijasi va keyingi qadam berilgan. Test ustuni mavjud assertni, amalda ustuni faqat qayta bajarilgan aniq qarorni bildiradi. Jadvalga mavjud NOT_APPLICABLE holatlar ham kiradi.

## RESP

### Material oilasi mas’uliyati va order ko‘rinishi

**Flutter va state** · [`_loadLegacyMaterialTabs` · preparation_list.dart:173](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/preparation/preparation_list.dart#L173) · [`_connectLive` · preparation_list.dart:429](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/preparation/preparation_list.dart#L429) · [`_showDetail` · preparation_list.dart:628](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/preparation/preparation_list.dart#L628) · [`preparationAssignResponsibility` · mobile_api_preparation.dart:925](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L925) · [`preparationOrders` · mobile_api_preparation_orders.dart:427](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_orders.dart#L427) · [`preparationOrderDetail` · mobile_api_preparation_orders.dart:499](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_orders.dart#L499) · [`preparationResponsibilities` · mobile_api_preparation.dart:910](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L910) · [`preparationAssignResponsibility` · mobile_api_preparation.dart:931](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L931) · [`preparationOrders` · mobile_api_preparation_orders.dart:451](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_orders.dart#L451) · [`preparationOrderMaterials` · mobile_api_preparation.dart:867](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L867) · [`preparationOrdersLive` · mobile_api_preparation_orders.dart:535](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_orders.dart#L535)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/preparation/responsibilities` · `POST /v1/mobile/admin/preparation/responsibilities` · `DELETE /v1/mobile/admin/preparation/responsibilities` · `GET /v1/mobile/preparation/orders` · `GET /v1/mobile/preparation/orders/{order_id}` · `GET /v1/mobile/preparation/order-materials` · `GET /v1/mobile/preparation/orders/live`

**Router** · [`routes` · core.rs:147](../../../src/http/router/mobile/core.rs#L147) · [`routes` · core.rs:87](../../../src/http/router/mobile/core.rs#L87) · [`routes` · core.rs:102](../../../src/http/router/mobile/core.rs#L102) · [`routes` · core.rs:143](../../../src/http/router/mobile/core.rs#L143) · [`routes` · core.rs:101](../../../src/http/router/mobile/core.rs#L101)

**Ruxsat** · Biriktirish AdminAccess va router doirasida. O‘qishda T va preparation.access. Jamoa faol master_ref bo‘yicha, a’zolik ended_at IS NULL.

**ERP, domen va saqlash** · [`require_preparation_access` · preparation.rs:66](../../../src/http/handlers/preparation.rs#L66) · [`enforce_scope` · brigader.rs:28](../../../src/http/router/mobile/brigader.rs#L28) · [`authorize_admin` · preparation.rs:78](../../../src/http/handlers/preparation.rs#L78) · [`responsibilities_assign` · formula_variant_rename.rs:266](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L266) · [`enrich` · order_estimates.rs:5](../../../src/http/handlers/preparation/order_estimates.rs#L5) · [`assign_responsibility` · list_responsibilities.rs:15](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L15) · [`unassign_responsibility` · list_responsibilities.rs:53](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L53) · [`order_list_catalog_tx` · orders.rs:88](../../../src/db/postgres_preparation/orders.rs#L88) · [`order_list_detail_allowed` · orders.rs:249](../../../src/db/postgres_preparation/orders.rs#L249) · [`legacy_order_material_layers` · orders.rs:324](../../../src/db/postgres_preparation/orders.rs#L324) · [`order_materials` · consume.rs:336](../../../src/db/postgres_preparation_parts/consume.rs#L336)

**Yaqin testlar** · [`preparation_order_catalog_filters_each_assigned_material` · preparation.rs:15](../../../src/db/tests/preparation.rs#L15) · [`preparation_material_responsibility_keys_are_trimmed_and_bounded` · preparation_tests.rs:3](../../../src/core/preparation_tests.rs#L3) · [`preparation_order_material_selection_uses_only_assigned_ids` · orders_tests.rs:189](../../../src/http/handlers/preparation/orders_tests.rs#L189) · [`preparation_orders_detail_and_reassignment_recheck_current_master_scope` · preparation_orders.rs:1627](../../../src/http/admin_route_tests/preparation_orders.rs#L1627) · [`repeated_material_layers_are_summed_and_actual_gsm_overrides_density` · preparation_material_estimates.rs:41](../../../tests/preparation_material_estimates.rs#L41) · [`incomplete_or_ambiguous_inputs_never_fall_back_to_entire_order_mass` · preparation_material_estimates.rs:72](../../../tests/preparation_material_estimates.rs#L72) · [`preparation_order_cursor_rejects_scope_and_revision_reuse` · orders_tests.rs:147](../../../src/http/handlers/preparation/orders_tests.rs#L147) · [`test · master permission rejection withdraws previously visible rows` · preparation_orders_list_test.dart:1577](../../../../accord_mobile_v2/test/preparation_orders_list_test.dart#L1577)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-RESP-001](../operations/06-tayyorlov-materiali.md#cr-resp-001) | D1 → T1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-RESP-002](../operations/06-tayyorlov-materiali.md#cr-resp-002) | T1 → D1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-RESP-003](../operations/06-tayyorlov-materiali.md#cr-resp-003) | T1 → D1 → T2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-RESP-004](../operations/06-tayyorlov-materiali.md#cr-resp-004) | T1 → T2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-RESP-005](../operations/06-tayyorlov-materiali.md#cr-resp-005) | D1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RESP-006](../operations/06-tayyorlov-materiali.md#cr-resp-006) | D1 → D2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RESP-007](../operations/06-tayyorlov-materiali.md#cr-resp-007) | T1 → T1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RESP-008](../operations/06-tayyorlov-materiali.md#cr-resp-008) | T1 → G1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RESP-009](../operations/06-tayyorlov-materiali.md#cr-resp-009) | I1 → T1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RESP-010](../operations/06-tayyorlov-materiali.md#cr-resp-010) | D1 → T1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-RESP-011](../operations/06-tayyorlov-materiali.md#cr-resp-011) | T1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-RESP-001

**admin#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED · [Q43](../open-questions/README.md#q43)

**Given** admin#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. D katalog oilasini mavjud T1 ga biriktirgan.

**When** tayyorlov_masteri#1 detalni amaldagi mas’uliyatda qayta ochadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Faqat mos qatlamlar, yangi scope va ro‘yxat. O‘qish xaritani o‘zgartirmaydi. T material variantini ko‘radi. Biriktirish o‘zgarsa eski detalni qayta so‘rash.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/preparation/orders` · `GET /v1/mobile/preparation/orders/{order_id}`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#resp).

Yaqin test — [`preparation_order_detail_returns_only_assigned_planned_material_layers` · preparation_orders.rs:1573](../../../src/http/admin_route_tests/preparation_orders.rs#L1573).

#### CR-RESP-002

**tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. D T1 biriktirishini yechdi. Eski order ID bilan so‘rov.

**When** tayyorlov_masteri#1 detalni amaldagi mas’uliyatda qayta ochadi.

**Then** Eski scope yaramaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/orders` · `GET /v1/mobile/preparation/orders/{order_id}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#resp).

Yaqin test — [`preparation_orders_detail_and_reassignment_recheck_current_master_scope` · preparation_orders.rs:1713](../../../src/http/admin_route_tests/preparation_orders.rs#L1713).

#### CR-RESP-003

**tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#2** · P1 · PARTIALLY_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. D mas’uliyatni T2 ga ko‘chirdi.

**When** tayyorlov_masteri#2 detalni amaldagi mas’uliyatda qayta ochadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — T2 uchun mos qatlam kerak. T1 tarixi ko‘chirilmaydi. Faqat mos qatlamlar, yangi scope va ro‘yxat. O‘qish xaritani o‘zgartirmaydi. T material variantini ko‘radi. Biriktirish o‘zgarsa eski detalni qayta so‘rash.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/preparation/orders` · `GET /v1/mobile/preparation/orders/{order_id}`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#resp).

Yaqin test — [`preparation_orders_detail_and_reassignment_recheck_current_master_scope` · preparation_orders.rs:1714](../../../src/http/admin_route_tests/preparation_orders.rs#L1714).

#### CR-RESP-004

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. T2 da mos mas’uliyat yo‘q.

**When** tayyorlov_masteri#2 detalni amaldagi mas’uliyatda qayta ochadi.

**Then** Faqat umumiy material ko‘rinishi orderga yetmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/orders` · `GET /v1/mobile/preparation/orders/{order_id}`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#resp).

Yaqin test — [`preparation_postgres_partial_fifo_atomic_retry_concurrency_and_scope` · preparation.rs:374](../../../src/db/tests/preparation.rs#L374).

#### CR-RESP-005

**admin#1 → admin#1** · P1 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** admin#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. Bir xil T, material oilasi va amaldagi katalog.

**When** admin#1 biriktirishni takrorlaydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — ON CONFLICT tegishli nomni yangilaydi. Bitta (role, ref, material_id) yozuvi. T material variantini ko‘radi. Biriktirish o‘zgarsa eski detalni qayta so‘rash.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/preparation/responsibilities`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#resp).

Yaqin test — [`preparation_order_catalog_filters_each_assigned_material` · preparation.rs:15](../../../src/db/tests/preparation.rs#L15) · [`preparation_material_responsibility_keys_are_trimmed_and_bounded` · preparation_tests.rs:3](../../../src/core/preparation_tests.rs#L3). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RESP-006

**admin#1 → admin#2** · P1 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** admin#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. Bir xil T, material oilasi va amaldagi katalog.

**When** admin#2 biriktirishni takrorlaydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — ON CONFLICT tegishli nomni yangilaydi. Bitta (role, ref, material_id) yozuvi. T material variantini ko‘radi. Biriktirish o‘zgarsa eski detalni qayta so‘rash.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/preparation/responsibilities`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#resp).

Yaqin test — [`preparation_order_catalog_filters_each_assigned_material` · preparation.rs:15](../../../src/db/tests/preparation.rs#L15) · [`preparation_material_responsibility_keys_are_trimmed_and_bounded` · preparation_tests.rs:3](../../../src/core/preparation_tests.rs#L3). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RESP-007

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. Mas’uliyat beruvchi admin marshruti.

**When** tayyorlov_masteri#1 o‘zi uchun mas’uliyat yozadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Rol yoki AdminAccess mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/preparation/responsibilities`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#resp).

Yaqin test — [`preparation_order_catalog_filters_each_assigned_material` · preparation.rs:15](../../../src/db/tests/preparation.rs#L15) · [`preparation_material_responsibility_keys_are_trimmed_and_bounded` · preparation_tests.rs:3](../../../src/core/preparation_tests.rs#L3). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RESP-008

**tayyorlov_masteri#1 → brigader#1** · P1 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. Mas’uliyat beruvchi admin marshruti.

**When** brigader#1 o‘zi uchun mas’uliyat yozadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Rol yoki AdminAccess mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/preparation/responsibilities`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#resp).

Yaqin test — [`preparation_order_catalog_filters_each_assigned_material` · preparation.rs:15](../../../src/db/tests/preparation.rs#L15) · [`preparation_material_responsibility_keys_are_trimmed_and_bounded` · preparation_tests.rs:3](../../../src/core/preparation_tests.rs#L3). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RESP-009

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P1 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_ishchisi#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. Mas’uliyat beruvchi admin marshruti.

**When** tayyorlov_masteri#1 o‘zi uchun mas’uliyat yozadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Rol yoki AdminAccess mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/preparation/responsibilities`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#resp).

Yaqin test — [`preparation_order_catalog_filters_each_assigned_material` · preparation.rs:15](../../../src/db/tests/preparation.rs#L15) · [`preparation_material_responsibility_keys_are_trimmed_and_bounded` · preparation_tests.rs:3](../../../src/core/preparation_tests.rs#L3). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RESP-010

**admin#1 → tayyorlov_masteri#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q43](../open-questions/README.md#q43)

**Given** admin#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. T faol orderlar oynasini ko‘ryapti. D biriktirishni olib tashladi.

**When** admin#1 biriktirishni yechadi va T live javobni oladi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Scope o‘zgarishi snapshotga olib keladi. T oynasidan mos kelmay qolgan qator chiqadi. Ishlab chiqarish orderi o‘chmaydi. T material variantini ko‘radi. Biriktirish o‘zgarsa eski detalni qayta so‘rash.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `DELETE /v1/mobile/admin/preparation/responsibilities` · `GET /v1/mobile/preparation/orders/live`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#resp).

Yaqin test — [`assert_preparation_orders_live` · preparation_orders.rs:1536](../../../src/http/admin_route_tests/preparation_orders.rs#L1536).

#### CR-RESP-011

**tayyorlov_masteri#1 → admin#1** · P1 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 bilan bog‘liq buyurtmada calculate qatlam mavjud. Rahbar joriy master uchun mas’uliyatni almashtirmoqda.

**When** D1 mas’ulni o‘zgartiradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — T ning oldingi o‘qishi yangi ruxsat uchun dalil emas. Yaroqli almashuvdan so‘ng eski ro‘yxat va detail qayta tekshiriladi. O‘tgan sarf muallifi saqlanadi. T material variantini ko‘radi. Biriktirish o‘zgarsa eski detalni qayta so‘rash.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/preparation/responsibilities`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#resp).

Yaqin test — [`preparation_order_catalog_filters_each_assigned_material` · preparation.rs:15](../../../src/db/tests/preparation.rs#L15) · [`preparation_material_responsibility_keys_are_trimmed_and_bounded` · preparation_tests.rs:3](../../../src/core/preparation_tests.rs#L3). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## SERIYO

### Seriyo katalogi, ombor doirasi va xavfsiz o‘chirish

**Flutter va state** · [`_reload` · preparation_screen.dart:149](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_screen.dart#L149) · [`_createWarehouse` · preparation_screen_forms.dart:268](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_screen_forms.dart#L268) · [`preparationRenameMaterial` · mobile_api_preparation_materials.dart:12](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_materials.dart#L12) · [`preparationSetMaterialWarehouses` · mobile_api_preparation_materials.dart:36](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_materials.dart#L36) · [`preparationCreateWarehouse` · mobile_api_preparation.dart:889](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L889) · [`preparationRenameWarehouse` · mobile_api_preparation_warehouses.dart:4](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_warehouses.dart#L4) · [`preparationSnapshot` · mobile_api_preparation.dart:27](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L27) · [`_preparationWarehouseMutation` · mobile_api_preparation_warehouses.dart:28](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_warehouses.dart#L28) · [`preparationSnapshot` · mobile_api_preparation.dart:34](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L34) · [`preparationHistory` · mobile_api_preparation_history.dart:21](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_history.dart#L21)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/preparation/materials` · `POST /v1/mobile/preparation/materials` · `PATCH /v1/mobile/preparation/materials` · `DELETE /v1/mobile/preparation/materials` · `GET /v1/mobile/preparation/materials/warehouses` · `PATCH /v1/mobile/preparation/materials/warehouses` · `POST /v1/mobile/preparation/warehouses` · `PATCH /v1/mobile/preparation/warehouses` · `DELETE /v1/mobile/preparation/warehouses` · `GET /v1/mobile/preparation/snapshot` · `GET /v1/mobile/preparation/history` · `GET /v1/mobile/preparation/material-stock`

**Router** · [`routes` · core.rs:120](../../../src/http/router/mobile/core.rs#L120) · [`routes` · core.rs:124](../../../src/http/router/mobile/core.rs#L124) · [`routes` · core.rs:126](../../../src/http/router/mobile/core.rs#L126) · [`routes` · core.rs:42](../../../src/http/router/mobile/core.rs#L42) · [`routes` · core.rs:74](../../../src/http/router/mobile/core.rs#L74) · [`routes` · core.rs:75](../../../src/http/router/mobile/core.rs#L75)

**Ruxsat** · T va preparation.access. Jamoa faol master_ref bo‘yicha, a’zolik ended_at IS NULL. Nom, warehouse_version, yaratuvchi va ombor bog‘lanishlari muhim.

**ERP, domen va saqlash** · [`require_preparation_access` · preparation.rs:66](../../../src/http/handlers/preparation.rs#L66) · [`material` · preparation.rs:289](../../../src/http/handlers/preparation.rs#L289) · [`clean` · preparation.rs:420](../../../src/core/preparation.rs#L420) · [`warehouse_material_scopes` · preparation.rs:187](../../../src/http/handlers/preparation.rs#L187) · [`history` · preparation.rs:273](../../../src/http/handlers/preparation.rs#L273) · [`material_stock` · material_stock.rs:3](../../../src/http/handlers/preparation/material_stock.rs#L3) · [`create_material` · create_material.rs:2](../../../src/db/postgres_preparation_parts/create_material.rs#L2) · [`rename_owned_material` · materials.rs:74](../../../src/db/postgres_preparation/materials.rs#L74) · [`delete_owned_material` · materials.rs:309](../../../src/db/postgres_preparation/materials.rs#L309) · [`material_warehouse_options` · materials.rs:7](../../../src/db/postgres_preparation/materials.rs#L7) · [`update_owned_material_warehouses` · materials.rs:126](../../../src/db/postgres_preparation/materials.rs#L126) · [`update_owned_material_warehouses` · materials.rs:157](../../../src/db/postgres_preparation/materials.rs#L157) · [`update_owned_material_warehouses` · materials.rs:255](../../../src/db/postgres_preparation/materials.rs#L255) · [`create_child_warehouse` · warehouses.rs:4](../../../src/db/postgres_preparation/warehouses.rs#L4) · [`rename_child_warehouse` · warehouses.rs:36](../../../src/db/postgres_preparation/warehouses.rs#L36) · [`delete_child_warehouse` · warehouses.rs:129](../../../src/db/postgres_preparation/warehouses.rs#L129) · [`snapshot_inner` · stock_snapshot.rs:18](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L18) · [`material_stock` · material_stock.rs:6](../../../src/db/postgres_preparation/material_stock.rs#L6) · [`finish_page` · material_stock.rs:109](../../../src/db/postgres_preparation/material_stock.rs#L109)

**Yaqin testlar** · [`own_material_list_rename_and_safe_delete` · preparation_material_management.rs:57](../../../tests/preparation_material_management.rs#L57) · [`test · new seriyo is created in an assigned warehouse $assigned` · preparation_material_management_test.dart:135](../../../../accord_mobile_v2/test/preparation_material_management_test.dart#L135) · [`test · rename prefilled own material, duplicate=$duplicate` · preparation_material_management_test.dart:212](../../../../accord_mobile_v2/test/preparation_material_management_test.dart#L212) · [`test · other role cannot list or mutate Tayyorlov materials: $role` · preparation_material_management_test.dart:464](../../../../accord_mobile_v2/test/preparation_material_management_test.dart#L464) · [`preparation_material_warehouse_options_are_fresh_and_owner_scoped` · preparation.rs:98](../../../src/db/tests/preparation.rs#L98) · [`test · three-dot warehouse editing uses exclusive choices, blocked=$blocked` · preparation_material_management_test.dart:351](../../../../accord_mobile_v2/test/preparation_material_management_test.dart#L351) · [`preparation_child_warehouse_names_are_validated` · preparation_tests.rs:47](../../../src/core/preparation_tests.rs#L47) · [`preparation_warehouse_ownership_atomicity_stock_and_rename` · preparation_warehouse_management.rs:40](../../../tests/preparation_warehouse_management.rs#L40) · [`test · long press renames own child and refreshes selected warehouse` · preparation_warehouse_management_test.dart:89](../../../../accord_mobile_v2/test/preparation_warehouse_management_test.dart#L89) · [`preparation_material_stock_lists_scoped_lots_and_untruncated_ledger_totals` · preparation.rs:143](../../../src/db/tests/preparation.rs#L143) · [`preparation_snapshot_lists_shared_raw_catalog_and_balances` · preparation.rs:872](../../../src/db/tests/preparation.rs#L872) · [`preparation_history_pages_scoped_movements_and_groups_transfer_receipts` · history_tests.rs:6](../../../src/db/postgres_preparation/history_tests.rs#L6) · [`test · warehouse list and detail refresh automatically after kirim` · preparation_test.dart:357](../../../../accord_mobile_v2/test/preparation_test.dart#L357)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-SERIYO-001](../operations/06-tayyorlov-materiali.md#cr-seriyo-001) | T1 → T1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-SERIYO-002](../operations/06-tayyorlov-materiali.md#cr-seriyo-002) | T1 → T2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SERIYO-003](../operations/06-tayyorlov-materiali.md#cr-seriyo-003) | T1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SERIYO-004](../operations/06-tayyorlov-materiali.md#cr-seriyo-004) | T1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SERIYO-005](../operations/06-tayyorlov-materiali.md#cr-seriyo-005) | T1 → T2 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-SERIYO-006](../operations/06-tayyorlov-materiali.md#cr-seriyo-006) | T1 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SERIYO-007](../operations/06-tayyorlov-materiali.md#cr-seriyo-007) | T1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-SERIYO-001

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · COVERED

**Given** tayyorlov_masteri#1 yaratgan Seriyo va biriktirilgan ombor bor. O‘z Seriyosi, versiya mos, mos omborlar.

**When** tayyorlov_masteri#1 nom yoki ombor doirasini o‘zgartiradi.

**Then** Tegishli yozuvda nom yoki omborlar yangilanadi. Tarixiy amallar qayta hisoblanmaydi. Qayta o‘qilgan can_receive va warehouse options bilan kirim qilish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/materials` · `PATCH /v1/mobile/preparation/materials` · `DELETE /v1/mobile/preparation/materials` · `PATCH /v1/mobile/preparation/materials/warehouses` · `POST /v1/mobile/preparation/warehouses` · `PATCH /v1/mobile/preparation/warehouses` · `DELETE /v1/mobile/preparation/warehouses`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#seriyo).

Aniq dalil — [`run_checks` · preparation_material_management.rs:163](../../../tests/preparation_material_management.rs#L163).

#### CR-SERIYO-002

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 yaratgan Seriyo va biriktirilgan ombor bor. Boshqa master yaratilgan materialga egalik qilmaydi.

**When** tayyorlov_masteri#2 nom yoki ombor doirasini o‘zgartiradi.

**Then** O‘qiluvchi katalog tahrir huquqini bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/materials` · `PATCH /v1/mobile/preparation/materials` · `DELETE /v1/mobile/preparation/materials` · `PATCH /v1/mobile/preparation/materials/warehouses` · `POST /v1/mobile/preparation/warehouses` · `PATCH /v1/mobile/preparation/warehouses` · `DELETE /v1/mobile/preparation/warehouses`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#seriyo).

Yaqin test — [`run_checks` · preparation_material_management.rs:139](../../../tests/preparation_material_management.rs#L139).

#### CR-SERIYO-003

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 yaratgan Seriyo va biriktirilgan ombor bor. Ombor versiyasi eskirgan yoki begona scope.

**When** tayyorlov_masteri#1 nom yoki ombor doirasini o‘zgartiradi.

**Then** Butun to‘plam saqlanmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/materials` · `PATCH /v1/mobile/preparation/materials` · `DELETE /v1/mobile/preparation/materials` · `PATCH /v1/mobile/preparation/materials/warehouses` · `POST /v1/mobile/preparation/warehouses` · `PATCH /v1/mobile/preparation/warehouses` · `DELETE /v1/mobile/preparation/warehouses`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#seriyo).

Yaqin test — [`run_checks` · preparation_material_management.rs:198](../../../tests/preparation_material_management.rs#L198).

#### CR-SERIYO-004

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 yaratgan Seriyo va biriktirilgan ombor bor. Bog‘lanish yoki foydalanish tarixi saqlangan.

**When** tayyorlov_masteri#1 ishlatilgan materialni o‘chiradi.

**Then** Tarix yo‘qolmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/preparation/materials`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#seriyo).

Yaqin test — [`run_checks` · preparation_material_management.rs:298](../../../tests/preparation_material_management.rs#L298).

#### CR-SERIYO-005

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P1 · COVERED

**Given** tayyorlov_masteri#1 yaratgan Seriyo va biriktirilgan ombor bor. T2 umumiy materialni o‘qiydi, T1 omboriga kira olmaydi.

**When** tayyorlov_masteri#2 snapshot ochadi.

**Then** can_receive=false. O‘qish yangi huquq bermaydi. Qayta o‘qilgan can_receive va warehouse options bilan kirim qilish.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/materials` · `GET /v1/mobile/preparation/materials/warehouses` · `GET /v1/mobile/preparation/snapshot`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#seriyo).

Aniq dalil — [`preparation_postgres_partial_fifo_atomic_retry_concurrency_and_scope` · preparation.rs:519](../../../src/db/tests/preparation.rs#L519).

#### CR-SERIYO-006

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P1 · NOT_COVERED

**Given** tayyorlov_masteri#1 yaratgan Seriyo va biriktirilgan ombor bor. Master material boshqaruvi.

**When** tayyorlov_ishchisi#1 Seriyo nomini tahrirlaydi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/materials` · `PATCH /v1/mobile/preparation/materials` · `DELETE /v1/mobile/preparation/materials` · `PATCH /v1/mobile/preparation/materials/warehouses` · `POST /v1/mobile/preparation/warehouses` · `PATCH /v1/mobile/preparation/warehouses` · `DELETE /v1/mobile/preparation/warehouses`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#seriyo).

Yaqin test — [`own_material_list_rename_and_safe_delete` · preparation_material_management.rs:57](../../../tests/preparation_material_management.rs#L57) · [`test · new seriyo is created in an assigned warehouse $assigned` · preparation_material_management_test.dart:135](../../../../accord_mobile_v2/test/preparation_material_management_test.dart#L135). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SERIYO-007

**tayyorlov_masteri#1 → material_taminotchi#1** · P1 · NOT_COVERED

**Given** tayyorlov_masteri#1 yaratgan Seriyo va biriktirilgan ombor bor. Master material boshqaruvi.

**When** material_taminotchi#1 Seriyo nomini tahrirlaydi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/materials` · `PATCH /v1/mobile/preparation/materials` · `DELETE /v1/mobile/preparation/materials` · `PATCH /v1/mobile/preparation/materials/warehouses` · `POST /v1/mobile/preparation/warehouses` · `PATCH /v1/mobile/preparation/warehouses` · `DELETE /v1/mobile/preparation/warehouses`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#seriyo).

Yaqin test — [`own_material_list_rename_and_safe_delete` · preparation_material_management.rs:57](../../../tests/preparation_material_management.rs#L57) · [`test · new seriyo is created in an assigned warehouse $assigned` · preparation_material_management_test.dart:135](../../../../accord_mobile_v2/test/preparation_material_management_test.dart#L135). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## PRECEIPT

### Kirim, GScale va transferni qabul qilish

**Flutter va state** · [`_reload` · preparation_screen.dart:149](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_screen.dart#L149) · [`_createWarehouse` · preparation_screen_forms.dart:268](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_screen_forms.dart#L268) · [`_startSeriyoReceipt` · preparation_screen.dart:243](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_screen.dart#L243) · [`_transferAction` · inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart:579](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart#L579) · [`gscaleSimpleMaterialReceipt` · mobile_api_preparation.dart:269](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L269) · [`preparationAcceptTransfer` · mobile_api_preparation.dart:236](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L236) · [`_submitPreparationCommand` · mobile_api_preparation.dart:278](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L278) · [`_submitPreparationCommand` · mobile_api_preparation.dart:333](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L333)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/preparation/receipts` · `POST /v1/mobile/gscale/material-receipt/simple` · `POST /v1/mobile/preparation/transfers/{transfer_id}/accept` · `POST /v1/mobile/preparation/materials` · `POST /v1/mobile/preparation/receipt-reversals` · `POST /v1/mobile/preparation/consumptions`

**Router** · [`routes` · core.rs:129](../../../src/http/router/mobile/core.rs#L129) · [`routes` · core.rs:267](../../../src/http/router/mobile/core.rs#L267) · [`routes` · core.rs:131](../../../src/http/router/mobile/core.rs#L131) · [`routes` · core.rs:120](../../../src/http/router/mobile/core.rs#L120) · [`routes` · core.rs:134](../../../src/http/router/mobile/core.rs#L134) · [`routes` · core.rs:135](../../../src/http/router/mobile/core.rs#L135)

**Ruxsat** · T va preparation.access. Jamoa faol master_ref bo‘yicha, a’zolik ended_at IS NULL. Oddiy kirimda assigned, GScale simple uchun exclusive ombor va mos katalog. Transferda received, destination va mos lot qayta tekshiriladi.

**ERP, domen va saqlash** · [`require_preparation_access` · preparation.rs:66](../../../src/http/handlers/preparation.rs#L66) · [`accept_received_transfer` · transfer_receipts.rs:85](../../../src/db/postgres_preparation/transfer_receipts.rs#L85) · [`receipt` · preparation.rs:366](../../../src/http/handlers/preparation.rs#L366) · [`gscale_simple_receipt` · preparation.rs:417](../../../src/http/handlers/preparation.rs#L417) · [`decimal` · preparation.rs:281](../../../src/core/preparation.rs#L281) · [`accept_received_transfer` · preparation.rs:380](../../../src/http/handlers/preparation.rs#L380) · [`receive` · create_material.rs:84](../../../src/db/postgres_preparation_parts/create_material.rs#L84) · [`receive_gscale_simple` · create_material.rs:159](../../../src/db/postgres_preparation_parts/create_material.rs#L159) · [`accept_received_transfer` · transfer_receipts.rs:26](../../../src/db/postgres_preparation/transfer_receipts.rs#L26) · [`accept_received_transfer` · transfer_receipts.rs:60](../../../src/db/postgres_preparation/transfer_receipts.rs#L60) · [`begin` · list_responsibilities.rs:286](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L286) · [`replay` · list_responsibilities.rs:314](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L314)

**Yaqin testlar** · [`preparation_child_warehouse_receipt_lands_in_child` · preparation.rs:1375](../../../src/db/tests/preparation.rs#L1375) · [`test · GScale simple receipt uses its isolated endpoint` · preparation_test.dart:143](../../../../accord_mobile_v2/test/preparation_test.dart#L143) · [`test · explicit scale destination overrides saved default warehouse` · preparation_scale_receipt_test.dart:128](../../../../accord_mobile_v2/test/preparation_scale_receipt_test.dart#L128) · [`both_roles_receive_only_their_paddons_and_read_live_stock` · raw_material_paddons.rs:52](../../../tests/raw_material_paddons.rs#L52) · [`preparation_history_pages_scoped_movements_and_groups_transfer_receipts` · history_tests.rs:6](../../../src/db/postgres_preparation/history_tests.rs#L6) · [`preparation_postgres_partial_fifo_atomic_retry_concurrency_and_scope` · preparation.rs:289](../../../src/db/tests/preparation.rs#L289) · [`test · receipt retry survives lost response and keeps request id` · preparation_test.dart:116](../../../../accord_mobile_v2/test/preparation_test.dart#L116) · [`test · insufficient stock response is displayed and is not left pending` · preparation_test.dart:210](../../../../accord_mobile_v2/test/preparation_test.dart#L210) · [`test · pending commands are isolated by account` · preparation_test.dart:228](../../../../accord_mobile_v2/test/preparation_test.dart#L228) · [`test · parallel client saves are blocked and auth errors preserve retry state` · preparation_test.dart:472](../../../../accord_mobile_v2/test/preparation_test.dart#L472)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-PRECEIPT-001](../operations/06-tayyorlov-materiali.md#cr-preceipt-001) | T1 → T1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-PRECEIPT-002](../operations/06-tayyorlov-materiali.md#cr-preceipt-002) | T1 → T1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-PRECEIPT-003](../operations/06-tayyorlov-materiali.md#cr-preceipt-003) | T1 → T1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-PRECEIPT-004](../operations/06-tayyorlov-materiali.md#cr-preceipt-004) | T1 → T2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-PRECEIPT-005](../operations/06-tayyorlov-materiali.md#cr-preceipt-005) | T1 → T2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PRECEIPT-006](../operations/06-tayyorlov-materiali.md#cr-preceipt-006) | W1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PRECEIPT-007](../operations/06-tayyorlov-materiali.md#cr-preceipt-007) | P1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PRECEIPT-008](../operations/06-tayyorlov-materiali.md#cr-preceipt-008) | W1 → T1 → T2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PRECEIPT-009](../operations/06-tayyorlov-materiali.md#cr-preceipt-009) | T1 → T1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PRECEIPT-010](../operations/06-tayyorlov-materiali.md#cr-preceipt-010) | T1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PRECEIPT-011](../operations/06-tayyorlov-materiali.md#cr-preceipt-011) | T1 → W1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PRECEIPT-012](../operations/06-tayyorlov-materiali.md#cr-preceipt-012) | T1 → P1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-PRECEIPT-001

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 ishtirokidagi material va qabul joyi ma’lum. O‘z ombori yoki ruxsatli child warehouse.

**When** tayyorlov_masteri#1 tayyorlov kirimini saqlaydi.

**Then** Kirim, owner, initial_kg, stock va tegishli amallar bir transactionda. T qoldiq va hujjatni tekshiradi. Foydalanilmagan bo‘lsa reversal mumkin.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipts` · `POST /v1/mobile/gscale/material-receipt/simple` · `POST /v1/mobile/preparation/transfers/{transfer_id}/accept`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#preceipt).

Aniq dalil — [`preparation_child_warehouse_receipt_lands_in_child` · preparation.rs:1375](../../../src/db/tests/preparation.rs#L1375).

#### CR-PRECEIPT-002

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 ishtirokidagi material va qabul joyi ma’lum. Bir xil owner, request_id va payload bilan ikkita parallel kirim.

**When** tayyorlov_masteri#1 tayyorlov kirimini saqlaydi.

**Then** Natija bitta. Receipt, stock va kg ikki marta qo‘shilmaydi. T qoldiq va hujjatni tekshiradi. Foydalanilmagan bo‘lsa reversal mumkin.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipts` · `POST /v1/mobile/gscale/material-receipt/simple` · `POST /v1/mobile/preparation/transfers/{transfer_id}/accept`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#preceipt).

Aniq dalil — [`preparation_postgres_partial_fifo_atomic_retry_concurrency_and_scope` · preparation.rs:440](../../../src/db/tests/preparation.rs#L440).

#### CR-PRECEIPT-003

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 ishtirokidagi material va qabul joyi ma’lum. Request_id qayta ishlatilgan, payload boshqa.

**When** tayyorlov_masteri#1 tayyorlov kirimini saqlaydi.

**Then** Idempotency konflikti. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipts` · `POST /v1/mobile/gscale/material-receipt/simple` · `POST /v1/mobile/preparation/transfers/{transfer_id}/accept`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#preceipt).

Aniq dalil — [`preparation_postgres_partial_fifo_atomic_retry_concurrency_and_scope` · preparation.rs:441](../../../src/db/tests/preparation.rs#L441).

#### CR-PRECEIPT-004

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · COVERED

**Given** tayyorlov_masteri#1 ishtirokidagi material va qabul joyi ma’lum. Bir xil material ko‘rinadi, T2 ga ombor berilmagan.

**When** tayyorlov_masteri#2 tayyorlov kirimini saqlaydi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipts` · `POST /v1/mobile/gscale/material-receipt/simple` · `POST /v1/mobile/preparation/transfers/{transfer_id}/accept`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#preceipt).

Aniq dalil — [`preparation_postgres_partial_fifo_atomic_retry_concurrency_and_scope` · preparation.rs:525](../../../src/db/tests/preparation.rs#L525).

#### CR-PRECEIPT-005

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · NOT_COVERED · [Q16](../open-questions/README.md#q16)

**Given** tayyorlov_masteri#1 ishtirokidagi material va qabul joyi ma’lum. T2 ham o‘ziga mos ombor va item bilan T1 ning request_id qiymatini ishlatadi.

**When** tayyorlov_masteri#2 tayyorlov kirimini saqlaydi.

**Then** Biznes qarori ochiq (Q16). Tekshiriladigan kod natijasi — Qaytarish kaliti owner bilan cheklangan. T2 mustaqil operatsiya ochishi mumkin. Bir fizik kirimga mosligini alohida solishtirish kerak. T qoldiq va hujjatni tekshiradi. Foydalanilmagan bo‘lsa reversal mumkin.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipts` · `POST /v1/mobile/gscale/material-receipt/simple` · `POST /v1/mobile/preparation/transfers/{transfer_id}/accept`

**Talab asosi** · Ochiq qaror Q16. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preceipt).

Yaqin test — [`preparation_child_warehouse_receipt_lands_in_child` · preparation.rs:1375](../../../src/db/tests/preparation.rs#L1375) · [`test · GScale simple receipt uses its isolated endpoint` · preparation_test.dart:143](../../../../accord_mobile_v2/test/preparation_test.dart#L143). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PRECEIPT-006

**werka#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** werka#1 ishtirokidagi material va qabul joyi ma’lum. ERP transfer received. T ga berilgan destination, eligible Seriyo lot.

**When** tayyorlov_masteri#1 transferni tayyorlovga qabul qiladi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Transferni bloklash va qayta o‘qish talab qilinadi. Faqat mos lotlar receipt bilan bog‘lanadi. Oldin qabul qilingan bo‘lsa dublikat yaratilmaydi. T qoldiq va hujjatni tekshiradi. Foydalanilmagan bo‘lsa reversal mumkin.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipts` · `POST /v1/mobile/gscale/material-receipt/simple` · `POST /v1/mobile/preparation/transfers/{transfer_id}/accept`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preceipt).

Yaqin test — [`preparation_child_warehouse_receipt_lands_in_child` · preparation.rs:1375](../../../src/db/tests/preparation.rs#L1375) · [`test · GScale simple receipt uses its isolated endpoint` · preparation_test.dart:143](../../../../accord_mobile_v2/test/preparation_test.dart#L143). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PRECEIPT-007

**material_taminotchi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** material_taminotchi#1 ishtirokidagi material va qabul joyi ma’lum. ERP transfer received. T ga berilgan destination, eligible Seriyo lot.

**When** tayyorlov_masteri#1 transferni tayyorlovga qabul qiladi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Transferni bloklash va qayta o‘qish talab qilinadi. Faqat mos lotlar receipt bilan bog‘lanadi. Oldin qabul qilingan bo‘lsa dublikat yaratilmaydi. T qoldiq va hujjatni tekshiradi. Foydalanilmagan bo‘lsa reversal mumkin.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipts` · `POST /v1/mobile/gscale/material-receipt/simple` · `POST /v1/mobile/preparation/transfers/{transfer_id}/accept`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preceipt).

Yaqin test — [`preparation_child_warehouse_receipt_lands_in_child` · preparation.rs:1375](../../../src/db/tests/preparation.rs#L1375) · [`test · GScale simple receipt uses its isolated endpoint` · preparation_test.dart:143](../../../../accord_mobile_v2/test/preparation_test.dart#L143). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PRECEIPT-008

**werka#1 → tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** werka#1 ishtirokidagi material va qabul joyi ma’lum. T1 ayrim lotlarni oldi, T2 da ham destination bor.

**When** tayyorlov_masteri#2 transferga accept yuboradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — T2 uchun qolgan mos lot yoki avvalgi o‘z receipt i kerak. Bir stock uchun ikkinchi receipt yaratilmasligi tekshirilsin. Mos lot bo‘lmasa konflikt. T qoldiq va hujjatni tekshiradi. Foydalanilmagan bo‘lsa reversal mumkin.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipts` · `POST /v1/mobile/gscale/material-receipt/simple` · `POST /v1/mobile/preparation/transfers/{transfer_id}/accept`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preceipt).

Yaqin test — [`preparation_child_warehouse_receipt_lands_in_child` · preparation.rs:1375](../../../src/db/tests/preparation.rs#L1375) · [`test · GScale simple receipt uses its isolated endpoint` · preparation_test.dart:143](../../../../accord_mobile_v2/test/preparation_test.dart#L143). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PRECEIPT-009

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 ishtirokidagi material va qabul joyi ma’lum. GScale simple ishlatilmoqda.

**When** tayyorlov_masteri#1 simple tarozi kirimini tasdiqlaydi.

**Then** Exclusive warehouse va assigned item qayta tekshiriladi. Kirim, owner, initial_kg, stock va tegishli amallar bir transactionda. T qoldiq va hujjatni tekshiradi. Foydalanilmagan bo‘lsa reversal mumkin.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipts` · `POST /v1/mobile/gscale/material-receipt/simple` · `POST /v1/mobile/preparation/transfers/{transfer_id}/accept`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#preceipt).

Yaqin test — [`test · explicit scale destination overrides saved default warehouse` · preparation_scale_receipt_test.dart:128](../../../../accord_mobile_v2/test/preparation_scale_receipt_test.dart#L128).

#### CR-PRECEIPT-010

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P0 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ishtirokidagi material va qabul joyi ma’lum. Tayyorlov receipts endpointi.

**When** tayyorlov_ishchisi#1 tayyorlov kirimini saqlaydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — T ning o‘rniga boshqa rol kirim qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipts` · `POST /v1/mobile/gscale/material-receipt/simple` · `POST /v1/mobile/preparation/transfers/{transfer_id}/accept`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preceipt).

Yaqin test — [`preparation_child_warehouse_receipt_lands_in_child` · preparation.rs:1375](../../../src/db/tests/preparation.rs#L1375) · [`test · GScale simple receipt uses its isolated endpoint` · preparation_test.dart:143](../../../../accord_mobile_v2/test/preparation_test.dart#L143). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PRECEIPT-011

**tayyorlov_masteri#1 → werka#1** · P0 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ishtirokidagi material va qabul joyi ma’lum. Tayyorlov receipts endpointi.

**When** werka#1 tayyorlov kirimini saqlaydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — T ning o‘rniga boshqa rol kirim qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipts` · `POST /v1/mobile/gscale/material-receipt/simple` · `POST /v1/mobile/preparation/transfers/{transfer_id}/accept`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preceipt).

Yaqin test — [`preparation_child_warehouse_receipt_lands_in_child` · preparation.rs:1375](../../../src/db/tests/preparation.rs#L1375) · [`test · GScale simple receipt uses its isolated endpoint` · preparation_test.dart:143](../../../../accord_mobile_v2/test/preparation_test.dart#L143). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PRECEIPT-012

**tayyorlov_masteri#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ishtirokidagi material va qabul joyi ma’lum. Tayyorlov receipts endpointi.

**When** material_taminotchi#1 tayyorlov kirimini saqlaydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — T ning o‘rniga boshqa rol kirim qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipts` · `POST /v1/mobile/gscale/material-receipt/simple` · `POST /v1/mobile/preparation/transfers/{transfer_id}/accept`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preceipt).

Yaqin test — [`preparation_child_warehouse_receipt_lands_in_child` · preparation.rs:1375](../../../src/db/tests/preparation.rs#L1375) · [`test · GScale simple receipt uses its isolated endpoint` · preparation_test.dart:143](../../../../accord_mobile_v2/test/preparation_test.dart#L143). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## PCONSUME

### Orderga tayyorlov sarfi va FIFO

**Flutter va state** · [`_reload` · preparation_screen.dart:149](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_screen.dart#L149) · [`_createWarehouse` · preparation_screen_forms.dart:268](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_screen_forms.dart#L268) · [`_loadLegacyMaterialTabs` · preparation_list.dart:173](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/preparation/preparation_list.dart#L173) · [`_connectLive` · preparation_list.dart:429](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/preparation/preparation_list.dart#L429) · [`_showDetail` · preparation_list.dart:628](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/preparation/preparation_list.dart#L628) · [`preparationSubmit` · mobile_api_preparation.dart:224](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L224) · [`_submitPreparationCommand` · mobile_api_preparation.dart:278](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L278) · [`_submitPreparationCommand` · mobile_api_preparation.dart:333](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L333) · [`preparationSnapshot` · mobile_api_preparation.dart:27](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L27) · [`preparationSnapshot` · mobile_api_preparation.dart:34](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L34) · [`preparationHistory` · mobile_api_preparation_history.dart:21](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_history.dart#L21)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/preparation/consumptions` · `POST /v1/mobile/preparation/materials` · `POST /v1/mobile/preparation/receipts` · `POST /v1/mobile/gscale/material-receipt/simple` · `POST /v1/mobile/preparation/receipt-reversals` · `GET /v1/mobile/preparation/snapshot` · `GET /v1/mobile/preparation/history` · `GET /v1/mobile/preparation/material-stock`

**Router** · [`routes` · core.rs:135](../../../src/http/router/mobile/core.rs#L135) · [`routes` · core.rs:120](../../../src/http/router/mobile/core.rs#L120) · [`routes` · core.rs:129](../../../src/http/router/mobile/core.rs#L129) · [`routes` · core.rs:267](../../../src/http/router/mobile/core.rs#L267) · [`routes` · core.rs:134](../../../src/http/router/mobile/core.rs#L134) · [`routes` · core.rs:42](../../../src/http/router/mobile/core.rs#L42) · [`routes` · core.rs:74](../../../src/http/router/mobile/core.rs#L74) · [`routes` · core.rs:75](../../../src/http/router/mobile/core.rs#L75)

**Ruxsat** · T va preparation.access. Jamoa faol master_ref bo‘yicha, a’zolik ended_at IS NULL. Sarf uchun kamida bitta mos calculate qatlam, released yoki in_progress, expected_order_kg aynan mos. Har bir lot qulfdan keyin qayta tekshiriladi.

**ERP, domen va saqlash** · [`require_preparation_access` · preparation.rs:66](../../../src/http/handlers/preparation.rs#L66) · [`consume` · consume.rs:39](../../../src/db/postgres_preparation_parts/consume.rs#L39) · [`consume` · consume.rs:104](../../../src/db/postgres_preparation_parts/consume.rs#L104) · [`required_kg` · preparation.rs:308](../../../src/core/preparation.rs#L308) · [`quantities` · preparation.rs:390](../../../src/core/preparation.rs#L390) · [`consumption` · preparation.rs:441](../../../src/http/handlers/preparation.rs#L441) · [`warehouse_material_scopes` · preparation.rs:187](../../../src/http/handlers/preparation.rs#L187) · [`history` · preparation.rs:273](../../../src/http/handlers/preparation.rs#L273) · [`material_stock` · material_stock.rs:3](../../../src/http/handlers/preparation/material_stock.rs#L3) · [`consume` · consume.rs:2](../../../src/db/postgres_preparation_parts/consume.rs#L2) · [`consume` · consume.rs:65](../../../src/db/postgres_preparation_parts/consume.rs#L65) · [`consume` · consume.rs:96](../../../src/db/postgres_preparation_parts/consume.rs#L96) · [`consume` · consume.rs:143](../../../src/db/postgres_preparation_parts/consume.rs#L143) · [`begin` · list_responsibilities.rs:286](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L286) · [`replay` · list_responsibilities.rs:314](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L314) · [`snapshot_inner` · stock_snapshot.rs:18](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L18) · [`material_stock` · material_stock.rs:6](../../../src/db/postgres_preparation/material_stock.rs#L6) · [`finish_page` · material_stock.rs:109](../../../src/db/postgres_preparation/material_stock.rs#L109)

**Yaqin testlar** · [`preparation_decimal_and_rounding_are_exact` · preparation_tests.rs:23](../../../src/core/preparation_tests.rs#L23) · [`preparation_recipe_rejects_duplicate_and_invalid_percent` · preparation_tests.rs:66](../../../src/core/preparation_tests.rs#L66) · [`preparation_postgres_partial_fifo_atomic_retry_concurrency_and_scope` · preparation.rs:289](../../../src/db/tests/preparation.rs#L289) · [`test · order consumption reviews only spendable Seriyo and retries the same command` · preparation_order_consumption_test.dart:28](../../../../accord_mobile_v2/test/preparation_order_consumption_test.dart#L28) · [`test · exact KG calculation shares ERP precision and rounding` · preparation_test.dart:104](../../../../accord_mobile_v2/test/preparation_test.dart#L104) · [`test · receipt retry survives lost response and keeps request id` · preparation_test.dart:116](../../../../accord_mobile_v2/test/preparation_test.dart#L116) · [`test · insufficient stock response is displayed and is not left pending` · preparation_test.dart:210](../../../../accord_mobile_v2/test/preparation_test.dart#L210) · [`test · pending commands are isolated by account` · preparation_test.dart:228](../../../../accord_mobile_v2/test/preparation_test.dart#L228) · [`test · parallel client saves are blocked and auth errors preserve retry state` · preparation_test.dart:472](../../../../accord_mobile_v2/test/preparation_test.dart#L472) · [`preparation_material_stock_lists_scoped_lots_and_untruncated_ledger_totals` · preparation.rs:143](../../../src/db/tests/preparation.rs#L143) · [`preparation_snapshot_lists_shared_raw_catalog_and_balances` · preparation.rs:872](../../../src/db/tests/preparation.rs#L872) · [`preparation_history_pages_scoped_movements_and_groups_transfer_receipts` · history_tests.rs:6](../../../src/db/postgres_preparation/history_tests.rs#L6) · [`test · warehouse list and detail refresh automatically after kirim` · preparation_test.dart:357](../../../../accord_mobile_v2/test/preparation_test.dart#L357)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-PCONSUME-001](../operations/06-tayyorlov-materiali.md#cr-pconsume-001) | T1 → T1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-PCONSUME-002](../operations/06-tayyorlov-materiali.md#cr-pconsume-002) | T1 → T1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-PCONSUME-003](../operations/06-tayyorlov-materiali.md#cr-pconsume-003) | T1 → T1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-PCONSUME-004](../operations/06-tayyorlov-materiali.md#cr-pconsume-004) | T1 → T1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-PCONSUME-005](../operations/06-tayyorlov-materiali.md#cr-pconsume-005) | T1 → T2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PCONSUME-006](../operations/06-tayyorlov-materiali.md#cr-pconsume-006) | T1 → D1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PCONSUME-007](../operations/06-tayyorlov-materiali.md#cr-pconsume-007) | G1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PCONSUME-008](../operations/06-tayyorlov-materiali.md#cr-pconsume-008) | D1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PCONSUME-009](../operations/06-tayyorlov-materiali.md#cr-pconsume-009) | P1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PCONSUME-010](../operations/06-tayyorlov-materiali.md#cr-pconsume-010) | A1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PCONSUME-011](../operations/06-tayyorlov-materiali.md#cr-pconsume-011) | H1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PCONSUME-012](../operations/06-tayyorlov-materiali.md#cr-pconsume-012) | T1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PCONSUME-013](../operations/06-tayyorlov-materiali.md#cr-pconsume-013) | T1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PCONSUME-014](../operations/06-tayyorlov-materiali.md#cr-pconsume-014) | T1 → P1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-PCONSUME-001

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 bilan bog‘liq material yoki order tayyor. Qoldiq yetadi, bir nechta lotdan qisman ajratish.

**When** tayyorlov_masteri#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** FIFO tartibida. Receipt miqdori saqlanadi. To‘liq lot consumed va samarali nol, qisman lot available va qoldiq. Ajratmalar, manfiy eventlar va order sarfi birga commit. T tarix va balansni qayta o‘qiydi. Band qism qayta ishlatilmasin.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/consumptions`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#pconsume).

Aniq dalil — [`preparation_postgres_partial_fifo_atomic_retry_concurrency_and_scope` · preparation.rs:468](../../../src/db/tests/preparation.rs#L468).

#### CR-PCONSUME-002

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 bilan bog‘liq material yoki order tayyor. Shu owner va orderga avval yozildi, yangi kalit.

**When** tayyorlov_masteri#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Ikkinchi sarf yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/consumptions`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#pconsume).

Aniq dalil — [`preparation_postgres_partial_fifo_atomic_retry_concurrency_and_scope` · preparation.rs:476](../../../src/db/tests/preparation.rs#L476).

#### CR-PCONSUME-003

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 bilan bog‘liq material yoki order tayyor. Oxirgi material yetishmaydi.

**When** tayyorlov_masteri#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Butun operatsiya rollback. Dastlabki lotlar ham qaytadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/consumptions`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#pconsume).

Aniq dalil — [`preparation_postgres_partial_fifo_atomic_retry_concurrency_and_scope` · preparation.rs:556](../../../src/db/tests/preparation.rs#L556).

#### CR-PCONSUME-004

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 bilan bog‘liq material yoki order tayyor. Ikki order bir xil oxirgi qoldiqqa talabgor. Birinchisi oldi, ikkinchisiga yetmaydi.

**When** tayyorlov_masteri#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Ikkinchi operatsiya rollback, faqat g‘olib balansga ta’sir qiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/consumptions`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#pconsume).

Aniq dalil — [`preparation_postgres_partial_fifo_atomic_retry_concurrency_and_scope` · preparation.rs:618](../../../src/db/tests/preparation.rs#L618).

#### CR-PCONSUME-005

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · NOT_COVERED · [Q16](../open-questions/README.md#q16)

**Given** tayyorlov_masteri#1 bilan bog‘liq material yoki order tayyor. O‘sha order, ikkalasiga mos hisob qatlami, T2 ning o‘z lotlari, alohida owner.

**When** tayyorlov_masteri#2 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Biznes qarori ochiq (Q16). Tekshiriladigan kod natijasi — Dublikat to‘sig‘i owner_ref va order_id bo‘yicha. T2 shartlarni bajarsa ikkinchi mustaqil sarf mumkin. Order bo‘yicha umumiy foiz va kg ni solishtirish zarur. T tarix va balansni qayta o‘qiydi. Band qism qayta ishlatilmasin.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/consumptions`

**Talab asosi** · Ochiq qaror Q16. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pconsume).

Yaqin test — [`preparation_decimal_and_rounding_are_exact` · preparation_tests.rs:23](../../../src/core/preparation_tests.rs#L23) · [`preparation_recipe_rejects_duplicate_and_invalid_percent` · preparation_tests.rs:66](../../../src/core/preparation_tests.rs#L66). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PCONSUME-006

**tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 bilan bog‘liq material yoki order tayyor. D mas’uliyatni yechdi, mos qatlam qolmadi. Yangi request.

**When** tayyorlov_masteri#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Yangi sarf scope tekshiruvidan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/consumptions`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pconsume).

Yaqin test — [`preparation_postgres_partial_fifo_atomic_retry_concurrency_and_scope` · preparation.rs:603](../../../src/db/tests/preparation.rs#L603).

#### CR-PCONSUME-007

**brigader#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** brigader#1 bilan bog‘liq material yoki order tayyor. Buyurtma kg o‘zgargan yoki order tugagan.

**When** tayyorlov_masteri#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Eski kutilgan kg qabul qilinmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/consumptions`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pconsume).

Yaqin test — [`preparation_postgres_partial_fifo_atomic_retry_concurrency_and_scope` · preparation.rs:577](../../../src/db/tests/preparation.rs#L577).

#### CR-PCONSUME-008

**admin#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 bilan bog‘liq material yoki order tayyor. Buyurtma kg o‘zgargan yoki order tugagan.

**When** tayyorlov_masteri#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Eski kutilgan kg qabul qilinmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/consumptions`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pconsume).

Yaqin test — [`preparation_postgres_partial_fifo_atomic_retry_concurrency_and_scope` · preparation.rs:577](../../../src/db/tests/preparation.rs#L577).

#### CR-PCONSUME-009

**material_taminotchi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** material_taminotchi#1 bilan bog‘liq material yoki order tayyor. Lotga buyurtma biriktirilgan, apparatda ishlatilgan yoki bo‘lingan.

**When** tayyorlov_masteri#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Qulf kutilgan bo‘lsa ham AVAILABLE_STOCK qayta o‘qiladi. Yaroqsiz lot tashlab ketiladi. Boshqa lot yetmasa rollback, yetsa faqat o‘shalardan sarf. T tarix va balansni qayta o‘qiydi. Band qism qayta ishlatilmasin.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/consumptions`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pconsume).

Yaqin test — [`preparation_decimal_and_rounding_are_exact` · preparation_tests.rs:23](../../../src/core/preparation_tests.rs#L23) · [`preparation_recipe_rejects_duplicate_and_invalid_percent` · preparation_tests.rs:66](../../../src/core/preparation_tests.rs#L66). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PCONSUME-010

**aparatchi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** aparatchi#1 bilan bog‘liq material yoki order tayyor. Lotga buyurtma biriktirilgan, apparatda ishlatilgan yoki bo‘lingan.

**When** tayyorlov_masteri#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Qulf kutilgan bo‘lsa ham AVAILABLE_STOCK qayta o‘qiladi. Yaroqsiz lot tashlab ketiladi. Boshqa lot yetmasa rollback, yetsa faqat o‘shalardan sarf. T tarix va balansni qayta o‘qiydi. Band qism qayta ishlatilmasin.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/consumptions`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pconsume).

Yaqin test — [`preparation_decimal_and_rounding_are_exact` · preparation_tests.rs:23](../../../src/core/preparation_tests.rs#L23) · [`preparation_recipe_rejects_duplicate_and_invalid_percent` · preparation_tests.rs:66](../../../src/core/preparation_tests.rs#L66). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PCONSUME-011

**homashyo_rezkachi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** homashyo_rezkachi#1 bilan bog‘liq material yoki order tayyor. Lotga buyurtma biriktirilgan, apparatda ishlatilgan yoki bo‘lingan.

**When** tayyorlov_masteri#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Qulf kutilgan bo‘lsa ham AVAILABLE_STOCK qayta o‘qiladi. Yaroqsiz lot tashlab ketiladi. Boshqa lot yetmasa rollback, yetsa faqat o‘shalardan sarf. T tarix va balansni qayta o‘qiydi. Band qism qayta ishlatilmasin.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/consumptions`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pconsume).

Yaqin test — [`preparation_decimal_and_rounding_are_exact` · preparation_tests.rs:23](../../../src/core/preparation_tests.rs#L23) · [`preparation_recipe_rejects_duplicate_and_invalid_percent` · preparation_tests.rs:66](../../../src/core/preparation_tests.rs#L66). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PCONSUME-012

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P0 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 bilan bog‘liq material yoki order tayyor. Tayyorlov consumption uchun T zarur.

**When** tayyorlov_ishchisi#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/consumptions`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pconsume).

Yaqin test — [`preparation_decimal_and_rounding_are_exact` · preparation_tests.rs:23](../../../src/core/preparation_tests.rs#L23) · [`preparation_recipe_rejects_duplicate_and_invalid_percent` · preparation_tests.rs:66](../../../src/core/preparation_tests.rs#L66). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PCONSUME-013

**tayyorlov_masteri#1 → aparatchi#1** · P0 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 bilan bog‘liq material yoki order tayyor. Tayyorlov consumption uchun T zarur.

**When** aparatchi#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/consumptions`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pconsume).

Yaqin test — [`preparation_decimal_and_rounding_are_exact` · preparation_tests.rs:23](../../../src/core/preparation_tests.rs#L23) · [`preparation_recipe_rejects_duplicate_and_invalid_percent` · preparation_tests.rs:66](../../../src/core/preparation_tests.rs#L66). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PCONSUME-014

**tayyorlov_masteri#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 bilan bog‘liq material yoki order tayyor. Tayyorlov consumption uchun T zarur.

**When** material_taminotchi#1 tanlangan ombordan foizlar bilan consumption yuboradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/consumptions`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pconsume).

Yaqin test — [`preparation_decimal_and_rounding_are_exact` · preparation_tests.rs:23](../../../src/core/preparation_tests.rs#L23) · [`preparation_recipe_rejects_duplicate_and_invalid_percent` · preparation_tests.rs:66](../../../src/core/preparation_tests.rs#L66). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## PREVERSE

### Tayyorlov kirimini orqaga qaytarish

**Flutter va state** · [`_reload` · preparation_screen.dart:149](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_screen.dart#L149) · [`_createWarehouse` · preparation_screen_forms.dart:268](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_screen_forms.dart#L268) · [`_showReceiptActions` · preparation_history_operation_card.dart:81](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/widgets/preparation_history_operation_card.dart#L81) · [`preparationReverseReceipt` · mobile_api_preparation.dart:252](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L252) · [`_submitPreparationCommand` · mobile_api_preparation.dart:278](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L278) · [`_submitPreparationCommand` · mobile_api_preparation.dart:333](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L333)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/preparation/receipt-reversals` · `POST /v1/mobile/preparation/materials` · `POST /v1/mobile/preparation/receipts` · `POST /v1/mobile/gscale/material-receipt/simple` · `POST /v1/mobile/preparation/consumptions`

**Router** · [`routes` · core.rs:134](../../../src/http/router/mobile/core.rs#L134) · [`routes` · core.rs:120](../../../src/http/router/mobile/core.rs#L120) · [`routes` · core.rs:129](../../../src/http/router/mobile/core.rs#L129) · [`routes` · core.rs:267](../../../src/http/router/mobile/core.rs#L267) · [`routes` · core.rs:135](../../../src/http/router/mobile/core.rs#L135)

**Ruxsat** · T va preparation.access. Jamoa faol master_ref bo‘yicha, a’zolik ended_at IS NULL. Receipt owner, joriy joy, to‘liq original kg, status, assignment, split, allocation va keyingi eventlar tekshiriladi.

**ERP, domen va saqlash** · [`require_preparation_access` · preparation.rs:66](../../../src/http/handlers/preparation.rs#L66) · [`reverse_receipt` · create_material.rs:323](../../../src/db/postgres_preparation_parts/create_material.rs#L323) · [`receipt_reversal` · preparation.rs:397](../../../src/http/handlers/preparation.rs#L397) · [`reverse_receipt` · create_material.rs:252](../../../src/db/postgres_preparation_parts/create_material.rs#L252) · [`reverse_receipt` · create_material.rs:352](../../../src/db/postgres_preparation_parts/create_material.rs#L352) · [`reverse_receipt` · create_material.rs:393](../../../src/db/postgres_preparation_parts/create_material.rs#L393) · [`reverse_receipt` · create_material.rs:447](../../../src/db/postgres_preparation_parts/create_material.rs#L447) · [`begin` · list_responsibilities.rs:286](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L286) · [`replay` · list_responsibilities.rs:314](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L314)

**Yaqin testlar** · [`preparation_receipt_reversal_is_append_only_and_guarded` · preparation.rs:662](../../../src/db/tests/preparation.rs#L662) · [`preparation_warehouse_ownership_atomicity_stock_and_rename` · preparation_warehouse_management.rs:40](../../../tests/preparation_warehouse_management.rs#L40) · [`test · receipt reversal uses its dedicated preparation endpoint` · preparation_test.dart:161](../../../../accord_mobile_v2/test/preparation_test.dart#L161) · [`test · receipt history long press exposes cancellation action` · preparation_test.dart:184](../../../../accord_mobile_v2/test/preparation_test.dart#L184) · [`preparation_postgres_partial_fifo_atomic_retry_concurrency_and_scope` · preparation.rs:289](../../../src/db/tests/preparation.rs#L289) · [`test · receipt retry survives lost response and keeps request id` · preparation_test.dart:116](../../../../accord_mobile_v2/test/preparation_test.dart#L116) · [`test · insufficient stock response is displayed and is not left pending` · preparation_test.dart:210](../../../../accord_mobile_v2/test/preparation_test.dart#L210) · [`test · pending commands are isolated by account` · preparation_test.dart:228](../../../../accord_mobile_v2/test/preparation_test.dart#L228) · [`test · parallel client saves are blocked and auth errors preserve retry state` · preparation_test.dart:472](../../../../accord_mobile_v2/test/preparation_test.dart#L472)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-PREVERSE-001](../operations/06-tayyorlov-materiali.md#cr-preverse-001) | T1 → T1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-PREVERSE-002](../operations/06-tayyorlov-materiali.md#cr-preverse-002) | T1 → T2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREVERSE-003](../operations/06-tayyorlov-materiali.md#cr-preverse-003) | T1 → D1 → T2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREVERSE-004](../operations/06-tayyorlov-materiali.md#cr-preverse-004) | T1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PREVERSE-005](../operations/06-tayyorlov-materiali.md#cr-preverse-005) | T1 → P1 → T1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREVERSE-006](../operations/06-tayyorlov-materiali.md#cr-preverse-006) | T1 → H1 → T1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREVERSE-007](../operations/06-tayyorlov-materiali.md#cr-preverse-007) | T1 → A1 → T1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREVERSE-008](../operations/06-tayyorlov-materiali.md#cr-preverse-008) | T1 → I1 → T1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREVERSE-009](../operations/06-tayyorlov-materiali.md#cr-preverse-009) | T1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREVERSE-010](../operations/06-tayyorlov-materiali.md#cr-preverse-010) | T1 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PREVERSE-011](../operations/06-tayyorlov-materiali.md#cr-preverse-011) | T1 → W1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-PREVERSE-001

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. 12.5 kg ishlatilmagan, joy va miqdor mos.

**When** tayyorlov_masteri#1 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Asl tarix saqlanadi. Stock deleted, receipt_reversal va manfiy harakat yoziladi. T tarixda reversed ni, boshqa rollar qoldiqdan chiqishini tekshiradi.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipt-reversals`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#preverse).

Aniq dalil — [`preparation_receipt_reversal_is_append_only_and_guarded` · preparation.rs:743](../../../src/db/tests/preparation.rs#L743).

#### CR-PREVERSE-002

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. T2 yangi master yoki boshqa egadir.

**When** tayyorlov_masteri#2 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — receipt.owner_ref eski T1 ga tegishli. Jamoa meros bo‘lsa ham kirim boshqa. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipt-reversals`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preverse).

Yaqin test — [`preparation_receipt_reversal_is_append_only_and_guarded` · preparation.rs:662](../../../src/db/tests/preparation.rs#L662) · [`preparation_warehouse_ownership_atomicity_stock_and_rename` · preparation_warehouse_management.rs:40](../../../tests/preparation_warehouse_management.rs#L40). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREVERSE-003

**tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#2** · P0 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. T2 yangi master yoki boshqa egadir.

**When** tayyorlov_masteri#2 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — receipt.owner_ref eski T1 ga tegishli. Jamoa meros bo‘lsa ham kirim boshqa. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipt-reversals`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preverse).

Yaqin test — [`preparation_receipt_reversal_is_append_only_and_guarded` · preparation.rs:662](../../../src/db/tests/preparation.rs#L662) · [`preparation_warehouse_ownership_atomicity_stock_and_rename` · preparation_warehouse_management.rs:40](../../../tests/preparation_warehouse_management.rs#L40). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREVERSE-004

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. Yangi request, allaqachon qaytarilgan yoki lot ishlatilgan.

**When** tayyorlov_masteri#1 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Qayta reversal yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipt-reversals`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#preverse).

Yaqin test — [`preparation_receipt_reversal_is_append_only_and_guarded` · preparation.rs:841](../../../src/db/tests/preparation.rs#L841).

#### CR-PREVERSE-005

**tayyorlov_masteri#1 → material_taminotchi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. Ikkinchi shaxs shu stockni orderga uladi, bo‘ldi yoki sarfladi.

**When** tayyorlov_masteri#1 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Keyingi bog‘lanish mavjudligi yetarli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipt-reversals`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preverse).

Yaqin test — [`preparation_receipt_reversal_is_append_only_and_guarded` · preparation.rs:841](../../../src/db/tests/preparation.rs#L841). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREVERSE-006

**tayyorlov_masteri#1 → homashyo_rezkachi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. Ikkinchi shaxs shu stockni orderga uladi, bo‘ldi yoki sarfladi.

**When** tayyorlov_masteri#1 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Keyingi bog‘lanish mavjudligi yetarli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipt-reversals`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preverse).

Yaqin test — [`preparation_receipt_reversal_is_append_only_and_guarded` · preparation.rs:841](../../../src/db/tests/preparation.rs#L841). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREVERSE-007

**tayyorlov_masteri#1 → aparatchi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. Ikkinchi shaxs shu stockni orderga uladi, bo‘ldi yoki sarfladi.

**When** tayyorlov_masteri#1 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Keyingi bog‘lanish mavjudligi yetarli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipt-reversals`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preverse).

Yaqin test — [`preparation_receipt_reversal_is_append_only_and_guarded` · preparation.rs:841](../../../src/db/tests/preparation.rs#L841). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREVERSE-008

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. Ikkinchi shaxs shu stockni orderga uladi, bo‘ldi yoki sarfladi.

**When** tayyorlov_masteri#1 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Keyingi bog‘lanish mavjudligi yetarli. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipt-reversals`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#preverse).

Yaqin test — [`preparation_receipt_reversal_is_append_only_and_guarded` · preparation.rs:841](../../../src/db/tests/preparation.rs#L841). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREVERSE-009

**tayyorlov_masteri#1 → material_taminotchi#1** · P0 · NOT_COVERED

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. Tayyorlov kirim egasi emas.

**When** material_taminotchi#1 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipt-reversals`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#preverse).

Yaqin test — [`preparation_receipt_reversal_is_append_only_and_guarded` · preparation.rs:662](../../../src/db/tests/preparation.rs#L662) · [`preparation_warehouse_ownership_atomicity_stock_and_rename` · preparation_warehouse_management.rs:40](../../../tests/preparation_warehouse_management.rs#L40). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREVERSE-010

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P0 · NOT_COVERED

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. Tayyorlov kirim egasi emas.

**When** tayyorlov_ishchisi#1 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipt-reversals`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#preverse).

Yaqin test — [`preparation_receipt_reversal_is_append_only_and_guarded` · preparation.rs:662](../../../src/db/tests/preparation.rs#L662) · [`preparation_warehouse_ownership_atomicity_stock_and_rename` · preparation_warehouse_management.rs:40](../../../tests/preparation_warehouse_management.rs#L40). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PREVERSE-011

**tayyorlov_masteri#1 → werka#1** · P0 · NOT_COVERED

**Given** tayyorlov_masteri#1 ishtirokidagi kirim bor. Tayyorlov kirim egasi emas.

**When** werka#1 receipt-reversals ga sabab bilan so‘rov beradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/receipt-reversals`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#preverse).

Yaqin test — [`preparation_receipt_reversal_is_append_only_and_guarded` · preparation.rs:662](../../../src/db/tests/preparation.rs#L662) · [`preparation_warehouse_ownership_atomicity_stock_and_rename` · preparation_warehouse_management.rs:40](../../../tests/preparation_warehouse_management.rs#L40). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## FORMULA

### Retsept, shnek, variant va buyurtma nusxasi

**Flutter va state** · [`_reload` · preparation_order_formula_screen.dart:235](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_formula_screen.dart#L235) · [`_startProduction` · preparation_order_formula_screen.dart:347](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_formula_screen.dart#L347) · [`_save` · preparation_order_formula_screen.dart:767](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_formula_screen.dart#L767) · [`preparationFormulaLibrary` · mobile_api_preparation.dart:473](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L473) · [`preparation_formula_library_store` · preparation_formula_library_store.dart:15](../../../../accord_mobile_v2/lib/src/features/preparation/state/preparation_formula_library_store.dart#L15) · [`preparationUpsertFormula` · mobile_api_preparation.dart:534](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L534) · [`preparationDeleteFormula` · mobile_api_preparation.dart:568](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L568) · [`preparationRenameFormulaSet` · mobile_api_preparation.dart:508](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L508) · [`preparationRenameFormulaVariant` · mobile_api_preparation.dart:710](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L710) · [`preparationSelectFormulaVariant` · mobile_api_preparation.dart:698](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L698) · [`preparationRemoveFormulaVariantFromOrder` · mobile_api_preparation.dart:830](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L830) · [`preparationUpdateRecipeAdditives` · mobile_api_preparation.dart:601](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L601) · [`preparationUpdateFormulaShares` · mobile_api_preparation.dart:640](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L640) · [`preparationReuseFormulaVariant` · mobile_api_preparation.dart:794](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L794) · [`preparationFormulaCatalog` · mobile_api_preparation.dart:431](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L431) · [`preparationFormulaSets` · mobile_api_preparation.dart:460](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L460) · [`preparationRenameFormulaSet` · mobile_api_preparation.dart:518](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L518) · [`preparationFormulaVariants` · mobile_api_preparation.dart:680](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L680) · [`preparationCreateFormulaVariant` · mobile_api_preparation.dart:780](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L780) · [`preparationFormulaLibraryLive` · mobile_api_preparation.dart:501](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L501) · [`preparationRemoveFormulaVariantFromOrder` · mobile_api_preparation.dart:837](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L837) · [`preparationUpdateRecipeAdditives` · mobile_api_preparation.dart:610](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L610) · [`preparationReuseFormulaVariant` · mobile_api_preparation.dart:804](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L804)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/preparation/formula-orders` · `GET /v1/mobile/preparation/formula-catalog` · `GET /v1/mobile/preparation/formula-sets` · `GET /v1/mobile/preparation/formula-variants` · `GET /v1/mobile/preparation/formulas/live` · `GET /v1/mobile/preparation/formulas` · `POST /v1/mobile/preparation/formulas` · `DELETE /v1/mobile/preparation/formulas` · `GET /v1/mobile/preparation/formulas/saved` · `PATCH /v1/mobile/preparation/formulas/saved` · `DELETE /v1/mobile/preparation/formulas/saved` · `PATCH /v1/mobile/preparation/formula-sets` · `POST /v1/mobile/preparation/formula-variants` · `PATCH /v1/mobile/preparation/formula-variants` · `POST /v1/mobile/preparation/formula-variants/order` · `DELETE /v1/mobile/preparation/formula-variants/order` · `PATCH /v1/mobile/preparation/formulas/shares` · `PATCH /v1/mobile/preparation/formulas/saved/shares` · `PATCH /v1/mobile/preparation/formula-variants/additives` · `POST /v1/mobile/preparation/formula-variants/reuse`

**Router** · [`routes` · core.rs:103](../../../src/http/router/mobile/core.rs#L103) · [`routes` · core.rs:104](../../../src/http/router/mobile/core.rs#L104) · [`routes` · core.rs:106](../../../src/http/router/mobile/core.rs#L106) · [`routes` · core.rs:108](../../../src/http/router/mobile/core.rs#L108) · [`routes` · core.rs:105](../../../src/http/router/mobile/core.rs#L105) · [`routes` · core.rs:137](../../../src/http/router/mobile/core.rs#L137) · [`routes` · core.rs:115](../../../src/http/router/mobile/core.rs#L115) · [`routes` · core.rs:113](../../../src/http/router/mobile/core.rs#L113) · [`routes` · core.rs:118](../../../src/http/router/mobile/core.rs#L118) · [`routes` · core.rs:119](../../../src/http/router/mobile/core.rs#L119) · [`routes` · core.rs:111](../../../src/http/router/mobile/core.rs#L111) · [`routes` · core.rs:112](../../../src/http/router/mobile/core.rs#L112)

**Ruxsat** · T va preparation.access. Jamoa faol master_ref bo‘yicha, a’zolik ended_at IS NULL. owner_ref, mahsulot, mas’ul material va order_id doirasi. Variant versiyasi va nomi ham tekshiriladi.

**ERP, domen va saqlash** · [`require_preparation_access` · preparation.rs:66](../../../src/http/handlers/preparation.rs#L66) · [`reuse_formula_variant_in_order` · formula_variant_reuse.rs:73](../../../src/db/postgres_preparation/formula_variant_reuse.rs#L73) · [`normalized_lines` · formula_variant_target.rs:183](../../../src/core/preparation_parts/formula_variant_target.rs#L183) · [`normalize_variant_name` · formula_variant_target.rs:14](../../../src/core/preparation_parts/formula_variant_target.rs#L14) · [`normalized` · formula_variant_target.rs:133](../../../src/core/preparation_parts/formula_variant_target.rs#L133) · [`normalized` · formula_variant_target.rs:73](../../../src/core/preparation_parts/formula_variant_target.rs#L73) · [`normalized` · formula_variant_target.rs:102](../../../src/core/preparation_parts/formula_variant_target.rs#L102) · [`formula_orders` · formula_orders.rs:8](../../../src/db/postgres_preparation/formula_orders.rs#L8) · [`formula_set_rows` · formula_sets.rs:10](../../../src/db/postgres_preparation/formula_sets.rs#L10) · [`formula_catalog_rows` · formula_catalog.rs:13](../../../src/db/postgres_preparation/formula_catalog.rs#L13) · [`order_scope` · formula_variant_orders.rs:21](../../../src/db/postgres_preparation/formula_variant_orders.rs#L21) · [`since` · formula_live.rs:57](../../../src/db/postgres_preparation/formula_live.rs#L57) · [`upsert_formula_in_order` · consume.rs:163](../../../src/db/postgres_preparation_parts/consume.rs#L163) · [`delete_formula_in_order` · consume.rs:271](../../../src/db/postgres_preparation_parts/consume.rs#L271) · [`upsert_order_component` · order_formula_contents.rs:30](../../../src/db/postgres_preparation/order_formula_contents.rs#L30) · [`update_saved_formula_variant` · saved_formulas.rs:48](../../../src/db/postgres_preparation/saved_formulas.rs#L48) · [`delete_saved_formula_variant` · saved_formulas.rs:116](../../../src/db/postgres_preparation/saved_formulas.rs#L116) · [`formula_write_transaction` · formula_shares.rs:4](../../../src/db/postgres_preparation/formula_shares.rs#L4) · [`rename_formula_set` · formula_sets.rs:90](../../../src/db/postgres_preparation/formula_sets.rs#L90) · [`create_formula_variant` · formula_variants.rs:70](../../../src/db/postgres_preparation/formula_variants.rs#L70) · [`rename_formula_variant` · formula_variant_orders.rs:161](../../../src/db/postgres_preparation/formula_variant_orders.rs#L161) · [`select_formula_variant` · formula_variant_orders.rs:128](../../../src/db/postgres_preparation/formula_variant_orders.rs#L128) · [`remove_formula_variant_from_order` · formula_variant_orders.rs:255](../../../src/db/postgres_preparation/formula_variant_orders.rs#L255) · [`require_visible_variant` · formula_variant_orders.rs:350](../../../src/db/postgres_preparation/formula_variant_orders.rs#L350) · [`pin_order_recipe` · formula_revisions.rs:169](../../../src/db/postgres_preparation/formula_revisions.rs#L169) · [`update_formula_shares_in_order` · formula_shares.rs:33](../../../src/db/postgres_preparation/formula_shares.rs#L33) · [`update_recipe_additives` · order_formula_contents.rs:63](../../../src/db/postgres_preparation/order_formula_contents.rs#L63) · [`available_formula_variants` · formula_variant_reuse.rs:7](../../../src/db/postgres_preparation/formula_variant_reuse.rs#L7) · [`reuse_formula_variant_in_order` · formula_variant_reuse.rs:54](../../../src/db/postgres_preparation/formula_variant_reuse.rs#L54) · [`reuse_formula_variant_in_order` · formula_variant_reuse.rs:175](../../../src/db/postgres_preparation/formula_variant_reuse.rs#L175) · [`reuse_request_id` · formula_variant_reuse.rs:233](../../../src/db/postgres_preparation/formula_variant_reuse.rs#L233) · [`restore` · formula_variant_orders.rs:47](../../../src/db/postgres_preparation/formula_variant_orders.rs#L47)

**Yaqin testlar** · [`formula_orders_scope_edit_delete_and_shared_product` · preparation_formula_orders.rs:52](../../../tests/preparation_formula_orders.rs#L52) · [`resumes_only_the_owners_changed_products_and_resets_after_a_gap` · formula_live.rs:196](../../../src/db/postgres_preparation/formula_live.rs#L196) · [`formula_library_commit_patches_both_lists_and_tracks_shared_recipe_orders` · formula_live_postgres_tests.rs:27](../../../src/db/postgres_preparation/formula_live_postgres_tests.rs#L27) · [`test · both tabs reuse one snapshot and apply live patches across reconnects` · preparation_formula_library_test.dart:43](../../../../accord_mobile_v2/test/preparation_formula_library_test.dart#L43) · [`test · an account change clears formulas and discards an in-flight read` · preparation_formula_catalog_test.dart:732](../../../../accord_mobile_v2/test/preparation_formula_catalog_test.dart#L732) · [`preparation_formula_sorts_alphabetically_and_validates` · preparation_tests.rs:84](../../../src/core/preparation_tests.rs#L84) · [`test · same formula name in two material scopes deletes only selected scope` · preparation_formula_orders_test.dart:456](../../../../accord_mobile_v2/test/preparation_formula_orders_test.dart#L456) · [`test · orphan legacy formulas can be viewed, edited and deleted by exact identity` · preparation_formula_orders_test.dart:500](../../../../accord_mobile_v2/test/preparation_formula_orders_test.dart#L500) · [`formula_sets_backfill_identity_names_scopes_and_concurrent_creation` · preparation_formula_sets.rs:47](../../../tests/preparation_formula_sets.rs#L47) · [`variant_names_are_required_and_normalized` · preparation_formula_variants.rs:39](../../../tests/preparation_formula_variants.rs#L39) · [`named_variants_persist_empty_and_isolate_screws_and_shares` · preparation_formula_variants.rs:73](../../../tests/preparation_formula_variants.rs#L73) · [`test · cancel creates nothing and uncertain creation retries the same request` · preparation_formula_variants_test.dart:195](../../../../accord_mobile_v2/test/preparation_formula_variants_test.dart#L195) · [`test · long press renames the same variant for this order` · preparation_formula_variant_actions_test.dart:159](../../../../accord_mobile_v2/test/preparation_formula_variant_actions_test.dart#L159) · [`test · deletion persists only for the selected order` · preparation_formula_variant_actions_test.dart:191](../../../../accord_mobile_v2/test/preparation_formula_variant_actions_test.dart#L191) · [`test · account switch cannot remove a formula from the previous order` · preparation_formula_variant_actions_test.dart:248](../../../../accord_mobile_v2/test/preparation_formula_variant_actions_test.dart#L248) · [`screw_shares_require_exact_hundred_and_unique_names` · preparation_screw_shares.rs:32](../../../tests/preparation_screw_shares.rs#L32) · [`screw_shares_migrate_persist_scope_and_update_atomically` · preparation_screw_shares.rs:61](../../../tests/preparation_screw_shares.rs#L61) · [`test · three screw shares save as one recipe and survive reload (saved=$savedOnly)` · preparation_screw_shares_test.dart:87](../../../../accord_mobile_v2/test/preparation_screw_shares_test.dart#L87) · [`test · incomplete allocation hides every screw kg and failed save keeps the editor` · preparation_screw_shares_test.dart:202](../../../../accord_mobile_v2/test/preparation_screw_shares_test.dart#L202) · [`formula_reuse_requires_source_and_target_scope` · preparation_formula_variants.rs:57](../../../tests/preparation_formula_variants.rs#L57) · [`test · shared product picker searches complete recipes and reuses one in the target scope` · preparation_formula_reuse_test.dart:156](../../../../accord_mobile_v2/test/preparation_formula_reuse_test.dart#L156) · [`test · selection from an old account cannot be reused in the new account` · preparation_formula_reuse_test.dart:236](../../../../accord_mobile_v2/test/preparation_formula_reuse_test.dart#L236)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-FORMULA-001](../operations/06-tayyorlov-materiali.md#cr-formula-001) | T1 → T1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-FORMULA-002](../operations/06-tayyorlov-materiali.md#cr-formula-002) | T1 → T2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-FORMULA-003](../operations/06-tayyorlov-materiali.md#cr-formula-003) | T1 → T1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-FORMULA-004](../operations/06-tayyorlov-materiali.md#cr-formula-004) | T1 → T1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-FORMULA-005](../operations/06-tayyorlov-materiali.md#cr-formula-005) | T1 → T1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-FORMULA-006](../operations/06-tayyorlov-materiali.md#cr-formula-006) | T1 → T2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-FORMULA-007](../operations/06-tayyorlov-materiali.md#cr-formula-007) | T1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FORMULA-008](../operations/06-tayyorlov-materiali.md#cr-formula-008) | T1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FORMULA-009](../operations/06-tayyorlov-materiali.md#cr-formula-009) | T1 → P1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FORMULA-010](../operations/06-tayyorlov-materiali.md#cr-formula-010) | T1 → D1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-FORMULA-001

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · COVERED

**Given** tayyorlov_masteri#1 ga tegishli katalog varianti yoki buyurtma retsepti bor. O‘z katalogidan bitta orderga oldi, keyin shu order tarkibini almashtirdi.

**When** tayyorlov_masteri#1 retseptdan foydalanadi yoki tarkibini o‘zgartiradi.

**Then** Boshqa order 50%, tanlangani 70%. Bitta doiradagi o‘zgarish yangi revision bilan qaytadi. O‘tgan rulon nusxasi va boshqa order o‘zgarishsiz. T shnek ulushlari, qo‘shimchalar va aktiv variantni tekshiradi. Chopda asl revision so‘raladi.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/formulas` · `PATCH /v1/mobile/preparation/formulas/saved` · `PATCH /v1/mobile/preparation/formula-sets` · `POST /v1/mobile/preparation/formula-variants` · `PATCH /v1/mobile/preparation/formula-variants` · `POST /v1/mobile/preparation/formula-variants/order` · `PATCH /v1/mobile/preparation/formulas/shares` · `POST /v1/mobile/preparation/formula-variants/reuse`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#formula).

Aniq dalil — [`run_formula_checks` · preparation_formula_traceability.rs:586](../../../tests/preparation_formula_traceability.rs#L586).

#### CR-FORMULA-002

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P1 · COVERED

**Given** tayyorlov_masteri#1 ga tegishli katalog varianti yoki buyurtma retsepti bor. T2 T1 ning variantini ID bilan oldi.

**When** tayyorlov_masteri#2 nomini o‘zgartiradi.

**Then** Boshqa owner. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PATCH /v1/mobile/preparation/formula-sets` · `PATCH /v1/mobile/preparation/formula-variants`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#formula).

Aniq dalil — [`run_formula_checks` · preparation_formula_traceability.rs:552](../../../tests/preparation_formula_traceability.rs#L552).

#### CR-FORMULA-003

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · COVERED

**Given** tayyorlov_masteri#1 ga tegishli katalog varianti yoki buyurtma retsepti bor. To‘g‘ri master, boshqa order konteksti.

**When** tayyorlov_masteri#1 nomini o‘zgartiradi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PATCH /v1/mobile/preparation/formula-sets` · `PATCH /v1/mobile/preparation/formula-variants`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#formula).

Aniq dalil — [`run_formula_checks` · preparation_formula_traceability.rs:553](../../../tests/preparation_formula_traceability.rs#L553).

#### CR-FORMULA-004

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · COVERED

**Given** tayyorlov_masteri#1 ga tegishli katalog varianti yoki buyurtma retsepti bor. Order varianti allaqachon o‘zgargan, revision eski.

**When** tayyorlov_masteri#1 eski variantni tanlaydi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/formula-variants/order` · `POST /v1/mobile/preparation/formula-variants/reuse`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#formula).

Aniq dalil — [`run_formula_checks` · preparation_formula_traceability.rs:569](../../../tests/preparation_formula_traceability.rs#L569).

#### CR-FORMULA-005

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 ga tegishli katalog varianti yoki buyurtma retsepti bor. Variantni orderdan ajratish.

**When** tayyorlov_masteri#1 variantni orderdan olib tashlaydi.

**Then** O‘chirish nishoni katalog yoki orderligini ajratish zarur. Joriy doira aloqasi olib tashlansa tarixiy retsept va boshqa orderni saqlash tekshirilsin. T shnek ulushlari, qo‘shimchalar va aktiv variantni tekshiradi. Chopda asl revision so‘raladi.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/formulas` · `PATCH /v1/mobile/preparation/formulas/saved` · `PATCH /v1/mobile/preparation/formula-sets` · `POST /v1/mobile/preparation/formula-variants` · `PATCH /v1/mobile/preparation/formula-variants` · `POST /v1/mobile/preparation/formula-variants/order` · `PATCH /v1/mobile/preparation/formulas/shares` · `POST /v1/mobile/preparation/formula-variants/reuse`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#formula).

Yaqin test — [`named_variants_persist_empty_and_isolate_screws_and_shares` · preparation_formula_variants.rs:73](../../../tests/preparation_formula_variants.rs#L73).

#### CR-FORMULA-006

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 ga tegishli katalog varianti yoki buyurtma retsepti bor. T2 katalogda T1 ga tegishli manba ID ni o‘z orderiga ko‘chirmoqchi.

**When** tayyorlov_masteri#2 retseptdan foydalanadi yoki tarkibini o‘zgartiradi.

**Then** owner_ref va katalog manbasi filtri. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/formulas` · `PATCH /v1/mobile/preparation/formulas/saved` · `PATCH /v1/mobile/preparation/formula-sets` · `POST /v1/mobile/preparation/formula-variants` · `PATCH /v1/mobile/preparation/formula-variants` · `POST /v1/mobile/preparation/formula-variants/order` · `PATCH /v1/mobile/preparation/formulas/shares` · `POST /v1/mobile/preparation/formula-variants/reuse`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#formula).

Yaqin test — [`run_formula_checks` · preparation_formula_traceability.rs:552](../../../tests/preparation_formula_traceability.rs#L552).

#### CR-FORMULA-007

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P1 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ga tegishli katalog varianti yoki buyurtma retsepti bor. Tayyorlov shnek tarkibi yoki qo‘shimchasi.

**When** tayyorlov_ishchisi#1 retseptdan foydalanadi yoki tarkibini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/formulas` · `PATCH /v1/mobile/preparation/formulas/saved` · `PATCH /v1/mobile/preparation/formula-sets` · `POST /v1/mobile/preparation/formula-variants` · `PATCH /v1/mobile/preparation/formula-variants` · `POST /v1/mobile/preparation/formula-variants/order` · `PATCH /v1/mobile/preparation/formulas/shares` · `POST /v1/mobile/preparation/formula-variants/reuse`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#formula).

Yaqin test — [`formula_orders_scope_edit_delete_and_shared_product` · preparation_formula_orders.rs:52](../../../tests/preparation_formula_orders.rs#L52) · [`resumes_only_the_owners_changed_products_and_resets_after_a_gap` · formula_live.rs:196](../../../src/db/postgres_preparation/formula_live.rs#L196). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FORMULA-008

**tayyorlov_masteri#1 → aparatchi#1** · P1 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ga tegishli katalog varianti yoki buyurtma retsepti bor. Tayyorlov shnek tarkibi yoki qo‘shimchasi.

**When** aparatchi#1 retseptdan foydalanadi yoki tarkibini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/formulas` · `PATCH /v1/mobile/preparation/formulas/saved` · `PATCH /v1/mobile/preparation/formula-sets` · `POST /v1/mobile/preparation/formula-variants` · `PATCH /v1/mobile/preparation/formula-variants` · `POST /v1/mobile/preparation/formula-variants/order` · `PATCH /v1/mobile/preparation/formulas/shares` · `POST /v1/mobile/preparation/formula-variants/reuse`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#formula).

Yaqin test — [`formula_orders_scope_edit_delete_and_shared_product` · preparation_formula_orders.rs:52](../../../tests/preparation_formula_orders.rs#L52) · [`resumes_only_the_owners_changed_products_and_resets_after_a_gap` · formula_live.rs:196](../../../src/db/postgres_preparation/formula_live.rs#L196). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FORMULA-009

**tayyorlov_masteri#1 → material_taminotchi#1** · P1 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ga tegishli katalog varianti yoki buyurtma retsepti bor. Tayyorlov shnek tarkibi yoki qo‘shimchasi.

**When** material_taminotchi#1 retseptdan foydalanadi yoki tarkibini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/formulas` · `PATCH /v1/mobile/preparation/formulas/saved` · `PATCH /v1/mobile/preparation/formula-sets` · `POST /v1/mobile/preparation/formula-variants` · `PATCH /v1/mobile/preparation/formula-variants` · `POST /v1/mobile/preparation/formula-variants/order` · `PATCH /v1/mobile/preparation/formulas/shares` · `POST /v1/mobile/preparation/formula-variants/reuse`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#formula).

Yaqin test — [`formula_orders_scope_edit_delete_and_shared_product` · preparation_formula_orders.rs:52](../../../tests/preparation_formula_orders.rs#L52) · [`resumes_only_the_owners_changed_products_and_resets_after_a_gap` · formula_live.rs:196](../../../src/db/postgres_preparation/formula_live.rs#L196). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FORMULA-010

**tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 ga tegishli katalog varianti yoki buyurtma retsepti bor. Mas’uliyat o‘zgargan.

**When** tayyorlov_masteri#1 retseptdan foydalanadi yoki tarkibini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Yangi tanlov mas’uliyatga bog‘liq. Tarix saqlanadi. Bitta doiradagi o‘zgarish yangi revision bilan qaytadi. O‘tgan rulon nusxasi va boshqa order o‘zgarishsiz. T shnek ulushlari, qo‘shimchalar va aktiv variantni tekshiradi. Chopda asl revision so‘raladi.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/formulas` · `PATCH /v1/mobile/preparation/formulas/saved` · `PATCH /v1/mobile/preparation/formula-sets` · `POST /v1/mobile/preparation/formula-variants` · `PATCH /v1/mobile/preparation/formula-variants` · `POST /v1/mobile/preparation/formula-variants/order` · `PATCH /v1/mobile/preparation/formulas/shares` · `POST /v1/mobile/preparation/formula-variants/reuse`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#formula).

Yaqin test — [`run_formula_checks` · preparation_formula_traceability.rs:349](../../../tests/preparation_formula_traceability.rs#L349).


## FPRINT

### Retseptni rulon va chop tarixiga bog‘lash

**Flutter va state** · [`_startRsBatchFromSelection` · gscale_mobile_app__OperatorDashboardPageState_methods_03.dart:600](../../../../accord_mobile_v2/lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_03.dart#L600) · [`gscaleRpsBatchStart` · mobile_api_gscale_declarations_part_01.dart:76](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L76) · [`gscaleRpsBatchUpdate` · mobile_api_gscale_declarations_part_01.dart:83](../../../../accord_mobile_v2/lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart#L83) · [`_reload` · preparation_order_formula_screen.dart:235](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_formula_screen.dart#L235) · [`_startProduction` · preparation_order_formula_screen.dart:347](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_formula_screen.dart#L347) · [`_save` · preparation_order_formula_screen.dart:767](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_formula_screen.dart#L767) · [`showPreparationFormulaDetails` · preparation_order_formula_screen.dart:41](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_formula_screen.dart#L41) · [`preparationFormulaLineMasses` · preparation_models.dart:98](../../../../accord_mobile_v2/lib/src/features/preparation/models/preparation_models.dart#L98) · [`_allocatePreparationMass` · preparation_models.dart:135](../../../../accord_mobile_v2/lib/src/features/preparation/models/preparation_models.dart#L135) · [`preparationDisplay` · preparation_models.dart:178](../../../../accord_mobile_v2/lib/src/features/preparation/models/preparation_models.dart#L178) · [`_reload` · preparation_order_formula_screen.dart:242](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_formula_screen.dart#L242)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/rps/batch/start` · `POST /v1/mobile/rps/batch/update`

**Router** · [`routes` · core.rs:270](../../../src/http/router/mobile/core.rs#L270) · [`routes` · core.rs:272](../../../src/http/router/mobile/core.rs#L272)

**Ruxsat** · T va preparation.access. Jamoa faol master_ref bo‘yicha, a’zolik ended_at IS NULL. T ning orderi, materiali va qabul qilingan revision. UI kg bahosi sarf tranzaksiyasi emas.

**ERP, domen va saqlash** · [`require_preparation_access` · preparation.rs:66](../../../src/http/handlers/preparation.rs#L66) · [`formula_print_snapshot` · formula_print_snapshot.rs:21](../../../src/db/postgres_preparation/formula_print_snapshot.rs#L21) · [`start` · rps_batch.rs:20](../../../src/http/handlers/rps_batch.rs#L20) · [`normalize_material_batch_item` · material_catalog.rs:25](../../../src/http/handlers/material_catalog.rs#L25) · [`normalize_material_batch_update_item` · material_catalog.rs:56](../../../src/http/handlers/material_catalog.rs#L56) · [`formula_print_snapshot` · formula_print_snapshot.rs:6](../../../src/db/postgres_preparation/formula_print_snapshot.rs#L6) · [`validate_print_recipe` · formula_print_snapshot.rs:74](../../../src/db/postgres_preparation/formula_print_snapshot.rs#L74) · [`recipe_revision` · formula_revisions.rs:87](../../../src/db/postgres_preparation/formula_revisions.rs#L87)

**Yaqin testlar** · [`preparation_formula_recipe_survives_edits_and_follows_each_roll_and_history` · preparation_formula_traceability.rs:22](../../../tests/preparation_formula_traceability.rs#L22) · [`test · formula library management does not offer order receipt start` · preparation_formula_start_test.dart:132](../../../../accord_mobile_v2/test/preparation_formula_start_test.dart#L132) · [`test · formula receipt sends its recipe identity with the batch start` · preparation_formula_traceability_test.dart:46](../../../../accord_mobile_v2/test/preparation_formula_traceability_test.dart#L46) · [`test · print history displays the recipe frozen for the printed roll` · preparation_formula_traceability_test.dart:69](../../../../accord_mobile_v2/test/preparation_formula_traceability_test.dart#L69) · [`test · estimated kg display rounds hundredths without a false zero` · preparation_formula_estimates_test.dart:83](../../../../accord_mobile_v2/test/preparation_formula_estimates_test.dart#L83) · [`test · additives take their share of the finished mixture` · preparation_formula_estimates_test.dart:90](../../../../accord_mobile_v2/test/preparation_formula_estimates_test.dart#L90) · [`test · master recipe apportions the residual mass to all screws` · preparation_formula_estimates_test.dart:114](../../../../accord_mobile_v2/test/preparation_formula_estimates_test.dart#L114) · [`test · unavailable estimate keeps percentages and does not use overall order kg ($failed)` · preparation_formula_estimates_test.dart:173](../../../../accord_mobile_v2/test/preparation_formula_estimates_test.dart#L173) · [`test · nested shares round once and require both levels to be valid` · preparation_screw_shares_test.dart:72](../../../../accord_mobile_v2/test/preparation_screw_shares_test.dart#L72)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-FPRINT-001](../operations/06-tayyorlov-materiali.md#cr-fprint-001) | T1 → T1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-FPRINT-002](../operations/06-tayyorlov-materiali.md#cr-fprint-002) | T1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-FPRINT-003](../operations/06-tayyorlov-materiali.md#cr-fprint-003) | T1 → T2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-FPRINT-004](../operations/06-tayyorlov-materiali.md#cr-fprint-004) | T1 → D1 → T1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-FPRINT-005](../operations/06-tayyorlov-materiali.md#cr-fprint-005) | T1 → I1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-FPRINT-001

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 tanlagan shnek retsepti va order kg bor. Material va revision mos.

**When** tayyorlov_masteri#1 formula reference bilan partiyani boshlaydi yoki yangilaydi.

**Then** Variant LG, ulush 30%, tarkib 88%. Snapshotda owner, variant, revision va foizlar saqlanadi. Keyingi nom yoki retsept tahriri eski nusxani qayta yozmaydi. T jurnal, I bichim rejasida tegishli tarkib nusxasini tekshiradi.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/start` · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#fprint).

Yaqin test — [`run_formula_checks` · preparation_formula_traceability.rs:342](../../../tests/preparation_formula_traceability.rs#L342).

#### CR-FPRINT-002

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 tanlagan shnek retsepti va order kg bor. Scope yoki reference yaroqsiz.

**When** tayyorlov_masteri#1 formula reference bilan partiyani boshlaydi yoki yangilaydi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/start` · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#fprint).

Yaqin test — [`run_formula_checks` · preparation_formula_traceability.rs:349](../../../tests/preparation_formula_traceability.rs#L349).

#### CR-FPRINT-003

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 tanlagan shnek retsepti va order kg bor. Boshqa owner ning reference qiymati.

**When** tayyorlov_masteri#2 formula reference bilan partiyani boshlaydi yoki yangilaydi.

**Then** Formula ownership. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/start` · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#fprint).

Yaqin test — [`run_formula_checks` · preparation_formula_traceability.rs:552](../../../tests/preparation_formula_traceability.rs#L552).

#### CR-FPRINT-004

**tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#1** · P1 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 tanlagan shnek retsepti va order kg bor. D aynan shu oilani yechgan. Yangi snapshot so‘ralmoqda.

**When** tayyorlov_masteri#1 formula reference bilan partiyani boshlaydi yoki yangilaydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Orderda mas’uliyat yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/start` · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#fprint).

Yaqin test — [`preparation_formula_recipe_survives_edits_and_follows_each_roll_and_history` · preparation_formula_traceability.rs:22](../../../tests/preparation_formula_traceability.rs#L22) · [`test · formula library management does not offer order receipt start` · preparation_formula_start_test.dart:132](../../../../accord_mobile_v2/test/preparation_formula_start_test.dart#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-FPRINT-005

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 tanlagan shnek retsepti va order kg bor. I avvalgi bichimni ko‘rgan, T retseptni yangiladi.

**When** tayyorlov_masteri#1 formula reference bilan partiyani boshlaydi yoki yangilaydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Avvalgi I job plan nusxasi saqlanadi. Snapshotda owner, variant, revision va foizlar saqlanadi. Keyingi nom yoki retsept tahriri eski nusxani qayta yozmaydi. T jurnal, I bichim rejasida tegishli tarkib nusxasini tekshiradi.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**So‘rov** · `POST /v1/mobile/rps/batch/start` · `POST /v1/mobile/rps/batch/update`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#fprint).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:440](../../../src/http/admin_route_tests/preparation_orders.rs#L440).


## PJOURNAL

### Tayyorlov jurnali, tarixiy vazn va partiya

**Flutter va state** · [`request` · preparation_production_screen.dart:417](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_screen.dart#L417) · [`request` · preparation_production_screen.dart:425](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_screen.dart#L425) · [`preparationProductionOrder` · mobile_api_preparation_production.dart:316](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L316) · [`preparationProductionBatch` · mobile_api_preparation_production.dart:330](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L330) · [`syncPreparationJournal` · mobile_api_preparation_production.dart:118](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L118) · [`syncPreparationJournal` · mobile_api_preparation_production.dart:130](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L130)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/preparation/production/orders` · `GET /v1/mobile/preparation/production/batches` · `GET /v1/mobile/preparation/production/rolls` · `GET /v1/mobile/preparation/production/order` · `GET /v1/mobile/preparation/production/batch` · `POST /v1/mobile/preparation/production/sync`

**Router** · [`routes` · core.rs:76](../../../src/http/router/mobile/core.rs#L76) · [`routes` · core.rs:80](../../../src/http/router/mobile/core.rs#L80) · [`routes` · core.rs:81](../../../src/http/router/mobile/core.rs#L81) · [`routes` · core.rs:77](../../../src/http/router/mobile/core.rs#L77) · [`routes` · core.rs:79](../../../src/http/router/mobile/core.rs#L79) · [`routes` · core.rs:84](../../../src/http/router/mobile/core.rs#L84)

**Ruxsat** · T va preparation.access. Jamoa faol master_ref bo‘yicha, a’zolik ended_at IS NULL. Submitted receipt ustidagi actor_role va actor_ref. History va active batch dublikatidan bitta batch tanlanadi.

**ERP, domen va saqlash** · [`production_orders` · production_journal.rs:38](../../../src/http/handlers/preparation/production_journal.rs#L38) · [`SQL · production_journal` · production_journal.sql:30](../../../src/db/postgres_preparation/production_journal.sql#L30) · [`authorize` · preparation.rs:55](../../../src/http/handlers/preparation.rs#L55) · [`validate` · production_journal.rs:24](../../../src/http/handlers/preparation/production_journal.rs#L24) · [`valid_status` · production_journal_sync.rs:32](../../../src/http/handlers/preparation/production_journal_sync.rs#L32) · [`sync_frame` · production_journal_sync.rs:141](../../../src/http/handlers/preparation/production_journal_sync.rs#L141) · [`sync_production_journal` · production_journal_sync.rs:174](../../../src/http/handlers/preparation/production_journal_sync.rs#L174) · [`SQL · production_journal` · production_journal.sql:1](../../../src/db/postgres_preparation/production_journal.sql#L1) · [`SQL · production_journal` · production_journal.sql:49](../../../src/db/postgres_preparation/production_journal.sql#L49) · [`SQL · production_journal` · production_journal.sql:85](../../../src/db/postgres_preparation/production_journal.sql#L85) · [`production_journal_order` · production_journal.rs:123](../../../src/db/postgres_preparation/production_journal.rs#L123) · [`SQL · production_journal` · production_journal.sql:16](../../../src/db/postgres_preparation/production_journal.sql#L16) · [`SQL · production_journal` · production_journal.sql:44](../../../src/db/postgres_preparation/production_journal.sql#L44) · [`roll_json` · production_journal.rs:25](../../../src/db/postgres_preparation/production_journal.rs#L25) · [`production_journal` · production_journal.rs:6](../../../src/db/postgres_preparation/production_journal.rs#L6)

**Yaqin testlar** · [`journal_groups_confirmed_rolls_by_order_preserves_recipe_and_scope_and_pages` · preparation_production_journal.rs:21](../../../tests/preparation_production_journal.rs#L21) · [`test · detail reads retain page limits and validate the returned identity` · preparation_production_journal_test.dart:229](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L229) · [`test · order detail separates the planned lanes, shared parent and measured child` · preparation_production_journal_test.dart:265](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L265) · [`test · late old-account results are discarded` · preparation_production_journal_test.dart:3662](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L3662) · [`test · order opens material, frozen recipe and produced roll QR` · preparation_production_journal_test.dart:3128](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L3128) · [`test · legacy output has an explicit unknown formula` · preparation_production_journal_test.dart:3240](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L3240) · [`journal_delta_keeps_the_ordered_window_and_only_sends_new_content` · production_journal_sync.rs:236](../../../src/http/handlers/preparation/production_journal_sync.rs#L236) · [`preparation_production_journal_requires_master_capability_and_valid_paging` · preparation.rs:224](../../../src/http/admin_route_tests/preparation.rs#L224) · [`test · swiping between tabs keeps their pages and applies journal deltas` · preparation_production_journal_test.dart:3539](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L3539)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-PJOURNAL-001](../operations/06-tayyorlov-materiali.md#cr-pjournal-001) | T1 → T1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-PJOURNAL-002](../operations/06-tayyorlov-materiali.md#cr-pjournal-002) | T1 → T2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PJOURNAL-003](../operations/06-tayyorlov-materiali.md#cr-pjournal-003) | I1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PJOURNAL-004](../operations/06-tayyorlov-materiali.md#cr-pjournal-004) | T1 → H1 → T1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PJOURNAL-005](../operations/06-tayyorlov-materiali.md#cr-pjournal-005) | T1 → P1 → T1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PJOURNAL-006](../operations/06-tayyorlov-materiali.md#cr-pjournal-006) | T1 → D1 → T2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PJOURNAL-007](../operations/06-tayyorlov-materiali.md#cr-pjournal-007) | T1 → P1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PJOURNAL-008](../operations/06-tayyorlov-materiali.md#cr-pjournal-008) | T1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PJOURNAL-009](../operations/06-tayyorlov-materiali.md#cr-pjournal-009) | T1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-PJOURNAL-001

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · COVERED

**Given** tayyorlov_masteri#1 qatnashgan tayyorlov ruloni avval kirim qilingan. Kirimdan keyin qoldiq o‘zgargan.

**When** tayyorlov_masteri#1 jurnalni order, batch va rulon kesimida ochadi.

**Then** Dastlabki netto 10, order jami 35. Netto birinchi receipt event qty_delta, keyin print.net_qty, so‘ng receipt.qty. Gross printdan. Order bilan batch mos bo‘lmasa alohida receipt guruhi. Stock sarfi tarixni kamaytirmaydi. T izohni yoki sahifa davomisini ochadi. Boshqa T o‘z scope ini o‘qiydi.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/production/orders` · `GET /v1/mobile/preparation/production/batches` · `GET /v1/mobile/preparation/production/rolls` · `GET /v1/mobile/preparation/production/order` · `GET /v1/mobile/preparation/production/batch`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#pjournal).

Aniq dalil — [`run_checks` · preparation_production_journal.rs:194](../../../tests/preparation_production_journal.rs#L194).

#### CR-PJOURNAL-002

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P1 · PARTIALLY_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 qatnashgan tayyorlov ruloni avval kirim qilingan. Boshqa owner o‘z sahifasini ochadi.

**When** tayyorlov_masteri#2 jurnalni order, batch va rulon kesimida ochadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — T1 ning yozuvi boshqa ownerga qo‘shilmaydi. Netto birinchi receipt event qty_delta, keyin print.net_qty, so‘ng receipt.qty. Gross printdan. Order bilan batch mos bo‘lmasa alohida receipt guruhi. Stock sarfi tarixni kamaytirmaydi. T izohni yoki sahifa davomisini ochadi. Boshqa T o‘z scope ini o‘qiydi.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/production/orders` · `GET /v1/mobile/preparation/production/batches` · `GET /v1/mobile/preparation/production/rolls` · `GET /v1/mobile/preparation/production/order` · `GET /v1/mobile/preparation/production/batch`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pjournal).

Yaqin test — [`check_output_workspace` · preparation_production_journal.rs:473](../../../tests/preparation_production_journal.rs#L473).

#### CR-PJOURNAL-003

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_ishchisi#1 qatnashgan tayyorlov ruloni avval kirim qilingan. Bichim I1 tomonidan jamoaga topshirilgan.

**When** tayyorlov_masteri#1 jurnalni order, batch va rulon kesimida ochadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Receipt actor T1 bo‘lsa T1 jurnalida, worker orqali alohida cutting history da. Netto birinchi receipt event qty_delta, keyin print.net_qty, so‘ng receipt.qty. Gross printdan. Order bilan batch mos bo‘lmasa alohida receipt guruhi. Stock sarfi tarixni kamaytirmaydi. T izohni yoki sahifa davomisini ochadi. Boshqa T o‘z scope ini o‘qiydi.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/production/orders` · `GET /v1/mobile/preparation/production/batches` · `GET /v1/mobile/preparation/production/rolls` · `GET /v1/mobile/preparation/production/order` · `GET /v1/mobile/preparation/production/batch`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pjournal).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:610](../../../src/http/admin_route_tests/preparation_orders.rs#L610).

#### CR-PJOURNAL-004

**tayyorlov_masteri#1 → homashyo_rezkachi#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 qatnashgan tayyorlov ruloni avval kirim qilingan. Rulon kesilgan yoki inventar joyi almashgan.

**When** tayyorlov_masteri#1 jurnalni order, batch va rulon kesimida ochadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Jurnal original event bo‘yicha. Netto birinchi receipt event qty_delta, keyin print.net_qty, so‘ng receipt.qty. Gross printdan. Order bilan batch mos bo‘lmasa alohida receipt guruhi. Stock sarfi tarixni kamaytirmaydi. T izohni yoki sahifa davomisini ochadi. Boshqa T o‘z scope ini o‘qiydi.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/production/orders` · `GET /v1/mobile/preparation/production/batches` · `GET /v1/mobile/preparation/production/rolls` · `GET /v1/mobile/preparation/production/order` · `GET /v1/mobile/preparation/production/batch`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pjournal).

Yaqin test — [`run_checks` · preparation_production_journal.rs:194](../../../tests/preparation_production_journal.rs#L194).

#### CR-PJOURNAL-005

**tayyorlov_masteri#1 → material_taminotchi#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 qatnashgan tayyorlov ruloni avval kirim qilingan. Rulon kesilgan yoki inventar joyi almashgan.

**When** tayyorlov_masteri#1 jurnalni order, batch va rulon kesimida ochadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Jurnal original event bo‘yicha. Netto birinchi receipt event qty_delta, keyin print.net_qty, so‘ng receipt.qty. Gross printdan. Order bilan batch mos bo‘lmasa alohida receipt guruhi. Stock sarfi tarixni kamaytirmaydi. T izohni yoki sahifa davomisini ochadi. Boshqa T o‘z scope ini o‘qiydi.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/production/orders` · `GET /v1/mobile/preparation/production/batches` · `GET /v1/mobile/preparation/production/rolls` · `GET /v1/mobile/preparation/production/order` · `GET /v1/mobile/preparation/production/batch`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pjournal).

Yaqin test — [`run_checks` · preparation_production_journal.rs:194](../../../tests/preparation_production_journal.rs#L194).

#### CR-PJOURNAL-006

**tayyorlov_masteri#1 → admin#1 → tayyorlov_masteri#2** · P1 · NOT_COVERED · [Q14](../open-questions/README.md#q14)

**Given** tayyorlov_masteri#1 qatnashgan tayyorlov ruloni avval kirim qilingan. T2 jamoaga voris.

**When** tayyorlov_masteri#2 jurnalni order, batch va rulon kesimida ochadi.

**Then** Biznes qarori ochiq (Q14). Tekshiriladigan kod natijasi — Jurnal owner_ref saqlanadi. Eski T1 yozuvi T2 ning o‘z jurnaliga o‘tmaydi. Netto birinchi receipt event qty_delta, keyin print.net_qty, so‘ng receipt.qty. Gross printdan. Order bilan batch mos bo‘lmasa alohida receipt guruhi. Stock sarfi tarixni kamaytirmaydi. T izohni yoki sahifa davomisini ochadi. Boshqa T o‘z scope ini o‘qiydi.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/production/orders` · `GET /v1/mobile/preparation/production/batches` · `GET /v1/mobile/preparation/production/rolls` · `GET /v1/mobile/preparation/production/order` · `GET /v1/mobile/preparation/production/batch`

**Talab asosi** · Ochiq qaror Q14. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pjournal).

Yaqin test — [`journal_groups_confirmed_rolls_by_order_preserves_recipe_and_scope_and_pages` · preparation_production_journal.rs:21](../../../tests/preparation_production_journal.rs#L21) · [`test · detail reads retain page limits and validate the returned identity` · preparation_production_journal_test.dart:229](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L229). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PJOURNAL-007

**tayyorlov_masteri#1 → material_taminotchi#1** · P1 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 qatnashgan tayyorlov ruloni avval kirim qilingan. T ishlab chiqarish jurnali. Inventar va I kunligi mustaqil.

**When** material_taminotchi#1 jurnalni order, batch va rulon kesimida ochadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/production/orders` · `GET /v1/mobile/preparation/production/batches` · `GET /v1/mobile/preparation/production/rolls` · `GET /v1/mobile/preparation/production/order` · `GET /v1/mobile/preparation/production/batch`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pjournal).

Yaqin test — [`journal_groups_confirmed_rolls_by_order_preserves_recipe_and_scope_and_pages` · preparation_production_journal.rs:21](../../../tests/preparation_production_journal.rs#L21) · [`test · detail reads retain page limits and validate the returned identity` · preparation_production_journal_test.dart:229](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L229). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PJOURNAL-008

**tayyorlov_masteri#1 → aparatchi#1** · P1 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 qatnashgan tayyorlov ruloni avval kirim qilingan. T ishlab chiqarish jurnali. Inventar va I kunligi mustaqil.

**When** aparatchi#1 jurnalni order, batch va rulon kesimida ochadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/production/orders` · `GET /v1/mobile/preparation/production/batches` · `GET /v1/mobile/preparation/production/rolls` · `GET /v1/mobile/preparation/production/order` · `GET /v1/mobile/preparation/production/batch`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pjournal).

Yaqin test — [`journal_groups_confirmed_rolls_by_order_preserves_recipe_and_scope_and_pages` · preparation_production_journal.rs:21](../../../tests/preparation_production_journal.rs#L21) · [`test · detail reads retain page limits and validate the returned identity` · preparation_production_journal_test.dart:229](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L229). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PJOURNAL-009

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P1 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 qatnashgan tayyorlov ruloni avval kirim qilingan. T ishlab chiqarish jurnali. Inventar va I kunligi mustaqil.

**When** tayyorlov_ishchisi#1 jurnalni order, batch va rulon kesimida ochadi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/production/orders` · `GET /v1/mobile/preparation/production/batches` · `GET /v1/mobile/preparation/production/rolls` · `GET /v1/mobile/preparation/production/order` · `GET /v1/mobile/preparation/production/batch`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pjournal).

Yaqin test — [`journal_groups_confirmed_rolls_by_order_preserves_recipe_and_scope_and_pages` · preparation_production_journal.rs:21](../../../tests/preparation_production_journal.rs#L21) · [`test · detail reads retain page limits and validate the returned identity` · preparation_production_journal_test.dart:229](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L229). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## NOTES

### Jurnal izohi, auditoriya va QR orqali ko‘rish

**Flutter va state** · [`request` · preparation_production_screen.dart:417](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_screen.dart#L417) · [`request` · preparation_production_screen.dart:425](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_screen.dart#L425) · [`Function` · scanned_preparation_roll_notes.dart:18](../../../../accord_mobile_v2/lib/src/features/shared/presentation/scanned_preparation_roll_notes.dart#L18) · [`_savePreparationOutputNotes` · mobile_api_preparation_production.dart:225](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L225) · [`preparationRollNotesForScan` · mobile_api_preparation_production.dart:4](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L4) · [`preparationRollNotesForScan` · mobile_api_preparation_production.dart:25](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_production.dart#L25)

**Amal va bog‘liq API yo‘llari** · `PATCH /v1/mobile/preparation/production/order/note` · `PATCH /v1/mobile/preparation/production/notes` · `PATCH /v1/mobile/raw-material-paddons/roll-notes` · `GET /v1/mobile/preparation/production/notes/scan`

**Router** · [`routes` · core.rs:78](../../../src/http/router/mobile/core.rs#L78) · [`routes` · core.rs:85](../../../src/http/router/mobile/core.rs#L85) · [`routes` · core.rs:31](../../../src/http/router/mobile/core.rs#L31) · [`routes` · core.rs:86](../../../src/http/router/mobile/core.rs#L86)

**Ruxsat** · T va preparation.access. Jamoa faol master_ref bo‘yicha, a’zolik ended_at IS NULL. P uchun inventory scope va mavjud auditoriya. Scan uchun roll_scan_capabilities va viewer role, A uchun faol Cut assignment.

**ERP, domen va saqlash** · [`production_orders` · production_journal.rs:38](../../../src/http/handlers/preparation/production_journal.rs#L38) · [`update_output_notes` · production_journal.rs:255](../../../src/http/handlers/preparation/production_journal.rs#L255) · [`update_inventory_roll_notes` · output_notes.rs:195](../../../src/db/postgres_preparation/output_notes.rs#L195) · [`output_notes_for_inventory_groups` · output_notes.rs:264](../../../src/db/postgres_preparation/output_notes.rs#L264) · [`update_production_note` · production_journal.rs:139](../../../src/http/handlers/preparation/production_journal.rs#L139) · [`scanned_roll_notes` · production_journal.rs:157](../../../src/http/handlers/preparation/production_journal.rs#L157) · [`scanned_roll_notes` · production_journal.rs:193](../../../src/http/handlers/preparation/production_journal.rs#L193) · [`roll_scan_capabilities` · production_journal.rs:228](../../../src/http/handlers/preparation/production_journal.rs#L228) · [`update_production_order_note` · production_notes.rs:25](../../../src/db/postgres_preparation/production_notes.rs#L25) · [`update_output_notes` · output_notes.rs:33](../../../src/db/postgres_preparation/output_notes.rs#L33) · [`update_inventory_roll_notes` · output_notes.rs:119](../../../src/db/postgres_preparation/output_notes.rs#L119) · [`SQL · 0203_preparation_output_note_audience` · 0203_preparation_output_note_audience.sql:1](../../../migrations/postgres/0203_preparation_output_note_audience.sql#L1) · [`output_notes_for_inventory_groups` · output_notes.rs:255](../../../src/db/postgres_preparation/output_notes.rs#L255)

**Yaqin testlar** · [`journal_groups_confirmed_rolls_by_order_preserves_recipe_and_scope_and_pages` · preparation_production_journal.rs:21](../../../tests/preparation_production_journal.rs#L21) · [`test · notes and audience apply only to the selected rolls` · preparation_production_journal_test.dart:2084](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L2084) · [`test · an unassigned batch note keeps its text when audience changes` · preparation_production_journal_test.dart:3027](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L3027)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · mas’ul, order, warehouse, partiya, sarf, qoldiq va append-only jurnal.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-NOTES-001](../operations/06-tayyorlov-materiali.md#cr-notes-001) | T1 → T1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-NOTES-002](../operations/06-tayyorlov-materiali.md#cr-notes-002) | T1 → T2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-NOTES-003](../operations/06-tayyorlov-materiali.md#cr-notes-003) | T1 → T1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-NOTES-004](../operations/06-tayyorlov-materiali.md#cr-notes-004) | T1 → R1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-NOTES-005](../operations/06-tayyorlov-materiali.md#cr-notes-005) | T1 → H1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-NOTES-006](../operations/06-tayyorlov-materiali.md#cr-notes-006) | T1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-NOTES-007](../operations/06-tayyorlov-materiali.md#cr-notes-007) | T1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-NOTES-008](../operations/06-tayyorlov-materiali.md#cr-notes-008) | T1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-NOTES-009](../operations/06-tayyorlov-materiali.md#cr-notes-009) | T1 → P1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-NOTES-010](../operations/06-tayyorlov-materiali.md#cr-notes-010) | P1 → T1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-NOTES-011](../operations/06-tayyorlov-materiali.md#cr-notes-011) | T1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-NOTES-001

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · COVERED

**Given** tayyorlov_masteri#1 izohli rulon yoki batch tayyorlagan. Batch va ikkita submitted roll o‘z doirasida.

**When** tayyorlov_masteri#1 ikkita rulonga izoh yozadi.

**Then** Ikkala izoh revision bilan birga yoziladi. O‘qilgan revision bilan tahrirni faqat tegishli profil yuboradi.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**So‘rov** · `PATCH /v1/mobile/preparation/production/order/note` · `PATCH /v1/mobile/preparation/production/notes` · `PATCH /v1/mobile/raw-material-paddons/roll-notes`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#notes).

Aniq dalil — [`check_output_workspace` · preparation_production_journal.rs:479](../../../tests/preparation_production_journal.rs#L479).

#### CR-NOTES-002

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P1 · COVERED

**Given** tayyorlov_masteri#1 izohli rulon yoki batch tayyorlagan. Boshqa master ayni batchni ko‘rsatdi.

**When** tayyorlov_masteri#2 batch izohini tahrirlaydi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PATCH /v1/mobile/preparation/production/order/note` · `PATCH /v1/mobile/preparation/production/notes` · `PATCH /v1/mobile/raw-material-paddons/roll-notes`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#notes).

Aniq dalil — [`check_output_workspace` · preparation_production_journal.rs:473](../../../tests/preparation_production_journal.rs#L473).

#### CR-NOTES-003

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · COVERED

**Given** tayyorlov_masteri#1 izohli rulon yoki batch tayyorlagan. Bir nechta nishondan bittasi begona yoki eskirgan.

**When** tayyorlov_masteri#1 bir nechta izohni yangilaydi.

**Then** Hammasi birga rad. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PATCH /v1/mobile/preparation/production/order/note` · `PATCH /v1/mobile/preparation/production/notes` · `PATCH /v1/mobile/raw-material-paddons/roll-notes`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#notes).

Aniq dalil — [`check_output_workspace` · preparation_production_journal.rs:484](../../../tests/preparation_production_journal.rs#L484).

#### CR-NOTES-004

**tayyorlov_masteri#1 → rezka_master#1** · P1 · COVERED

**Given** tayyorlov_masteri#1 izohli rulon yoki batch tayyorlagan. Batch audience faqat R. Roll audience faqat H va rezka_worker.

**When** rezka_master#1 barcode bilan izohlarni so‘raydi.

**Then** R ga faqat batch ko‘rinadi. Faqat ruxsatli text va revision. Scan o‘zi stock yoki journalni yozmaydi. O‘qilgan revision bilan tahrirni faqat tegishli profil yuboradi.

**Amal ijrochisi** R1 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/production/notes/scan`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#notes).

Aniq dalil — [`check_note_audiences` · preparation_production_journal.rs:611](../../../tests/preparation_production_journal.rs#L611).

#### CR-NOTES-005

**tayyorlov_masteri#1 → homashyo_rezkachi#1** · P1 · COVERED

**Given** tayyorlov_masteri#1 izohli rulon yoki batch tayyorlagan. Batch audience faqat R. Roll audience H va rezka_worker.

**When** homashyo_rezkachi#1 barcode bilan izohlarni so‘raydi.

**Then** H ga faqat roll ko‘rinadi. Faqat ruxsatli text va revision. Scan o‘zi stock yoki journalni yozmaydi. O‘qilgan revision bilan tahrirni faqat tegishli profil yuboradi.

**Amal ijrochisi** H1 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/production/notes/scan`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#notes).

Aniq dalil — [`check_note_audiences` · preparation_production_journal.rs:612](../../../tests/preparation_production_journal.rs#L612).

#### CR-NOTES-006

**tayyorlov_masteri#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 izohli rulon yoki batch tayyorlagan. A faol Cut da, roll uchun rezka_worker tanlandi.

**When** aparatchi#1 barcode bilan izohlarni so‘raydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — A ning viewer turi rezka_worker. Faqat ruxsatli text va revision. Scan o‘zi stock yoki journalni yozmaydi. O‘qilgan revision bilan tahrirni faqat tegishli profil yuboradi.

**Amal ijrochisi** A1 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/production/notes/scan`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#notes).

Yaqin test — [`check_note_audiences` · preparation_production_journal.rs:613](../../../tests/preparation_production_journal.rs#L613).

#### CR-NOTES-007

**tayyorlov_masteri#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 izohli rulon yoki batch tayyorlagan. A faqat Bosma, queue.read bor.

**When** aparatchi#1 barcode bilan izohlarni so‘raydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — HTTP muvaffaqiyatli, ikkala note null. Faqat ruxsatli text va revision. Scan o‘zi stock yoki journalni yozmaydi. O‘qilgan revision bilan tahrirni faqat tegishli profil yuboradi.

**Amal ijrochisi** A1 · **Avval** master_ref va ombor doirasi · **Keyin** oldingi yozuv muallifi saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/production/notes/scan`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#notes).

Yaqin test — [`check_note_audiences` · preparation_production_journal.rs:614](../../../tests/preparation_production_journal.rs#L614).

#### CR-NOTES-008

**tayyorlov_masteri#1 → material_taminotchi#1** · P1 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 izohli rulon yoki batch tayyorlagan. Inventory dagi mos rulon, auditoriya P ni o‘z ichiga oladi yoki ochiq.

**When** material_taminotchi#1 inventar receipt izohini yangilaydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — P roll izohini yozadi, auditoriya o‘zgarmaydi. T ownership saqlanadi, revision ortadi. Scope dan tashqari nishon yoki eski revision bo‘lsa hammasi rad. O‘qilgan revision bilan tahrirni faqat tegishli profil yuboradi.

**Amal ijrochisi** P1 · **Avval** master_ref va ombor doirasi · **Keyin** shart bajarilsa oldingi yozuv muallifi saqlanadi.

**So‘rov** · `PATCH /v1/mobile/preparation/production/order/note` · `PATCH /v1/mobile/preparation/production/notes` · `PATCH /v1/mobile/raw-material-paddons/roll-notes`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#notes).

Yaqin test — [`journal_groups_confirmed_rolls_by_order_preserves_recipe_and_scope_and_pages` · preparation_production_journal.rs:21](../../../tests/preparation_production_journal.rs#L21) · [`test · notes and audience apply only to the selected rolls` · preparation_production_journal_test.dart:2084](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L2084). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-NOTES-009

**tayyorlov_masteri#1 → material_taminotchi#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 izohli rulon yoki batch tayyorlagan. Ikkinchi shaxs birinchi bo‘lib yangi matnni yozdi. Joriy so‘rovda eski revision.

**When** tayyorlov_masteri#1 eski revision bilan o‘sha izohni saqlaydi.

**Then** Stale write. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PATCH /v1/mobile/preparation/production/order/note` · `PATCH /v1/mobile/preparation/production/notes` · `PATCH /v1/mobile/raw-material-paddons/roll-notes`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#notes).

Yaqin test — [`check_output_workspace` · preparation_production_journal.rs:484](../../../tests/preparation_production_journal.rs#L484).

#### CR-NOTES-010

**material_taminotchi#1 → tayyorlov_masteri#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED

**Given** material_taminotchi#1 izohli rulon yoki batch tayyorlagan. Ikkinchi shaxs birinchi bo‘lib yangi matnni yozdi. Joriy so‘rovda eski revision.

**When** material_taminotchi#1 eski revision bilan o‘sha izohni saqlaydi.

**Then** Stale write. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PATCH /v1/mobile/preparation/production/order/note` · `PATCH /v1/mobile/preparation/production/notes` · `PATCH /v1/mobile/raw-material-paddons/roll-notes`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#notes).

Yaqin test — [`check_output_workspace` · preparation_production_journal.rs:484](../../../tests/preparation_production_journal.rs#L484).

#### CR-NOTES-011

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P1 · NOT_COVERED · [Q43](../open-questions/README.md#q43)

**Given** tayyorlov_masteri#1 izohli rulon yoki batch tayyorlagan. I login yo‘li scan notes ni o‘z ichiga olmaydi.

**When** tayyorlov_ishchisi#1 barcode bilan izohlarni so‘raydi.

**Then** Biznes qarori ochiq (Q43). Tekshiriladigan kod natijasi — I job label endpointi boshqacha. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** master_ref va ombor doirasi · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/preparation/production/notes/scan`

**Talab asosi** · Ochiq qaror Q43. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#notes).

Yaqin test — [`journal_groups_confirmed_rolls_by_order_preserves_recipe_and_scope_and_pages` · preparation_production_journal.rs:21](../../../tests/preparation_production_journal.rs#L21) · [`test · notes and audience apply only to the selected rolls` · preparation_production_journal_test.dart:2084](../../../../accord_mobile_v2/test/preparation_production_journal_test.dart#L2084). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.
