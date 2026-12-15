# Miqdor va hisob · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-calc) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/calc.md) · [Kirish va SQL](../trace/calc.md) · [Sinovlar](../coverage/calc.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-CALC-001

[BR-CALC-001](../rules/calc.md#br-calc-001) Rulon netto va qoldiq · **VERIFIED** · qisman · istisno qisman

- [`src/db/postgres_production_map/output_stats/tests.rs:126`](../../../src/db/postgres_production_map/output_stats/tests.rs#L126) `bobina_sale_output_stats_use_gross_as_net_only_for_saved_special_rolls` — ishga tushirilmadi, ignore
- [`src/core/production_map/progress_session/service_progress_metrics.rs:451`](../../../src/core/production_map/progress_session/service_progress_metrics.rs#L451) `rezka_output_rejects_bobina_above_effective_gross` — o‘tdi [E04](../test-runs.md#e04)
- [`test/paddon_weight_totals_test.dart:21`](../../../../accord_mobile_v2/test/paddon_weight_totals_test.dart#L21) `nullable server totals preserve zero and full precision` — o‘tdi [V02](../test-runs.md#v02)
- [`tests/lamination_layer_remainder.rs:56`](../../../tests/lamination_layer_remainder.rs#L56) `exact_balance_identity_retry_and_reusable_wip_and_raw_stock` — ishga tushirilmadi, ignore
- [`src/core/production_map/paddon/weights.rs:115`](../../../src/core/production_map/paddon/weights.rs#L115) `bobina_validation_uses_stored_precision_and_preserves_unknowns` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/paddon/weights.rs:108`](../../../src/core/production_map/paddon/weights.rs#L108) `explicit_measured_gross_is_distinct_from_finished_goods` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/paddon/weights.rs:264`](../../../src/core/production_map/paddon/weights.rs#L264) `gross_zero_and_sub_micro_measurements_are_unknown` — o‘tdi [E04](../test-runs.md#e04)
- **Tayanch** [`src/core/production_map/paddon/weights.rs:215`](../../../src/core/production_map/paddon/weights.rs#L215) `invalid_weights_and_core_larger_than_gross_are_unknown` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/paddon/weights.rs:276`](../../../src/core/production_map/paddon/weights.rs#L276) `removed_correction_is_unknown_and_zero_core_is_known` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/paddon/weights.rs:200`](../../../src/core/production_map/paddon/weights.rs#L200) `six_decimal_sum_has_no_binary_noise` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs:175`](../../../src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs#L175) `bobina_sale_does_not_change_intermediate_rezka` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs:146`](../../../src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs#L146) `bobina_sale_final_roll_survives_reprint_and_order_setting_change` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Manfiy brutto ikkala natijani noma’lum qiladi. Bobina brutto qiymatidan katta bo‘lsa brutto saqlanadi, netto aniqlanmaydi. [`tekshiruv`:218](../../../src/core/production_map/paddon/weights.rs#L218) · [`tekshiruv`:220](../../../src/core/production_map/paddon/weights.rs#L220)

**Given** gross 10, tara 10, null va 11 variantlari

**When** SQL va V2 bir xil batchni ko‘rsatadi

**Then** oddiy net 0, null va null, maxsus flagda 10

## BR-CALC-002

[BR-CALC-002](../rules/calc.md#br-calc-002) Buyurtma metrajini hisoblash · **VERIFIED** · qisman · chegara qisman

- **Tayanch** [`src/core/formula_tests.rs:8`](../../../src/core/formula_tests.rs#L8) `calculates_formula_with_waste_and_rounding` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/formula_tests.rs:93`](../../../src/core/formula_tests.rs#L93) `calculates_rubber_size_from_width` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/formula_tests.rs:112`](../../../src/core/formula_tests.rs#L112) `calculates_min_mold_size_at_least_50mm_above_rubber_size` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/formula_tests.rs:340`](../../../src/core/formula_tests.rs#L340) `calculates_user_example_with_physical_gsm_and_yield_waste` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/formula_tests.rs:363`](../../../src/core/formula_tests.rs#L363) `rejects_waste_percent_that_cannot_be_a_yield` — o‘tdi [E03](../test-runs.md#e03)

**Tayanch natijasi** Sinov retseptida jami 46.9 GSM, chiqindi uzunligi taxminan 635.2124 va yaxlitlangan metraj 13000. [`tekshiruv`:20](../../../src/core/formula_tests.rs#L20) · [`tekshiruv`:23](../../../src/core/formula_tests.rs#L23) · [`tekshiruv`:25](../../../src/core/formula_tests.rs#L25)

**Given** net 950 m va 5 foiz, keyin 950.001 m

**When** production_lengths

**Then** birinchi 1000 m, ikkinchi 1500 m yuqoriga yaxlitlanadi

## BR-CALC-003

[BR-CALC-003](../rules/calc.md#br-calc-003) Qatlam variantini tanlash · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/core/formula_tests.rs:233`](../../../src/core/formula_tests.rs#L233) `scanned_roll_auto_selects_matching_layer_alternative` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/formula_tests.rs:431`](../../../src/core/formula_tests.rs#L431) `mixed_scans_preserve_the_layer_plan_and_resolve_other_layers` — o‘tdi [E03](../test-runs.md#e03)
- [`src/core/formula/runtime_mix.rs:132`](../../../src/core/formula/runtime_mix.rs#L132) `runtime_mix_weights_each_layer_by_its_own_measured_length` — o‘tdi [E24](../test-runs.md#e24)
- [`src/core/formula/runtime_mix.rs:188`](../../../src/core/formula/runtime_mix.rs#L188) `runtime_mix_uses_catalog_gsm_and_keeps_unobserved_layers_on_their_plan` — o‘tdi [E24](../test-runs.md#e24)

**Tayanch natijasi** Birinchi qatlam uchun skan qilingan rulonga mos variant rejalashtirilgan qiymatga o‘tadi. [`tekshiruv`:261](../../../src/core/formula_tests.rs#L261)

**Given** birinchi qatlamda ikki xil spetsifikatsiya, ikkinchisida skan yo‘q, reja va primary dan musbat GSM olinmaydi

**When** amaldagi aralashma bo‘yicha hisob so‘raladi

**Then** taxmin chiqmaydi, aralash skanlar avvalgi rejani bitta majburiy variant bilan almashtirmaydi

## BR-CALC-004

[BR-CALC-004](../rules/calc.md#br-calc-004) V2 andozani topish · **VERIFIED** · qisman

- **Tayanch** [`test/production_order_calculation_test.dart:33`](../../../../accord_mobile_v2/test/production_order_calculation_test.dart#L33) `an explicit link wins over suffix, code and product matching` — o‘tdi [V01](../test-runs.md#v01)
- [`test/production_order_calculation_test.dart:42`](../../../../accord_mobile_v2/test/production_order_calculation_test.dart#L42) `product matching respects the half millimeter width tolerance` — o‘tdi [V01](../test-runs.md#v01)
- [`test/production_order_calculation_test.dart:48`](../../../../accord_mobile_v2/test/production_order_calculation_test.dart#L48) `stored weight and length take precedence over template values` — o‘tdi [V01](../test-runs.md#v01)
- [`test/production_order_calculation_test.dart:64`](../../../../accord_mobile_v2/test/production_order_calculation_test.dart#L64) `a map with no usable dimensions creates no remote request` — o‘tdi [V01](../test-runs.md#v01)

**Tayanch natijasi** Aniq bog‘lanish ustun. U bo‘lmasa raqam bo‘yicha topilgan andoza mahsulot bo‘yicha moslikdan oldin olinadi. [`tekshiruv`:37](../../../../accord_mobile_v2/test/production_order_calculation_test.dart#L37) · [`tekshiruv`:39](../../../../accord_mobile_v2/test/production_order_calculation_test.dart#L39)

**Given** bir mahsulotning bir xil enli ikkita andozasida sourceMapId yo‘q

**When** ro‘yxat tartibi almashadi

**Then** qaysi fallback tanlanishi ikkala tartibda qayd etiladi

## BR-CALC-005

[BR-CALC-005](../rules/calc.md#br-calc-005) Yakun metrikalarini tekshirish · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/http/admin_route_tests/queue_progress/bosma.rs:55`](../../../src/http/admin_route_tests/queue_progress/bosma.rs#L55) `bosma_complete_requires_or_persists_completion_metrics` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/bosma.rs:549`](../../../src/http/admin_route_tests/queue_progress/bosma.rs#L549) `bosma_can_complete_with_an_image_only_returned_paint_report` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/laminatsiya.rs:538`](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L538) `laminatsiya_complete_requires_or_persists_completion_metrics` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/laminatsiya.rs:990`](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L990) `laminatsiya_pause_does_not_persist_leftover_or_order_waste_metrics` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Bosma batchiga 125.5 miqdor, 1.25 qaytgan bo‘yoq va 2.5 chiqindi yoziladi. [`tekshiruv`:200](../../../src/http/admin_route_tests/queue_progress/bosma.rs#L200) · [`tekshiruv`:202](../../../src/http/admin_route_tests/queue_progress/bosma.rs#L202) · [`tekshiruv`:203](../../../src/http/admin_route_tests/queue_progress/bosma.rs#L203)

**Given** total 0 va kategoriyalar 2,3,null

**When** reported_waste_kg va oddiy validator chaqiriladi

**Then** hisob 5, oddiy positive validator 0 ni o‘tkazmaydi

## BR-CALC-006

[BR-CALC-006](../rules/calc.md#br-calc-006) Hisob materiali va variantini saqlash · **VERIFIED** · qisman

- **Tayanch** [`src/core/calculate_materials_parts/part_02.rs:91`](../../../src/core/calculate_materials_parts/part_02.rs#L91) `normalizes_density_and_sorts_material_variants` — o‘tdi [E17](../test-runs.md#e17)
- [`src/core/calculate_materials_parts/part_02.rs:119`](../../../src/core/calculate_materials_parts/part_02.rs#L119) `allows_density_only_material_without_micron_variants` — o‘tdi [E17](../test-runs.md#e17)
- [`test/admin_calculate_materials_screen_test.dart:41`](../../../../accord_mobile_v2/test/admin_calculate_materials_screen_test.dart#L41) `shows and edits material density and microns` — o‘tdi [V06](../test-runs.md#v06)
- [`src/http/calculate_route_tests.rs:70`](../../../src/http/calculate_route_tests.rs#L70) `calculate_material_upsert_creates_catalog_item_in_rulon_group` — o‘tdi [E18](../test-runs.md#e18)
- [`src/http/calculate_route_tests.rs:132`](../../../src/http/calculate_route_tests.rs#L132) `calculate_material_upsert_reuses_catalog_item_with_matching_name` — o‘tdi [E18](../test-runs.md#e18)

**Tayanch natijasi** Normallangan nom BOPP metal, birinchi variant 20 mikron va koeffitsiyenti 1.092. [`tekshiruv`:113](../../../src/core/calculate_materials_parts/part_02.rs#L113) · [`tekshiruv`:114](../../../src/core/calculate_materials_parts/part_02.rs#L114) · [`tekshiruv`:115](../../../src/core/calculate_materials_parts/part_02.rs#L115)

**Given** katalog sinxronlangan, ikkinchi yozuvda xato

**When** aynan shu nomni takror saqlash

**Then** birinchi urinish muvaffaqiyat sifatida qaytmaydi. UNKNOWN — katalogdagi element saqlanib qoldimi va retry uni qayta ishlatadimi. Nom bo‘yicha ikkala saqlagichdagi satrlar soni va ikkinchi javob qayd etiladi

## BR-CALC-007

[BR-CALC-007](../rules/calc.md#br-calc-007) Hisob materiallarini tartiblash · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/core/calculate_materials_parts/part_02.rs:7`](../../../src/core/calculate_materials_parts/part_02.rs#L7) `sequence_keeps_hidden_materials_fixed_and_survives_edits` — o‘tdi [E17](../test-runs.md#e17)
- [`src/http/admin_route_tests/calculate_materials.rs:4`](../../../src/http/admin_route_tests/calculate_materials.rs#L4) `calculate_material_sequence_is_admin_only_and_validates_visible_ids` — o‘tdi [E16](../test-runs.md#e16)

**Tayanch natijasi** Yashirin builtin-bopp oxirida qoladi, birinchi material tahrirdan keyin ham birinchi. [`tekshiruv`:36](../../../src/core/calculate_materials_parts/part_02.rs#L36) · [`tekshiruv`:47](../../../src/core/calculate_materials_parts/part_02.rs#L47)

**Given** ro‘yxat olingach bir faol material o‘chirildi

**When** eski to‘liq tartib yuboriladi

**Then** nofaol ID sabab rad, qolganlar tartibi buzilmaydi
