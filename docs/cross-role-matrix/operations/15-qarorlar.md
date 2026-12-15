# Qarorlar

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

| Amal | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| [Order metraji, hisob va map simulyatsiyasi](../operations/15-qarorlar.md#estimate) | 22 | 0 | 16 | 6 | 0 | 0 | 0 |
| [Ochilgan order tahriri, material himoyasi va Flexo Lak](../operations/15-qarorlar.md#editorder) | 25 | 6 | 19 | 0 | 0 | 0 | 6 |
| [Hujjat raqami va bir vaqtdagi tahrir](../operations/15-qarorlar.md#docnum) | 18 | 0 | 0 | 18 | 0 | 0 | 0 |
| [Kirim turini tanlash va qatlam aralashmasi](../operations/15-qarorlar.md#mix) | 9 | 0 | 9 | 0 | 0 | 0 | 0 |
| [Yakuniy hisobot, brutto, tara va yo‘qotish](../operations/15-qarorlar.md#metric) | 16 | 5 | 5 | 6 | 0 | 0 | 5 |
| [Bir xil queue hodisasi va kechikkan javob](../operations/15-qarorlar.md#event) | 14 | 2 | 10 | 2 | 0 | 0 | 2 |

Har bir ID shu bo‘limdagi yo‘l va dalillarga tegishli. Jadvaldagi ID ostida shart, amal, saqlash natijasi va keyingi qadam berilgan. Test ustuni mavjud assertni, amalda ustuni faqat qayta bajarilgan aniq qarorni bildiradi. Jadvalga mavjud NOT_APPLICABLE holatlar ham kiradi.

## ESTIMATE

### Order metraji, hisob va map simulyatsiyasi

**Flutter va state** · [`_calculate` · calculation_actions.dart:340](../../../../accord_mobile_v2/lib/src/features/production/presentation/calculator/calculation_actions.dart#L340) · [`calculate` · mobile_api_calculate_models_part_01.dart:40](../../../../accord_mobile_v2/lib/src/core/api/calculate/mobile_api_calculate_models_part_01.dart#L40) · [`productionOrderKg` · order_calculation.dart:18](../../../../accord_mobile_v2/lib/src/features/production/logic/order_calculation.dart#L18) · [`orderTemplateForMap` · order_calculation.dart:34](../../../../accord_mobile_v2/lib/src/features/production/logic/order_calculation.dart#L34) · [`orderTemplateForMap` · order_calculation.dart:62](../../../../accord_mobile_v2/lib/src/features/production/logic/order_calculation.dart#L62) · [`baseLengthRequest` · order_calculation.dart:85](../../../../accord_mobile_v2/lib/src/features/production/logic/order_calculation.dart#L85) · [`adminRunProductionMap` · mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart:671](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart#L671)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Router** · [`routes` · core.rs:189](../../../src/http/router/mobile/core.rs#L189) · [`production_routes` · production.rs:30](../../../src/http/router/mobile/admin_route_parts/production.rs#L30)

**Ruxsat** · Hisob uchun D/G, map.manage yoki order create/edit. POST run uchun admin yoki map.manage. S da alohida yopiq yo‘llar ro‘yxati.

**ERP, domen va saqlash** · [`calculate_route` · calculate.rs:16](../../../src/http/handlers/calculate.rs#L16) · [`production_map_run` · move_run.rs:98](../../../src/http/handlers/admin/production_maps/move_run.rs#L98) · [`allows` · sales.rs:119](../../../src/http/router/mobile/sales.rs#L119) · [`formula` · formula.rs:19](../../../src/core/formula.rs#L19) · [`calculate_with_material_catalog` · calculation.rs:36](../../../src/core/formula/calculation.rs#L36) · [`production_lengths` · calculation.rs:155](../../../src/core/formula/calculation.rs#L155) · [`derive_width_mm` · calculation.rs:200](../../../src/core/formula/calculation.rs#L200) · [`min_mold_size_mm` · calculation.rs:238](../../../src/core/formula/calculation.rs#L238) · [`rubber_size` · calculation.rs:288](../../../src/core/formula/calculation.rs#L288) · [`validate_map` · validation.rs:11](../../../src/core/production_map/compiler/validation.rs#L11) · [`validate_rezka_frame_groups` · validation.rs:126](../../../src/core/production_map/compiler/validation.rs#L126) · [`run_map_with_variables` · runner.rs:17](../../../src/core/production_map/compiler/runner.rs#L17)

**Yaqin testlar** · [`calculates_formula_with_waste_and_rounding` · formula_tests.rs:8](../../../src/core/formula_tests.rs#L8) · [`calculates_rubber_size_from_width` · formula_tests.rs:93](../../../src/core/formula_tests.rs#L93) · [`calculates_min_mold_size_at_least_50mm_above_rubber_size` · formula_tests.rs:112](../../../src/core/formula_tests.rs#L112) · [`calculates_user_example_with_physical_gsm_and_yield_waste` · formula_tests.rs:340](../../../src/core/formula_tests.rs#L340) · [`rejects_waste_percent_that_cannot_be_a_yield` · formula_tests.rs:363](../../../src/core/formula_tests.rs#L363) · [`test · an explicit link wins over suffix, code and product matching` · production_order_calculation_test.dart:33](../../../../accord_mobile_v2/test/production_order_calculation_test.dart#L33) · [`test · product matching respects the half millimeter width tolerance` · production_order_calculation_test.dart:42](../../../../accord_mobile_v2/test/production_order_calculation_test.dart#L42) · [`test · stored weight and length take precedence over template values` · production_order_calculation_test.dart:48](../../../../accord_mobile_v2/test/production_order_calculation_test.dart#L48) · [`test · a map with no usable dimensions creates no remote request` · production_order_calculation_test.dart:64](../../../../accord_mobile_v2/test/production_order_calculation_test.dart#L64) · [`compile_map_rejects_cycles` · compile_run.rs:98](../../../src/core/production_map/tests/compile_run.rs#L98) · [`compile_map_validates_dynamic_rezka_frame_groups` · compile_run.rs:126](../../../src/core/production_map/tests/compile_run.rs#L126) · [`run_map_evaluates_formulas_and_generates_task_drafts` · compile_run.rs:159](../../../src/core/production_map/tests/compile_run.rs#L159) · [`run_map_stops_at_condition_when_runtime_variable_is_missing` · compile_run.rs:217](../../../src/core/production_map/tests/compile_run.rs#L217) · [`run_map_rejects_non_positive_node_qty` · compile_run.rs:234](../../../src/core/production_map/tests/compile_run.rs#L234)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · order, revision, hisob qiymatlari, material yoki event_id.

**Chegara** · Hisoblash uchun mahsulot va bosqich kiritiladi. Run hisobining o‘zi navbatdagi ishni boshlamaydi. Ushbu yerda queue transaction yo‘q.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-ESTIMATE-001](../operations/15-qarorlar.md#cr-estimate-001) | D1 → D1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ESTIMATE-002](../operations/15-qarorlar.md#cr-estimate-002) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ESTIMATE-003](../operations/15-qarorlar.md#cr-estimate-003) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ESTIMATE-004](../operations/15-qarorlar.md#cr-estimate-004) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ESTIMATE-005](../operations/15-qarorlar.md#cr-estimate-005) | G1 → G1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ESTIMATE-006](../operations/15-qarorlar.md#cr-estimate-006) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ESTIMATE-007](../operations/15-qarorlar.md#cr-estimate-007) | S1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ESTIMATE-008](../operations/15-qarorlar.md#cr-estimate-008) | S1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ESTIMATE-009](../operations/15-qarorlar.md#cr-estimate-009) | D1 → S1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ESTIMATE-010](../operations/15-qarorlar.md#cr-estimate-010) | G1 → S1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ESTIMATE-011](../operations/15-qarorlar.md#cr-estimate-011) | D1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ESTIMATE-012](../operations/15-qarorlar.md#cr-estimate-012) | D1 → D2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ESTIMATE-013](../operations/15-qarorlar.md#cr-estimate-013) | D1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ESTIMATE-014](../operations/15-qarorlar.md#cr-estimate-014) | G1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ESTIMATE-015](../operations/15-qarorlar.md#cr-estimate-015) | G1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ESTIMATE-016](../operations/15-qarorlar.md#cr-estimate-016) | G1 → G2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ESTIMATE-017](../operations/15-qarorlar.md#cr-estimate-017) | D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ESTIMATE-018](../operations/15-qarorlar.md#cr-estimate-018) | D1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ESTIMATE-019](../operations/15-qarorlar.md#cr-estimate-019) | G1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ESTIMATE-020](../operations/15-qarorlar.md#cr-estimate-020) | G1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ESTIMATE-021](../operations/15-qarorlar.md#cr-estimate-021) | D1 → S1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ESTIMATE-022](../operations/15-qarorlar.md#cr-estimate-022) | G1 → S1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-ESTIMATE-001

**admin#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Vakolatli hisob va haqiqiy material katalogi.

**When** admin#1 andoza bo‘yicha qayta hisoblaydi.

**Then** Bir xil input va katalog bir xil yield, kg va reja berishi kerak. Rejalangan metraj, kg va muqobil variantlar qaytadi. Run shartlar va task draftlarni hisoblaydi. Navbat, WIP va haqiqiy stockga yozuv yo‘q. Natijani xaritada saqlash alohida amal. Noto‘g‘ri formula va sikl bilan ijroga o‘tilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`calculates_formula_with_waste_and_rounding` · formula_tests.rs:8](../../../src/core/formula_tests.rs#L8) · [`calculates_rubber_size_from_width` · formula_tests.rs:93](../../../src/core/formula_tests.rs#L93).

#### CR-ESTIMATE-002

**admin#1 → admin#2** · P1 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** admin#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Vakolatli hisob va haqiqiy material katalogi.

**When** admin#2 andoza bo‘yicha qayta hisoblaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil input va katalog bir xil yield, kg va reja berishi kerak. Rejalangan metraj, kg va muqobil variantlar qaytadi. Run shartlar va task draftlarni hisoblaydi. Navbat, WIP va haqiqiy stockga yozuv yo‘q. Natijani xaritada saqlash alohida amal. Noto‘g‘ri formula va sikl bilan ijroga o‘tilmaydi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`calculates_formula_with_waste_and_rounding` · formula_tests.rs:8](../../../src/core/formula_tests.rs#L8) · [`calculates_rubber_size_from_width` · formula_tests.rs:93](../../../src/core/formula_tests.rs#L93).

#### CR-ESTIMATE-003

**admin#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** admin#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Vakolatli hisob va haqiqiy material katalogi.

**When** brigader#1 andoza bo‘yicha qayta hisoblaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil input va katalog bir xil yield, kg va reja berishi kerak. Rejalangan metraj, kg va muqobil variantlar qaytadi. Run shartlar va task draftlarni hisoblaydi. Navbat, WIP va haqiqiy stockga yozuv yo‘q. Natijani xaritada saqlash alohida amal. Noto‘g‘ri formula va sikl bilan ijroga o‘tilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`calculates_formula_with_waste_and_rounding` · formula_tests.rs:8](../../../src/core/formula_tests.rs#L8) · [`calculates_rubber_size_from_width` · formula_tests.rs:93](../../../src/core/formula_tests.rs#L93).

#### CR-ESTIMATE-004

**brigader#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Vakolatli hisob va haqiqiy material katalogi.

**When** admin#1 andoza bo‘yicha qayta hisoblaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil input va katalog bir xil yield, kg va reja berishi kerak. Rejalangan metraj, kg va muqobil variantlar qaytadi. Run shartlar va task draftlarni hisoblaydi. Navbat, WIP va haqiqiy stockga yozuv yo‘q. Natijani xaritada saqlash alohida amal. Noto‘g‘ri formula va sikl bilan ijroga o‘tilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`calculates_formula_with_waste_and_rounding` · formula_tests.rs:8](../../../src/core/formula_tests.rs#L8) · [`calculates_rubber_size_from_width` · formula_tests.rs:93](../../../src/core/formula_tests.rs#L93).

#### CR-ESTIMATE-005

**brigader#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Vakolatli hisob va haqiqiy material katalogi.

**When** brigader#1 andoza bo‘yicha qayta hisoblaydi.

**Then** Bir xil input va katalog bir xil yield, kg va reja berishi kerak. Rejalangan metraj, kg va muqobil variantlar qaytadi. Run shartlar va task draftlarni hisoblaydi. Navbat, WIP va haqiqiy stockga yozuv yo‘q. Natijani xaritada saqlash alohida amal. Noto‘g‘ri formula va sikl bilan ijroga o‘tilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`calculates_formula_with_waste_and_rounding` · formula_tests.rs:8](../../../src/core/formula_tests.rs#L8) · [`calculates_rubber_size_from_width` · formula_tests.rs:93](../../../src/core/formula_tests.rs#L93).

#### CR-ESTIMATE-006

**brigader#1 → brigader#2** · P1 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Vakolatli hisob va haqiqiy material katalogi.

**When** brigader#2 andoza bo‘yicha qayta hisoblaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil input va katalog bir xil yield, kg va reja berishi kerak. Rejalangan metraj, kg va muqobil variantlar qaytadi. Run shartlar va task draftlarni hisoblaydi. Navbat, WIP va haqiqiy stockga yozuv yo‘q. Natijani xaritada saqlash alohida amal. Noto‘g‘ri formula va sikl bilan ijroga o‘tilmaydi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`calculates_formula_with_waste_and_rounding` · formula_tests.rs:8](../../../src/core/formula_tests.rs#L8) · [`calculates_rubber_size_from_width` · formula_tests.rs:93](../../../src/core/formula_tests.rs#L93).

#### CR-ESTIMATE-007

**sales_manager#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** sales_manager#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Vakolatli hisob va haqiqiy material katalogi.

**When** admin#1 andoza bo‘yicha qayta hisoblaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil input va katalog bir xil yield, kg va reja berishi kerak. Rejalangan metraj, kg va muqobil variantlar qaytadi. Run shartlar va task draftlarni hisoblaydi. Navbat, WIP va haqiqiy stockga yozuv yo‘q. Natijani xaritada saqlash alohida amal. Noto‘g‘ri formula va sikl bilan ijroga o‘tilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`calculates_formula_with_waste_and_rounding` · formula_tests.rs:8](../../../src/core/formula_tests.rs#L8) · [`calculates_rubber_size_from_width` · formula_tests.rs:93](../../../src/core/formula_tests.rs#L93).

#### CR-ESTIMATE-008

**sales_manager#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** sales_manager#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Vakolatli hisob va haqiqiy material katalogi.

**When** brigader#1 andoza bo‘yicha qayta hisoblaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil input va katalog bir xil yield, kg va reja berishi kerak. Rejalangan metraj, kg va muqobil variantlar qaytadi. Run shartlar va task draftlarni hisoblaydi. Navbat, WIP va haqiqiy stockga yozuv yo‘q. Natijani xaritada saqlash alohida amal. Noto‘g‘ri formula va sikl bilan ijroga o‘tilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`calculates_formula_with_waste_and_rounding` · formula_tests.rs:8](../../../src/core/formula_tests.rs#L8) · [`calculates_rubber_size_from_width` · formula_tests.rs:93](../../../src/core/formula_tests.rs#L93).

#### CR-ESTIMATE-009

**admin#1 → sales_manager#1** · P1 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** admin#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Vakolatli hisob va haqiqiy material katalogi.

**When** sales_manager#1 andoza bo‘yicha qayta hisoblaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil input va katalog bir xil yield, kg va reja berishi kerak. Rejalangan metraj, kg va muqobil variantlar qaytadi. Run shartlar va task draftlarni hisoblaydi. Navbat, WIP va haqiqiy stockga yozuv yo‘q. Natijani xaritada saqlash alohida amal. Noto‘g‘ri formula va sikl bilan ijroga o‘tilmaydi.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`calculates_formula_with_waste_and_rounding` · formula_tests.rs:8](../../../src/core/formula_tests.rs#L8) · [`calculates_rubber_size_from_width` · formula_tests.rs:93](../../../src/core/formula_tests.rs#L93).

#### CR-ESTIMATE-010

**brigader#1 → sales_manager#1** · P1 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Vakolatli hisob va haqiqiy material katalogi.

**When** sales_manager#1 andoza bo‘yicha qayta hisoblaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil input va katalog bir xil yield, kg va reja berishi kerak. Rejalangan metraj, kg va muqobil variantlar qaytadi. Run shartlar va task draftlarni hisoblaydi. Navbat, WIP va haqiqiy stockga yozuv yo‘q. Natijani xaritada saqlash alohida amal. Noto‘g‘ri formula va sikl bilan ijroga o‘tilmaydi.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`calculates_formula_with_waste_and_rounding` · formula_tests.rs:8](../../../src/core/formula_tests.rs#L8) · [`calculates_rubber_size_from_width` · formula_tests.rs:93](../../../src/core/formula_tests.rs#L93).

#### CR-ESTIMATE-011

**admin#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Mapda cycle yoki noto‘g‘ri Cut frame group.

**When** admin#1 map run so‘raydi.

**Then** Run validatsiyasidan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`compile_map_rejects_cycles` · compile_run.rs:98](../../../src/core/production_map/tests/compile_run.rs#L98) · [`compile_map_validates_dynamic_rezka_frame_groups` · compile_run.rs:126](../../../src/core/production_map/tests/compile_run.rs#L126).

#### CR-ESTIMATE-012

**admin#1 → admin#2** · P1 · PARTIALLY_COVERED

**Given** admin#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Mapda cycle yoki noto‘g‘ri Cut frame group.

**When** admin#2 map run so‘raydi.

**Then** Run validatsiyasidan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`compile_map_rejects_cycles` · compile_run.rs:98](../../../src/core/production_map/tests/compile_run.rs#L98) · [`compile_map_validates_dynamic_rezka_frame_groups` · compile_run.rs:126](../../../src/core/production_map/tests/compile_run.rs#L126).

#### CR-ESTIMATE-013

**admin#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Mapda cycle yoki noto‘g‘ri Cut frame group.

**When** brigader#1 map run so‘raydi.

**Then** Run validatsiyasidan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`compile_map_rejects_cycles` · compile_run.rs:98](../../../src/core/production_map/tests/compile_run.rs#L98) · [`compile_map_validates_dynamic_rezka_frame_groups` · compile_run.rs:126](../../../src/core/production_map/tests/compile_run.rs#L126).

#### CR-ESTIMATE-014

**brigader#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Mapda cycle yoki noto‘g‘ri Cut frame group.

**When** admin#1 map run so‘raydi.

**Then** Run validatsiyasidan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`compile_map_rejects_cycles` · compile_run.rs:98](../../../src/core/production_map/tests/compile_run.rs#L98) · [`compile_map_validates_dynamic_rezka_frame_groups` · compile_run.rs:126](../../../src/core/production_map/tests/compile_run.rs#L126).

#### CR-ESTIMATE-015

**brigader#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Mapda cycle yoki noto‘g‘ri Cut frame group.

**When** brigader#1 map run so‘raydi.

**Then** Run validatsiyasidan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`compile_map_rejects_cycles` · compile_run.rs:98](../../../src/core/production_map/tests/compile_run.rs#L98) · [`compile_map_validates_dynamic_rezka_frame_groups` · compile_run.rs:126](../../../src/core/production_map/tests/compile_run.rs#L126).

#### CR-ESTIMATE-016

**brigader#1 → brigader#2** · P1 · PARTIALLY_COVERED

**Given** brigader#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Mapda cycle yoki noto‘g‘ri Cut frame group.

**When** brigader#2 map run so‘raydi.

**Then** Run validatsiyasidan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`compile_map_rejects_cycles` · compile_run.rs:98](../../../src/core/production_map/tests/compile_run.rs#L98) · [`compile_map_validates_dynamic_rezka_frame_groups` · compile_run.rs:126](../../../src/core/production_map/tests/compile_run.rs#L126).

#### CR-ESTIMATE-017

**admin#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** admin#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Standart operator yoki S xaritani to‘g‘ridan-to‘g‘ri run qilmoqchi.

**When** aparatchi#1 map run so‘raydi.

**Then** Run uchun o‘ziga tegishli ruxsat zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`calculates_formula_with_waste_and_rounding` · formula_tests.rs:8](../../../src/core/formula_tests.rs#L8) · [`calculates_rubber_size_from_width` · formula_tests.rs:93](../../../src/core/formula_tests.rs#L93). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ESTIMATE-018

**admin#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** admin#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Standart operator yoki S xaritani to‘g‘ridan-to‘g‘ri run qilmoqchi.

**When** rezka_master#1 map run so‘raydi.

**Then** Run uchun o‘ziga tegishli ruxsat zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`calculates_formula_with_waste_and_rounding` · formula_tests.rs:8](../../../src/core/formula_tests.rs#L8) · [`calculates_rubber_size_from_width` · formula_tests.rs:93](../../../src/core/formula_tests.rs#L93). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ESTIMATE-019

**brigader#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** brigader#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Standart operator yoki S xaritani to‘g‘ridan-to‘g‘ri run qilmoqchi.

**When** aparatchi#1 map run so‘raydi.

**Then** Run uchun o‘ziga tegishli ruxsat zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`calculates_formula_with_waste_and_rounding` · formula_tests.rs:8](../../../src/core/formula_tests.rs#L8) · [`calculates_rubber_size_from_width` · formula_tests.rs:93](../../../src/core/formula_tests.rs#L93). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ESTIMATE-020

**brigader#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** brigader#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Standart operator yoki S xaritani to‘g‘ridan-to‘g‘ri run qilmoqchi.

**When** rezka_master#1 map run so‘raydi.

**Then** Run uchun o‘ziga tegishli ruxsat zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`calculates_formula_with_waste_and_rounding` · formula_tests.rs:8](../../../src/core/formula_tests.rs#L8) · [`calculates_rubber_size_from_width` · formula_tests.rs:93](../../../src/core/formula_tests.rs#L93). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ESTIMATE-021

**admin#1 → sales_manager#1** · P1 · NOT_COVERED

**Given** admin#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Standart operator yoki S xaritani to‘g‘ridan-to‘g‘ri run qilmoqchi.

**When** sales_manager#1 map run so‘raydi.

**Then** Run uchun o‘ziga tegishli ruxsat zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`calculates_formula_with_waste_and_rounding` · formula_tests.rs:8](../../../src/core/formula_tests.rs#L8) · [`calculates_rubber_size_from_width` · formula_tests.rs:93](../../../src/core/formula_tests.rs#L93). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ESTIMATE-022

**brigader#1 → sales_manager#1** · P1 · NOT_COVERED

**Given** brigader#1 qatlam, zichlik, hajm va chiqindi rejasini bergan. Standart operator yoki S xaritani to‘g‘ridan-to‘g‘ri run qilmoqchi.

**When** sales_manager#1 map run so‘raydi.

**Then** Run uchun o‘ziga tegishli ruxsat zarur. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/calculate` · `POST /v1/mobile/admin/production-maps/run`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#estimate).

Yaqin test — [`calculates_formula_with_waste_and_rounding` · formula_tests.rs:8](../../../src/core/formula_tests.rs#L8) · [`calculates_rubber_size_from_width` · formula_tests.rs:93](../../../src/core/formula_tests.rs#L93). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## EDITORDER

### Ochilgan order tahriri, material himoyasi va Flexo Lak

**Flutter va state** · [`_showOrderActions` · production_orders_state.dart:2889](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L2889) · [`_calculate` · calculation_actions.dart:340](../../../../accord_mobile_v2/lib/src/features/production/presentation/calculator/calculation_actions.dart#L340) · [`adminEditMapFlexoLak` · mobile_api_opened_order_edit.dart:173](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_opened_order_edit.dart#L173) · [`adminOpenedOrderEditSource` · mobile_api_opened_order_edit.dart:216](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_opened_order_edit.dart#L216)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Router** · [`production_routes` · production.rs:21](../../../src/http/router/mobile/admin_route_parts/production.rs#L21)

**Ruxsat** · D, G yoki S uchun tegishli production.order.create/edit yoki production.map.edit. Har birida usul va marshrut alohida tekshiriladi. Original hisob va revision qayta o‘qiladi. Flexo uchun joy, mavjud downstream va xavfli o‘zgarishlarda dolzarb confirmation token tekshiriladi.

**ERP, domen va saqlash** · [`production_map_order_edit` · production_maps_order_edit.rs:192](../../../src/http/handlers/admin/production_maps_order_edit.rs#L192) · [`save_order_edit` · postgres_mini_order.rs:521](../../../src/db/postgres_mini_order.rs#L521) · [`edit_flexo_lak` · flexo_lak.rs:187](../../../src/db/postgres_mini_order/order_edit/flexo_lak.rs#L187) · [`plan_disable` · removal.rs:139](../../../src/core/production_map/flexo_lak/removal.rs#L139) · [`production_map_order_edit` · production_maps_order_edit.rs:112](../../../src/http/handlers/admin/production_maps_order_edit.rs#L112) · [`production_map_order_edit` · production_maps_order_edit.rs:268](../../../src/http/handlers/admin/production_maps_order_edit.rs#L268) · [`validate_material_edit` · order_edit.rs:100](../../../src/core/order_edit.rs#L100) · [`SQL · 0001_mini_erp_foundation` · 0001_mini_erp_foundation.sql:139](../../../migrations/postgres/0001_mini_erp_foundation.sql#L139)

**Yaqin testlar** · [`order_edit_route_authorization_stale_form_and_existing_order_update` · order_edit.rs:142](../../../src/http/admin_route_tests/order_edit.rs#L142) · [`sales_order_edit_preserves_stale_form_and_material_guards` · order_edit.rs:147](../../../src/http/admin_route_tests/order_edit.rs#L147) · [`brigader_order_edit_preserves_stale_form_and_material_guards` · order_edit.rs:152](../../../src/http/admin_route_tests/order_edit.rs#L152) · [`test · opened order material restrictions round trip with the exact snapshot` · opened_order_edit_api_test.dart:75](../../../../accord_mobile_v2/test/opened_order_edit_api_test.dart#L75)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · order, revision, hisob qiymatlari, material yoki event_id.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-EDITORDER-001](../operations/15-qarorlar.md#cr-editorder-001) | D1 → D1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-EDITORDER-002](../operations/15-qarorlar.md#cr-editorder-002) | D1 → D1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-EDITORDER-003](../operations/15-qarorlar.md#cr-editorder-003) | D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EDITORDER-004](../operations/15-qarorlar.md#cr-editorder-004) | P1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EDITORDER-005](../operations/15-qarorlar.md#cr-editorder-005) | G1 → G1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-EDITORDER-006](../operations/15-qarorlar.md#cr-editorder-006) | G1 → G1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-EDITORDER-007](../operations/15-qarorlar.md#cr-editorder-007) | G1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EDITORDER-008](../operations/15-qarorlar.md#cr-editorder-008) | P1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EDITORDER-009](../operations/15-qarorlar.md#cr-editorder-009) | S1 → S1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-EDITORDER-010](../operations/15-qarorlar.md#cr-editorder-010) | S1 → S1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-EDITORDER-011](../operations/15-qarorlar.md#cr-editorder-011) | S1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EDITORDER-012](../operations/15-qarorlar.md#cr-editorder-012) | P1 → S1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EDITORDER-013](../operations/15-qarorlar.md#cr-editorder-013) | D1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EDITORDER-014](../operations/15-qarorlar.md#cr-editorder-014) | G1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EDITORDER-015](../operations/15-qarorlar.md#cr-editorder-015) | D1 → D2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EDITORDER-016](../operations/15-qarorlar.md#cr-editorder-016) | G1 → G2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EDITORDER-017](../operations/15-qarorlar.md#cr-editorder-017) | S1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EDITORDER-018](../operations/15-qarorlar.md#cr-editorder-018) | S1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EDITORDER-019](../operations/15-qarorlar.md#cr-editorder-019) | D1 → S1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EDITORDER-020](../operations/15-qarorlar.md#cr-editorder-020) | G1 → S1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EDITORDER-021](../operations/15-qarorlar.md#cr-editorder-021) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EDITORDER-022](../operations/15-qarorlar.md#cr-editorder-022) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EDITORDER-023](../operations/15-qarorlar.md#cr-editorder-023) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EDITORDER-024](../operations/15-qarorlar.md#cr-editorder-024) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EDITORDER-025](../operations/15-qarorlar.md#cr-editorder-025) | S1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-EDITORDER-001

**admin#1 → admin#1** · P0 · COVERED

**Given** admin#1 tayyorlagan ishlab chiqarish orderi mavjud. Tahrirlash huquqi va yaroqli original.

**When** admin#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Tarmoq avvalgi xarita aloqalarini saqlaydi, saqlash bir marta. Ruxsatli o‘zgarish mavjud orderga yoziladi. Yangi kalkulyatsiya nusxasi va ikkinchi order paydo bo‘lmaydi. Navbatdagi o‘qish yangi restriction va revision oladi. Material bilan himoyalangan qatlam tahriri yopiladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#editorder).

Aniq dalil — [`order_edit_route_authorization_stale_form_and_existing_order_update` · order_edit.rs:142](../../../src/http/admin_route_tests/order_edit.rs#L142) · [`check_order_edit_route` · order_edit.rs:301](../../../src/http/admin_route_tests/order_edit.rs#L301). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-EDITORDER-002

**admin#1 → admin#1** · P0 · COVERED

**Given** admin#1 tayyorlagan ishlab chiqarish orderi mavjud. Avval saqlangan original qayta jo‘natildi.

**When** admin#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** 409. Ikkinchi save yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#editorder).

Aniq dalil — [`order_edit_route_authorization_stale_form_and_existing_order_update` · order_edit.rs:142](../../../src/http/admin_route_tests/order_edit.rs#L142) · [`check_order_edit_route` · order_edit.rs:301](../../../src/http/admin_route_tests/order_edit.rs#L301). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-EDITORDER-003

**admin#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 tayyorlagan ishlab chiqarish orderi mavjud. Xuddi shu URL bilan A tahrir qilmoqchi.

**When** aparatchi#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#editorder).

Yaqin test — [`order_edit_route_authorization_stale_form_and_existing_order_update` · order_edit.rs:142](../../../src/http/admin_route_tests/order_edit.rs#L142) · [`check_order_edit_route` · order_edit.rs:239](../../../src/http/admin_route_tests/order_edit.rs#L239).

#### CR-EDITORDER-004

**material_taminotchi#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 tayyorlagan ishlab chiqarish orderi mavjud. GET dan keyin material ulanib birinchi qatlam himoyalangan.

**When** admin#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Server UI dagi restriction ni qayta hisoblaydi. 400. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#editorder).

Yaqin test — [`order_edit_route_authorization_stale_form_and_existing_order_update` · order_edit.rs:142](../../../src/http/admin_route_tests/order_edit.rs#L142) · [`check_order_edit_route` · order_edit.rs:316](../../../src/http/admin_route_tests/order_edit.rs#L316).

#### CR-EDITORDER-005

**brigader#1 → brigader#1** · P0 · COVERED

**Given** brigader#1 tayyorlagan ishlab chiqarish orderi mavjud. Tahrirlash huquqi va yaroqli original.

**When** brigader#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Tarmoq avvalgi xarita aloqalarini saqlaydi, saqlash bir marta. Ruxsatli o‘zgarish mavjud orderga yoziladi. Yangi kalkulyatsiya nusxasi va ikkinchi order paydo bo‘lmaydi. Navbatdagi o‘qish yangi restriction va revision oladi. Material bilan himoyalangan qatlam tahriri yopiladi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#editorder).

Aniq dalil — [`brigader_order_edit_preserves_stale_form_and_material_guards` · order_edit.rs:152](../../../src/http/admin_route_tests/order_edit.rs#L152) · [`check_order_edit_route` · order_edit.rs:301](../../../src/http/admin_route_tests/order_edit.rs#L301). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-EDITORDER-006

**brigader#1 → brigader#1** · P0 · COVERED

**Given** brigader#1 tayyorlagan ishlab chiqarish orderi mavjud. Avval saqlangan original qayta jo‘natildi.

**When** brigader#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** 409. Ikkinchi save yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#editorder).

Aniq dalil — [`brigader_order_edit_preserves_stale_form_and_material_guards` · order_edit.rs:152](../../../src/http/admin_route_tests/order_edit.rs#L152) · [`check_order_edit_route` · order_edit.rs:301](../../../src/http/admin_route_tests/order_edit.rs#L301). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-EDITORDER-007

**brigader#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** brigader#1 tayyorlagan ishlab chiqarish orderi mavjud. Xuddi shu URL bilan A tahrir qilmoqchi.

**When** aparatchi#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#editorder).

Yaqin test — [`brigader_order_edit_preserves_stale_form_and_material_guards` · order_edit.rs:152](../../../src/http/admin_route_tests/order_edit.rs#L152) · [`check_order_edit_route` · order_edit.rs:239](../../../src/http/admin_route_tests/order_edit.rs#L239).

#### CR-EDITORDER-008

**material_taminotchi#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 tayyorlagan ishlab chiqarish orderi mavjud. GET dan keyin material ulanib birinchi qatlam himoyalangan.

**When** brigader#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Server UI dagi restriction ni qayta hisoblaydi. 400. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#editorder).

Yaqin test — [`brigader_order_edit_preserves_stale_form_and_material_guards` · order_edit.rs:152](../../../src/http/admin_route_tests/order_edit.rs#L152) · [`check_order_edit_route` · order_edit.rs:316](../../../src/http/admin_route_tests/order_edit.rs#L316).

#### CR-EDITORDER-009

**sales_manager#1 → sales_manager#1** · P0 · COVERED

**Given** sales_manager#1 tayyorlagan ishlab chiqarish orderi mavjud. Tahrirlash huquqi va yaroqli original.

**When** sales_manager#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Tarmoq avvalgi xarita aloqalarini saqlaydi, saqlash bir marta. Ruxsatli o‘zgarish mavjud orderga yoziladi. Yangi kalkulyatsiya nusxasi va ikkinchi order paydo bo‘lmaydi. Navbatdagi o‘qish yangi restriction va revision oladi. Material bilan himoyalangan qatlam tahriri yopiladi.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#editorder).

Aniq dalil — [`sales_order_edit_preserves_stale_form_and_material_guards` · order_edit.rs:147](../../../src/http/admin_route_tests/order_edit.rs#L147) · [`check_order_edit_route` · order_edit.rs:301](../../../src/http/admin_route_tests/order_edit.rs#L301). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-EDITORDER-010

**sales_manager#1 → sales_manager#1** · P0 · COVERED

**Given** sales_manager#1 tayyorlagan ishlab chiqarish orderi mavjud. Avval saqlangan original qayta jo‘natildi.

**When** sales_manager#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** 409. Ikkinchi save yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#editorder).

Aniq dalil — [`sales_order_edit_preserves_stale_form_and_material_guards` · order_edit.rs:147](../../../src/http/admin_route_tests/order_edit.rs#L147) · [`check_order_edit_route` · order_edit.rs:301](../../../src/http/admin_route_tests/order_edit.rs#L301). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-EDITORDER-011

**sales_manager#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** sales_manager#1 tayyorlagan ishlab chiqarish orderi mavjud. Xuddi shu URL bilan A tahrir qilmoqchi.

**When** aparatchi#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#editorder).

Yaqin test — [`sales_order_edit_preserves_stale_form_and_material_guards` · order_edit.rs:147](../../../src/http/admin_route_tests/order_edit.rs#L147) · [`check_order_edit_route` · order_edit.rs:239](../../../src/http/admin_route_tests/order_edit.rs#L239).

#### CR-EDITORDER-012

**material_taminotchi#1 → sales_manager#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 tayyorlagan ishlab chiqarish orderi mavjud. GET dan keyin material ulanib birinchi qatlam himoyalangan.

**When** sales_manager#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Server UI dagi restriction ni qayta hisoblaydi. 400. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#editorder).

Yaqin test — [`sales_order_edit_preserves_stale_form_and_material_guards` · order_edit.rs:147](../../../src/http/admin_route_tests/order_edit.rs#L147) · [`check_order_edit_route` · order_edit.rs:316](../../../src/http/admin_route_tests/order_edit.rs#L316).

#### CR-EDITORDER-013

**admin#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 tayyorlagan ishlab chiqarish orderi mavjud. Ikkinchi xodim eski original bilan saqlamoqda.

**When** brigader#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Oldingi saqlashni yo‘qotmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#editorder).

Yaqin test — [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308).

#### CR-EDITORDER-014

**brigader#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** brigader#1 tayyorlagan ishlab chiqarish orderi mavjud. Ikkinchi xodim eski original bilan saqlamoqda.

**When** admin#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Oldingi saqlashni yo‘qotmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#editorder).

Yaqin test — [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308).

#### CR-EDITORDER-015

**admin#1 → admin#2** · P0 · PARTIALLY_COVERED

**Given** admin#1 tayyorlagan ishlab chiqarish orderi mavjud. Ikkinchi xodim eski original bilan saqlamoqda.

**When** admin#2 saqlangan original bilan hisobni tahrirlaydi.

**Then** Oldingi saqlashni yo‘qotmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#editorder).

Yaqin test — [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308).

#### CR-EDITORDER-016

**brigader#1 → brigader#2** · P0 · PARTIALLY_COVERED

**Given** brigader#1 tayyorlagan ishlab chiqarish orderi mavjud. Ikkinchi xodim eski original bilan saqlamoqda.

**When** brigader#2 saqlangan original bilan hisobni tahrirlaydi.

**Then** Oldingi saqlashni yo‘qotmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#editorder).

Yaqin test — [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308).

#### CR-EDITORDER-017

**sales_manager#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** sales_manager#1 tayyorlagan ishlab chiqarish orderi mavjud. Ikkinchi xodim eski original bilan saqlamoqda.

**When** brigader#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Oldingi saqlashni yo‘qotmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#editorder).

Yaqin test — [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308).

#### CR-EDITORDER-018

**sales_manager#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** sales_manager#1 tayyorlagan ishlab chiqarish orderi mavjud. Ikkinchi xodim eski original bilan saqlamoqda.

**When** admin#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Oldingi saqlashni yo‘qotmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#editorder).

Yaqin test — [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308).

#### CR-EDITORDER-019

**admin#1 → sales_manager#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 tayyorlagan ishlab chiqarish orderi mavjud. Ikkinchi xodim eski original bilan saqlamoqda.

**When** sales_manager#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Oldingi saqlashni yo‘qotmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#editorder).

Yaqin test — [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308).

#### CR-EDITORDER-020

**brigader#1 → sales_manager#1** · P0 · PARTIALLY_COVERED

**Given** brigader#1 tayyorlagan ishlab chiqarish orderi mavjud. Ikkinchi xodim eski original bilan saqlamoqda.

**When** sales_manager#1 saqlangan original bilan hisobni tahrirlaydi.

**Then** Oldingi saqlashni yo‘qotmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#editorder).

Yaqin test — [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308).

#### CR-EDITORDER-021

**aparatchi#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** aparatchi#1 tayyorlagan ishlab chiqarish orderi mavjud. Flexo Lak yo‘li tahrirlanmoqda. Downstream yoki WIP ta’siri hisoblanadi.

**When** admin#1 Flexo Lak ni o‘chiradi yoki qayta qo‘shadi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Noaniq qaytish yo‘li bloklanadi. Eskirgan confirmation uchun yangi preview qaytadi. Tasdiq va mos yo‘l bilan map, jadval va tegishli marshrut birga saqlanadi. Preview o‘zi yozmaydi. Navbatdagi o‘qish yangi restriction va revision oladi. Material bilan himoyalangan qatlam tahriri yopiladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#editorder).

Yaqin test — [`flexo_lak_routes_every_metal_choice_through_the_existing_flexo` · tests.rs:248](../../../src/core/production_map/automatic/tests.rs#L248).

#### CR-EDITORDER-022

**aparatchi#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** aparatchi#1 tayyorlagan ishlab chiqarish orderi mavjud. Flexo Lak yo‘li tahrirlanmoqda. Downstream yoki WIP ta’siri hisoblanadi.

**When** brigader#1 Flexo Lak ni o‘chiradi yoki qayta qo‘shadi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Noaniq qaytish yo‘li bloklanadi. Eskirgan confirmation uchun yangi preview qaytadi. Tasdiq va mos yo‘l bilan map, jadval va tegishli marshrut birga saqlanadi. Preview o‘zi yozmaydi. Navbatdagi o‘qish yangi restriction va revision oladi. Material bilan himoyalangan qatlam tahriri yopiladi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#editorder).

Yaqin test — [`flexo_lak_routes_every_metal_choice_through_the_existing_flexo` · tests.rs:248](../../../src/core/production_map/automatic/tests.rs#L248).

#### CR-EDITORDER-023

**admin#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** admin#1 tayyorlagan ishlab chiqarish orderi mavjud. Flexo Lak yo‘li tahrirlanmoqda. Downstream yoki WIP ta’siri hisoblanadi.

**When** brigader#1 Flexo Lak ni o‘chiradi yoki qayta qo‘shadi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Noaniq qaytish yo‘li bloklanadi. Eskirgan confirmation uchun yangi preview qaytadi. Tasdiq va mos yo‘l bilan map, jadval va tegishli marshrut birga saqlanadi. Preview o‘zi yozmaydi. Navbatdagi o‘qish yangi restriction va revision oladi. Material bilan himoyalangan qatlam tahriri yopiladi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#editorder).

Yaqin test — [`flexo_lak_routes_every_metal_choice_through_the_existing_flexo` · tests.rs:248](../../../src/core/production_map/automatic/tests.rs#L248).

#### CR-EDITORDER-024

**brigader#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 tayyorlagan ishlab chiqarish orderi mavjud. Flexo Lak yo‘li tahrirlanmoqda. Downstream yoki WIP ta’siri hisoblanadi.

**When** admin#1 Flexo Lak ni o‘chiradi yoki qayta qo‘shadi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Noaniq qaytish yo‘li bloklanadi. Eskirgan confirmation uchun yangi preview qaytadi. Tasdiq va mos yo‘l bilan map, jadval va tegishli marshrut birga saqlanadi. Preview o‘zi yozmaydi. Navbatdagi o‘qish yangi restriction va revision oladi. Material bilan himoyalangan qatlam tahriri yopiladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#editorder).

Yaqin test — [`flexo_lak_routes_every_metal_choice_through_the_existing_flexo` · tests.rs:248](../../../src/core/production_map/automatic/tests.rs#L248).

#### CR-EDITORDER-025

**sales_manager#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** sales_manager#1 tayyorlagan ishlab chiqarish orderi mavjud. Flexo Lak yo‘li tahrirlanmoqda. Downstream yoki WIP ta’siri hisoblanadi.

**When** admin#1 Flexo Lak ni o‘chiradi yoki qayta qo‘shadi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Noaniq qaytish yo‘li bloklanadi. Eskirgan confirmation uchun yangi preview qaytadi. Tasdiq va mos yo‘l bilan map, jadval va tegishli marshrut birga saqlanadi. Preview o‘zi yozmaydi. Navbatdagi o‘qish yangi restriction va revision oladi. Material bilan himoyalangan qatlam tahriri yopiladi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/order-edit` · `PUT /v1/mobile/admin/production-maps/order-edit`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#editorder).

Yaqin test — [`flexo_lak_routes_every_metal_choice_through_the_existing_flexo` · tests.rs:248](../../../src/core/production_map/automatic/tests.rs#L248).


## DOCNUM

### Hujjat raqami va bir vaqtdagi tahrir

**Flutter va state** · [`_editOrderDocumentNumber` · production_orders_state.dart:2576](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L2576) · [`_orderDocumentNumberUri` · mobile_api_opened_order_edit.dart:20](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_opened_order_edit.dart#L20)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/order-document-number` · `PUT /v1/mobile/admin/production-maps/order-document-number`

**Router** · [`production_routes` · production.rs:22](../../../src/http/router/mobile/admin_route_parts/production.rs#L22)

**Ruxsat** · admin.access, production.map.manage yoki production.order.edit. S uchun alohida router allowlist. Musbat yoki nol revision va yaroqli raqam.

**ERP, domen va saqlash** · [`update` · document_number.rs:24](../../../src/db/postgres_mini_order/document_number.rs#L24) · [`update` · document_number.rs:49](../../../src/db/postgres_mini_order/document_number.rs#L49) · [`save_tx` · document_number.rs:67](../../../src/db/postgres_mini_order/document_number.rs#L67) · [`attach_document_numbers_to_map_patch` · live_delta.rs:364](../../../src/http/handlers/admin/production_maps/live_delta.rs#L364) · [`allows` · sales.rs:127](../../../src/http/router/mobile/sales.rs#L127) · [`production_map_order_document_number` · production_maps_order_edit.rs:30](../../../src/http/handlers/admin/production_maps_order_edit.rs#L30) · [`SQL · 0237_order_document_numbers` · 0237_order_document_numbers.sql:1](../../../migrations/postgres/0237_order_document_numbers.sql#L1) · [`SQL · 0239_order_document_number_page_revision` · 0239_order_document_number_page_revision.sql:1](../../../migrations/postgres/0239_order_document_number_page_revision.sql#L1)

**Yaqin testlar** · [`order_document_numbers` · order_pages.rs:62](../../../src/http/admin_route_tests/order_pages.rs#L62) · [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · order, revision, hisob qiymatlari, material yoki event_id.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-DOCNUM-001](../operations/15-qarorlar.md#cr-docnum-001) | D1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DOCNUM-002](../operations/15-qarorlar.md#cr-docnum-002) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DOCNUM-003](../operations/15-qarorlar.md#cr-docnum-003) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DOCNUM-004](../operations/15-qarorlar.md#cr-docnum-004) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DOCNUM-005](../operations/15-qarorlar.md#cr-docnum-005) | G1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DOCNUM-006](../operations/15-qarorlar.md#cr-docnum-006) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DOCNUM-007](../operations/15-qarorlar.md#cr-docnum-007) | D1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DOCNUM-008](../operations/15-qarorlar.md#cr-docnum-008) | D1 → D2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DOCNUM-009](../operations/15-qarorlar.md#cr-docnum-009) | D1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DOCNUM-010](../operations/15-qarorlar.md#cr-docnum-010) | G1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DOCNUM-011](../operations/15-qarorlar.md#cr-docnum-011) | G1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DOCNUM-012](../operations/15-qarorlar.md#cr-docnum-012) | G1 → G2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DOCNUM-013](../operations/15-qarorlar.md#cr-docnum-013) | D1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DOCNUM-014](../operations/15-qarorlar.md#cr-docnum-014) | D1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DOCNUM-015](../operations/15-qarorlar.md#cr-docnum-015) | D1 → S1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DOCNUM-016](../operations/15-qarorlar.md#cr-docnum-016) | G1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DOCNUM-017](../operations/15-qarorlar.md#cr-docnum-017) | G1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DOCNUM-018](../operations/15-qarorlar.md#cr-docnum-018) | G1 → S1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-DOCNUM-001

**admin#1 → admin#1** · P1 · NOT_COVERED · [Q52](../open-questions/README.md#q52)

**Given** admin#1 raqamli orderni ochgan. Dolzarb revision va qonuniy raqam.

**When** admin#1 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil raqamni UI takror saqlamaydi. Yangi revision va o‘zgartiruvchi role/ref saqlanadi. Order page o‘zgarishi sifatida tarqatiladi. A yoki master keyingi o‘qishda yangilangan kartani ko‘radi. Session va material egasi almashmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/order-document-number`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#docnum).

Yaqin test — [`order_document_numbers` · order_pages.rs:62](../../../src/http/admin_route_tests/order_pages.rs#L62) · [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DOCNUM-002

**admin#1 → admin#2** · P1 · NOT_COVERED · [Q52](../open-questions/README.md#q52)

**Given** admin#1 raqamli orderni ochgan. Dolzarb revision va qonuniy raqam.

**When** admin#2 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil raqamni UI takror saqlamaydi. Yangi revision va o‘zgartiruvchi role/ref saqlanadi. Order page o‘zgarishi sifatida tarqatiladi. A yoki master keyingi o‘qishda yangilangan kartani ko‘radi. Session va material egasi almashmaydi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/order-document-number`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#docnum).

Yaqin test — [`order_document_numbers` · order_pages.rs:62](../../../src/http/admin_route_tests/order_pages.rs#L62) · [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DOCNUM-003

**admin#1 → brigader#1** · P1 · NOT_COVERED · [Q52](../open-questions/README.md#q52)

**Given** admin#1 raqamli orderni ochgan. Dolzarb revision va qonuniy raqam.

**When** brigader#1 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil raqamni UI takror saqlamaydi. Yangi revision va o‘zgartiruvchi role/ref saqlanadi. Order page o‘zgarishi sifatida tarqatiladi. A yoki master keyingi o‘qishda yangilangan kartani ko‘radi. Session va material egasi almashmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/order-document-number`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#docnum).

Yaqin test — [`order_document_numbers` · order_pages.rs:62](../../../src/http/admin_route_tests/order_pages.rs#L62) · [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DOCNUM-004

**brigader#1 → admin#1** · P1 · NOT_COVERED · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 raqamli orderni ochgan. Dolzarb revision va qonuniy raqam.

**When** admin#1 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil raqamni UI takror saqlamaydi. Yangi revision va o‘zgartiruvchi role/ref saqlanadi. Order page o‘zgarishi sifatida tarqatiladi. A yoki master keyingi o‘qishda yangilangan kartani ko‘radi. Session va material egasi almashmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/order-document-number`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#docnum).

Yaqin test — [`order_document_numbers` · order_pages.rs:62](../../../src/http/admin_route_tests/order_pages.rs#L62) · [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DOCNUM-005

**brigader#1 → brigader#1** · P1 · NOT_COVERED · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 raqamli orderni ochgan. Dolzarb revision va qonuniy raqam.

**When** brigader#1 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil raqamni UI takror saqlamaydi. Yangi revision va o‘zgartiruvchi role/ref saqlanadi. Order page o‘zgarishi sifatida tarqatiladi. A yoki master keyingi o‘qishda yangilangan kartani ko‘radi. Session va material egasi almashmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/order-document-number`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#docnum).

Yaqin test — [`order_document_numbers` · order_pages.rs:62](../../../src/http/admin_route_tests/order_pages.rs#L62) · [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DOCNUM-006

**brigader#1 → brigader#2** · P1 · NOT_COVERED · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 raqamli orderni ochgan. Dolzarb revision va qonuniy raqam.

**When** brigader#2 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bir xil raqamni UI takror saqlamaydi. Yangi revision va o‘zgartiruvchi role/ref saqlanadi. Order page o‘zgarishi sifatida tarqatiladi. A yoki master keyingi o‘qishda yangilangan kartani ko‘radi. Session va material egasi almashmaydi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/order-document-number`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#docnum).

Yaqin test — [`order_document_numbers` · order_pages.rs:62](../../../src/http/admin_route_tests/order_pages.rs#L62) · [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DOCNUM-007

**admin#1 → admin#1** · P1 · NOT_COVERED

**Given** admin#1 raqamli orderni ochgan. Birinchi xodim saqlagani uchun ikkinchining soni eskirdi.

**When** admin#1 raqamni oldingi revision bilan PUT qiladi.

**Then** OrderEditError::Conflict. Qayta o‘qish shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/order-document-number`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#docnum).

Yaqin test — [`order_document_numbers` · order_pages.rs:62](../../../src/http/admin_route_tests/order_pages.rs#L62) · [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DOCNUM-008

**admin#1 → admin#2** · P1 · NOT_COVERED

**Given** admin#1 raqamli orderni ochgan. Birinchi xodim saqlagani uchun ikkinchining soni eskirdi.

**When** admin#2 raqamni oldingi revision bilan PUT qiladi.

**Then** OrderEditError::Conflict. Qayta o‘qish shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/order-document-number`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#docnum).

Yaqin test — [`order_document_numbers` · order_pages.rs:62](../../../src/http/admin_route_tests/order_pages.rs#L62) · [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DOCNUM-009

**admin#1 → brigader#1** · P1 · NOT_COVERED

**Given** admin#1 raqamli orderni ochgan. Birinchi xodim saqlagani uchun ikkinchining soni eskirdi.

**When** brigader#1 raqamni oldingi revision bilan PUT qiladi.

**Then** OrderEditError::Conflict. Qayta o‘qish shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/order-document-number`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#docnum).

Yaqin test — [`order_document_numbers` · order_pages.rs:62](../../../src/http/admin_route_tests/order_pages.rs#L62) · [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DOCNUM-010

**brigader#1 → admin#1** · P1 · NOT_COVERED

**Given** brigader#1 raqamli orderni ochgan. Birinchi xodim saqlagani uchun ikkinchining soni eskirdi.

**When** admin#1 raqamni oldingi revision bilan PUT qiladi.

**Then** OrderEditError::Conflict. Qayta o‘qish shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/order-document-number`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#docnum).

Yaqin test — [`order_document_numbers` · order_pages.rs:62](../../../src/http/admin_route_tests/order_pages.rs#L62) · [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DOCNUM-011

**brigader#1 → brigader#1** · P1 · NOT_COVERED

**Given** brigader#1 raqamli orderni ochgan. Birinchi xodim saqlagani uchun ikkinchining soni eskirdi.

**When** brigader#1 raqamni oldingi revision bilan PUT qiladi.

**Then** OrderEditError::Conflict. Qayta o‘qish shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/order-document-number`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#docnum).

Yaqin test — [`order_document_numbers` · order_pages.rs:62](../../../src/http/admin_route_tests/order_pages.rs#L62) · [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DOCNUM-012

**brigader#1 → brigader#2** · P1 · NOT_COVERED

**Given** brigader#1 raqamli orderni ochgan. Birinchi xodim saqlagani uchun ikkinchining soni eskirdi.

**When** brigader#2 raqamni oldingi revision bilan PUT qiladi.

**Then** OrderEditError::Conflict. Qayta o‘qish shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/order-document-number`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#docnum).

Yaqin test — [`order_document_numbers` · order_pages.rs:62](../../../src/http/admin_route_tests/order_pages.rs#L62) · [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DOCNUM-013

**admin#1 → aparatchi#1** · P1 · NOT_COVERED · [Q52](../open-questions/README.md#q52)

**Given** admin#1 raqamli orderni ochgan. A/R yoki S dagi standart profil.

**When** aparatchi#1 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Order tahriri va alohida hujjat raqami endpointlari bir xil emas. S ro‘yxatida shu PUT yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/order-document-number`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#docnum).

Yaqin test — [`order_document_numbers` · order_pages.rs:62](../../../src/http/admin_route_tests/order_pages.rs#L62) · [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DOCNUM-014

**admin#1 → rezka_master#1** · P1 · NOT_COVERED · [Q52](../open-questions/README.md#q52)

**Given** admin#1 raqamli orderni ochgan. A/R yoki S dagi standart profil.

**When** rezka_master#1 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Order tahriri va alohida hujjat raqami endpointlari bir xil emas. S ro‘yxatida shu PUT yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/order-document-number`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#docnum).

Yaqin test — [`order_document_numbers` · order_pages.rs:62](../../../src/http/admin_route_tests/order_pages.rs#L62) · [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DOCNUM-015

**admin#1 → sales_manager#1** · P1 · NOT_COVERED · [Q52](../open-questions/README.md#q52)

**Given** admin#1 raqamli orderni ochgan. A/R yoki S dagi standart profil.

**When** sales_manager#1 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Order tahriri va alohida hujjat raqami endpointlari bir xil emas. S ro‘yxatida shu PUT yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/order-document-number`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#docnum).

Yaqin test — [`order_document_numbers` · order_pages.rs:62](../../../src/http/admin_route_tests/order_pages.rs#L62) · [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DOCNUM-016

**brigader#1 → aparatchi#1** · P1 · NOT_COVERED · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 raqamli orderni ochgan. A/R yoki S dagi standart profil.

**When** aparatchi#1 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Order tahriri va alohida hujjat raqami endpointlari bir xil emas. S ro‘yxatida shu PUT yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/order-document-number`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#docnum).

Yaqin test — [`order_document_numbers` · order_pages.rs:62](../../../src/http/admin_route_tests/order_pages.rs#L62) · [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DOCNUM-017

**brigader#1 → rezka_master#1** · P1 · NOT_COVERED · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 raqamli orderni ochgan. A/R yoki S dagi standart profil.

**When** rezka_master#1 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Order tahriri va alohida hujjat raqami endpointlari bir xil emas. S ro‘yxatida shu PUT yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/order-document-number`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#docnum).

Yaqin test — [`order_document_numbers` · order_pages.rs:62](../../../src/http/admin_route_tests/order_pages.rs#L62) · [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DOCNUM-018

**brigader#1 → sales_manager#1** · P1 · NOT_COVERED · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 raqamli orderni ochgan. A/R yoki S dagi standart profil.

**When** sales_manager#1 raqamni oldingi revision bilan PUT qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Order tahriri va alohida hujjat raqami endpointlari bir xil emas. S ro‘yxatida shu PUT yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** S1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/order-document-number`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#docnum).

Yaqin test — [`order_document_numbers` · order_pages.rs:62](../../../src/http/admin_route_tests/order_pages.rs#L62) · [`check_order_edit_route` · order_edit.rs:308](../../../src/http/admin_route_tests/order_edit.rs#L308). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## MIX

### Kirim turini tanlash va qatlam aralashmasi

**Flutter va state** · [`_runIntegratedLaminationAstatka` · layer_remainders.dart:35](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/layer_remainders.dart#L35) · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`layerRollJournal` · mobile_api_layer_roll_journal.dart:116](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_layer_roll_journal.dart#L116)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Router** · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178) · [`material_routes` · material.rs:3](../../../src/http/router/mobile/admin_route_parts/material.rs#L3)

**Ruxsat** · queue-action uchun admin.access, production.map.manage yoki apparatus.queue.manage va amaldagi canonical uskuna doirasi. R faqat faol Cut, training taqiqlangan. Qatlamni tanlashda order rejasidagi material, real scan va tarixiy GSM farqlanadi.

**ERP, domen va saqlash** · [`runtime_mix_weights_each_layer_by_its_own_measured_length` · runtime_mix.rs:132](../../../src/core/formula/runtime_mix.rs#L132) · [`select_planned_layers_from_scans` · scan_plan.rs:17](../../../src/core/formula/scan_plan.rs#L17) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`estimate` · runtime_mix.rs:47](../../../src/core/formula/runtime_mix.rs#L47) · [`estimate` · runtime_mix.rs:75](../../../src/core/formula/runtime_mix.rs#L75) · [`layer_roll_readings` · layer_roll_readings.rs:21](../../../src/http/handlers/admin/production_maps/layer_roll_readings.rs#L21) · [`runtime_estimate_tx` · layer_roll_readings.rs:196](../../../src/db/postgres_production_map/layer_roll_readings.rs#L196) · [`readings_tx` · layer_roll_readings.rs:161](../../../src/db/postgres_production_map/layer_roll_readings.rs#L161) · [`layer_roll_journal` · layer_roll_readings.rs:322](../../../src/db/postgres_production_map/layer_roll_readings.rs#L322) · [`layer_roll_journal` · layer_roll_readings.rs:395](../../../src/db/postgres_production_map/layer_roll_readings.rs#L395) · [`SQL · 0217_layer_roll_readings` · 0217_layer_roll_readings.sql:1](../../../migrations/postgres/0217_layer_roll_readings.sql#L1)

**Yaqin testlar** · [`runtime_mix_uses_catalog_gsm_and_keeps_unobserved_layers_on_their_plan` · runtime_mix.rs:188](../../../src/core/formula/runtime_mix.rs#L188) · [`mixed_scans_preserve_the_layer_plan_and_resolve_other_layers` · formula_tests.rs:431](../../../src/core/formula_tests.rs#L431) · [`scanned_roll_auto_selects_matching_layer_alternative` · formula_tests.rs:233](../../../src/core/formula_tests.rs#L233) · [`runtime_mix_weights_each_layer_by_its_own_measured_length` · runtime_mix.rs:132](../../../src/core/formula/runtime_mix.rs#L132) · [`mixed_roll_journal_postgres` · layer_roll_readings.rs:11](../../../src/http/admin_route_tests/layer_roll_readings.rs#L11) · [`test · mount, switch and close PET12 + ${second.$1}${second.$2}` · layer_roll_journal_test.dart:109](../../../../accord_mobile_v2/test/layer_roll_journal_test.dart#L109)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · order, revision, hisob qiymatlari, material yoki event_id.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-MIX-001](../operations/15-qarorlar.md#cr-mix-001) | P1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-MIX-002](../operations/15-qarorlar.md#cr-mix-002) | T1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-MIX-003](../operations/15-qarorlar.md#cr-mix-003) | A1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-MIX-004](../operations/15-qarorlar.md#cr-mix-004) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-MIX-005](../operations/15-qarorlar.md#cr-mix-005) | D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-MIX-006](../operations/15-qarorlar.md#cr-mix-006) | G1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-MIX-007](../operations/15-qarorlar.md#cr-mix-007) | P1 → A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-MIX-008](../operations/15-qarorlar.md#cr-mix-008) | A1 → P1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-MIX-009](../operations/15-qarorlar.md#cr-mix-009) | T1 → A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-MIX-001

**material_taminotchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** material_taminotchi#1 variantli material bilan ishlab chiqarishga kirim tayyorlagan. Skan qilingan alternativ material va mikron.

**When** aparatchi#1 mos qatlam bo‘yicha rulon skanerlaydi va o‘lchovni saqlaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Muqobil qatlam boshqa bosqichdagi tasdiqlangan retseptni o‘zgartirmasligi kerak. Mos variant aniqlanadi. O‘lchovli kesimlar o‘z uzunligi bo‘yicha vaznlanadi. Kuzatilmagan qatlam reja bo‘yicha. Boshqa operator jurnalda taqqoslaydi. Tarixiy GSM yetishmasa asossiz aralashma hisoblanmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#mix).

Yaqin test — [`scanned_roll_auto_selects_matching_layer_alternative` · formula_tests.rs:233](../../../src/core/formula_tests.rs#L233) · [`mixed_scans_preserve_the_layer_plan_and_resolve_other_layers` · formula_tests.rs:431](../../../src/core/formula_tests.rs#L431).

#### CR-MIX-002

**tayyorlov_masteri#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** tayyorlov_masteri#1 variantli material bilan ishlab chiqarishga kirim tayyorlagan. Skan qilingan alternativ material va mikron.

**When** aparatchi#1 mos qatlam bo‘yicha rulon skanerlaydi va o‘lchovni saqlaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Muqobil qatlam boshqa bosqichdagi tasdiqlangan retseptni o‘zgartirmasligi kerak. Mos variant aniqlanadi. O‘lchovli kesimlar o‘z uzunligi bo‘yicha vaznlanadi. Kuzatilmagan qatlam reja bo‘yicha. Boshqa operator jurnalda taqqoslaydi. Tarixiy GSM yetishmasa asossiz aralashma hisoblanmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#mix).

Yaqin test — [`scanned_roll_auto_selects_matching_layer_alternative` · formula_tests.rs:233](../../../src/core/formula_tests.rs#L233) · [`mixed_scans_preserve_the_layer_plan_and_resolve_other_layers` · formula_tests.rs:431](../../../src/core/formula_tests.rs#L431).

#### CR-MIX-003

**aparatchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 variantli material bilan ishlab chiqarishga kirim tayyorlagan. Skan qilingan alternativ material va mikron.

**When** aparatchi#1 mos qatlam bo‘yicha rulon skanerlaydi va o‘lchovni saqlaydi.

**Then** Muqobil qatlam boshqa bosqichdagi tasdiqlangan retseptni o‘zgartirmasligi kerak. Mos variant aniqlanadi. O‘lchovli kesimlar o‘z uzunligi bo‘yicha vaznlanadi. Kuzatilmagan qatlam reja bo‘yicha. Boshqa operator jurnalda taqqoslaydi. Tarixiy GSM yetishmasa asossiz aralashma hisoblanmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#mix).

Yaqin test — [`scanned_roll_auto_selects_matching_layer_alternative` · formula_tests.rs:233](../../../src/core/formula_tests.rs#L233) · [`mixed_scans_preserve_the_layer_plan_and_resolve_other_layers` · formula_tests.rs:431](../../../src/core/formula_tests.rs#L431).

#### CR-MIX-004

**aparatchi#1 → aparatchi#2** · P1 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** aparatchi#1 variantli material bilan ishlab chiqarishga kirim tayyorlagan. Skan qilingan alternativ material va mikron.

**When** aparatchi#2 mos qatlam bo‘yicha rulon skanerlaydi va o‘lchovni saqlaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Muqobil qatlam boshqa bosqichdagi tasdiqlangan retseptni o‘zgartirmasligi kerak. Mos variant aniqlanadi. O‘lchovli kesimlar o‘z uzunligi bo‘yicha vaznlanadi. Kuzatilmagan qatlam reja bo‘yicha. Boshqa operator jurnalda taqqoslaydi. Tarixiy GSM yetishmasa asossiz aralashma hisoblanmaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#mix).

Yaqin test — [`scanned_roll_auto_selects_matching_layer_alternative` · formula_tests.rs:233](../../../src/core/formula_tests.rs#L233) · [`mixed_scans_preserve_the_layer_plan_and_resolve_other_layers` · formula_tests.rs:431](../../../src/core/formula_tests.rs#L431).

#### CR-MIX-005

**admin#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** admin#1 variantli material bilan ishlab chiqarishga kirim tayyorlagan. Skan qilingan alternativ material va mikron.

**When** aparatchi#1 mos qatlam bo‘yicha rulon skanerlaydi va o‘lchovni saqlaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Muqobil qatlam boshqa bosqichdagi tasdiqlangan retseptni o‘zgartirmasligi kerak. Mos variant aniqlanadi. O‘lchovli kesimlar o‘z uzunligi bo‘yicha vaznlanadi. Kuzatilmagan qatlam reja bo‘yicha. Boshqa operator jurnalda taqqoslaydi. Tarixiy GSM yetishmasa asossiz aralashma hisoblanmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#mix).

Yaqin test — [`scanned_roll_auto_selects_matching_layer_alternative` · formula_tests.rs:233](../../../src/core/formula_tests.rs#L233) · [`mixed_scans_preserve_the_layer_plan_and_resolve_other_layers` · formula_tests.rs:431](../../../src/core/formula_tests.rs#L431).

#### CR-MIX-006

**brigader#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** brigader#1 variantli material bilan ishlab chiqarishga kirim tayyorlagan. Skan qilingan alternativ material va mikron.

**When** aparatchi#1 mos qatlam bo‘yicha rulon skanerlaydi va o‘lchovni saqlaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Muqobil qatlam boshqa bosqichdagi tasdiqlangan retseptni o‘zgartirmasligi kerak. Mos variant aniqlanadi. O‘lchovli kesimlar o‘z uzunligi bo‘yicha vaznlanadi. Kuzatilmagan qatlam reja bo‘yicha. Boshqa operator jurnalda taqqoslaydi. Tarixiy GSM yetishmasa asossiz aralashma hisoblanmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#mix).

Yaqin test — [`scanned_roll_auto_selects_matching_layer_alternative` · formula_tests.rs:233](../../../src/core/formula_tests.rs#L233) · [`mixed_scans_preserve_the_layer_plan_and_resolve_other_layers` · formula_tests.rs:431](../../../src/core/formula_tests.rs#L431).

#### CR-MIX-007

**material_taminotchi#1 → aparatchi#1 → aparatchi#2** · P1 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** material_taminotchi#1 variantli material bilan ishlab chiqarishga kirim tayyorlagan. Material o‘zgardi, eski va yangi o‘lchovlar mustaqil.

**When** aparatchi#2 mos qatlam bo‘yicha rulon skanerlaydi va o‘lchovni saqlaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bitta specification aralashma hisoblanmaydi. Mavjud bo‘lmagan GSM ni nolga almashtirmaslik. Mos variant aniqlanadi. O‘lchovli kesimlar o‘z uzunligi bo‘yicha vaznlanadi. Kuzatilmagan qatlam reja bo‘yicha. Boshqa operator jurnalda taqqoslaydi. Tarixiy GSM yetishmasa asossiz aralashma hisoblanmaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#mix).

Yaqin test — [`runtime_mix_weights_each_layer_by_its_own_measured_length` · runtime_mix.rs:132](../../../src/core/formula/runtime_mix.rs#L132) · [`runtime_mix_uses_catalog_gsm_and_keeps_unobserved_layers_on_their_plan` · runtime_mix.rs:188](../../../src/core/formula/runtime_mix.rs#L188).

#### CR-MIX-008

**aparatchi#1 → material_taminotchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** aparatchi#1 variantli material bilan ishlab chiqarishga kirim tayyorlagan. Material o‘zgardi, eski va yangi o‘lchovlar mustaqil.

**When** aparatchi#1 mos qatlam bo‘yicha rulon skanerlaydi va o‘lchovni saqlaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bitta specification aralashma hisoblanmaydi. Mavjud bo‘lmagan GSM ni nolga almashtirmaslik. Mos variant aniqlanadi. O‘lchovli kesimlar o‘z uzunligi bo‘yicha vaznlanadi. Kuzatilmagan qatlam reja bo‘yicha. Boshqa operator jurnalda taqqoslaydi. Tarixiy GSM yetishmasa asossiz aralashma hisoblanmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#mix).

Yaqin test — [`runtime_mix_weights_each_layer_by_its_own_measured_length` · runtime_mix.rs:132](../../../src/core/formula/runtime_mix.rs#L132) · [`runtime_mix_uses_catalog_gsm_and_keeps_unobserved_layers_on_their_plan` · runtime_mix.rs:188](../../../src/core/formula/runtime_mix.rs#L188).

#### CR-MIX-009

**tayyorlov_masteri#1 → aparatchi#1 → aparatchi#2** · P1 · PARTIALLY_COVERED · [Q52](../open-questions/README.md#q52)

**Given** tayyorlov_masteri#1 variantli material bilan ishlab chiqarishga kirim tayyorlagan. Material o‘zgardi, eski va yangi o‘lchovlar mustaqil.

**When** aparatchi#2 mos qatlam bo‘yicha rulon skanerlaydi va o‘lchovni saqlaydi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Bitta specification aralashma hisoblanmaydi. Mavjud bo‘lmagan GSM ni nolga almashtirmaslik. Mos variant aniqlanadi. O‘lchovli kesimlar o‘z uzunligi bo‘yicha vaznlanadi. Kuzatilmagan qatlam reja bo‘yicha. Boshqa operator jurnalda taqqoslaydi. Tarixiy GSM yetishmasa asossiz aralashma hisoblanmaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/layer-roll-readings` · `POST /v1/mobile/layer-roll-readings`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#mix).

Yaqin test — [`runtime_mix_weights_each_layer_by_its_own_measured_length` · runtime_mix.rs:132](../../../src/core/formula/runtime_mix.rs#L132) · [`runtime_mix_uses_catalog_gsm_and_keeps_unobserved_layers_on_their_plan` · runtime_mix.rs:188](../../../src/core/formula/runtime_mix.rs#L188).


## METRIC

### Yakuniy hisobot, brutto, tara va yo‘qotish

**Flutter va state** · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`wip_weights` · wip_weights.dart:4](../../../../accord_mobile_v2/lib/src/features/shared/logic/wip_weights.dart#L4) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:111](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L111) · [`adminLayerRemainders` · mobile_api_admin_layer_remainders.dart:456](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L456)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/production-maps/output-stats` · `POST /v1/mobile/admin/production-maps/layer-remainders`

**Router** · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178) · [`production_routes` · production.rs:4](../../../src/http/router/mobile/admin_route_parts/production.rs#L4) · [`production_routes` · production.rs:198](../../../src/http/router/mobile/admin_route_parts/production.rs#L198)

**Ruxsat** · queue-action uchun admin.access, production.map.manage yoki apparatus.queue.manage va amaldagi canonical uskuna doirasi. R faqat faol Cut, training taqiqlangan. Hisobot talablari station, action, to‘liq yoki qisman yakun va bobina rejimiga qarab baholanadi.

**ERP, domen va saqlash** · [`product_weights` · weights.rs:40](../../../src/core/production_map/paddon/weights.rs#L40) · [`lock_for_output` · output_assignment.rs:15](../../../src/db/postgres_production_map/paddon/output_assignment.rs#L15) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`reported_waste_kg` · service_progress_metrics.rs:63](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L63) · [`validated_progress_metrics` · service_progress_metrics.rs:90](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L90) · [`validated_progress_metrics` · service_progress_metrics.rs:143](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L143) · [`validate_progress_metrics` · service_progress_metrics.rs:271](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L271) · [`bosma_completion_metrics_are_complete` · service_progress_metrics.rs:346](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L346) · [`includes_bobina_in_output_net` · definition.rs:78](../../../src/core/production_map/catalog/definition.rs#L78) · [`layer_remainder_meter` · layer_remainder.rs:248](../../../src/core/production_map/layer_remainder.rs#L248) · [`SQL · 0001_mini_erp_foundation` · 0001_mini_erp_foundation.sql:339](../../../migrations/postgres/0001_mini_erp_foundation.sql#L339) · [`SQL · output_stats` · output_stats.sql:40](../../../src/db/postgres_production_map/output_stats.sql#L40) · [`SQL · output_stats` · output_stats.sql:93](../../../src/db/postgres_production_map/output_stats.sql#L93)

**Yaqin testlar** · [`bosma_complete_requires_or_persists_completion_metrics` · bosma.rs:55](../../../src/http/admin_route_tests/queue_progress/bosma.rs#L55) · [`bosma_can_complete_with_an_image_only_returned_paint_report` · bosma.rs:549](../../../src/http/admin_route_tests/queue_progress/bosma.rs#L549) · [`laminatsiya_complete_requires_or_persists_completion_metrics` · laminatsiya.rs:538](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L538) · [`laminatsiya_pause_does_not_persist_leftover_or_order_waste_metrics` · laminatsiya.rs:990](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L990) · [`bobina_sale_output_stats_use_gross_as_net_only_for_saved_special_rolls` · tests.rs:126](../../../src/db/postgres_production_map/output_stats/tests.rs#L126) · [`rezka_output_rejects_bobina_above_effective_gross` · service_progress_metrics.rs:451](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L451) · [`test · nullable server totals preserve zero and full precision` · paddon_weight_totals_test.dart:21](../../../../accord_mobile_v2/test/paddon_weight_totals_test.dart#L21) · [`exact_balance_identity_retry_and_reusable_wip_and_raw_stock` · lamination_layer_remainder.rs:56](../../../tests/lamination_layer_remainder.rs#L56)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · order, revision, hisob qiymatlari, material yoki event_id.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-METRIC-001](../operations/15-qarorlar.md#cr-metric-001) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-METRIC-002](../operations/15-qarorlar.md#cr-metric-002) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-METRIC-003](../operations/15-qarorlar.md#cr-metric-003) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-METRIC-004](../operations/15-qarorlar.md#cr-metric-004) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-METRIC-005](../operations/15-qarorlar.md#cr-metric-005) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-METRIC-006](../operations/15-qarorlar.md#cr-metric-006) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-METRIC-007](../operations/15-qarorlar.md#cr-metric-007) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-METRIC-008](../operations/15-qarorlar.md#cr-metric-008) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-METRIC-009](../operations/15-qarorlar.md#cr-metric-009) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-METRIC-010](../operations/15-qarorlar.md#cr-metric-010) | R1 → R1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-METRIC-011](../operations/15-qarorlar.md#cr-metric-011) | A1 → R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-METRIC-012](../operations/15-qarorlar.md#cr-metric-012) | R1 → A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-METRIC-013](../operations/15-qarorlar.md#cr-metric-013) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-METRIC-014](../operations/15-qarorlar.md#cr-metric-014) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-METRIC-015](../operations/15-qarorlar.md#cr-metric-015) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-METRIC-016](../operations/15-qarorlar.md#cr-metric-016) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-METRIC-001

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 o‘lchov so‘raladigan ishni boshlagan. Laminatsiya Complete zarur hisobot maydonlarisiz.

**When** A1 majburiy maydonlar yetishmagan Complete yuboradi.

**Then** HTTP 400. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#metric).

Aniq dalil — [`laminatsiya_complete_requires_or_persists_completion_metrics` · laminatsiya.rs:614](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L614). [Bajarildi · E17](../test-coverage/runs.md).

#### CR-METRIC-002

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 o‘lchov so‘raladigan ishni boshlagan. Laminatsiya to‘liq hisoboti.

**When** aparatchi#1 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Testda 14.75 kg, waste 2.25 va bitta chop chaqiruvi. Hisobga mos qiymatlar output va hodisada saqlanadi. QR uchun brutto, sotiladigan bobina rejimi va netto, statistikada real unitlar solishtiriladi. Keyingi apparat yoki W ayni qaydga tayanadi. Printer javobi yomon bo‘lsa oldin saqlangan batchni qayta ishlab chiqarmaslik.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** hisobot A1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#metric).

Aniq dalil — [`laminatsiya_complete_requires_or_persists_completion_metrics` · laminatsiya.rs:642](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L642). [Bajarildi · E17](../test-coverage/runs.md).

#### CR-METRIC-003

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 o‘lchov so‘raladigan ishni boshlagan. Laminatsiya Pause da Complete ga xos qoldiq va order chiqindisi yuborildi.

**When** aparatchi#1 Pause qiladi.

**Then** Bu maydonlar Pause natijasiga kirmaydi. Pause natijasi saqlanadi. Yakun hisobotini keyin alohida to‘ldirish kerak. Keyingi apparat yoki W ayni qaydga tayanadi. Printer javobi yomon bo‘lsa oldin saqlangan batchni qayta ishlab chiqarmaslik.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** hisobot A1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#metric).

Aniq dalil — [`laminatsiya_pause_does_not_persist_leftover_or_order_waste_metrics` · laminatsiya.rs:990](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L990). [Bajarildi · E17](../test-coverage/runs.md).

#### CR-METRIC-004

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 o‘lchov so‘raladigan ishni boshlagan. Laminatsiya yakunlandi, driver xato qaytardi.

**When** aparatchi#1 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Ishonchli saqlangan output va chop muvaffaqiyati farqlanadi. Hisobga mos qiymatlar output va hodisada saqlanadi. QR uchun brutto, sotiladigan bobina rejimi va netto, statistikada real unitlar solishtiriladi. Keyingi apparat yoki W ayni qaydga tayanadi. Printer javobi yomon bo‘lsa oldin saqlangan batchni qayta ishlab chiqarmaslik.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** hisobot A1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#metric).

Aniq dalil — [`laminatsiya_complete_keeps_state_successful_when_progress_print_fails` · laminatsiya.rs:889](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L889). [Bajarildi · E17](../test-coverage/runs.md).

#### CR-METRIC-005

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 o‘lchov so‘raladigan ishni boshlagan. Bosma, qaytarilgan bo‘yoq hisoboti faqat yaroqli rasm bilan.

**When** aparatchi#1 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Hisobot uchun ushbu variant qabul qilinadi. Hisobga mos qiymatlar output va hodisada saqlanadi. QR uchun brutto, sotiladigan bobina rejimi va netto, statistikada real unitlar solishtiriladi. Keyingi apparat yoki W ayni qaydga tayanadi. Printer javobi yomon bo‘lsa oldin saqlangan batchni qayta ishlab chiqarmaslik.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** hisobot A1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#metric).

Aniq dalil — [`bosma_can_complete_with_an_image_only_returned_paint_report` · bosma.rs:549](../../../src/http/admin_route_tests/queue_progress/bosma.rs#L549). [Bajarildi · E17](../test-coverage/runs.md).

#### CR-METRIC-006

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q10](../open-questions/README.md#q10)

**Given** aparatchi#1 o‘lchov so‘raladigan ishni boshlagan. Ishchi almashtirildi, o‘lchov yozayotgan shaxs boshqa. R faqat Cut.

**When** aparatchi#2 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Amaldagi ijrochi, real chiqargan shaxs, o‘lchov va waste kimga yozilishini tekshirish. Hisobga mos qiymatlar output va hodisada saqlanadi. QR uchun brutto, sotiladigan bobina rejimi va netto, statistikada real unitlar solishtiriladi. Keyingi apparat yoki W ayni qaydga tayanadi. Printer javobi yomon bo‘lsa oldin saqlangan batchni qayta ishlab chiqarmaslik.

**Amal ijrochisi** A2 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A2, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q10. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#metric).

Yaqin test — [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:477](../../../src/http/admin_route_tests/rezka_master.rs#L477). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-METRIC-007

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q10](../open-questions/README.md#q10)

**Given** aparatchi#1 o‘lchov so‘raladigan ishni boshlagan. Ishchi almashtirildi, o‘lchov yozayotgan shaxs boshqa. R faqat Cut.

**When** rezka_master#1 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Amaldagi ijrochi, real chiqargan shaxs, o‘lchov va waste kimga yozilishini tekshirish. Hisobga mos qiymatlar output va hodisada saqlanadi. QR uchun brutto, sotiladigan bobina rejimi va netto, statistikada real unitlar solishtiriladi. Keyingi apparat yoki W ayni qaydga tayanadi. Printer javobi yomon bo‘lsa oldin saqlangan batchni qayta ishlab chiqarmaslik.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot R1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q10. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#metric).

Yaqin test — [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:477](../../../src/http/admin_route_tests/rezka_master.rs#L477). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-METRIC-008

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q10](../open-questions/README.md#q10)

**Given** rezka_master#1 o‘lchov so‘raladigan ishni boshlagan. Ishchi almashtirildi, o‘lchov yozayotgan shaxs boshqa. R faqat Cut.

**When** aparatchi#1 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Amaldagi ijrochi, real chiqargan shaxs, o‘lchov va waste kimga yozilishini tekshirish. Hisobga mos qiymatlar output va hodisada saqlanadi. QR uchun brutto, sotiladigan bobina rejimi va netto, statistikada real unitlar solishtiriladi. Keyingi apparat yoki W ayni qaydga tayanadi. Printer javobi yomon bo‘lsa oldin saqlangan batchni qayta ishlab chiqarmaslik.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** shart bajarilsa hisobot A1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q10. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#metric).

Yaqin test — [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:477](../../../src/http/admin_route_tests/rezka_master.rs#L477). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-METRIC-009

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [Q10](../open-questions/README.md#q10)

**Given** rezka_master#1 o‘lchov so‘raladigan ishni boshlagan. Ishchi almashtirildi, o‘lchov yozayotgan shaxs boshqa. R faqat Cut.

**When** rezka_master#2 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Amaldagi ijrochi, real chiqargan shaxs, o‘lchov va waste kimga yozilishini tekshirish. Hisobga mos qiymatlar output va hodisada saqlanadi. QR uchun brutto, sotiladigan bobina rejimi va netto, statistikada real unitlar solishtiriladi. Keyingi apparat yoki W ayni qaydga tayanadi. Printer javobi yomon bo‘lsa oldin saqlangan batchni qayta ishlab chiqarmaslik.

**Amal ijrochisi** R2 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** shart bajarilsa hisobot R2, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q10. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#metric).

Yaqin test — [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:477](../../../src/http/admin_route_tests/rezka_master.rs#L477). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-METRIC-010

**rezka_master#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 o‘lchov so‘raladigan ishni boshlagan. Rezka, frame va bobina rejimi almashgan.

**When** rezka_master#1 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Har bir batch o‘z paytidagi flag bilan. Jami brutto faqat bir xil batch_id ni bir marta sanaydi. Hisobga mos qiymatlar output va hodisada saqlanadi. QR uchun brutto, sotiladigan bobina rejimi va netto, statistikada real unitlar solishtiriladi. Keyingi apparat yoki W ayni qaydga tayanadi. Printer javobi yomon bo‘lsa oldin saqlangan batchni qayta ishlab chiqarmaslik.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** shart bajarilsa hisobot R1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#metric).

Yaqin test — [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:477](../../../src/http/admin_route_tests/rezka_master.rs#L477) · [`sold_bobina_counts_in_net_even_when_its_weight_is_unknown` · weights.rs:167](../../../src/core/production_map/paddon/weights.rs#L167).

#### CR-METRIC-011

**aparatchi#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q52](../open-questions/README.md#q52)

**Given** aparatchi#1 o‘lchov so‘raladigan ishni boshlagan. Rezka, frame va bobina rejimi almashgan.

**When** aparatchi#1 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Har bir batch o‘z paytidagi flag bilan. Jami brutto faqat bir xil batch_id ni bir marta sanaydi. Hisobga mos qiymatlar output va hodisada saqlanadi. QR uchun brutto, sotiladigan bobina rejimi va netto, statistikada real unitlar solishtiriladi. Keyingi apparat yoki W ayni qaydga tayanadi. Printer javobi yomon bo‘lsa oldin saqlangan batchni qayta ishlab chiqarmaslik.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** shart bajarilsa hisobot A1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#metric).

Yaqin test — [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:477](../../../src/http/admin_route_tests/rezka_master.rs#L477) · [`sold_bobina_counts_in_net_even_when_its_weight_is_unknown` · weights.rs:167](../../../src/core/production_map/paddon/weights.rs#L167). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-METRIC-012

**rezka_master#1 → aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q52](../open-questions/README.md#q52)

**Given** rezka_master#1 o‘lchov so‘raladigan ishni boshlagan. Rezka, frame va bobina rejimi almashgan.

**When** rezka_master#1 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Har bir batch o‘z paytidagi flag bilan. Jami brutto faqat bir xil batch_id ni bir marta sanaydi. Hisobga mos qiymatlar output va hodisada saqlanadi. QR uchun brutto, sotiladigan bobina rejimi va netto, statistikada real unitlar solishtiriladi. Keyingi apparat yoki W ayni qaydga tayanadi. Printer javobi yomon bo‘lsa oldin saqlangan batchni qayta ishlab chiqarmaslik.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** shart bajarilsa hisobot R1, oldingi muallif saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#metric).

Yaqin test — [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:477](../../../src/http/admin_route_tests/rezka_master.rs#L477) · [`sold_bobina_counts_in_net_even_when_its_weight_is_unknown` · weights.rs:167](../../../src/core/production_map/paddon/weights.rs#L167). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-METRIC-013

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 o‘lchov so‘raladigan ishni boshlagan. Bobina o‘lchangan brutto dan katta. O‘lchovlar haqiqiy saqlash aniqligida solishtirilgan.

**When** aparatchi#1 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Yaroqsiz og‘irlik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#metric).

Yaqin test — [`bobina_validation_uses_stored_precision_and_preserves_unknowns` · weights.rs:126](../../../src/core/production_map/paddon/weights.rs#L126).

#### CR-METRIC-014

**aparatchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 o‘lchov so‘raladigan ishni boshlagan. Bobina o‘lchangan brutto dan katta. O‘lchovlar haqiqiy saqlash aniqligida solishtirilgan.

**When** rezka_master#1 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Yaroqsiz og‘irlik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi ish yoki hisobot A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#metric).

Yaqin test — [`bobina_validation_uses_stored_precision_and_preserves_unknowns` · weights.rs:126](../../../src/core/production_map/paddon/weights.rs#L126).

#### CR-METRIC-015

**rezka_master#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 o‘lchov so‘raladigan ishni boshlagan. Bobina o‘lchangan brutto dan katta. O‘lchovlar haqiqiy saqlash aniqligida solishtirilgan.

**When** aparatchi#1 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Yaroqsiz og‘irlik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#metric).

Yaqin test — [`bobina_validation_uses_stored_precision_and_preserves_unknowns` · weights.rs:126](../../../src/core/production_map/paddon/weights.rs#L126).

#### CR-METRIC-016

**rezka_master#1 → rezka_master#2** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 o‘lchov so‘raladigan ishni boshlagan. Bobina o‘lchangan brutto dan katta. O‘lchovlar haqiqiy saqlash aniqligida solishtirilgan.

**When** rezka_master#2 metraj, kg, bobina, chiqindi va kerakli qoldiq bilan Complete qiladi.

**Then** Yaroqsiz og‘irlik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** oldingi ish yoki hisobot R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#metric).

Yaqin test — [`bobina_validation_uses_stored_precision_and_preserves_unknowns` · weights.rs:126](../../../src/core/production_map/paddon/weights.rs#L126).


## EVENT

### Bir xil queue hodisasi va kechikkan javob

**Flutter va state** · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:154](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L154) · [`_resumeWorkerLive` · live_state.dart:164](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/sync/live_state.dart#L164) · [`adminMoveProductionMapSequence` · mobile_api_admin_sequence_move.dart:85](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_sequence_move.dart#L85) · [`workerProductionOrderDetail` · mobile_api_worker_order_list.dart:348](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_worker_order_list.dart#L348)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/production-maps/sequence`

**Router** · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178) · [`production_routes` · production.rs:138](../../../src/http/router/mobile/admin_route_parts/production.rs#L138)

**Ruxsat** · queue-action uchun admin.access, production.map.manage yoki apparatus.queue.manage va amaldagi canonical uskuna doirasi. R faqat faol Cut, training taqiqlangan. PG da event_id bo‘yicha serializatsiya va saqlangan hodisa identifikatori. Mobil retry yangi so‘rov bo‘lishi mumkin.

**ERP, domen va saqlash** · [`queue_event_identity_matches` · normalized_assigned_apparatus.rs:31](../../../src/db/postgres_production_map/queue/helpers_parts/normalized_assigned_apparatus.rs#L31) · [`queue_action_event_replay_tx` · helpers.rs:13](../../../src/db/postgres_production_map/queue/helpers.rs#L13) · [`queue_action_event_replay_tx` · helpers.rs:90](../../../src/db/postgres_production_map/queue/helpers.rs#L90) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`commit_prepared_queue_action_with_raw_material_stock` · completion_progress_build_snapshot.rs:188](../../../src/core/production_map/queue/execution_parts/completion_progress_build_snapshot.rs#L188) · [`notify_committed_event_once` · resolve_canonical_apparatus.rs:231](../../../src/core/production_map/service_parts/resolve_canonical_apparatus.rs#L231) · [`validate_queue_action_event_transition_tx` · helpers.rs:100](../../../src/db/postgres_production_map/queue/helpers.rs#L100) · [`insert_queue_action_event_tx` · helpers.rs:398](../../../src/db/postgres_production_map/queue/helpers.rs#L398) · [`SQL · 0001_mini_erp_foundation` · 0001_mini_erp_foundation.sql:286](../../../migrations/postgres/0001_mini_erp_foundation.sql#L286) · [`SQL · 0156_production_live_invalidation` · 0156_production_live_invalidation.sql:1](../../../migrations/postgres/0156_production_live_invalidation.sql#L1)

**Yaqin testlar** · [`queue_action_ack_cursor_covers_committed_state_and_rejected_replay_does_not_write` · order_scan_bootstrap.rs:1382](../../../tests/order_scan_bootstrap.rs#L1382) · [`committed_start_invalidates_even_when_response_status_read_fails` · queue_commit_invalidation.rs:271](../../../tests/queue_commit_invalidation.rs#L271) · [`successful_start_invalidates_once` · queue_commit_invalidation.rs:254](../../../tests/queue_commit_invalidation.rs#L254) · [`committed_start_invalidates_before_response_read_can_be_cancelled` · queue_commit_invalidation.rs:299](../../../tests/queue_commit_invalidation.rs#L299) · [`rejected_actions_do_not_invalidate_or_persist` · queue_commit_invalidation.rs:333](../../../tests/queue_commit_invalidation.rs#L333)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [Ishchi navbati, qidiruv, oldingi smena va sahifa](../operations/16-jonli-navbat.md#window)

**Obyektlar** · order, revision, hisob qiymatlari, material yoki event_id.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-EVENT-001](../operations/15-qarorlar.md#cr-event-001) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EVENT-002](../operations/15-qarorlar.md#cr-event-002) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EVENT-003](../operations/15-qarorlar.md#cr-event-003) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EVENT-004](../operations/15-qarorlar.md#cr-event-004) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EVENT-005](../operations/15-qarorlar.md#cr-event-005) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EVENT-006](../operations/15-qarorlar.md#cr-event-006) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EVENT-007](../operations/15-qarorlar.md#cr-event-007) | A1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-EVENT-008](../operations/15-qarorlar.md#cr-event-008) | R1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-EVENT-009](../operations/15-qarorlar.md#cr-event-009) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-EVENT-010](../operations/15-qarorlar.md#cr-event-010) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-EVENT-011](../operations/15-qarorlar.md#cr-event-011) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EVENT-012](../operations/15-qarorlar.md#cr-event-012) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EVENT-013](../operations/15-qarorlar.md#cr-event-013) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-EVENT-014](../operations/15-qarorlar.md#cr-event-014) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-EVENT-001

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ning Start hodisasi saqlangan, javob yo‘qolgan. O‘sha event_id, actor, tayinlangan uskuna, display name, stage yoki payload maydonlaridan kamida bittasi boshqacha.

**When** aparatchi#1 o‘sha event_id bilan saqlashni qaytaradi.

**Then** Saqlangan identifikator mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#event).

Yaqin test — [`queue_action_ack_cursor_covers_committed_state_and_rejected_replay_does_not_write` · order_scan_bootstrap.rs:1382](../../../tests/order_scan_bootstrap.rs#L1382).

#### CR-EVENT-002

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ning Start hodisasi saqlangan, javob yo‘qolgan. O‘sha event_id, actor, tayinlangan uskuna, display name, stage yoki payload maydonlaridan kamida bittasi boshqacha.

**When** aparatchi#2 o‘sha event_id bilan saqlashni qaytaradi.

**Then** Saqlangan identifikator mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#event).

Yaqin test — [`queue_action_ack_cursor_covers_committed_state_and_rejected_replay_does_not_write` · order_scan_bootstrap.rs:1382](../../../tests/order_scan_bootstrap.rs#L1382).

#### CR-EVENT-003

**aparatchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ning Start hodisasi saqlangan, javob yo‘qolgan. O‘sha event_id, actor, tayinlangan uskuna, display name, stage yoki payload maydonlaridan kamida bittasi boshqacha.

**When** rezka_master#1 o‘sha event_id bilan saqlashni qaytaradi.

**Then** Saqlangan identifikator mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#event).

Yaqin test — [`queue_action_ack_cursor_covers_committed_state_and_rejected_replay_does_not_write` · order_scan_bootstrap.rs:1382](../../../tests/order_scan_bootstrap.rs#L1382).

#### CR-EVENT-004

**rezka_master#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ning Start hodisasi saqlangan, javob yo‘qolgan. O‘sha event_id, actor, tayinlangan uskuna, display name, stage yoki payload maydonlaridan kamida bittasi boshqacha.

**When** aparatchi#1 o‘sha event_id bilan saqlashni qaytaradi.

**Then** Saqlangan identifikator mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#event).

Yaqin test — [`queue_action_ack_cursor_covers_committed_state_and_rejected_replay_does_not_write` · order_scan_bootstrap.rs:1382](../../../tests/order_scan_bootstrap.rs#L1382).

#### CR-EVENT-005

**rezka_master#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ning Start hodisasi saqlangan, javob yo‘qolgan. O‘sha event_id, actor, tayinlangan uskuna, display name, stage yoki payload maydonlaridan kamida bittasi boshqacha.

**When** rezka_master#1 o‘sha event_id bilan saqlashni qaytaradi.

**Then** Saqlangan identifikator mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#event).

Yaqin test — [`queue_action_ack_cursor_covers_committed_state_and_rejected_replay_does_not_write` · order_scan_bootstrap.rs:1382](../../../tests/order_scan_bootstrap.rs#L1382).

#### CR-EVENT-006

**rezka_master#1 → rezka_master#2** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ning Start hodisasi saqlangan, javob yo‘qolgan. O‘sha event_id, actor, tayinlangan uskuna, display name, stage yoki payload maydonlaridan kamida bittasi boshqacha.

**When** rezka_master#2 o‘sha event_id bilan saqlashni qaytaradi.

**Then** Saqlangan identifikator mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#event).

Yaqin test — [`queue_action_ack_cursor_covers_committed_state_and_rejected_replay_does_not_write` · order_scan_bootstrap.rs:1382](../../../tests/order_scan_bootstrap.rs#L1382).

#### CR-EVENT-007

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED · [Q52](../open-questions/README.md#q52)

**Given** aparatchi#1 ning Start hodisasi saqlangan, javob yo‘qolgan. Bir xil event_id, butun saqlash identik, PG ichki chaqirig‘i.

**When** aparatchi#1 o‘sha event_id bilan saqlashni qaytaradi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Qayta yozish sodir bo‘lmaydi. Aynan bir saqlash bo‘lsa replay. Qo‘shimcha reservation, log va output yo‘q. Oddiy ikkinchi HTTP Start alohida rad bo‘lishi mumkin. Rev va state qayta olinadi. Birinchi commitdan keyingi response xatosi yangi yozishga asos emas.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#event).

Yaqin test — [`queue_action_ack_cursor_covers_committed_state_and_rejected_replay_does_not_write` · order_scan_bootstrap.rs:1382](../../../tests/order_scan_bootstrap.rs#L1382). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-EVENT-008

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [Q52](../open-questions/README.md#q52)

**Given** rezka_master#1 ning Start hodisasi saqlangan, javob yo‘qolgan. Bir xil event_id, butun saqlash identik, PG ichki chaqirig‘i.

**When** rezka_master#1 o‘sha event_id bilan saqlashni qaytaradi.

**Then** Biznes qarori ochiq (Q52). Tekshiriladigan kod natijasi — Qayta yozish sodir bo‘lmaydi. Aynan bir saqlash bo‘lsa replay. Qo‘shimcha reservation, log va output yo‘q. Oddiy ikkinchi HTTP Start alohida rad bo‘lishi mumkin. Rev va state qayta olinadi. Birinchi commitdan keyingi response xatosi yangi yozishga asos emas.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Ochiq qaror Q52. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#event).

Yaqin test — [`queue_action_ack_cursor_covers_committed_state_and_rejected_replay_does_not_write` · order_scan_bootstrap.rs:1382](../../../tests/order_scan_bootstrap.rs#L1382). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-EVENT-009

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ning Start hodisasi saqlangan, javob yo‘qolgan. Oddiy HTTP ikkinchi POST, birinchi Start commit bo‘lgan.

**When** aparatchi#1 ikkinchi HTTP Start yuboradi.

**Then** Status success emas, queue va rev o‘zgarishsiz. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#event).

Aniq dalil — [`queue_action_ack_cursor_covers_committed_state_and_rejected_replay_does_not_write` · order_scan_bootstrap.rs:1382](../../../tests/order_scan_bootstrap.rs#L1382). [Bajarildi · E02](../test-coverage/runs.md).

#### CR-EVENT-010

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ning Start hodisasi saqlangan, javob yo‘qolgan. Start saqlandi, keyingi status o‘qish xato yoki task bekor qilindi.

**When** aparatchi#1 yangi snapshot oladi.

**Then** Javob yo‘q bo‘lsa ham commit qilingan queue ko‘rinadi. Bitta start, invalidation va in_progress saqlangan. Qayta Start bloklanadi. Rev va state qayta olinadi. Birinchi commitdan keyingi response xatosi yangi yozishga asos emas.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#event).

Aniq dalil — [`committed_start_invalidates_even_when_response_status_read_fails` · queue_commit_invalidation.rs:271](../../../tests/queue_commit_invalidation.rs#L271) · [`committed_start_invalidates_before_response_read_can_be_cancelled` · queue_commit_invalidation.rs:299](../../../tests/queue_commit_invalidation.rs#L299). [Bajarildi · E16](../test-coverage/runs.md).

#### CR-EVENT-011

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ning Start hodisasi saqlangan, javob yo‘qolgan. Oldingi commit dan keyin yangi ijrochi eski ekrandan Start qilmoqda.

**When** aparatchi#2 HTTP orqali Start yuboradi.

**Then** Eskirgan ekran bandlikni bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#event).

Yaqin test — [`rejected_actions_do_not_invalidate_or_persist` · queue_commit_invalidation.rs:333](../../../tests/queue_commit_invalidation.rs#L333).

#### CR-EVENT-012

**aparatchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ning Start hodisasi saqlangan, javob yo‘qolgan. Oldingi commit dan keyin yangi ijrochi eski ekrandan Start qilmoqda.

**When** rezka_master#1 HTTP orqali Start yuboradi.

**Then** Eskirgan ekran bandlikni bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#event).

Yaqin test — [`rejected_actions_do_not_invalidate_or_persist` · queue_commit_invalidation.rs:333](../../../tests/queue_commit_invalidation.rs#L333).

#### CR-EVENT-013

**rezka_master#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ning Start hodisasi saqlangan, javob yo‘qolgan. Oldingi commit dan keyin yangi ijrochi eski ekrandan Start qilmoqda.

**When** aparatchi#1 HTTP orqali Start yuboradi.

**Then** Eskirgan ekran bandlikni bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#event).

Yaqin test — [`rejected_actions_do_not_invalidate_or_persist` · queue_commit_invalidation.rs:333](../../../tests/queue_commit_invalidation.rs#L333).

#### CR-EVENT-014

**rezka_master#1 → rezka_master#2** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ning Start hodisasi saqlangan, javob yo‘qolgan. Oldingi commit dan keyin yangi ijrochi eski ekrandan Start qilmoqda.

**When** rezka_master#2 HTTP orqali Start yuboradi.

**Then** Eskirgan ekran bandlikni bekor qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `GET /v1/mobile/admin/production-maps/sequence`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#event).

Yaqin test — [`rejected_actions_do_not_invalidate_or_persist` · queue_commit_invalidation.rs:333](../../../tests/queue_commit_invalidation.rs#L333).
