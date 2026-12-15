# Boyoq va chiqindi

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

| Amal | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| [Bosma qaytimini bo‘yoqchiga topshirish](../operations/10-boyoq-va-chiqindi.md#paint) | 10 | 2 | 5 | 3 | 0 | 0 | 2 |
| [Qaytim hisobini yakunlash va dublikat](../operations/10-boyoq-va-chiqindi.md#paintdone) | 10 | 3 | 3 | 4 | 0 | 0 | 3 |
| [Rasm va profilga bog‘liq qoralama](../operations/10-boyoq-va-chiqindi.md#paintimg) | 9 | 3 | 2 | 4 | 0 | 0 | 3 |
| [Kunlik chiqindi va bichim astatkasi](../operations/10-boyoq-va-chiqindi.md#dailywaste) | 43 | 1 | 3 | 38 | 1 | 0 | 0 |
| [Qutini ro‘yxatga olish va umumiy sikl](../operations/10-boyoq-va-chiqindi.md#bin) | 48 | 6 | 26 | 11 | 0 | 5 | 0 |
| [Ishlab chiqarish chiqindisi va pending yozuv](../operations/10-boyoq-va-chiqindi.md#wentry) | 35 | 4 | 4 | 27 | 0 | 0 | 0 |
| [Qutini topshirish, almashtirish va retry](../operations/10-boyoq-va-chiqindi.md#binswap) | 35 | 3 | 19 | 8 | 0 | 5 | 0 |
| [Tortish, tara, tafovut va chiqindi ombori](../operations/10-boyoq-va-chiqindi.md#weigh) | 16 | 5 | 7 | 4 | 0 | 0 | 0 |
| [Eski kirimga ombor berish va qutini bo‘shatish](../operations/10-boyoq-va-chiqindi.md#binreset) | 8 | 2 | 5 | 1 | 0 | 0 | 0 |

Har bir ID shu bo‘limdagi yo‘l va dalillarga tegishli. Jadvaldagi ID ostida shart, amal, saqlash natijasi va keyingi qadam berilgan. Test ustuni mavjud assertni, amalda ustuni faqat qayta bajarilgan aniq qarorni bildiradi. Jadvalga mavjud NOT_APPLICABLE holatlar ham kiradi.

## PAINT

### Bosma qaytimini bo‘yoqchiga topshirish

**Flutter va state** · [`_openReturnedPaintSheet` · progress_qty.dart:501](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/progress_qty.dart#L501) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:149](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L149) · [`_openReturnedPaintInput` · boyoqchi_astatka_screen.dart:67](../../../../accord_mobile_v2/lib/src/features/boyoqchi/presentation/boyoqchi_astatka_screen.dart#L67) · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`submitReturnedPaint` · mobile_api_boyoqchi.dart:8](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L8) · [`returnedPaintAstatkaTotal` · returned_paint_models.dart:41](../../../../accord_mobile_v2/lib/src/features/boyoqchi/models/returned_paint_models.dart#L41) · [`completeReturnedPaint` · mobile_api_boyoqchi.dart:157](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L157) · [`boyoqchiReturnedPaintRequests` · mobile_api_boyoqchi.dart:249](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L249) · [`submitReturnedPaint` · mobile_api_boyoqchi.dart:49](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L49) · [`boyoqchiReturnedPaintRequests` · mobile_api_boyoqchi.dart:265](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L265) · [`adminBosmaAstatkaReport` · mobile_api_admin_bosma_astatka.dart:85](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_bosma_astatka.dart#L85) · [`completeReturnedPaint` · mobile_api_boyoqchi.dart:193](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L193)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/returned-paint/requests` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/returned-paint/requests/complete` · `GET /v1/mobile/returned-paint/requests`

**Router** · [`routes` · core.rs:173](../../../src/http/router/mobile/core.rs#L173) · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178) · [`production_routes` · production.rs:186](../../../src/http/router/mobile/admin_route_parts/production.rs#L186) · [`routes` · core.rs:177](../../../src/http/router/mobile/core.rs#L177)

**Ruxsat** · A/G/D returned_paint.request.create. Alohida POST bilan birga queue-action va bosma-astatka o‘z ish shartlariga ega. B returned_paint.request.read bilan umumiy ro‘yxatni oladi.

**ERP, domen va saqlash** · [`prepare_request` · returned_paint.rs:220](../../../src/core/returned_paint.rs#L220) · [`requests` · returned_paint.rs:38](../../../src/http/handlers/returned_paint.rs#L38) · [`list` · postgres_returned_paint.rs:64](../../../src/db/postgres_returned_paint.rs#L64) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`authz_catalog` · authz_catalog.rs:162](../../../src/core/authz_catalog.rs#L162) · [`create` · returned_paint.rs:204](../../../src/core/returned_paint.rs#L204) · [`returned_paint_has_minimum_values_per_usage` · returned_paint_calculations.rs:21](../../../src/core/returned_paint_calculations.rs#L21) · [`prepare_returned_paint_report` · queue_action_completion_support.rs:10](../../../src/http/handlers/admin/production_maps/queue_action_completion_support.rs#L10) · [`production_map_bosma_astatka` · astatka.rs:73](../../../src/http/handlers/admin/production_maps/astatka.rs#L73) · [`returned_paint_astatka_total` · returned_paint_calculations.rs:80](../../../src/core/returned_paint_calculations.rs#L80) · [`calculate_returned_paint` · returned_paint_calculations.rs:93](../../../src/core/returned_paint_calculations.rs#L93) · [`calculate_returned_paint` · returned_paint_calculations.rs:169](../../../src/core/returned_paint_calculations.rs#L169) · [`normalize_items` · returned_paint_calculations.rs:371](../../../src/core/returned_paint_calculations.rs#L371) · [`effective_return_ink_kg` · queue_action_completion_support.rs:53](../../../src/http/handlers/admin/production_maps/queue_action_completion_support.rs#L53) · [`authz_catalog` · authz_catalog.rs:168](../../../src/core/authz_catalog.rs#L168) · [`requests` · returned_paint.rs:60](../../../src/http/handlers/returned_paint.rs#L60) · [`complete_request` · returned_paint.rs:80](../../../src/http/handlers/returned_paint.rs#L80) · [`complete` · returned_paint.rs:302](../../../src/core/returned_paint.rs#L302) · [`insert_returned_paint_request_tx` · postgres_returned_paint.rs:292](../../../src/db/postgres_returned_paint.rs#L292) · [`complete` · postgres_returned_paint.rs:90](../../../src/db/postgres_returned_paint.rs#L90) · [`list` · postgres_returned_paint.rs:40](../../../src/db/postgres_returned_paint.rs#L40) · [`complete` · postgres_returned_paint.rs:76](../../../src/db/postgres_returned_paint.rs#L76)

**Yaqin testlar** · [`aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it` · boyoqchi_returned_paint.rs:58](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L58) · [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:132](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L132) · [`minimum_returned_paint_fields_are_checked_per_usage` · returned_paint_inline_tests.rs:60](../../../src/core/returned_paint_inline_tests.rs#L60) · [`test · close rule requires three fields in each tab or image-only input` · returned_paint_models_test.dart:122](../../../../accord_mobile_v2/test/returned_paint_models_test.dart#L122) · [`rasxot_and_astatka_stay_separate` · returned_paint_inline_tests.rs:6](../../../src/core/returned_paint_inline_tests.rs#L6) · [`calculates_color_mix_and_all_solvent_fields_as_pure_alcohol` · returned_paint_inline_tests.rs:93](../../../src/core/returned_paint_inline_tests.rs#L93) · [`treats_named_values_inside_mix_item_as_mix` · returned_paint_inline_tests.rs:129](../../../src/core/returned_paint_inline_tests.rs#L129) · [`rejects_astatka_that_would_make_a_final_value_negative` · returned_paint_inline_tests.rs:158](../../../src/core/returned_paint_inline_tests.rs#L158) · [`keeps_eleven_digit_input_precision_without_floating_point_rounding` · returned_paint_inline_tests.rs:187](../../../src/core/returned_paint_inline_tests.rs#L187) · [`test · astatka values become the aggregate return ink amount` · returned_paint_models_test.dart:68](../../../../accord_mobile_v2/test/returned_paint_models_test.dart#L68)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-PAINT-001](../operations/10-boyoq-va-chiqindi.md#cr-paint-001) | A1 → B1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-PAINT-002](../operations/10-boyoq-va-chiqindi.md#cr-paint-002) | A1 → B1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PAINT-003](../operations/10-boyoq-va-chiqindi.md#cr-paint-003) | G1 → B1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PAINT-004](../operations/10-boyoq-va-chiqindi.md#cr-paint-004) | D1 → B1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PAINT-005](../operations/10-boyoq-va-chiqindi.md#cr-paint-005) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PAINT-006](../operations/10-boyoq-va-chiqindi.md#cr-paint-006) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PAINT-007](../operations/10-boyoq-va-chiqindi.md#cr-paint-007) | A1 → B1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-PAINT-008](../operations/10-boyoq-va-chiqindi.md#cr-paint-008) | B1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PAINT-009](../operations/10-boyoq-va-chiqindi.md#cr-paint-009) | R1 → B1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PAINT-010](../operations/10-boyoq-va-chiqindi.md#cr-paint-010) | A1 → B1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-PAINT-001

**aparatchi#1 → boyoqchi#1** · P0 · COVERED

**Given** aparatchi#1 bo‘yoq sarfi va qoldig‘ini tayyorladi. Rasxot Mix 12.5 va astatka 5.

**When** aparatchi#1 so‘rovni yuboradi va boyoqchi#1 qabul qiluvchilar ro‘yxatida natijani o‘qiydi.

**Then** Natijada sarf 13.5 spirt va 7.5 sof bo‘yoq. To‘liq qiymatlardan Mix, spirt va sof bo‘yoq hisoblanadi. Faqat rasm bo‘lsa waiting_for_boyoqchi_input. Asl sender saqlanadi. B yetishmagan miqdorlarni kiritadi yoki yakuniy hisobni ko‘radi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/returned-paint/requests` · `GET /v1/mobile/returned-paint/requests`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#paint).

Aniq dalil — [`aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it` · boyoqchi_returned_paint.rs:127](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L127). [Bajarildi · E07](../test-coverage/runs.md).

#### CR-PAINT-002

**aparatchi#1 → boyoqchi#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 bo‘yoq sarfi va qoldig‘ini tayyorladi. Faqat mos rasm va bo‘sh items.

**When** aparatchi#1 so‘rovni yuboradi va boyoqchi#1 qabul qiluvchilar ro‘yxatida natijani o‘qiydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — waiting_for_boyoqchi_input. To‘liq qiymatlardan Mix, spirt va sof bo‘yoq hisoblanadi. Faqat rasm bo‘lsa waiting_for_boyoqchi_input. Asl sender saqlanadi. B yetishmagan miqdorlarni kiritadi yoki yakuniy hisobni ko‘radi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/returned-paint/requests` · `GET /v1/mobile/returned-paint/requests`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#paint).

Yaqin test — [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:227](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L227).

#### CR-PAINT-003

**brigader#1 → boyoqchi#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** brigader#1 bo‘yoq sarfi va qoldig‘ini tayyorladi. Bevosita create capability va valid request.

**When** brigader#1 so‘rovni yuboradi va boyoqchi#1 qabul qiluvchilar ro‘yxatida natijani o‘qiydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Queue sig‘imi bu alohida endpoint orqali tekshirilmaydi. To‘liq qiymatlardan Mix, spirt va sof bo‘yoq hisoblanadi. Faqat rasm bo‘lsa waiting_for_boyoqchi_input. Asl sender saqlanadi. B yetishmagan miqdorlarni kiritadi yoki yakuniy hisobni ko‘radi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/returned-paint/requests` · `GET /v1/mobile/returned-paint/requests`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#paint).

Yaqin test — [`aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it` · boyoqchi_returned_paint.rs:87](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L87).

#### CR-PAINT-004

**admin#1 → boyoqchi#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** admin#1 bo‘yoq sarfi va qoldig‘ini tayyorladi. Bevosita create capability va valid request.

**When** admin#1 so‘rovni yuboradi va boyoqchi#1 qabul qiluvchilar ro‘yxatida natijani o‘qiydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Queue sig‘imi bu alohida endpoint orqali tekshirilmaydi. To‘liq qiymatlardan Mix, spirt va sof bo‘yoq hisoblanadi. Faqat rasm bo‘lsa waiting_for_boyoqchi_input. Asl sender saqlanadi. B yetishmagan miqdorlarni kiritadi yoki yakuniy hisobni ko‘radi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/returned-paint/requests` · `GET /v1/mobile/returned-paint/requests`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#paint).

Yaqin test — [`aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it` · boyoqchi_returned_paint.rs:87](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L87).

#### CR-PAINT-005

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 bo‘yoq sarfi va qoldig‘ini tayyorladi. A yaratgan qaytim. Faqat B ga ajratilgan inbox.

**When** aparatchi#1 B ning inbox ini ochadi.

**Then** Yuboruvchi A ning read vakolati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/returned-paint/requests`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#paint).

Yaqin test — [`aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it` · boyoqchi_returned_paint.rs:97](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L97).

#### CR-PAINT-006

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 bo‘yoq sarfi va qoldig‘ini tayyorladi. A yaratgan qaytim. Faqat B ga ajratilgan inbox.

**When** aparatchi#2 B ning inbox ini ochadi.

**Then** Yuboruvchi A ning read vakolati yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/returned-paint/requests`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#paint).

Yaqin test — [`aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it` · boyoqchi_returned_paint.rs:97](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L97).

#### CR-PAINT-007

**aparatchi#1 → boyoqchi#1** · P0 · COVERED

**Given** aparatchi#1 bo‘yoq sarfi va qoldig‘ini tayyorladi. Rasm bor, ammo items chala kiritilgan.

**When** aparatchi#1 qisman kiritilgan so‘rov yuboradi.

**Then** Rasmga ega bo‘lish chala hisobga ruxsat bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/returned-paint/requests`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#paint).

Aniq dalil — [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:203](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L203). [Bajarildi · E07](../test-coverage/runs.md).

#### CR-PAINT-008

**boyoqchi#1 → aparatchi#1** · P0 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** boyoqchi#1 bo‘yoq sarfi va qoldig‘ini tayyorladi. B create qilmoqchi yoki R shu endpointga kiradi.

**When** boyoqchi#1 mustaqil qaytim yaratadi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Standart role yoki marshrut taqiqi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** B1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/returned-paint/requests`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#paint).

Yaqin test — [`aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it` · boyoqchi_returned_paint.rs:58](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L58) · [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:132](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PAINT-009

**rezka_master#1 → boyoqchi#1** · P0 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** rezka_master#1 bo‘yoq sarfi va qoldig‘ini tayyorladi. B create qilmoqchi yoki R shu endpointga kiradi.

**When** rezka_master#1 mustaqil qaytim yaratadi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Standart role yoki marshrut taqiqi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/returned-paint/requests`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#paint).

Yaqin test — [`aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it` · boyoqchi_returned_paint.rs:58](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L58) · [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:132](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PAINT-010

**aparatchi#1 → boyoqchi#1** · P0 · NOT_COVERED · [Q23](../open-questions/README.md#q23)

**Given** aparatchi#1 bo‘yoq sarfi va qoldig‘ini tayyorladi. To‘g‘ri formatdagi order va canonical apparat, A bu mashinaga tayinlanmagan. Bevosita create yo‘li.

**When** aparatchi#1 so‘rovni yuboradi va boyoqchi#1 qabul qiluvchilar ro‘yxatida natijani o‘qiydi.

**Then** Biznes qarori ochiq (Q23). Tekshiriladigan kod natijasi — create da sender va qiymatlar tekshiriladi. Ushbu yo‘lda mashina assignmenti qayta olinmaydi. To‘liq qiymatlardan Mix, spirt va sof bo‘yoq hisoblanadi. Faqat rasm bo‘lsa waiting_for_boyoqchi_input. Asl sender saqlanadi. B yetishmagan miqdorlarni kiritadi yoki yakuniy hisobni ko‘radi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/returned-paint/requests` · `GET /v1/mobile/returned-paint/requests`

**Talab asosi** · Ochiq qaror Q23. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#paint).

Yaqin test — [`aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it` · boyoqchi_returned_paint.rs:58](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L58) · [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:132](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## PAINTDONE

### Qaytim hisobini yakunlash va dublikat

**Flutter va state** · [`_openReturnedPaintSheet` · progress_qty.dart:501](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/progress_qty.dart#L501) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:149](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L149) · [`_openReturnedPaintInput` · boyoqchi_astatka_screen.dart:67](../../../../accord_mobile_v2/lib/src/features/boyoqchi/presentation/boyoqchi_astatka_screen.dart#L67) · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`completeReturnedPaint` · mobile_api_boyoqchi.dart:157](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L157) · [`boyoqchiReturnedPaintRequests` · mobile_api_boyoqchi.dart:249](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L249) · [`returnedPaintAstatkaTotal` · returned_paint_models.dart:41](../../../../accord_mobile_v2/lib/src/features/boyoqchi/models/returned_paint_models.dart#L41) · [`load` · returned_paint_draft_store.dart:108](../../../../accord_mobile_v2/lib/src/features/boyoqchi/state/returned_paint_draft_store.dart#L108) · [`clear` · returned_paint_draft_store.dart:191](../../../../accord_mobile_v2/lib/src/features/boyoqchi/state/returned_paint_draft_store.dart#L191) · [`returnedPaintWorkerDraftScope` · returned_paint_draft_store.dart:271](../../../../accord_mobile_v2/lib/src/features/boyoqchi/state/returned_paint_draft_store.dart#L271) · [`submitReturnedPaint` · mobile_api_boyoqchi.dart:49](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L49) · [`boyoqchiReturnedPaintRequests` · mobile_api_boyoqchi.dart:265](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L265) · [`completeReturnedPaint` · mobile_api_boyoqchi.dart:193](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L193) · [`adminBosmaAstatkaReport` · mobile_api_admin_bosma_astatka.dart:85](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_bosma_astatka.dart#L85)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/returned-paint/requests` · `POST /v1/mobile/returned-paint/requests/complete` · `POST /v1/mobile/returned-paint/requests` · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/bosma-astatka`

**Router** · [`routes` · core.rs:173](../../../src/http/router/mobile/core.rs#L173) · [`routes` · core.rs:177](../../../src/http/router/mobile/core.rs#L177) · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178) · [`production_routes` · production.rs:186](../../../src/http/router/mobile/admin_route_parts/production.rs#L186)

**Ruxsat** · B read capability. complete DAO ga request_id va hisoblar boradi, alohida oluvchi ref sharti yo‘q.

**ERP, domen va saqlash** · [`prepare_request` · returned_paint.rs:220](../../../src/core/returned_paint.rs#L220) · [`requests` · returned_paint.rs:38](../../../src/http/handlers/returned_paint.rs#L38) · [`complete` · returned_paint.rs:302](../../../src/core/returned_paint.rs#L302) · [`complete` · postgres_returned_paint.rs:115](../../../src/db/postgres_returned_paint.rs#L115) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`authz_catalog` · authz_catalog.rs:168](../../../src/core/authz_catalog.rs#L168) · [`requests` · returned_paint.rs:60](../../../src/http/handlers/returned_paint.rs#L60) · [`complete_request` · returned_paint.rs:80](../../../src/http/handlers/returned_paint.rs#L80) · [`returned_paint_astatka_total` · returned_paint_calculations.rs:80](../../../src/core/returned_paint_calculations.rs#L80) · [`calculate_returned_paint` · returned_paint_calculations.rs:93](../../../src/core/returned_paint_calculations.rs#L93) · [`calculate_returned_paint` · returned_paint_calculations.rs:169](../../../src/core/returned_paint_calculations.rs#L169) · [`normalize_items` · returned_paint_calculations.rs:371](../../../src/core/returned_paint_calculations.rs#L371) · [`effective_return_ink_kg` · queue_action_completion_support.rs:53](../../../src/http/handlers/admin/production_maps/queue_action_completion_support.rs#L53) · [`list` · postgres_returned_paint.rs:40](../../../src/db/postgres_returned_paint.rs#L40) · [`complete` · postgres_returned_paint.rs:76](../../../src/db/postgres_returned_paint.rs#L76) · [`complete` · postgres_returned_paint.rs:90](../../../src/db/postgres_returned_paint.rs#L90)

**Yaqin testlar** · [`aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it` · boyoqchi_returned_paint.rs:58](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L58) · [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:132](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L132) · [`rasxot_and_astatka_stay_separate` · returned_paint_inline_tests.rs:6](../../../src/core/returned_paint_inline_tests.rs#L6) · [`calculates_color_mix_and_all_solvent_fields_as_pure_alcohol` · returned_paint_inline_tests.rs:93](../../../src/core/returned_paint_inline_tests.rs#L93) · [`treats_named_values_inside_mix_item_as_mix` · returned_paint_inline_tests.rs:129](../../../src/core/returned_paint_inline_tests.rs#L129) · [`rejects_astatka_that_would_make_a_final_value_negative` · returned_paint_inline_tests.rs:158](../../../src/core/returned_paint_inline_tests.rs#L158) · [`keeps_eleven_digit_input_precision_without_floating_point_rounding` · returned_paint_inline_tests.rs:187](../../../src/core/returned_paint_inline_tests.rs#L187) · [`test · astatka values become the aggregate return ink amount` · returned_paint_models_test.dart:68](../../../../accord_mobile_v2/test/returned_paint_models_test.dart#L68) · [`test · returned paint draft restores named fields, tab and image` · returned_paint_draft_store_test.dart:13](../../../../accord_mobile_v2/test/returned_paint_draft_store_test.dart#L13) · [`test · returned paint draft rejects malformed or over-precision values` · returned_paint_draft_store_test.dart:41](../../../../accord_mobile_v2/test/returned_paint_draft_store_test.dart#L41) · [`test · pantone hybrid keeps paint and mix fields separate` · returned_paint_draft_store_test.dart:57](../../../../accord_mobile_v2/test/returned_paint_draft_store_test.dart#L57)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-PAINTDONE-001](../operations/10-boyoq-va-chiqindi.md#cr-paintdone-001) | A1 → B1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-PAINTDONE-002](../operations/10-boyoq-va-chiqindi.md#cr-paintdone-002) | A1 → B1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-PAINTDONE-003](../operations/10-boyoq-va-chiqindi.md#cr-paintdone-003) | B1 → B1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-PAINTDONE-004](../operations/10-boyoq-va-chiqindi.md#cr-paintdone-004) | B1 → B2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PAINTDONE-005](../operations/10-boyoq-va-chiqindi.md#cr-paintdone-005) | A1 → B1 → B2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PAINTDONE-006](../operations/10-boyoq-va-chiqindi.md#cr-paintdone-006) | A1 → B1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PAINTDONE-007](../operations/10-boyoq-va-chiqindi.md#cr-paintdone-007) | B1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PAINTDONE-008](../operations/10-boyoq-va-chiqindi.md#cr-paintdone-008) | B1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PAINTDONE-009](../operations/10-boyoq-va-chiqindi.md#cr-paintdone-009) | B1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PAINTDONE-010](../operations/10-boyoq-va-chiqindi.md#cr-paintdone-010) | B1 → B2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-PAINTDONE-001

**aparatchi#1 → boyoqchi#1** · P0 · COVERED

**Given** aparatchi#1 qatnashgan qaytimda B javobi kutiladi. Valid rasmli so‘rov va to‘liq raqamlar.

**When** boyoqchi#1 hisobni complete qiladi.

**Then** Avvalgi ID o‘zgarmaydi. Faqat waiting_for_boyoqchi_input holatidan completed ga o‘tadi. Eski sender saqlanadi. Yangi hisob va rasm bir requestda. B ro‘yxatni yangilaydi, o‘z qoralamasini tozalaydi. Ikkinchi javobda birinchi hisobni tekshirish.

**Amal ijrochisi** B1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal B1.

**So‘rov** · `POST /v1/mobile/returned-paint/requests/complete`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#paintdone).

Aniq dalil — [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:273](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L273). [Bajarildi · E07](../test-coverage/runs.md).

#### CR-PAINTDONE-002

**aparatchi#1 → boyoqchi#1** · P0 · COVERED

**Given** aparatchi#1 qatnashgan qaytimda B javobi kutiladi. Har bir usage uchun miqdor yetmaydi.

**When** boyoqchi#1 hisobni complete qiladi.

**Then** Kutilmoqda holati qoladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** B1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/returned-paint/requests/complete`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#paintdone).

Aniq dalil — [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:249](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L249). [Bajarildi · E07](../test-coverage/runs.md).

#### CR-PAINTDONE-003

**boyoqchi#1 → boyoqchi#1** · P0 · COVERED

**Given** boyoqchi#1 qatnashgan qaytimda B javobi kutiladi. B1 tugatdi. Yangi valid qiymat 99 bilan takroriy complete.

**When** boyoqchi#1 hisobni complete qiladi.

**Then** Eski Mix 10 qoladi. Qayta hisoblab yozilmaydi. B ro‘yxatni yangilaydi, o‘z qoralamasini tozalaydi. Ikkinchi javobda birinchi hisobni tekshirish.

**Amal ijrochisi** B1 · **Avval** oldingi yozuv yoki obyekt B1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal B1.

**So‘rov** · `POST /v1/mobile/returned-paint/requests/complete`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#paintdone).

Aniq dalil — [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:296](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L296). [Bajarildi · E07](../test-coverage/runs.md).

#### CR-PAINTDONE-004

**boyoqchi#1 → boyoqchi#2** · P0 · NOT_COVERED · [Q23](../open-questions/README.md#q23)

**Given** boyoqchi#1 qatnashgan qaytimda B javobi kutiladi. B1 tugatgan, B2 eskirgan kartada boshqa qiymatlar bilan yuboradi.

**When** boyoqchi#2 hisobni complete qiladi.

**Then** Biznes qarori ochiq (Q23). Tekshiriladigan kod natijasi — UPDATE 0 qator, ayni completed qaytadi. B1 hisoblari o‘zgarmaydi. B2 o‘z natijasi qabul qilingan deb xato tushunmasligini tekshirish. B ro‘yxatni yangilaydi, o‘z qoralamasini tozalaydi. Ikkinchi javobda birinchi hisobni tekshirish.

**Amal ijrochisi** B2 · **Avval** oldingi yozuv yoki obyekt B1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal B2.

**So‘rov** · `POST /v1/mobile/returned-paint/requests/complete`

**Talab asosi** · Ochiq qaror Q23. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#paintdone).

Yaqin test — [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:296](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L296). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PAINTDONE-005

**aparatchi#1 → boyoqchi#1 → boyoqchi#2** · P0 · NOT_COVERED · [Q23](../open-questions/README.md#q23)

**Given** aparatchi#1 qatnashgan qaytimda B javobi kutiladi. B1 tugatgan, B2 eskirgan kartada boshqa qiymatlar bilan yuboradi.

**When** boyoqchi#2 hisobni complete qiladi.

**Then** Biznes qarori ochiq (Q23). Tekshiriladigan kod natijasi — UPDATE 0 qator, ayni completed qaytadi. B1 hisoblari o‘zgarmaydi. B2 o‘z natijasi qabul qilingan deb xato tushunmasligini tekshirish. B ro‘yxatni yangilaydi, o‘z qoralamasini tozalaydi. Ikkinchi javobda birinchi hisobni tekshirish.

**Amal ijrochisi** B2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal B2.

**So‘rov** · `POST /v1/mobile/returned-paint/requests/complete`

**Talab asosi** · Ochiq qaror Q23. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#paintdone).

Yaqin test — [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:296](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L296). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PAINTDONE-006

**aparatchi#1 → boyoqchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 qatnashgan qaytimda B javobi kutiladi. B inboxidagi yozuv.

**When** aparatchi#1 hisobni complete qiladi.

**Then** Submitter roliga javobni yakunlash huquqi avtomatik berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/returned-paint/requests/complete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#paintdone).

Yaqin test — [`aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it` · boyoqchi_returned_paint.rs:97](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L97). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PAINTDONE-007

**boyoqchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** boyoqchi#1 qatnashgan qaytimda B javobi kutiladi. B inboxidagi yozuv.

**When** aparatchi#1 hisobni complete qiladi.

**Then** Submitter roliga javobni yakunlash huquqi avtomatik berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt B1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/returned-paint/requests/complete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#paintdone).

Yaqin test — [`aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it` · boyoqchi_returned_paint.rs:97](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L97).

#### CR-PAINTDONE-008

**boyoqchi#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** boyoqchi#1 qatnashgan qaytimda B javobi kutiladi. B inboxidagi yozuv.

**When** brigader#1 hisobni complete qiladi.

**Then** Submitter roliga javobni yakunlash huquqi avtomatik berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt B1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/returned-paint/requests/complete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#paintdone).

Yaqin test — [`aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it` · boyoqchi_returned_paint.rs:97](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L97).

#### CR-PAINTDONE-009

**boyoqchi#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** boyoqchi#1 qatnashgan qaytimda B javobi kutiladi. B inboxidagi yozuv.

**When** admin#1 hisobni complete qiladi.

**Then** Submitter roliga javobni yakunlash huquqi avtomatik berilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt B1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/returned-paint/requests/complete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#paintdone).

Yaqin test — [`aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it` · boyoqchi_returned_paint.rs:97](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L97).

#### CR-PAINTDONE-010

**boyoqchi#1 → boyoqchi#2** · P0 · NOT_COVERED · [Q23](../open-questions/README.md#q23)

**Given** boyoqchi#1 qatnashgan qaytimda B javobi kutiladi. Ikkala B kutayotgan kartani parallel saqlaydi.

**When** boyoqchi#2 hisobni complete qiladi.

**Then** Biznes qarori ochiq (Q23). Tekshiriladigan kod natijasi — UPDATE faqat waiting holatiga ega qatorni oladi. Bitta calculation saqlanishi va ikkala foydalanuvchiga bir xil yakuniy yozuv qaytishi tekshirilsin. Yakunlagan B ref ushbu UPDATE da yozilmaydi. B ro‘yxatni yangilaydi, o‘z qoralamasini tozalaydi. Ikkinchi javobda birinchi hisobni tekshirish.

**Amal ijrochisi** B2 · **Avval** oldingi yozuv yoki obyekt B1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal B2.

**So‘rov** · `POST /v1/mobile/returned-paint/requests/complete`

**Talab asosi** · Ochiq qaror Q23. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#paintdone).

Yaqin test — [`aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it` · boyoqchi_returned_paint.rs:58](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L58) · [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:132](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L132). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## PAINTIMG

### Rasm va profilga bog‘liq qoralama

**Flutter va state** · [`_openReturnedPaintSheet` · progress_qty.dart:501](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/progress_qty.dart#L501) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:149](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L149) · [`_openReturnedPaintInput` · boyoqchi_astatka_screen.dart:67](../../../../accord_mobile_v2/lib/src/features/boyoqchi/presentation/boyoqchi_astatka_screen.dart#L67) · [`_pickImage` · returned_paint_sheet__ReturnedPaintSheetState_methods_01.dart:304](../../../../accord_mobile_v2/lib/src/features/boyoqchi/presentation/widgets/returned_paint_sheet__ReturnedPaintSheetState_methods_01.dart#L304) · [`uploadReturnedPaintImage` · mobile_api_boyoqchi.dart:70](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L70) · [`deleteReturnedPaintImage` · mobile_api_boyoqchi.dart:129](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L129) · [`load` · returned_paint_draft_store.dart:108](../../../../accord_mobile_v2/lib/src/features/boyoqchi/state/returned_paint_draft_store.dart#L108) · [`clear` · returned_paint_draft_store.dart:191](../../../../accord_mobile_v2/lib/src/features/boyoqchi/state/returned_paint_draft_store.dart#L191) · [`returnedPaintWorkerDraftScope` · returned_paint_draft_store.dart:271](../../../../accord_mobile_v2/lib/src/features/boyoqchi/state/returned_paint_draft_store.dart#L271) · [`uploadReturnedPaintImage` · mobile_api_boyoqchi.dart:99](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L99) · [`deleteReturnedPaintImage` · mobile_api_boyoqchi.dart:143](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L143)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/returned-paint/images` · `GET /v1/mobile/returned-paint/images/view` · `DELETE /v1/mobile/returned-paint/images`

**Router** · [`routes` · core.rs:181](../../../src/http/router/mobile/core.rs#L181) · [`routes` · core.rs:185](../../../src/http/router/mobile/core.rs#L185)

**Ruxsat** · Rasm yuboruvchining ref, order va canonical apparatus i bir xil bo‘lishi kerak. O‘qish owner yoki B. O‘chirish erkin, o‘ziga tegishli rasm uchun.

**ERP, domen va saqlash** · [`prepare_request` · returned_paint.rs:220](../../../src/core/returned_paint.rs#L220) · [`requests` · returned_paint.rs:38](../../../src/http/handlers/returned_paint.rs#L38) · [`image_view` · returned_paint.rs:181](../../../src/http/handlers/returned_paint.rs#L181) · [`images` · returned_paint.rs:103](../../../src/http/handlers/returned_paint.rs#L103) · [`image_view` · returned_paint.rs:164](../../../src/http/handlers/returned_paint.rs#L164) · [`save_image` · returned_paint.rs:318](../../../src/core/returned_paint.rs#L318) · [`delete_image` · returned_paint.rs:374](../../../src/core/returned_paint.rs#L374) · [`save_image` · postgres_returned_paint.rs:125](../../../src/db/postgres_returned_paint.rs#L125) · [`delete_image` · postgres_returned_paint.rs:166](../../../src/db/postgres_returned_paint.rs#L166)

**Yaqin testlar** · [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:132](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L132) · [`test · image-only report keeps waiting status and image metadata` · returned_paint_models_test.dart:94](../../../../accord_mobile_v2/test/returned_paint_models_test.dart#L94) · [`test · returned paint draft restores named fields, tab and image` · returned_paint_draft_store_test.dart:13](../../../../accord_mobile_v2/test/returned_paint_draft_store_test.dart#L13) · [`test · returned paint draft rejects malformed or over-precision values` · returned_paint_draft_store_test.dart:41](../../../../accord_mobile_v2/test/returned_paint_draft_store_test.dart#L41) · [`test · pantone hybrid keeps paint and mix fields separate` · returned_paint_draft_store_test.dart:57](../../../../accord_mobile_v2/test/returned_paint_draft_store_test.dart#L57)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-PAINTIMG-001](../operations/10-boyoq-va-chiqindi.md#cr-paintimg-001) | A1 → B1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-PAINTIMG-002](../operations/10-boyoq-va-chiqindi.md#cr-paintimg-002) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-PAINTIMG-003](../operations/10-boyoq-va-chiqindi.md#cr-paintimg-003) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-PAINTIMG-004](../operations/10-boyoq-va-chiqindi.md#cr-paintimg-004) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PAINTIMG-005](../operations/10-boyoq-va-chiqindi.md#cr-paintimg-005) | A1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PAINTIMG-006](../operations/10-boyoq-va-chiqindi.md#cr-paintimg-006) | A1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PAINTIMG-007](../operations/10-boyoq-va-chiqindi.md#cr-paintimg-007) | B1 → B2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PAINTIMG-008](../operations/10-boyoq-va-chiqindi.md#cr-paintimg-008) | B1 → B1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PAINTIMG-009](../operations/10-boyoq-va-chiqindi.md#cr-paintimg-009) | B1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-PAINTIMG-001

**aparatchi#1 → boyoqchi#1** · P1 · COVERED

**Given** aparatchi#1 rasm yuklagan va lokal qoralama ochgan. B rasmni inboxdan ko‘radi.

**When** boyoqchi#1 rasmni so‘raydi.

**Then** B read. Rasm o‘qiladi, stock mutatsiyasi yo‘q. Worker draft kaliti actorRef, orderId va apparat. B draft kaliti actorRef va requestId. Chala formani to‘g‘ri profilda ochish. Yuborilgan rasm o‘chmasligini tekshirish.

**Amal ijrochisi** B1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/returned-paint/images/view`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#paintimg).

Aniq dalil — [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:308](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L308). [Bajarildi · E07](../test-coverage/runs.md).

#### CR-PAINTIMG-002

**aparatchi#1 → aparatchi#1** · P1 · COVERED

**Given** aparatchi#1 rasm yuklagan va lokal qoralama ochgan. Rasm requestga biriktirilgan.

**When** aparatchi#1 rasmni o‘chiradi.

**Then** Biriktirilgan rasm o‘chmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `DELETE /v1/mobile/returned-paint/images`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#paintimg).

Aniq dalil — [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:324](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L324). [Bajarildi · E07](../test-coverage/runs.md).

#### CR-PAINTIMG-003

**aparatchi#1 → aparatchi#1** · P1 · COVERED

**Given** aparatchi#1 rasm yuklagan va lokal qoralama ochgan. Boshqa orderga rasm qayta ishlatilmoqda.

**When** aparatchi#1 rasmli so‘rov yaratadi.

**Then** ImageMismatch. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/returned-paint/images/view`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#paintimg).

Aniq dalil — [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:180](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L180). [Bajarildi · E07](../test-coverage/runs.md).

#### CR-PAINTIMG-004

**aparatchi#1 → aparatchi#2** · P1 · NOT_COVERED

**Given** aparatchi#1 rasm yuklagan va lokal qoralama ochgan. Boshqa ref da B read huquqi yo‘q.

**When** aparatchi#2 rasmni so‘raydi.

**Then** Rasm ham, lokal draft scope ham mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/returned-paint/images/view`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#paintimg).

Yaqin test — [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:132](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L132) · [`test · image-only report keeps waiting status and image metadata` · returned_paint_models_test.dart:94](../../../../accord_mobile_v2/test/returned_paint_models_test.dart#L94). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PAINTIMG-005

**aparatchi#1 → brigader#1** · P1 · NOT_COVERED · [Q12](../open-questions/README.md#q12)

**Given** aparatchi#1 rasm yuklagan va lokal qoralama ochgan. Laboratoriya sharti, boshqa rolga tegishli ref matni aynan teng.

**When** brigader#1 rasmni so‘raydi.

**Then** Biznes qarori ochiq (Q12). Tekshiriladigan kod natijasi — Rasm tekshiruvi ref bo‘yicha. Rasm o‘qiladi, stock mutatsiyasi yo‘q. Worker draft kaliti actorRef, orderId va apparat. B draft kaliti actorRef va requestId. Chala formani to‘g‘ri profilda ochish. Yuborilgan rasm o‘chmasligini tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/returned-paint/images/view`

**Talab asosi** · Ochiq qaror Q12. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#paintimg).

Yaqin test — [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:132](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L132) · [`test · image-only report keeps waiting status and image metadata` · returned_paint_models_test.dart:94](../../../../accord_mobile_v2/test/returned_paint_models_test.dart#L94). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PAINTIMG-006

**aparatchi#1 → admin#1** · P1 · NOT_COVERED · [Q12](../open-questions/README.md#q12)

**Given** aparatchi#1 rasm yuklagan va lokal qoralama ochgan. Laboratoriya sharti, boshqa rolga tegishli ref matni aynan teng.

**When** admin#1 rasmni so‘raydi.

**Then** Biznes qarori ochiq (Q12). Tekshiriladigan kod natijasi — Rasm tekshiruvi ref bo‘yicha. Rasm o‘qiladi, stock mutatsiyasi yo‘q. Worker draft kaliti actorRef, orderId va apparat. B draft kaliti actorRef va requestId. Chala formani to‘g‘ri profilda ochish. Yuborilgan rasm o‘chmasligini tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/returned-paint/images/view`

**Talab asosi** · Ochiq qaror Q12. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#paintimg).

Yaqin test — [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:132](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L132) · [`test · image-only report keeps waiting status and image metadata` · returned_paint_models_test.dart:94](../../../../accord_mobile_v2/test/returned_paint_models_test.dart#L94). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PAINTIMG-007

**boyoqchi#1 → boyoqchi#2** · P1 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** boyoqchi#1 rasm yuklagan va lokal qoralama ochgan. Bir qurilmada B profili qayta ochildi.

**When** boyoqchi#2 rasmni va saqlangan qoralamani qayta ochadi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Lokal qoralama actorRef va requestId mos bo‘lsa tiklanadi. Rasm o‘qiladi, stock mutatsiyasi yo‘q. Worker draft kaliti actorRef, orderId va apparat. B draft kaliti actorRef va requestId. Chala formani to‘g‘ri profilda ochish. Yuborilgan rasm o‘chmasligini tekshirish.

**Amal ijrochisi** B2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/returned-paint/images/view`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#paintimg).

Yaqin test — [`test · returned paint draft rejects malformed or over-precision values` · returned_paint_draft_store_test.dart:41](../../../../accord_mobile_v2/test/returned_paint_draft_store_test.dart#L41).

#### CR-PAINTIMG-008

**boyoqchi#1 → boyoqchi#1** · P1 · PARTIALLY_COVERED

**Given** boyoqchi#1 rasm yuklagan va lokal qoralama ochgan. Bir qurilmada B profili qayta ochildi.

**When** boyoqchi#1 rasmni va saqlangan qoralamani qayta ochadi.

**Then** Lokal qoralama actorRef va requestId mos bo‘lsa tiklanadi. Rasm o‘qiladi, stock mutatsiyasi yo‘q. Worker draft kaliti actorRef, orderId va apparat. B draft kaliti actorRef va requestId. Chala formani to‘g‘ri profilda ochish. Yuborilgan rasm o‘chmasligini tekshirish.

**Amal ijrochisi** B1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/returned-paint/images/view`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#paintimg).

Yaqin test — [`test · returned paint draft rejects malformed or over-precision values` · returned_paint_draft_store_test.dart:41](../../../../accord_mobile_v2/test/returned_paint_draft_store_test.dart#L41).

#### CR-PAINTIMG-009

**boyoqchi#1 → aparatchi#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** boyoqchi#1 rasm yuklagan va lokal qoralama ochgan. B1 ga berilgan qaytimning asl rasmini A1 yuklagan.

**When** A1 o‘zi yuklagan rasmni qayta so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ko‘rish qaytimni yakunlash huquqi bermaydi. Rasm saqlangan va owner mos bo‘lsa ko‘rinadi. Boshqa operator uchun shu IDning o‘zi yetmaydi. Chala formani to‘g‘ri profilda ochish. Yuborilgan rasm o‘chmasligini tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/returned-paint/images`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#paintimg).

Yaqin test — [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once` · boyoqchi_returned_paint.rs:132](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L132) · [`test · image-only report keeps waiting status and image metadata` · returned_paint_models_test.dart:94](../../../../accord_mobile_v2/test/returned_paint_models_test.dart#L94). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## DAILYWASTE

### Kunlik chiqindi va bichim astatkasi

**Flutter va state** · [`allows` · route_access.dart:32](../../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L32) · [`PreparationWorkerTab` · preparation_navigation.dart:20](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_navigation.dart#L20) · [`_load` · worker_daily_waste_screen.dart:36](../../../../accord_mobile_v2/lib/src/features/waste/presentation/worker_daily_waste_screen.dart#L36) · [`workerDailyWaste` · mobile_api_waste.dart:255](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L255)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/waste/daily`

**Router** · [`routes` · waste.rs:27](../../../src/http/handlers/waste.rs#L27)

**Ruxsat** · A queue.read, kun Toshkent bo‘yicha, actor_role va ref mos. I uchun handler bor, mobile route allowlist yo‘q.

**ERP, domen va saqlash** · [`routes` · mobile.rs:27](../../../src/http/router/mobile.rs#L27) · [`enforce_scope` · brigader.rs:29](../../../src/http/router/mobile/brigader.rs#L29) · [`allows_preparation_cutting` · brigader.rs:54](../../../src/http/router/mobile/brigader.rs#L54) · [`daily_cutting_remainders` · cutting_work.rs:960](../../../src/db/postgres_preparation/cutting_work.rs#L960) · [`daily` · waste.rs:273](../../../src/http/handlers/waste.rs#L273) · [`daily` · waste.rs:252](../../../src/http/handlers/waste.rs#L252) · [`daily_entries` · read.rs:286](../../../src/db/postgres_waste_bins/read.rs#L286) · [`enforce_scope` · brigader.rs:43](../../../src/http/router/mobile/brigader.rs#L43)

**Yaqin testlar** · [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-DAILYWASTE-001](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-001) | A1 → A1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-DAILYWASTE-002](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-002) | A1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-DAILYWASTE-003](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-003) | I1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | CONFLICT |
| [CR-DAILYWASTE-004](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-004) | I1 → I2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-DAILYWASTE-005](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-005) | I1 → T1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-DAILYWASTE-006](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-006) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-007](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-007) | H1 → H1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-008](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-008) | M1 → M1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-009](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-009) | C1 → C1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-010](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-010) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-011](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-011) | H1 → H2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-012](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-012) | M1 → M2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-013](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-013) | C1 → C2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-014](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-014) | R1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-015](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-015) | H1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-016](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-016) | M1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-017](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-017) | C1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-018](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-018) | I1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-019](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-019) | A1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-020](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-020) | A1 → H1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-021](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-021) | A1 → M1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-022](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-022) | A1 → C1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-023](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-023) | R1 → H1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-024](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-024) | R1 → M1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-025](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-025) | R1 → C1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-026](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-026) | H1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-027](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-027) | H1 → M1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-028](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-028) | H1 → C1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-029](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-029) | M1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-030](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-030) | M1 → H1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-031](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-031) | M1 → C1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-032](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-032) | C1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-033](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-033) | C1 → H1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-034](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-034) | C1 → M1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-035](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-035) | I1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-036](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-036) | I1 → H1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-037](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-037) | I1 → M1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-038](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-038) | I1 → C1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-039](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-039) | A1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-040](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-040) | R1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-041](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-041) | H1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-042](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-042) | M1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-DAILYWASTE-043](../operations/10-boyoq-va-chiqindi.md#cr-dailywaste-043) | C1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-DAILYWASTE-001

**aparatchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. A ning musbat entry lari.

**When** aparatchi#1 kunlik chiqindi sahifasini ochadi.

**Then** Birlik kg. Shaxsiy sana kesimi qaytadi. O‘qish quti va stockni o‘zgartirmaydi. Sanani almashtirib ayni profilni tekshirish. Bichim ishlarining alohida cutting/daily sahifasi ham bor.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22).

#### CR-DAILYWASTE-002

**aparatchi#1 → aparatchi#2** · P1 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. A2 ayni apparatda.

**When** aparatchi#2 kunlik chiqindi sahifasini ochadi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — A2 ga faqat o‘z entry lari. Umumiy quti jami bu hisobotdan farq qiladi. Shaxsiy sana kesimi qaytadi. O‘qish quti va stockni o‘zgartirmaydi. Sanani almashtirib ayni profilni tekshirish. Bichim ishlarining alohida cutting/daily sahifasi ham bor.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`waste_bin_lifecycle` · tests.rs:200](../../../src/db/postgres_waste_bins/tests.rs#L200).

#### CR-DAILYWASTE-003

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#1** · P1 · CONFLICT · [F6](../inconsistencies/README.md#f6) · [Q24](../open-questions/README.md#q24)

**Given** tayyorlov_ishchisi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Astatka mavjud. V2 route va widget testida metrdagi natija kutilgan. ERP testi aynan 403 kutadi.

**When** tayyorlov_ishchisi#1 kunlik chiqindi sahifasini ochadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — V2 mock 200 va m. ERPda GET /waste/daily buyruq I allowlist idan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:65](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L65) · [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:702](../../../src/http/admin_route_tests/preparation_orders.rs#L702). V2 ALLOWED (mock, V3), ERP DENIED (403 assert, PG bajarilmagan).

#### CR-DAILYWASTE-004

**tayyorlov_ishchisi#1 → tayyorlov_ishchisi#2** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_ishchisi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. I2 bir jamoada.

**When** tayyorlov_ishchisi#2 kunlik chiqindi sahifasini ochadi.

**Then** Endpoint to‘silgan. Store darajasida ham I1 ning astatkasi boshqa workerga ko‘chmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:698](../../../src/http/admin_route_tests/preparation_orders.rs#L698).

#### CR-DAILYWASTE-005

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P1 · COVERED

**Given** tayyorlov_ishchisi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. T umumiy worker daily endpointini ochdi.

**When** tayyorlov_masteri#1 kunlik chiqindi sahifasini ochadi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#dailywaste).

Aniq dalil — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:703](../../../src/http/admin_route_tests/preparation_orders.rs#L703).

#### CR-DAILYWASTE-006

**rezka_master#1 → rezka_master#1** · P1 · NOT_COVERED

**Given** rezka_master#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Operator qutisi yoki receiver ekrani umumiy worker daily vakolati bermaydi.

**When** rezka_master#1 kunlik chiqindi sahifasini ochadi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-007

**homashyo_rezkachi#1 → homashyo_rezkachi#1** · P1 · NOT_COVERED

**Given** homashyo_rezkachi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Operator qutisi yoki receiver ekrani umumiy worker daily vakolati bermaydi.

**When** homashyo_rezkachi#1 kunlik chiqindi sahifasini ochadi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-008

**metalayzer#1 → metalayzer#1** · P1 · NOT_COVERED

**Given** metalayzer#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Operator qutisi yoki receiver ekrani umumiy worker daily vakolati bermaydi.

**When** metalayzer#1 kunlik chiqindi sahifasini ochadi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-009

**chiqindi_qabulchi#1 → chiqindi_qabulchi#1** · P1 · NOT_COVERED

**Given** chiqindi_qabulchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Operator qutisi yoki receiver ekrani umumiy worker daily vakolati bermaydi.

**When** chiqindi_qabulchi#1 kunlik chiqindi sahifasini ochadi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-010

**rezka_master#1 → rezka_master#2** · P1 · NOT_COVERED

**Given** rezka_master#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Xuddi shu rolning boshqa xodimi bor.

**When** rezka_master#2 kunlik chiqindi sahifasini ochadi.

**Then** Kunlik shaxsiy yo‘lga ikkinchi operatorning ref qiymati huquq bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-011

**homashyo_rezkachi#1 → homashyo_rezkachi#2** · P1 · NOT_COVERED

**Given** homashyo_rezkachi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Xuddi shu rolning boshqa xodimi bor.

**When** homashyo_rezkachi#2 kunlik chiqindi sahifasini ochadi.

**Then** Kunlik shaxsiy yo‘lga ikkinchi operatorning ref qiymati huquq bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-012

**metalayzer#1 → metalayzer#2** · P1 · NOT_COVERED

**Given** metalayzer#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Xuddi shu rolning boshqa xodimi bor.

**When** metalayzer#2 kunlik chiqindi sahifasini ochadi.

**Then** Kunlik shaxsiy yo‘lga ikkinchi operatorning ref qiymati huquq bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-013

**chiqindi_qabulchi#1 → chiqindi_qabulchi#2** · P1 · NOT_COVERED

**Given** chiqindi_qabulchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Xuddi shu rolning boshqa xodimi bor.

**When** chiqindi_qabulchi#2 kunlik chiqindi sahifasini ochadi.

**Then** Kunlik shaxsiy yo‘lga ikkinchi operatorning ref qiymati huquq bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-014

**rezka_master#1 → aparatchi#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** rezka_master#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Bitta kunda har xil profillar. A profilida boshqa rolga tegishli yozuv mavjud emas.

**When** aparatchi#1 o‘z daily ro‘yxatidan rezka_master#1 ning satrini olmoqchi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Kunlik kesim rol va ref bilan olinadi. GET 200 bo‘lsa ham boshqa roldagi satr ochilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-015

**homashyo_rezkachi#1 → aparatchi#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Bitta kunda har xil profillar. A profilida boshqa rolga tegishli yozuv mavjud emas.

**When** aparatchi#1 o‘z daily ro‘yxatidan homashyo_rezkachi#1 ning satrini olmoqchi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Kunlik kesim rol va ref bilan olinadi. GET 200 bo‘lsa ham boshqa roldagi satr ochilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-016

**metalayzer#1 → aparatchi#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Bitta kunda har xil profillar. A profilida boshqa rolga tegishli yozuv mavjud emas.

**When** aparatchi#1 o‘z daily ro‘yxatidan metalayzer#1 ning satrini olmoqchi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Kunlik kesim rol va ref bilan olinadi. GET 200 bo‘lsa ham boshqa roldagi satr ochilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-017

**chiqindi_qabulchi#1 → aparatchi#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Bitta kunda har xil profillar. A profilida boshqa rolga tegishli yozuv mavjud emas.

**When** aparatchi#1 o‘z daily ro‘yxatidan chiqindi_qabulchi#1 ning satrini olmoqchi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Kunlik kesim rol va ref bilan olinadi. GET 200 bo‘lsa ham boshqa roldagi satr ochilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-018

**tayyorlov_ishchisi#1 → aparatchi#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_ishchisi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Bitta kunda har xil profillar. A profilida boshqa rolga tegishli yozuv mavjud emas.

**When** aparatchi#1 o‘z daily ro‘yxatidan tayyorlov_ishchisi#1 ning satrini olmoqchi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Kunlik kesim rol va ref bilan olinadi. GET 200 bo‘lsa ham boshqa roldagi satr ochilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-019

**aparatchi#1 → rezka_master#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** rezka_master#1 daily orqali aparatchi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-020

**aparatchi#1 → homashyo_rezkachi#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** homashyo_rezkachi#1 daily orqali aparatchi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-021

**aparatchi#1 → metalayzer#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** metalayzer#1 daily orqali aparatchi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-022

**aparatchi#1 → chiqindi_qabulchi#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** chiqindi_qabulchi#1 daily orqali aparatchi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-023

**rezka_master#1 → homashyo_rezkachi#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** rezka_master#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** homashyo_rezkachi#1 daily orqali rezka_master#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-024

**rezka_master#1 → metalayzer#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** rezka_master#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** metalayzer#1 daily orqali rezka_master#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-025

**rezka_master#1 → chiqindi_qabulchi#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** rezka_master#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** chiqindi_qabulchi#1 daily orqali rezka_master#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-026

**homashyo_rezkachi#1 → rezka_master#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** rezka_master#1 daily orqali homashyo_rezkachi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-027

**homashyo_rezkachi#1 → metalayzer#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** metalayzer#1 daily orqali homashyo_rezkachi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-028

**homashyo_rezkachi#1 → chiqindi_qabulchi#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** chiqindi_qabulchi#1 daily orqali homashyo_rezkachi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-029

**metalayzer#1 → rezka_master#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** rezka_master#1 daily orqali metalayzer#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-030

**metalayzer#1 → homashyo_rezkachi#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** homashyo_rezkachi#1 daily orqali metalayzer#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-031

**metalayzer#1 → chiqindi_qabulchi#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** chiqindi_qabulchi#1 daily orqali metalayzer#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-032

**chiqindi_qabulchi#1 → rezka_master#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** rezka_master#1 daily orqali chiqindi_qabulchi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-033

**chiqindi_qabulchi#1 → homashyo_rezkachi#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** homashyo_rezkachi#1 daily orqali chiqindi_qabulchi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-034

**chiqindi_qabulchi#1 → metalayzer#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** metalayzer#1 daily orqali chiqindi_qabulchi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-035

**tayyorlov_ishchisi#1 → rezka_master#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_ishchisi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** rezka_master#1 daily orqali tayyorlov_ishchisi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-036

**tayyorlov_ishchisi#1 → homashyo_rezkachi#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_ishchisi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** homashyo_rezkachi#1 daily orqali tayyorlov_ishchisi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-037

**tayyorlov_ishchisi#1 → metalayzer#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_ishchisi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** metalayzer#1 daily orqali tayyorlov_ishchisi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-038

**tayyorlov_ishchisi#1 → chiqindi_qabulchi#1** · P1 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_ishchisi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. Kunlik chiqindi endpointi. Boshqa roldagi yozuv muallifi mavjud.

**When** chiqindi_qabulchi#1 daily orqali tayyorlov_ishchisi#1 ning shaxsiy yozuvini olishni so‘raydi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Ushbu so‘rovchi uchun boshqa rolning daily yozuvini o‘qitadigan yo‘l yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-039

**aparatchi#1 → tayyorlov_ishchisi#1** · P1 · NOT_COVERED · [F6](../inconsistencies/README.md#f6) · [Q24](../open-questions/README.md#q24)

**Given** aparatchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. I1 boshqa roldan shaxsiy hisobot olmoqchi.

**When** tayyorlov_ishchisi#1 kunlik chiqindi sahifasini ochadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — I uchun daily so‘rovining o‘zi middlewaredan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-040

**rezka_master#1 → tayyorlov_ishchisi#1** · P1 · NOT_COVERED · [F6](../inconsistencies/README.md#f6) · [Q24](../open-questions/README.md#q24)

**Given** rezka_master#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. I1 boshqa roldan shaxsiy hisobot olmoqchi.

**When** tayyorlov_ishchisi#1 kunlik chiqindi sahifasini ochadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — I uchun daily so‘rovining o‘zi middlewaredan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-041

**homashyo_rezkachi#1 → tayyorlov_ishchisi#1** · P1 · NOT_COVERED · [F6](../inconsistencies/README.md#f6) · [Q24](../open-questions/README.md#q24)

**Given** homashyo_rezkachi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. I1 boshqa roldan shaxsiy hisobot olmoqchi.

**When** tayyorlov_ishchisi#1 kunlik chiqindi sahifasini ochadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — I uchun daily so‘rovining o‘zi middlewaredan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-042

**metalayzer#1 → tayyorlov_ishchisi#1** · P1 · NOT_COVERED · [F6](../inconsistencies/README.md#f6) · [Q24](../open-questions/README.md#q24)

**Given** metalayzer#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. I1 boshqa roldan shaxsiy hisobot olmoqchi.

**When** tayyorlov_ishchisi#1 kunlik chiqindi sahifasini ochadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — I uchun daily so‘rovining o‘zi middlewaredan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-DAILYWASTE-043

**chiqindi_qabulchi#1 → tayyorlov_ishchisi#1** · P1 · NOT_COVERED · [F6](../inconsistencies/README.md#f6) · [Q24](../open-questions/README.md#q24)

**Given** chiqindi_qabulchi#1 kunlik hisobga kirishi mumkin bo‘lgan yozuv yaratgan. I1 boshqa roldan shaxsiy hisobot olmoqchi.

**When** tayyorlov_ishchisi#1 kunlik chiqindi sahifasini ochadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — I uchun daily so‘rovining o‘zi middlewaredan o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/daily`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#dailywaste).

Yaqin test — [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:303](../../../src/http/admin_route_tests/preparation_orders.rs#L303) · [`test · daily waste for ${role.name}` · worker_daily_waste_screen_test.dart:22](../../../../accord_mobile_v2/test/worker_daily_waste_screen_test.dart#L22). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## BIN

### Qutini ro‘yxatga olish va umumiy sikl

**Flutter va state** · [`build` · production_orders_state.dart:449](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L449) · [`build` · production_orders_state.dart:511](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L511) · [`_hasRezkaOrdersTab` · production_orders_state.dart:956](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L956) · [`build` · read_only_sheet.dart:692](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L692) · [`build` · waste_operator_screen.dart:27](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_operator_screen.dart#L27) · [`_refresh` · waste_operator_screen.dart:150](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_operator_screen.dart#L150) · [`_editBin` · waste_receiving_screen.dart:119](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_receiving_screen.dart#L119) · [`_receive` · waste_receiving_screen.dart:337](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_receiving_screen.dart#L337) · [`wasteBinDetail` · mobile_api_waste.dart:285](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L285) · [`registerWasteBin` · mobile_api_waste.dart:300](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L300) · [`assignWasteBin` · mobile_api_waste.dart:326](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L326)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/waste/bins` · `GET /v1/mobile/waste/bins/active` · `GET /v1/mobile/waste/bins/detail` · `GET /v1/mobile/waste/bins/history` · `GET /v1/mobile/waste/warehouses` · `GET /v1/mobile/waste/bins/options` · `POST /v1/mobile/waste/bins/register` · `POST /v1/mobile/waste/bins/configure` · `POST /v1/mobile/waste/bins/assign`

**Router** · [`routes` · waste.rs:28](../../../src/http/handlers/waste.rs#L28) · [`routes` · waste.rs:29](../../../src/http/handlers/waste.rs#L29) · [`routes` · waste.rs:30](../../../src/http/handlers/waste.rs#L30) · [`routes` · waste.rs:31](../../../src/http/handlers/waste.rs#L31) · [`routes` · waste.rs:38](../../../src/http/handlers/waste.rs#L38) · [`routes` · waste.rs:32](../../../src/http/handlers/waste.rs#L32) · [`routes` · waste.rs:33](../../../src/http/handlers/waste.rs#L33) · [`routes` · waste.rs:34](../../../src/http/handlers/waste.rs#L34) · [`routes` · waste.rs:35](../../../src/http/handlers/waste.rs#L35)

**Ruxsat** · A/T/H/M uchun tegishli huquq va real assigned apparatus. R handlerdagi ro‘yxatda bor, mobile middleware alohida to‘sadi. C/D inspeksiya, qabul faqat C.  Register/configure faqat C. Bo‘sh qutida apparatlar, nom, tara va toleransni o‘zgartirish mumkin.

**ERP, domen va saqlash** · [`operator_scope` · waste.rs:202](../../../src/http/handlers/waste.rs#L202) · [`operator_capability` · waste.rs:234](../../../src/http/handlers/waste.rs#L234) · [`is_receiver` · waste.rs:138](../../../src/http/handlers/waste.rs#L138) · [`receiver` · waste.rs:155](../../../src/http/handlers/waste.rs#L155) · [`routes` · mobile.rs:27](../../../src/http/router/mobile.rs#L27) · [`allows` · rezka_master.rs:28](../../../src/http/router/mobile/rezka_master.rs#L28) · [`login` · auth.rs:107](../../../src/http/handlers/auth.rs#L107) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`can_inspect_all` · waste.rs:146](../../../src/http/handlers/waste.rs#L146) · [`allows` · rezka_master.rs:77](../../../src/http/router/mobile/rezka_master.rs#L77) · [`detail` · waste.rs:359](../../../src/http/handlers/waste.rs#L359) · [`options` · waste.rs:405](../../../src/http/handlers/waste.rs#L405) · [`register` · waste.rs:434](../../../src/http/handlers/waste.rs#L434) · [`configure` · waste.rs:470](../../../src/http/handlers/waste.rs#L470) · [`validate_apparatuses` · operators.rs:250](../../../src/http/handlers/waste/operators.rs#L250) · [`assign` · waste.rs:501](../../../src/http/handlers/waste.rs#L501) · [`list_with_scope` · read.rs:376](../../../src/db/postgres_waste_bins/read.rs#L376) · [`operator_snapshot` · postgres_waste_bins.rs:109](../../../src/db/postgres_waste_bins.rs#L109) · [`normalized` · access.rs:12](../../../src/db/postgres_waste_bins/access.rs#L12) · [`register` · postgres_waste_bins.rs:268](../../../src/db/postgres_waste_bins.rs#L268) · [`configure` · postgres_waste_bins.rs:332](../../../src/db/postgres_waste_bins.rs#L332) · [`SQL · 0213_waste_bin_generated_codes` · 0213_waste_bin_generated_codes.sql:1](../../../migrations/postgres/0213_waste_bin_generated_codes.sql#L1) · [`assign` · postgres_waste_bins.rs:418](../../../src/db/postgres_waste_bins.rs#L418) · [`is_legacy_holder` · read.rs:102](../../../src/db/postgres_waste_bins/read.rs#L102) · [`SQL · 0208_waste_bins` · 0208_waste_bins.sql:30](../../../migrations/postgres/0208_waste_bins.sql#L30) · [`enforce_scope` · brigader.rs:29](../../../src/http/router/mobile/brigader.rs#L29) · [`enforce_scope` · brigader.rs:43](../../../src/http/router/mobile/brigader.rs#L43)

**Yaqin testlar** · [`test · the waste receiver has its own capability-gated system workspace` · waste_bins_test.dart:73](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) · [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:280](../../../tests/metalayzer_role.rs#L280) · [`waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` · waste_warehouse.rs:83](../../../tests/waste_warehouse.rs#L83) · [`receiver_can_configure_bins_with_apparatuses_and_no_operator_selection` · waste_bin_options.rs:119](../../../tests/waste_bin_options.rs#L119) · [`test · the API does not request operator options without a token and passes QR denial through` · waste_bins_test.dart:90](../../../../accord_mobile_v2/test/waste_bins_test.dart#L90) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-BIN-001](../operations/10-boyoq-va-chiqindi.md#cr-bin-001) | C1 → C1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-BIN-002](../operations/10-boyoq-va-chiqindi.md#cr-bin-002) | C1 → C2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BIN-003](../operations/10-boyoq-va-chiqindi.md#cr-bin-003) | A1 → C1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-BIN-004](../operations/10-boyoq-va-chiqindi.md#cr-bin-004) | C1 → A1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-BIN-005](../operations/10-boyoq-va-chiqindi.md#cr-bin-005) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-BIN-006](../operations/10-boyoq-va-chiqindi.md#cr-bin-006) | A1 → A2 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-BIN-007](../operations/10-boyoq-va-chiqindi.md#cr-bin-007) | A1 → A2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-BIN-008](../operations/10-boyoq-va-chiqindi.md#cr-bin-008) | C1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-009](../operations/10-boyoq-va-chiqindi.md#cr-bin-009) | C1 → H1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-010](../operations/10-boyoq-va-chiqindi.md#cr-bin-010) | C1 → M1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-011](../operations/10-boyoq-va-chiqindi.md#cr-bin-011) | C1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-012](../operations/10-boyoq-va-chiqindi.md#cr-bin-012) | C1 → H1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-013](../operations/10-boyoq-va-chiqindi.md#cr-bin-013) | C1 → M1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-014](../operations/10-boyoq-va-chiqindi.md#cr-bin-014) | A1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-015](../operations/10-boyoq-va-chiqindi.md#cr-bin-015) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-016](../operations/10-boyoq-va-chiqindi.md#cr-bin-016) | A1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-017](../operations/10-boyoq-va-chiqindi.md#cr-bin-017) | A1 → H1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-018](../operations/10-boyoq-va-chiqindi.md#cr-bin-018) | A1 → M1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-019](../operations/10-boyoq-va-chiqindi.md#cr-bin-019) | T1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-020](../operations/10-boyoq-va-chiqindi.md#cr-bin-020) | T1 → T1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-021](../operations/10-boyoq-va-chiqindi.md#cr-bin-021) | T1 → T2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-022](../operations/10-boyoq-va-chiqindi.md#cr-bin-022) | T1 → H1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-023](../operations/10-boyoq-va-chiqindi.md#cr-bin-023) | T1 → M1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-024](../operations/10-boyoq-va-chiqindi.md#cr-bin-024) | H1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-025](../operations/10-boyoq-va-chiqindi.md#cr-bin-025) | H1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-026](../operations/10-boyoq-va-chiqindi.md#cr-bin-026) | H1 → H1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-027](../operations/10-boyoq-va-chiqindi.md#cr-bin-027) | H1 → H2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-028](../operations/10-boyoq-va-chiqindi.md#cr-bin-028) | H1 → M1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-029](../operations/10-boyoq-va-chiqindi.md#cr-bin-029) | M1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-030](../operations/10-boyoq-va-chiqindi.md#cr-bin-030) | M1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-031](../operations/10-boyoq-va-chiqindi.md#cr-bin-031) | M1 → H1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-032](../operations/10-boyoq-va-chiqindi.md#cr-bin-032) | M1 → M1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-033](../operations/10-boyoq-va-chiqindi.md#cr-bin-033) | M1 → M2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BIN-034](../operations/10-boyoq-va-chiqindi.md#cr-bin-034) | C1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BIN-035](../operations/10-boyoq-va-chiqindi.md#cr-bin-035) | R1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BIN-036](../operations/10-boyoq-va-chiqindi.md#cr-bin-036) | R1 → R2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BIN-037](../operations/10-boyoq-va-chiqindi.md#cr-bin-037) | A1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BIN-038](../operations/10-boyoq-va-chiqindi.md#cr-bin-038) | C1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BIN-039](../operations/10-boyoq-va-chiqindi.md#cr-bin-039) | C1 → G1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BIN-040](../operations/10-boyoq-va-chiqindi.md#cr-bin-040) | C1 → D1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BIN-041](../operations/10-boyoq-va-chiqindi.md#cr-bin-041) | T1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BIN-042](../operations/10-boyoq-va-chiqindi.md#cr-bin-042) | H1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BIN-043](../operations/10-boyoq-va-chiqindi.md#cr-bin-043) | M1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BIN-044](../operations/10-boyoq-va-chiqindi.md#cr-bin-044) | R1 → A1 | NOT_APPLICABLE | NOT_APPLICABLE | UNKNOWN | UNKNOWN | UNKNOWN |
| [CR-BIN-045](../operations/10-boyoq-va-chiqindi.md#cr-bin-045) | R1 → T1 | NOT_APPLICABLE | NOT_APPLICABLE | UNKNOWN | UNKNOWN | UNKNOWN |
| [CR-BIN-046](../operations/10-boyoq-va-chiqindi.md#cr-bin-046) | R1 → H1 | NOT_APPLICABLE | NOT_APPLICABLE | UNKNOWN | UNKNOWN | UNKNOWN |
| [CR-BIN-047](../operations/10-boyoq-va-chiqindi.md#cr-bin-047) | R1 → M1 | NOT_APPLICABLE | NOT_APPLICABLE | UNKNOWN | UNKNOWN | UNKNOWN |
| [CR-BIN-048](../operations/10-boyoq-va-chiqindi.md#cr-bin-048) | R1 → C1 | NOT_APPLICABLE | NOT_APPLICABLE | UNKNOWN | UNKNOWN | UNKNOWN |

#### CR-BIN-001

**chiqindi_qabulchi#1 → chiqindi_qabulchi#1** · P0 · COVERED

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Bir xil register identifikatori va parametrlari.

**When** chiqindi_qabulchi#1 Register ni takrorlaydi.

**Then** QR o‘zgarmaydi. Bitta quti qaytadi, yana cycle ochilmaydi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/register`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#bin).

Aniq dalil — [`verify_bin_race_and_scope` · waste_warehouse.rs:432](../../../tests/waste_warehouse.rs#L432).

#### CR-BIN-002

**chiqindi_qabulchi#1 → chiqindi_qabulchi#2** · P0 · NOT_COVERED · [Q25](../open-questions/README.md#q25)

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Bo‘sh quti, ikkala C ham faol.

**When** chiqindi_qabulchi#2 quti nomi yoki apparatlarini yangilaydi.

**Then** Biznes qarori ochiq (Q25). Tekshiriladigan kod natijasi — Configure da dastlabki yaratuvchiga tenglik yo‘q. Yangi qoidalar kelgusi cycle uchun amal qiladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** C2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/configure`

**Talab asosi** · Ochiq qaror Q25. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`test · the waste receiver has its own capability-gated system workspace` · waste_bins_test.dart:73](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) · [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:280](../../../tests/metalayzer_role.rs#L280). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BIN-003

**aparatchi#1 → chiqindi_qabulchi#1** · P0 · COVERED

**Given** aparatchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Open cycle bor.

**When** chiqindi_qabulchi#1 tarani o‘zgartiradi.

**Then** Tara, tolerans va access o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/configure`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#bin).

Aniq dalil — [`waste_bin_lifecycle` · tests.rs:216](../../../src/db/postgres_waste_bins/tests.rs#L216).

#### CR-BIN-004

**chiqindi_qabulchi#1 → aparatchi#1** · P0 · COVERED

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Uskuna qutida ruxsatli.

**When** aparatchi#1 shu apparatga qutini biriktiradi.

**Then** Yangi sikl ochiladi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#bin).

Aniq dalil — [`waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` · waste_warehouse.rs:221](../../../tests/waste_warehouse.rs#L221).

#### CR-BIN-005

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Bitta apparat va o‘sha open quti.

**When** aparatchi#1 shu apparatga qutini biriktiradi.

**Then** Qayta biriktirish oldingi egani almashtirmaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#bin).

Aniq dalil — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-006

**aparatchi#1 → aparatchi#2** · P0 · COVERED

**Given** aparatchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Bitta apparat va o‘sha open quti.

**When** aparatchi#2 shu apparatga qutini biriktiradi.

**Then** Qayta biriktirish oldingi egani almashtirmaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#bin).

Aniq dalil — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-007

**aparatchi#1 → aparatchi#2** · P0 · COVERED

**Given** aparatchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni quti boshqa apparatda ochiq yoki shu apparatda boshqa quti band.

**When** aparatchi#2 shu apparatga qutini biriktiradi.

**Then** Konflikt. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#bin).

Aniq dalil — [`waste_bin_lifecycle` · tests.rs:222](../../../src/db/postgres_waste_bins/tests.rs#L222).

#### CR-BIN-008

**chiqindi_qabulchi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Profil va qutiga shu apparat berilgan.

**When** tayyorlov_masteri#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Route testida store gacha yetadi. 503 saqlash muvaffaqiyati sifatida olinmadi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:430](../../../tests/metalayzer_role.rs#L430).

#### CR-BIN-009

**chiqindi_qabulchi#1 → homashyo_rezkachi#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Profil va qutiga shu apparat berilgan.

**When** homashyo_rezkachi#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Route testida store gacha yetadi. 503 saqlash muvaffaqiyati sifatida olinmadi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:430](../../../tests/metalayzer_role.rs#L430).

#### CR-BIN-010

**chiqindi_qabulchi#1 → metalayzer#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Profil va qutiga shu apparat berilgan.

**When** metalayzer#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Route testida store gacha yetadi. 503 saqlash muvaffaqiyati sifatida olinmadi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:430](../../../tests/metalayzer_role.rs#L430).

#### CR-BIN-011

**chiqindi_qabulchi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Boshqa, berilmagan apparat.

**When** tayyorlov_masteri#1 begona apparatdagi active qutini o‘qiydi.

**Then** 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/bins/active`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:434](../../../tests/metalayzer_role.rs#L434).

#### CR-BIN-012

**chiqindi_qabulchi#1 → homashyo_rezkachi#1** · P0 · PARTIALLY_COVERED

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Boshqa, berilmagan apparat.

**When** homashyo_rezkachi#1 begona apparatdagi active qutini o‘qiydi.

**Then** 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/bins/active`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:434](../../../tests/metalayzer_role.rs#L434).

#### CR-BIN-013

**chiqindi_qabulchi#1 → metalayzer#1** · P0 · PARTIALLY_COVERED

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Boshqa, berilmagan apparat.

**When** metalayzer#1 begona apparatdagi active qutini o‘qiydi.

**Then** 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/bins/active`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:434](../../../tests/metalayzer_role.rs#L434).

#### CR-BIN-014

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** aparatchi#1 shu apparatga qutini biriktiradi.

**Then** Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-015

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** aparatchi#2 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-016

**aparatchi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** tayyorlov_masteri#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-017

**aparatchi#1 → homashyo_rezkachi#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** homashyo_rezkachi#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-018

**aparatchi#1 → metalayzer#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** metalayzer#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-019

**tayyorlov_masteri#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_masteri#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** aparatchi#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-020

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** tayyorlov_masteri#1 shu apparatga qutini biriktiradi.

**Then** Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-021

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_masteri#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** tayyorlov_masteri#2 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-022

**tayyorlov_masteri#1 → homashyo_rezkachi#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_masteri#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** homashyo_rezkachi#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-023

**tayyorlov_masteri#1 → metalayzer#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_masteri#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** metalayzer#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-024

**homashyo_rezkachi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** aparatchi#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-025

**homashyo_rezkachi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** tayyorlov_masteri#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-026

**homashyo_rezkachi#1 → homashyo_rezkachi#1** · P0 · PARTIALLY_COVERED

**Given** homashyo_rezkachi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** homashyo_rezkachi#1 shu apparatga qutini biriktiradi.

**Then** Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-027

**homashyo_rezkachi#1 → homashyo_rezkachi#2** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** homashyo_rezkachi#2 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** H2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-028

**homashyo_rezkachi#1 → metalayzer#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** metalayzer#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-029

**metalayzer#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** aparatchi#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-030

**metalayzer#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** tayyorlov_masteri#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-031

**metalayzer#1 → homashyo_rezkachi#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** homashyo_rezkachi#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-032

**metalayzer#1 → metalayzer#1** · P0 · PARTIALLY_COVERED

**Given** metalayzer#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** metalayzer#1 shu apparatga qutini biriktiradi.

**Then** Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-033

**metalayzer#1 → metalayzer#2** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 tegishli qutini sozlagan yoki apparatda ochgan. Ayni open qutiga ruxsatli operatorlar, rollar almashishi.

**When** metalayzer#2 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Handler capability va canonical assignment, DB current_cycle va access bilan cheklaydi. Aynan o‘sha open cycle qaytadi yoki bo‘sh quti uchun yangi cycle ochiladi. opened_by avvalgi shaxsda qoladi. Joriy apparat operatorlari quti va o‘z pending yozuvlarini ochadi.

**Amal ijrochisi** M2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:536](../../../tests/waste_warehouse.rs#L536).

#### CR-BIN-034

**chiqindi_qabulchi#1 → rezka_master#1** · P0 · NOT_COVERED · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Faol Cut va assigned apparat. V2 workerMode da quti tugmasi ochiladi.

**When** rezka_master#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R ning /waste/bins/active va assign yo‘llari mobile allowlist da yo‘q. Handler R ni tanisa ham 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`test · the waste receiver has its own capability-gated system workspace` · waste_bins_test.dart:73](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) · [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:280](../../../tests/metalayzer_role.rs#L280). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BIN-035

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** rezka_master#1 tegishli qutini sozlagan yoki apparatda ochgan. Faol Cut va assigned apparat. V2 workerMode da quti tugmasi ochiladi.

**When** rezka_master#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R ning /waste/bins/active va assign yo‘llari mobile allowlist da yo‘q. Handler R ni tanisa ham 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`test · the waste receiver has its own capability-gated system workspace` · waste_bins_test.dart:73](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) · [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:280](../../../tests/metalayzer_role.rs#L280). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BIN-036

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** rezka_master#1 tegishli qutini sozlagan yoki apparatda ochgan. Faol Cut va assigned apparat. V2 workerMode da quti tugmasi ochiladi.

**When** rezka_master#2 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R ning /waste/bins/active va assign yo‘llari mobile allowlist da yo‘q. Handler R ni tanisa ham 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`test · the waste receiver has its own capability-gated system workspace` · waste_bins_test.dart:73](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) · [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:280](../../../tests/metalayzer_role.rs#L280). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BIN-037

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** aparatchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Faol Cut va assigned apparat. V2 workerMode da quti tugmasi ochiladi.

**When** rezka_master#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R ning /waste/bins/active va assign yo‘llari mobile allowlist da yo‘q. Handler R ni tanisa ham 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`test · the waste receiver has its own capability-gated system workspace` · waste_bins_test.dart:73](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) · [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:280](../../../tests/metalayzer_role.rs#L280). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BIN-038

**chiqindi_qabulchi#1 → tayyorlov_ishchisi#1** · P0 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Qutini operator sifatida assign qilish so‘raldi.

**When** tayyorlov_ishchisi#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Inspeksiya yoki bichim rolidan operatorda yozish kelib chiqmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`test · the waste receiver has its own capability-gated system workspace` · waste_bins_test.dart:73](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) · [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:280](../../../tests/metalayzer_role.rs#L280). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BIN-039

**chiqindi_qabulchi#1 → brigader#1** · P0 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Qutini operator sifatida assign qilish so‘raldi.

**When** brigader#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Inspeksiya yoki bichim rolidan operatorda yozish kelib chiqmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`test · the waste receiver has its own capability-gated system workspace` · waste_bins_test.dart:73](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) · [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:280](../../../tests/metalayzer_role.rs#L280). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BIN-040

**chiqindi_qabulchi#1 → admin#1** · P0 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 tegishli qutini sozlagan yoki apparatda ochgan. Qutini operator sifatida assign qilish so‘raldi.

**When** admin#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Inspeksiya yoki bichim rolidan operatorda yozish kelib chiqmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`test · the waste receiver has its own capability-gated system workspace` · waste_bins_test.dart:73](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) · [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:280](../../../tests/metalayzer_role.rs#L280). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BIN-041

**tayyorlov_masteri#1 → rezka_master#1** · P0 · NOT_COVERED · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** tayyorlov_masteri#1 tegishli qutini sozlagan yoki apparatda ochgan. Cut da qutidan foydalanishga ehtiyoj bor.

**When** rezka_master#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R uchun /waste yo‘li handlerdan oldin to‘xtaydi. Oldingi ishchining sikli o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`test · the waste receiver has its own capability-gated system workspace` · waste_bins_test.dart:73](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) · [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:280](../../../tests/metalayzer_role.rs#L280). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BIN-042

**homashyo_rezkachi#1 → rezka_master#1** · P0 · NOT_COVERED · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** homashyo_rezkachi#1 tegishli qutini sozlagan yoki apparatda ochgan. Cut da qutidan foydalanishga ehtiyoj bor.

**When** rezka_master#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R uchun /waste yo‘li handlerdan oldin to‘xtaydi. Oldingi ishchining sikli o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`test · the waste receiver has its own capability-gated system workspace` · waste_bins_test.dart:73](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) · [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:280](../../../tests/metalayzer_role.rs#L280). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BIN-043

**metalayzer#1 → rezka_master#1** · P0 · NOT_COVERED · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** metalayzer#1 tegishli qutini sozlagan yoki apparatda ochgan. Cut da qutidan foydalanishga ehtiyoj bor.

**When** rezka_master#1 shu apparatga qutini biriktiradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R uchun /waste yo‘li handlerdan oldin to‘xtaydi. Oldingi ishchining sikli o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`test · the waste receiver has its own capability-gated system workspace` · waste_bins_test.dart:73](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) · [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:280](../../../tests/metalayzer_role.rs#L280). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BIN-044

**rezka_master#1 → aparatchi#1** · P0 · UNKNOWN

**Given** rezka_master#1 tegishli qutini sozlagan yoki apparatda ochgan. Oldingi operator R aynan mobil quti so‘rovi bilan sikl ochishi talab qilingan.

**When** aparatchi#1 R1 shu mobil yo‘l bilan ochgan siklni so‘raydi.

**Then** R ning dastlabki amali filtrdan o‘tmaydi. Unga tegishli siklning boshqa qonuniy manbasi isbotlanmadi. R mobil yo‘li bilan ochgan sikl yo‘q. Mavjud qutini boshqa xodim ochgan holat alohida.

**Amal ijrochisi** A1 · **Avval** R uchun dastlabki mobil qadam yo‘q · **Keyin** NOT_APPLICABLE.

**So‘rov** · `oldingi amaldan o‘tmaydi` · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Dastlabki mobil qadam bloklangan. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`test · the waste receiver has its own capability-gated system workspace` · waste_bins_test.dart:73](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) · [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:280](../../../tests/metalayzer_role.rs#L280).

#### CR-BIN-045

**rezka_master#1 → tayyorlov_masteri#1** · P0 · UNKNOWN

**Given** rezka_master#1 tegishli qutini sozlagan yoki apparatda ochgan. Oldingi operator R aynan mobil quti so‘rovi bilan sikl ochishi talab qilingan.

**When** tayyorlov_masteri#1 R1 shu mobil yo‘l bilan ochgan siklni so‘raydi.

**Then** R ning dastlabki amali filtrdan o‘tmaydi. Unga tegishli siklning boshqa qonuniy manbasi isbotlanmadi. R mobil yo‘li bilan ochgan sikl yo‘q. Mavjud qutini boshqa xodim ochgan holat alohida.

**Amal ijrochisi** T1 · **Avval** R uchun dastlabki mobil qadam yo‘q · **Keyin** NOT_APPLICABLE.

**So‘rov** · `oldingi amaldan o‘tmaydi` · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Dastlabki mobil qadam bloklangan. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`test · the waste receiver has its own capability-gated system workspace` · waste_bins_test.dart:73](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) · [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:280](../../../tests/metalayzer_role.rs#L280).

#### CR-BIN-046

**rezka_master#1 → homashyo_rezkachi#1** · P0 · UNKNOWN

**Given** rezka_master#1 tegishli qutini sozlagan yoki apparatda ochgan. Oldingi operator R aynan mobil quti so‘rovi bilan sikl ochishi talab qilingan.

**When** homashyo_rezkachi#1 R1 shu mobil yo‘l bilan ochgan siklni so‘raydi.

**Then** R ning dastlabki amali filtrdan o‘tmaydi. Unga tegishli siklning boshqa qonuniy manbasi isbotlanmadi. R mobil yo‘li bilan ochgan sikl yo‘q. Mavjud qutini boshqa xodim ochgan holat alohida.

**Amal ijrochisi** H1 · **Avval** R uchun dastlabki mobil qadam yo‘q · **Keyin** NOT_APPLICABLE.

**So‘rov** · `oldingi amaldan o‘tmaydi` · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Dastlabki mobil qadam bloklangan. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`test · the waste receiver has its own capability-gated system workspace` · waste_bins_test.dart:73](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) · [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:280](../../../tests/metalayzer_role.rs#L280).

#### CR-BIN-047

**rezka_master#1 → metalayzer#1** · P0 · UNKNOWN

**Given** rezka_master#1 tegishli qutini sozlagan yoki apparatda ochgan. Oldingi operator R aynan mobil quti so‘rovi bilan sikl ochishi talab qilingan.

**When** metalayzer#1 R1 shu mobil yo‘l bilan ochgan siklni so‘raydi.

**Then** R ning dastlabki amali filtrdan o‘tmaydi. Unga tegishli siklning boshqa qonuniy manbasi isbotlanmadi. R mobil yo‘li bilan ochgan sikl yo‘q. Mavjud qutini boshqa xodim ochgan holat alohida.

**Amal ijrochisi** M1 · **Avval** R uchun dastlabki mobil qadam yo‘q · **Keyin** NOT_APPLICABLE.

**So‘rov** · `oldingi amaldan o‘tmaydi` · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Dastlabki mobil qadam bloklangan. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`test · the waste receiver has its own capability-gated system workspace` · waste_bins_test.dart:73](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) · [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:280](../../../tests/metalayzer_role.rs#L280).

#### CR-BIN-048

**rezka_master#1 → chiqindi_qabulchi#1** · P0 · UNKNOWN

**Given** rezka_master#1 tegishli qutini sozlagan yoki apparatda ochgan. Oldingi operator R aynan mobil quti so‘rovi bilan sikl ochishi talab qilingan.

**When** chiqindi_qabulchi#1 R1 shu mobil yo‘l bilan ochgan siklni so‘raydi.

**Then** R ning dastlabki amali filtrdan o‘tmaydi. Unga tegishli siklning boshqa qonuniy manbasi isbotlanmadi. R mobil yo‘li bilan ochgan sikl yo‘q. Mavjud qutini boshqa xodim ochgan holat alohida.

**Amal ijrochisi** C1 · **Avval** R uchun dastlabki mobil qadam yo‘q · **Keyin** NOT_APPLICABLE.

**So‘rov** · `oldingi amaldan o‘tmaydi` · `GET /v1/mobile/waste/bins/active` · `POST /v1/mobile/waste/bins/assign`

**Talab asosi** · Dastlabki mobil qadam bloklangan. [Yo‘l va funksiyalar](#bin).

Yaqin test — [`test · the waste receiver has its own capability-gated system workspace` · waste_bins_test.dart:73](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) · [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:280](../../../tests/metalayzer_role.rs#L280).


## WENTRY

### Ishlab chiqarish chiqindisi va pending yozuv

**Flutter va state** · [`_refresh` · waste_operator_screen.dart:150](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_operator_screen.dart#L150) · [`build` · waste_operator_screen.dart:27](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_operator_screen.dart#L27) · [`build` · production_orders_state.dart:511](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L511) · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`reconcileWasteEntries` · mobile_api_waste.dart:344](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L344) · [`adminBosmaAstatkaReport` · mobile_api_admin_bosma_astatka.dart:85](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_bosma_astatka.dart#L85) · [`adminLaminatsiyaAstatkaReport` · mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart:420](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart#L420) · [`adminLaminationAstatkaSnapshot` · mobile_api_admin_layer_remainders.dart:404](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_layer_remainders.dart#L404) · [`adminRezkaAstatkaSnapshot` · mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_02.dart:40](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_02.dart#L40) · [`adminRezkaAstatkaReport` · mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_02.dart:170](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_02.dart#L170)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka` · `POST /v1/mobile/waste/bins/reconcile`

**Router** · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178) · [`production_routes` · production.rs:186](../../../src/http/router/mobile/admin_route_parts/production.rs#L186) · [`production_routes` · production.rs:190](../../../src/http/router/mobile/admin_route_parts/production.rs#L190) · [`production_routes` · production.rs:206](../../../src/http/router/mobile/admin_route_parts/production.rs#L206) · [`routes` · waste.rs:37](../../../src/http/handlers/waste.rs#L37)

**Ruxsat** · A/T/H/M uchun tegishli huquq va real assigned apparatus. R handlerdagi ro‘yxatda bor, mobile middleware alohida to‘sadi. C/D inspeksiya, qabul faqat C.  Hisobot entry kaliti production, actor role/ref va request_id. Reconcile apparat, cycle va entry egasini tekshiradi.

**ERP, domen va saqlash** · [`operator_scope` · waste.rs:202](../../../src/http/handlers/waste.rs#L202) · [`operator_capability` · waste.rs:234](../../../src/http/handlers/waste.rs#L234) · [`reconcile` · entries.rs:213](../../../src/db/postgres_waste_bins/entries.rs#L213) · [`production_map_queue_action` · queue_actions.rs:176](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L176) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`reconcile` · waste.rs:560](../../../src/http/handlers/waste.rs#L560) · [`record_progress` · waste.rs:10](../../../src/db/postgres_production_map/waste.rs#L10) · [`record_astatka` · waste.rs:48](../../../src/db/postgres_production_map/waste.rs#L48) · [`previously_recorded` · entries.rs:45](../../../src/db/postgres_waste_bins/entries.rs#L45) · [`record_production_waste` · entries.rs:77](../../../src/db/postgres_waste_bins/entries.rs#L77) · [`cover_manual` · entries.rs:142](../../../src/db/postgres_waste_bins/entries.rs#L142) · [`SQL · 0208_waste_bins` · 0208_waste_bins.sql:57](../../../migrations/postgres/0208_waste_bins.sql#L57) · [`reconcile` · entries.rs:181](../../../src/db/postgres_waste_bins/entries.rs#L181) · [`reconcile` · entries.rs:210](../../../src/db/postgres_waste_bins/entries.rs#L210) · [`reconcile` · entries.rs:234](../../../src/db/postgres_waste_bins/entries.rs#L234) · [`enforce_scope` · brigader.rs:29](../../../src/http/router/mobile/brigader.rs#L29) · [`allows` · rezka_master.rs:28](../../../src/http/router/mobile/rezka_master.rs#L28) · [`routes` · mobile.rs:27](../../../src/http/router/mobile.rs#L27) · [`enforce_scope` · brigader.rs:43](../../../src/http/router/mobile/brigader.rs#L43)

**Yaqin testlar** · [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24) · [`test · operator attaches reported waste and swaps the bin` · waste_bins_test.dart:310](../../../../accord_mobile_v2/test/waste_bins_test.dart#L310)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-WENTRY-001](../operations/10-boyoq-va-chiqindi.md#cr-wentry-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-WENTRY-002](../operations/10-boyoq-va-chiqindi.md#cr-wentry-002) | A1 → A2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-WENTRY-003](../operations/10-boyoq-va-chiqindi.md#cr-wentry-003) | A1 → A2 → A1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-WENTRY-004](../operations/10-boyoq-va-chiqindi.md#cr-wentry-004) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-WENTRY-005](../operations/10-boyoq-va-chiqindi.md#cr-wentry-005) | A1 → A2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WENTRY-006](../operations/10-boyoq-va-chiqindi.md#cr-wentry-006) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-007](../operations/10-boyoq-va-chiqindi.md#cr-wentry-007) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-008](../operations/10-boyoq-va-chiqindi.md#cr-wentry-008) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-009](../operations/10-boyoq-va-chiqindi.md#cr-wentry-009) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-010](../operations/10-boyoq-va-chiqindi.md#cr-wentry-010) | T1 → T1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WENTRY-011](../operations/10-boyoq-va-chiqindi.md#cr-wentry-011) | H1 → H1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WENTRY-012](../operations/10-boyoq-va-chiqindi.md#cr-wentry-012) | M1 → M1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WENTRY-013](../operations/10-boyoq-va-chiqindi.md#cr-wentry-013) | R1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-014](../operations/10-boyoq-va-chiqindi.md#cr-wentry-014) | R1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-015](../operations/10-boyoq-va-chiqindi.md#cr-wentry-015) | A1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-016](../operations/10-boyoq-va-chiqindi.md#cr-wentry-016) | A1 → H1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-017](../operations/10-boyoq-va-chiqindi.md#cr-wentry-017) | A1 → M1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-018](../operations/10-boyoq-va-chiqindi.md#cr-wentry-018) | T1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-019](../operations/10-boyoq-va-chiqindi.md#cr-wentry-019) | T1 → T2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-020](../operations/10-boyoq-va-chiqindi.md#cr-wentry-020) | T1 → H1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-021](../operations/10-boyoq-va-chiqindi.md#cr-wentry-021) | T1 → M1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-022](../operations/10-boyoq-va-chiqindi.md#cr-wentry-022) | H1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-023](../operations/10-boyoq-va-chiqindi.md#cr-wentry-023) | H1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-024](../operations/10-boyoq-va-chiqindi.md#cr-wentry-024) | H1 → H2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-025](../operations/10-boyoq-va-chiqindi.md#cr-wentry-025) | H1 → M1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-026](../operations/10-boyoq-va-chiqindi.md#cr-wentry-026) | M1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-027](../operations/10-boyoq-va-chiqindi.md#cr-wentry-027) | M1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-028](../operations/10-boyoq-va-chiqindi.md#cr-wentry-028) | M1 → H1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-029](../operations/10-boyoq-va-chiqindi.md#cr-wentry-029) | M1 → M2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-030](../operations/10-boyoq-va-chiqindi.md#cr-wentry-030) | R1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-031](../operations/10-boyoq-va-chiqindi.md#cr-wentry-031) | R1 → H1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-032](../operations/10-boyoq-va-chiqindi.md#cr-wentry-032) | R1 → M1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-033](../operations/10-boyoq-va-chiqindi.md#cr-wentry-033) | T1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-034](../operations/10-boyoq-va-chiqindi.md#cr-wentry-034) | H1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WENTRY-035](../operations/10-boyoq-va-chiqindi.md#cr-wentry-035) | M1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-WENTRY-001

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 hisobotda shu apparatga chiqindi kiritgan. Quti yo‘q paytdagi pending, endi ochiq.

**When** aparatchi#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Tanlanmagan 3 kg pending da qoladi. Faqat tanlangan mos entry bir marta cycle ga yoziladi. Kutilgan kg va pending ro‘yxat yangilanadi. Operatorlar detailni, C keyingi tortishdan avval umumiy miqdorni tekshiradi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#wentry).

Aniq dalil — [`waste_bin_lifecycle` · tests.rs:252](../../../src/db/postgres_waste_bins/tests.rs#L252).

#### CR-WENTRY-002

**aparatchi#1 → aparatchi#2** · P0 · COVERED

**Given** aparatchi#1 hisobotda shu apparatga chiqindi kiritgan. Ikkalasi bir xil apparatda, lekin entry A1 niki.

**When** aparatchi#2 pending entry ni ochiq qutiga qo‘shadi.

**Then** A2 ning qutini ushlab turishi A1 yozuvini reconcile qilishga yetmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** yozuv muallifi A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#wentry).

Aniq dalil — [`waste_bin_lifecycle` · tests.rs:242](../../../src/db/postgres_waste_bins/tests.rs#L242).

#### CR-WENTRY-003

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 hisobotda shu apparatga chiqindi kiritgan. A1 pending yaratdi. A2 apparatda sikl ochdi.

**When** aparatchi#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** A1 o‘z pending ini shu cycle ga qo‘shadi. Faqat tanlangan mos entry bir marta cycle ga yoziladi. Kutilgan kg va pending ro‘yxat yangilanadi. Operatorlar detailni, C keyingi tortishdan avval umumiy miqdorni tekshiradi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#wentry).

Aniq dalil — [`waste_bin_lifecycle` · tests.rs:249](../../../src/db/postgres_waste_bins/tests.rs#L249).

#### CR-WENTRY-004

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 hisobotda shu apparatga chiqindi kiritgan. Open qutida bir xil 12 kg production report ikki marta.

**When** aparatchi#1 ayni report ni qaytaradi.

**Then** Jami 12 kg. Bir entry. Manual qoplashda order, apparat, actor va session mosligi saqlanadi. Operatorlar detailni, C keyingi tortishdan avval umumiy miqdorni tekshiradi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#wentry).

Aniq dalil — [`waste_bin_lifecycle` · tests.rs:238](../../../src/db/postgres_waste_bins/tests.rs#L238).

#### CR-WENTRY-005

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 hisobotda shu apparatga chiqindi kiritgan. Ikkalasi ochiq qutiga o‘z yozuvini kiritgan.

**When** aparatchi#2 siklning umumiy massasini tekshiradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — 3.25 + 1.75 = 5 kg. Har bir sabab va actor alohida. Ikki yozuv bitta expected ga kiradi. Kunlik ajratish ref bilan. Operatorlar detailni, C keyingi tortishdan avval umumiy miqdorni tekshiradi.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:560](../../../tests/waste_warehouse.rs#L560).

#### CR-WENTRY-006

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q10](../open-questions/README.md#q10)

**Given** aparatchi#1 hisobotda shu apparatga chiqindi kiritgan. Cut da boshqa operator avvalgi hisobotdagi request_id bilan yana action jo‘natdi.

**When** aparatchi#2 shu report qiymatini yana yuboradi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Entry kalitida actor ham bor. Yuqoridagi session va idempotency tekshiruvi muhim. Eski session bo‘lsa action rad etilishi, yangi qonuniy progress bo‘lsa aynan bitta yangi entry yaratilishi tekshirilsin. Operatorlar detailni, C keyingi tortishdan avval umumiy miqdorni tekshiradi.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Ochiq qaror Q10. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`waste_bin_lifecycle` · tests.rs:238](../../../src/db/postgres_waste_bins/tests.rs#L238). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-007

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q10](../open-questions/README.md#q10)

**Given** aparatchi#1 hisobotda shu apparatga chiqindi kiritgan. Cut da boshqa operator avvalgi hisobotdagi request_id bilan yana action jo‘natdi.

**When** rezka_master#1 shu report qiymatini yana yuboradi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Entry kalitida actor ham bor. Yuqoridagi session va idempotency tekshiruvi muhim. Eski session bo‘lsa action rad etilishi, yangi qonuniy progress bo‘lsa aynan bitta yangi entry yaratilishi tekshirilsin. Operatorlar detailni, C keyingi tortishdan avval umumiy miqdorni tekshiradi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Ochiq qaror Q10. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`waste_bin_lifecycle` · tests.rs:238](../../../src/db/postgres_waste_bins/tests.rs#L238). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-008

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q10](../open-questions/README.md#q10)

**Given** rezka_master#1 hisobotda shu apparatga chiqindi kiritgan. Cut da boshqa operator avvalgi hisobotdagi request_id bilan yana action jo‘natdi.

**When** aparatchi#1 shu report qiymatini yana yuboradi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Entry kalitida actor ham bor. Yuqoridagi session va idempotency tekshiruvi muhim. Eski session bo‘lsa action rad etilishi, yangi qonuniy progress bo‘lsa aynan bitta yangi entry yaratilishi tekshirilsin. Operatorlar detailni, C keyingi tortishdan avval umumiy miqdorni tekshiradi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Ochiq qaror Q10. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`waste_bin_lifecycle` · tests.rs:238](../../../src/db/postgres_waste_bins/tests.rs#L238). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-009

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [Q10](../open-questions/README.md#q10)

**Given** rezka_master#1 hisobotda shu apparatga chiqindi kiritgan. Cut da boshqa operator avvalgi hisobotdagi request_id bilan yana action jo‘natdi.

**When** rezka_master#2 shu report qiymatini yana yuboradi.

**Then** Biznes qarori ochiq (Q10). Tekshiriladigan kod natijasi — Entry kalitida actor ham bor. Yuqoridagi session va idempotency tekshiruvi muhim. Eski session bo‘lsa action rad etilishi, yangi qonuniy progress bo‘lsa aynan bitta yangi entry yaratilishi tekshirilsin. Operatorlar detailni, C keyingi tortishdan avval umumiy miqdorni tekshiradi.

**Amal ijrochisi** R2 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action` · `POST /v1/mobile/admin/production-maps/bosma-astatka` · `POST /v1/mobile/admin/production-maps/laminatsiya-astatka` · `POST /v1/mobile/admin/production-maps/rezka-astatka`

**Talab asosi** · Ochiq qaror Q10. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`waste_bin_lifecycle` · tests.rs:238](../../../src/db/postgres_waste_bins/tests.rs#L238). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-010

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 hisobotda shu apparatga chiqindi kiritgan. Operator scope mos. O‘ziga tegishli pending yozuv mavjudligi ham talab qilinadi.

**When** tayyorlov_masteri#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Bu rollar uchun production manbadan entry paydo bo‘lishi alohida isbotlanmagan. Faqat tanlangan mos entry bir marta cycle ga yoziladi. Kutilgan kg va pending ro‘yxat yangilanadi. Operatorlar detailni, C keyingi tortishdan avval umumiy miqdorni tekshiradi.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal T1.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`waste_bin_lifecycle` · tests.rs:242](../../../src/db/postgres_waste_bins/tests.rs#L242).

#### CR-WENTRY-011

**homashyo_rezkachi#1 → homashyo_rezkachi#1** · P0 · PARTIALLY_COVERED

**Given** homashyo_rezkachi#1 hisobotda shu apparatga chiqindi kiritgan. Operator scope mos. O‘ziga tegishli pending yozuv mavjudligi ham talab qilinadi.

**When** homashyo_rezkachi#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Bu rollar uchun production manbadan entry paydo bo‘lishi alohida isbotlanmagan. Faqat tanlangan mos entry bir marta cycle ga yoziladi. Kutilgan kg va pending ro‘yxat yangilanadi. Operatorlar detailni, C keyingi tortishdan avval umumiy miqdorni tekshiradi.

**Amal ijrochisi** H1 · **Avval** oldingi yozuv yoki obyekt H1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal H1.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`waste_bin_lifecycle` · tests.rs:242](../../../src/db/postgres_waste_bins/tests.rs#L242).

#### CR-WENTRY-012

**metalayzer#1 → metalayzer#1** · P0 · PARTIALLY_COVERED

**Given** metalayzer#1 hisobotda shu apparatga chiqindi kiritgan. Operator scope mos. O‘ziga tegishli pending yozuv mavjudligi ham talab qilinadi.

**When** metalayzer#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Bu rollar uchun production manbadan entry paydo bo‘lishi alohida isbotlanmagan. Faqat tanlangan mos entry bir marta cycle ga yoziladi. Kutilgan kg va pending ro‘yxat yangilanadi. Operatorlar detailni, C keyingi tortishdan avval umumiy miqdorni tekshiradi.

**Amal ijrochisi** M1 · **Avval** oldingi yozuv yoki obyekt M1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal M1.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`waste_bin_lifecycle` · tests.rs:242](../../../src/db/postgres_waste_bins/tests.rs#L242).

#### CR-WENTRY-013

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** rezka_master#1 hisobotda shu apparatga chiqindi kiritgan. R ning entry si. R uchun route yopiq, A uchun owner boshqa.

**When** rezka_master#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — Reconcile to‘sig‘i. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-014

**rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q24](../open-questions/README.md#q24)

**Given** rezka_master#1 hisobotda shu apparatga chiqindi kiritgan. R ning entry si. R uchun route yopiq, A uchun owner boshqa.

**When** aparatchi#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — Reconcile to‘sig‘i. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** yozuv muallifi R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-015

**aparatchi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED

**Given** aparatchi#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun aparatchi#1 ga tegishli valid pending yozuv mavjud. tayyorlov_masteri#1 tegishli operator, ammo boshqa role/ref.

**When** tayyorlov_masteri#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** yozuv muallifi A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-016

**aparatchi#1 → homashyo_rezkachi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun aparatchi#1 ga tegishli valid pending yozuv mavjud. homashyo_rezkachi#1 tegishli operator, ammo boshqa role/ref.

**When** homashyo_rezkachi#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** yozuv muallifi A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-017

**aparatchi#1 → metalayzer#1** · P0 · NOT_COVERED

**Given** aparatchi#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun aparatchi#1 ga tegishli valid pending yozuv mavjud. metalayzer#1 tegishli operator, ammo boshqa role/ref.

**When** metalayzer#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** yozuv muallifi A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-018

**tayyorlov_masteri#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** tayyorlov_masteri#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun tayyorlov_masteri#1 ga tegishli valid pending yozuv mavjud. aparatchi#1 tegishli operator, ammo boshqa role/ref.

**When** aparatchi#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** yozuv muallifi T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-019

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · NOT_COVERED

**Given** tayyorlov_masteri#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun tayyorlov_masteri#1 ga tegishli valid pending yozuv mavjud. tayyorlov_masteri#2 tegishli operator, ammo boshqa role/ref.

**When** tayyorlov_masteri#2 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** yozuv muallifi T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-020

**tayyorlov_masteri#1 → homashyo_rezkachi#1** · P0 · NOT_COVERED

**Given** tayyorlov_masteri#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun tayyorlov_masteri#1 ga tegishli valid pending yozuv mavjud. homashyo_rezkachi#1 tegishli operator, ammo boshqa role/ref.

**When** homashyo_rezkachi#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** yozuv muallifi T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-021

**tayyorlov_masteri#1 → metalayzer#1** · P0 · NOT_COVERED

**Given** tayyorlov_masteri#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun tayyorlov_masteri#1 ga tegishli valid pending yozuv mavjud. metalayzer#1 tegishli operator, ammo boshqa role/ref.

**When** metalayzer#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** yozuv muallifi T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-022

**homashyo_rezkachi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** homashyo_rezkachi#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun homashyo_rezkachi#1 ga tegishli valid pending yozuv mavjud. aparatchi#1 tegishli operator, ammo boshqa role/ref.

**When** aparatchi#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** yozuv muallifi H1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-023

**homashyo_rezkachi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED

**Given** homashyo_rezkachi#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun homashyo_rezkachi#1 ga tegishli valid pending yozuv mavjud. tayyorlov_masteri#1 tegishli operator, ammo boshqa role/ref.

**When** tayyorlov_masteri#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** yozuv muallifi H1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-024

**homashyo_rezkachi#1 → homashyo_rezkachi#2** · P0 · NOT_COVERED

**Given** homashyo_rezkachi#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun homashyo_rezkachi#1 ga tegishli valid pending yozuv mavjud. homashyo_rezkachi#2 tegishli operator, ammo boshqa role/ref.

**When** homashyo_rezkachi#2 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H2 · **Avval** yozuv muallifi H1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-025

**homashyo_rezkachi#1 → metalayzer#1** · P0 · NOT_COVERED

**Given** homashyo_rezkachi#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun homashyo_rezkachi#1 ga tegishli valid pending yozuv mavjud. metalayzer#1 tegishli operator, ammo boshqa role/ref.

**When** metalayzer#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** yozuv muallifi H1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-026

**metalayzer#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** metalayzer#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun metalayzer#1 ga tegishli valid pending yozuv mavjud. aparatchi#1 tegishli operator, ammo boshqa role/ref.

**When** aparatchi#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** yozuv muallifi M1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-027

**metalayzer#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED

**Given** metalayzer#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun metalayzer#1 ga tegishli valid pending yozuv mavjud. tayyorlov_masteri#1 tegishli operator, ammo boshqa role/ref.

**When** tayyorlov_masteri#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** yozuv muallifi M1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-028

**metalayzer#1 → homashyo_rezkachi#1** · P0 · NOT_COVERED

**Given** metalayzer#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun metalayzer#1 ga tegishli valid pending yozuv mavjud. homashyo_rezkachi#1 tegishli operator, ammo boshqa role/ref.

**When** homashyo_rezkachi#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** yozuv muallifi M1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-029

**metalayzer#1 → metalayzer#2** · P0 · NOT_COVERED

**Given** metalayzer#1 hisobotda shu apparatga chiqindi kiritgan. Faqat tekshirish uchun metalayzer#1 ga tegishli valid pending yozuv mavjud. metalayzer#2 tegishli operator, ammo boshqa role/ref.

**When** metalayzer#2 pending entry ni ochiq qutiga qo‘shadi.

**Then** Shu apparatga biriktirish pending entry muallifini o‘zgartirmaydi. T/H/M muallifligidagi yozuvning real paydo bo‘lishi alohida tekshirilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M2 · **Avval** yozuv muallifi M1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-030

**rezka_master#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED

**Given** rezka_master#1 hisobotda shu apparatga chiqindi kiritgan. R reportidan qolgan, hali qutiga ulanmagan yozuv.

**When** tayyorlov_masteri#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Keyingi ijrochi assignment bilan avvalgi owner talabini chetlab o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** yozuv muallifi R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-031

**rezka_master#1 → homashyo_rezkachi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 hisobotda shu apparatga chiqindi kiritgan. R reportidan qolgan, hali qutiga ulanmagan yozuv.

**When** homashyo_rezkachi#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Keyingi ijrochi assignment bilan avvalgi owner talabini chetlab o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** yozuv muallifi R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-032

**rezka_master#1 → metalayzer#1** · P0 · NOT_COVERED

**Given** rezka_master#1 hisobotda shu apparatga chiqindi kiritgan. R reportidan qolgan, hali qutiga ulanmagan yozuv.

**When** metalayzer#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Keyingi ijrochi assignment bilan avvalgi owner talabini chetlab o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** M1 · **Avval** yozuv muallifi R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-033

**tayyorlov_masteri#1 → rezka_master#1** · P0 · NOT_COVERED · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** tayyorlov_masteri#1 hisobotda shu apparatga chiqindi kiritgan. Master o‘z faol Cut uskunasida pending yozuvni ko‘rmoqchi.

**When** rezka_master#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R uchun /waste yo‘li operator handleriga yetib bormaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** yozuv muallifi T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-034

**homashyo_rezkachi#1 → rezka_master#1** · P0 · NOT_COVERED · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** homashyo_rezkachi#1 hisobotda shu apparatga chiqindi kiritgan. Master o‘z faol Cut uskunasida pending yozuvni ko‘rmoqchi.

**When** rezka_master#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R uchun /waste yo‘li operator handleriga yetib bormaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** yozuv muallifi H1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WENTRY-035

**metalayzer#1 → rezka_master#1** · P0 · NOT_COVERED · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** metalayzer#1 hisobotda shu apparatga chiqindi kiritgan. Master o‘z faol Cut uskunasida pending yozuvni ko‘rmoqchi.

**When** rezka_master#1 pending entry ni ochiq qutiga qo‘shadi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R uchun /waste yo‘li operator handleriga yetib bormaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** yozuv muallifi M1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reconcile`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#wentry).

Yaqin test — [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted` · waste.rs:102](../../../src/db/postgres_production_map/waste.rs#L102) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## BINSWAP

### Qutini topshirish, almashtirish va retry

**Flutter va state** · [`build` · production_orders_state.dart:449](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L449) · [`build` · production_orders_state.dart:511](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L511) · [`_hasRezkaOrdersTab` · production_orders_state.dart:956](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L956) · [`build` · read_only_sheet.dart:692](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L692) · [`build` · waste_operator_screen.dart:27](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_operator_screen.dart#L27) · [`_refresh` · waste_operator_screen.dart:150](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_operator_screen.dart#L150) · [`_submit` · waste_operator_screen.dart:206](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_operator_screen.dart#L206) · [`submitWasteBin` · mobile_api_waste.dart:332](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L332) · [`wasteBinDetail` · mobile_api_waste.dart:285](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L285)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/waste/bins/submit` · `GET /v1/mobile/waste/bins` · `GET /v1/mobile/waste/bins/active` · `GET /v1/mobile/waste/bins/detail` · `GET /v1/mobile/waste/bins/history` · `GET /v1/mobile/waste/warehouses`

**Router** · [`routes` · waste.rs:36](../../../src/http/handlers/waste.rs#L36) · [`routes` · waste.rs:28](../../../src/http/handlers/waste.rs#L28) · [`routes` · waste.rs:29](../../../src/http/handlers/waste.rs#L29) · [`routes` · waste.rs:30](../../../src/http/handlers/waste.rs#L30) · [`routes` · waste.rs:31](../../../src/http/handlers/waste.rs#L31) · [`routes` · waste.rs:38](../../../src/http/handlers/waste.rs#L38)

**Ruxsat** · A/T/H/M uchun tegishli huquq va real assigned apparatus. R handlerdagi ro‘yxatda bor, mobile middleware alohida to‘sadi. C/D inspeksiya, qabul faqat C.  Joriy quti, cycle va apparat mosligi hamda yangi quti access tekshiriladi.

**ERP, domen va saqlash** · [`operator_scope` · waste.rs:202](../../../src/http/handlers/waste.rs#L202) · [`operator_capability` · waste.rs:234](../../../src/http/handlers/waste.rs#L234) · [`submit` · postgres_waste_bins.rs:498](../../../src/db/postgres_waste_bins.rs#L498) · [`submit` · waste.rs:524](../../../src/http/handlers/waste.rs#L524) · [`can_inspect_all` · waste.rs:146](../../../src/http/handlers/waste.rs#L146) · [`allows` · rezka_master.rs:77](../../../src/http/router/mobile/rezka_master.rs#L77) · [`detail` · waste.rs:359](../../../src/http/handlers/waste.rs#L359) · [`submit` · postgres_waste_bins.rs:446](../../../src/db/postgres_waste_bins.rs#L446) · [`submit` · postgres_waste_bins.rs:481](../../../src/db/postgres_waste_bins.rs#L481) · [`held_by` · read.rs:108](../../../src/db/postgres_waste_bins/read.rs#L108) · [`list_with_scope` · read.rs:376](../../../src/db/postgres_waste_bins/read.rs#L376) · [`operator_snapshot` · postgres_waste_bins.rs:109](../../../src/db/postgres_waste_bins.rs#L109) · [`allows` · rezka_master.rs:28](../../../src/http/router/mobile/rezka_master.rs#L28) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`routes` · mobile.rs:27](../../../src/http/router/mobile.rs#L27) · [`enforce_scope` · brigader.rs:29](../../../src/http/router/mobile/brigader.rs#L29) · [`enforce_scope` · brigader.rs:43](../../../src/http/router/mobile/brigader.rs#L43)

**Yaqin testlar** · [`test · operator attaches reported waste and swaps the bin` · waste_bins_test.dart:310](../../../../accord_mobile_v2/test/waste_bins_test.dart#L310) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24) · [`test · the waste receiver has its own capability-gated system workspace` · waste_bins_test.dart:73](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) · [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:280](../../../tests/metalayzer_role.rs#L280) · [`waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` · waste_warehouse.rs:83](../../../tests/waste_warehouse.rs#L83)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-BINSWAP-001](../operations/10-boyoq-va-chiqindi.md#cr-binswap-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-BINSWAP-002](../operations/10-boyoq-va-chiqindi.md#cr-binswap-002) | A1 → A2 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-BINSWAP-003](../operations/10-boyoq-va-chiqindi.md#cr-binswap-003) | A1 → A2 → A1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-BINSWAP-004](../operations/10-boyoq-va-chiqindi.md#cr-binswap-004) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINSWAP-005](../operations/10-boyoq-va-chiqindi.md#cr-binswap-005) | T1 → T1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINSWAP-006](../operations/10-boyoq-va-chiqindi.md#cr-binswap-006) | T1 → T2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINSWAP-007](../operations/10-boyoq-va-chiqindi.md#cr-binswap-007) | T1 → H1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINSWAP-008](../operations/10-boyoq-va-chiqindi.md#cr-binswap-008) | T1 → M1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINSWAP-009](../operations/10-boyoq-va-chiqindi.md#cr-binswap-009) | H1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINSWAP-010](../operations/10-boyoq-va-chiqindi.md#cr-binswap-010) | H1 → H1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINSWAP-011](../operations/10-boyoq-va-chiqindi.md#cr-binswap-011) | H1 → H2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINSWAP-012](../operations/10-boyoq-va-chiqindi.md#cr-binswap-012) | H1 → M1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINSWAP-013](../operations/10-boyoq-va-chiqindi.md#cr-binswap-013) | M1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINSWAP-014](../operations/10-boyoq-va-chiqindi.md#cr-binswap-014) | M1 → H1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINSWAP-015](../operations/10-boyoq-va-chiqindi.md#cr-binswap-015) | M1 → M1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINSWAP-016](../operations/10-boyoq-va-chiqindi.md#cr-binswap-016) | M1 → M2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINSWAP-017](../operations/10-boyoq-va-chiqindi.md#cr-binswap-017) | A1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINSWAP-018](../operations/10-boyoq-va-chiqindi.md#cr-binswap-018) | T1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINSWAP-019](../operations/10-boyoq-va-chiqindi.md#cr-binswap-019) | A1 → H1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINSWAP-020](../operations/10-boyoq-va-chiqindi.md#cr-binswap-020) | H1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINSWAP-021](../operations/10-boyoq-va-chiqindi.md#cr-binswap-021) | A1 → M1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINSWAP-022](../operations/10-boyoq-va-chiqindi.md#cr-binswap-022) | M1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINSWAP-023](../operations/10-boyoq-va-chiqindi.md#cr-binswap-023) | R1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BINSWAP-024](../operations/10-boyoq-va-chiqindi.md#cr-binswap-024) | R1 → R2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BINSWAP-025](../operations/10-boyoq-va-chiqindi.md#cr-binswap-025) | A1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BINSWAP-026](../operations/10-boyoq-va-chiqindi.md#cr-binswap-026) | C1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BINSWAP-027](../operations/10-boyoq-va-chiqindi.md#cr-binswap-027) | A1 → C1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BINSWAP-028](../operations/10-boyoq-va-chiqindi.md#cr-binswap-028) | T1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BINSWAP-029](../operations/10-boyoq-va-chiqindi.md#cr-binswap-029) | H1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BINSWAP-030](../operations/10-boyoq-va-chiqindi.md#cr-binswap-030) | M1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BINSWAP-031](../operations/10-boyoq-va-chiqindi.md#cr-binswap-031) | R1 → A1 | NOT_APPLICABLE | NOT_APPLICABLE | UNKNOWN | UNKNOWN | UNKNOWN |
| [CR-BINSWAP-032](../operations/10-boyoq-va-chiqindi.md#cr-binswap-032) | R1 → T1 | NOT_APPLICABLE | NOT_APPLICABLE | UNKNOWN | UNKNOWN | UNKNOWN |
| [CR-BINSWAP-033](../operations/10-boyoq-va-chiqindi.md#cr-binswap-033) | R1 → H1 | NOT_APPLICABLE | NOT_APPLICABLE | UNKNOWN | UNKNOWN | UNKNOWN |
| [CR-BINSWAP-034](../operations/10-boyoq-va-chiqindi.md#cr-binswap-034) | R1 → M1 | NOT_APPLICABLE | NOT_APPLICABLE | UNKNOWN | UNKNOWN | UNKNOWN |
| [CR-BINSWAP-035](../operations/10-boyoq-va-chiqindi.md#cr-binswap-035) | R1 → C1 | NOT_APPLICABLE | NOT_APPLICABLE | UNKNOWN | UNKNOWN | UNKNOWN |

#### CR-BINSWAP-001

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ochgan quti va sikl ma’lum. Ruxsatli bo‘sh replacement. Takroriy ayni submit.

**When** aparatchi#1 submit bilan replacement kodini yuboradi.

**Then** Bitta almashtirish. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#binswap).

Aniq dalil — [`waste_bin_lifecycle` · tests.rs:267](../../../src/db/postgres_waste_bins/tests.rs#L267).

#### CR-BINSWAP-002

**aparatchi#1 → aparatchi#2** · P0 · COVERED

**Given** aparatchi#1 ochgan quti va sikl ma’lum. Ikkalasi shu apparatda vakolatli.

**When** aparatchi#2 submit bilan replacement kodini yuboradi.

**Then** A2 topshirishi mumkin. opened_by o‘zgarmaydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#binswap).

Aniq dalil — [`verify_bin_race_and_scope` · waste_warehouse.rs:580](../../../tests/waste_warehouse.rs#L580).

#### CR-BINSWAP-003

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ochgan quti va sikl ma’lum. A2 allaqachon yangi cycle ochdi. A1 eski submitni qaytardi.

**When** aparatchi#1 submit bilan replacement kodini yuboradi.

**Then** Yangi sikl egasi boshqa. Retry konflikti. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#binswap).

Aniq dalil — [`verify_bin_race_and_scope` · waste_warehouse.rs:582](../../../tests/waste_warehouse.rs#L582).

#### CR-BINSWAP-004

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ochgan quti va sikl ma’lum. Replacement ushbu apparatga ruxsatsiz.

**When** aparatchi#2 submit bilan replacement kodini yuboradi.

**Then** Eski ochiq quti saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:542](../../../tests/waste_warehouse.rs#L542).

#### CR-BINSWAP-005

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** tayyorlov_masteri#1 submit bilan replacement kodini yuboradi.

**Then** Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:580](../../../tests/waste_warehouse.rs#L580).

#### CR-BINSWAP-006

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_masteri#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** tayyorlov_masteri#2 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:580](../../../tests/waste_warehouse.rs#L580).

#### CR-BINSWAP-007

**tayyorlov_masteri#1 → homashyo_rezkachi#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_masteri#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** homashyo_rezkachi#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:580](../../../tests/waste_warehouse.rs#L580).

#### CR-BINSWAP-008

**tayyorlov_masteri#1 → metalayzer#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_masteri#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** metalayzer#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:580](../../../tests/waste_warehouse.rs#L580).

#### CR-BINSWAP-009

**homashyo_rezkachi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** tayyorlov_masteri#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:580](../../../tests/waste_warehouse.rs#L580).

#### CR-BINSWAP-010

**homashyo_rezkachi#1 → homashyo_rezkachi#1** · P0 · PARTIALLY_COVERED

**Given** homashyo_rezkachi#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** homashyo_rezkachi#1 submit bilan replacement kodini yuboradi.

**Then** Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:580](../../../tests/waste_warehouse.rs#L580).

#### CR-BINSWAP-011

**homashyo_rezkachi#1 → homashyo_rezkachi#2** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** homashyo_rezkachi#2 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** H2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:580](../../../tests/waste_warehouse.rs#L580).

#### CR-BINSWAP-012

**homashyo_rezkachi#1 → metalayzer#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** metalayzer#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:580](../../../tests/waste_warehouse.rs#L580).

#### CR-BINSWAP-013

**metalayzer#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** tayyorlov_masteri#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:580](../../../tests/waste_warehouse.rs#L580).

#### CR-BINSWAP-014

**metalayzer#1 → homashyo_rezkachi#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** homashyo_rezkachi#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:580](../../../tests/waste_warehouse.rs#L580).

#### CR-BINSWAP-015

**metalayzer#1 → metalayzer#1** · P0 · PARTIALLY_COVERED

**Given** metalayzer#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** metalayzer#1 submit bilan replacement kodini yuboradi.

**Then** Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:580](../../../tests/waste_warehouse.rs#L580).

#### CR-BINSWAP-016

**metalayzer#1 → metalayzer#2** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** metalayzer#2 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** M2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:580](../../../tests/waste_warehouse.rs#L580).

#### CR-BINSWAP-017

**aparatchi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** tayyorlov_masteri#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:580](../../../tests/waste_warehouse.rs#L580).

#### CR-BINSWAP-018

**tayyorlov_masteri#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_masteri#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** aparatchi#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:580](../../../tests/waste_warehouse.rs#L580).

#### CR-BINSWAP-019

**aparatchi#1 → homashyo_rezkachi#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** homashyo_rezkachi#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:580](../../../tests/waste_warehouse.rs#L580).

#### CR-BINSWAP-020

**homashyo_rezkachi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** aparatchi#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:580](../../../tests/waste_warehouse.rs#L580).

#### CR-BINSWAP-021

**aparatchi#1 → metalayzer#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** metalayzer#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:580](../../../tests/waste_warehouse.rs#L580).

#### CR-BINSWAP-022

**metalayzer#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 ochgan quti va sikl ma’lum. Aynan bir canonical apparat, ikkala profil ham vakolatli bo‘lishi kerak.

**When** aparatchi#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Eski open quti bir shaxsga yopilmagan. Replacement retry si shaxsga qaraydi. Eski expected bilan sealed, sealed_by joriy shaxs. Almashtirilsa yangi cycle va replacement_cycle_id bir transactionda. C eski qutini oladi. Operator yangi qutiga yozishni boshlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:580](../../../tests/waste_warehouse.rs#L580).

#### CR-BINSWAP-023

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** rezka_master#1 ochgan quti va sikl ma’lum. R apparatda, qutini topshirishga urindi.

**When** rezka_master#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — Router /waste yo‘lini o‘tkazmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`test · operator attaches reported waste and swaps the bin` · waste_bins_test.dart:310](../../../../accord_mobile_v2/test/waste_bins_test.dart#L310) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BINSWAP-024

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** rezka_master#1 ochgan quti va sikl ma’lum. R apparatda, qutini topshirishga urindi.

**When** rezka_master#2 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — Router /waste yo‘lini o‘tkazmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`test · operator attaches reported waste and swaps the bin` · waste_bins_test.dart:310](../../../../accord_mobile_v2/test/waste_bins_test.dart#L310) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BINSWAP-025

**aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** aparatchi#1 ochgan quti va sikl ma’lum. R apparatda, qutini topshirishga urindi.

**When** rezka_master#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — Router /waste yo‘lini o‘tkazmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`test · operator attaches reported waste and swaps the bin` · waste_bins_test.dart:310](../../../../accord_mobile_v2/test/waste_bins_test.dart#L310) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BINSWAP-026

**chiqindi_qabulchi#1 → aparatchi#1** · P0 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 ochgan quti va sikl ma’lum. C operator bo‘lib submit qilmoqda yoki C qabul qilgan siklga A boshqa replacement bermoqchi.

**When** aparatchi#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Qabul va submit turli yo‘l. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`test · operator attaches reported waste and swaps the bin` · waste_bins_test.dart:310](../../../../accord_mobile_v2/test/waste_bins_test.dart#L310) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BINSWAP-027

**aparatchi#1 → chiqindi_qabulchi#1** · P0 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 ochgan quti va sikl ma’lum. C operator bo‘lib submit qilmoqda yoki C qabul qilgan siklga A boshqa replacement bermoqchi.

**When** chiqindi_qabulchi#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Qabul va submit turli yo‘l. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`test · operator attaches reported waste and swaps the bin` · waste_bins_test.dart:310](../../../../accord_mobile_v2/test/waste_bins_test.dart#L310) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BINSWAP-028

**tayyorlov_masteri#1 → rezka_master#1** · P0 · NOT_COVERED · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** tayyorlov_masteri#1 ochgan quti va sikl ma’lum. Cut da qutidan foydalanishga ehtiyoj bor.

**When** rezka_master#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R uchun /waste yo‘li handlerdan oldin to‘xtaydi. Oldingi ishchining sikli o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`test · operator attaches reported waste and swaps the bin` · waste_bins_test.dart:310](../../../../accord_mobile_v2/test/waste_bins_test.dart#L310) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BINSWAP-029

**homashyo_rezkachi#1 → rezka_master#1** · P0 · NOT_COVERED · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** homashyo_rezkachi#1 ochgan quti va sikl ma’lum. Cut da qutidan foydalanishga ehtiyoj bor.

**When** rezka_master#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R uchun /waste yo‘li handlerdan oldin to‘xtaydi. Oldingi ishchining sikli o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`test · operator attaches reported waste and swaps the bin` · waste_bins_test.dart:310](../../../../accord_mobile_v2/test/waste_bins_test.dart#L310) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BINSWAP-030

**metalayzer#1 → rezka_master#1** · P0 · NOT_COVERED · [F7](../inconsistencies/README.md#f7) · [Q24](../open-questions/README.md#q24)

**Given** metalayzer#1 ochgan quti va sikl ma’lum. Cut da qutidan foydalanishga ehtiyoj bor.

**When** rezka_master#1 submit bilan replacement kodini yuboradi.

**Then** Biznes qarori ochiq (Q24). Tekshiriladigan kod natijasi — R uchun /waste yo‘li handlerdan oldin to‘xtaydi. Oldingi ishchining sikli o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Ochiq qaror Q24. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`test · operator attaches reported waste and swaps the bin` · waste_bins_test.dart:310](../../../../accord_mobile_v2/test/waste_bins_test.dart#L310) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BINSWAP-031

**rezka_master#1 → aparatchi#1** · P0 · UNKNOWN

**Given** rezka_master#1 ochgan quti va sikl ma’lum. Oldingi operator R aynan mobil quti so‘rovi bilan sikl ochishi talab qilingan.

**When** aparatchi#1 R1 shu mobil yo‘l bilan ochgan siklni so‘raydi.

**Then** R ning dastlabki amali filtrdan o‘tmaydi. Unga tegishli siklning boshqa qonuniy manbasi isbotlanmadi. R mobil yo‘li bilan ochgan sikl yo‘q. Mavjud qutini boshqa xodim ochgan holat alohida.

**Amal ijrochisi** A1 · **Avval** R uchun dastlabki mobil qadam yo‘q · **Keyin** NOT_APPLICABLE.

**So‘rov** · `oldingi amaldan o‘tmaydi` · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Dastlabki mobil qadam bloklangan. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`test · operator attaches reported waste and swaps the bin` · waste_bins_test.dart:310](../../../../accord_mobile_v2/test/waste_bins_test.dart#L310) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24).

#### CR-BINSWAP-032

**rezka_master#1 → tayyorlov_masteri#1** · P0 · UNKNOWN

**Given** rezka_master#1 ochgan quti va sikl ma’lum. Oldingi operator R aynan mobil quti so‘rovi bilan sikl ochishi talab qilingan.

**When** tayyorlov_masteri#1 R1 shu mobil yo‘l bilan ochgan siklni so‘raydi.

**Then** R ning dastlabki amali filtrdan o‘tmaydi. Unga tegishli siklning boshqa qonuniy manbasi isbotlanmadi. R mobil yo‘li bilan ochgan sikl yo‘q. Mavjud qutini boshqa xodim ochgan holat alohida.

**Amal ijrochisi** T1 · **Avval** R uchun dastlabki mobil qadam yo‘q · **Keyin** NOT_APPLICABLE.

**So‘rov** · `oldingi amaldan o‘tmaydi` · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Dastlabki mobil qadam bloklangan. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`test · operator attaches reported waste and swaps the bin` · waste_bins_test.dart:310](../../../../accord_mobile_v2/test/waste_bins_test.dart#L310) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24).

#### CR-BINSWAP-033

**rezka_master#1 → homashyo_rezkachi#1** · P0 · UNKNOWN

**Given** rezka_master#1 ochgan quti va sikl ma’lum. Oldingi operator R aynan mobil quti so‘rovi bilan sikl ochishi talab qilingan.

**When** homashyo_rezkachi#1 R1 shu mobil yo‘l bilan ochgan siklni so‘raydi.

**Then** R ning dastlabki amali filtrdan o‘tmaydi. Unga tegishli siklning boshqa qonuniy manbasi isbotlanmadi. R mobil yo‘li bilan ochgan sikl yo‘q. Mavjud qutini boshqa xodim ochgan holat alohida.

**Amal ijrochisi** H1 · **Avval** R uchun dastlabki mobil qadam yo‘q · **Keyin** NOT_APPLICABLE.

**So‘rov** · `oldingi amaldan o‘tmaydi` · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Dastlabki mobil qadam bloklangan. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`test · operator attaches reported waste and swaps the bin` · waste_bins_test.dart:310](../../../../accord_mobile_v2/test/waste_bins_test.dart#L310) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24).

#### CR-BINSWAP-034

**rezka_master#1 → metalayzer#1** · P0 · UNKNOWN

**Given** rezka_master#1 ochgan quti va sikl ma’lum. Oldingi operator R aynan mobil quti so‘rovi bilan sikl ochishi talab qilingan.

**When** metalayzer#1 R1 shu mobil yo‘l bilan ochgan siklni so‘raydi.

**Then** R ning dastlabki amali filtrdan o‘tmaydi. Unga tegishli siklning boshqa qonuniy manbasi isbotlanmadi. R mobil yo‘li bilan ochgan sikl yo‘q. Mavjud qutini boshqa xodim ochgan holat alohida.

**Amal ijrochisi** M1 · **Avval** R uchun dastlabki mobil qadam yo‘q · **Keyin** NOT_APPLICABLE.

**So‘rov** · `oldingi amaldan o‘tmaydi` · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Dastlabki mobil qadam bloklangan. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`test · operator attaches reported waste and swaps the bin` · waste_bins_test.dart:310](../../../../accord_mobile_v2/test/waste_bins_test.dart#L310) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24).

#### CR-BINSWAP-035

**rezka_master#1 → chiqindi_qabulchi#1** · P0 · UNKNOWN

**Given** rezka_master#1 ochgan quti va sikl ma’lum. Oldingi operator R aynan mobil quti so‘rovi bilan sikl ochishi talab qilingan.

**When** chiqindi_qabulchi#1 R1 shu mobil yo‘l bilan ochgan siklni so‘raydi.

**Then** R ning dastlabki amali filtrdan o‘tmaydi. Unga tegishli siklning boshqa qonuniy manbasi isbotlanmadi. R mobil yo‘li bilan ochgan sikl yo‘q. Mavjud qutini boshqa xodim ochgan holat alohida.

**Amal ijrochisi** C1 · **Avval** R uchun dastlabki mobil qadam yo‘q · **Keyin** NOT_APPLICABLE.

**So‘rov** · `oldingi amaldan o‘tmaydi` · `POST /v1/mobile/waste/bins/submit`

**Talab asosi** · Dastlabki mobil qadam bloklangan. [Yo‘l va funksiyalar](#binswap).

Yaqin test — [`test · operator attaches reported waste and swaps the bin` · waste_bins_test.dart:310](../../../../accord_mobile_v2/test/waste_bins_test.dart#L310) · [`waste_bin_lifecycle` · tests.rs:24](../../../src/db/postgres_waste_bins/tests.rs#L24).


## WEIGH

### Tortish, tara, tafovut va chiqindi ombori

**Flutter va state** · [`_editBin` · waste_receiving_screen.dart:119](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_receiving_screen.dart#L119) · [`_receive` · waste_receiving_screen.dart:337](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_receiving_screen.dart#L337) · [`receiveWasteBin` · mobile_api_waste.dart:355](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L355) · [`wasteBinDetail` · mobile_api_waste.dart:285](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L285)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/waste/bins/receive` · `GET /v1/mobile/waste/bins` · `GET /v1/mobile/waste/bins/active` · `GET /v1/mobile/waste/bins/detail` · `GET /v1/mobile/waste/bins/history` · `GET /v1/mobile/waste/warehouses`

**Router** · [`routes` · waste.rs:39](../../../src/http/handlers/waste.rs#L39) · [`routes` · waste.rs:28](../../../src/http/handlers/waste.rs#L28) · [`routes` · waste.rs:29](../../../src/http/handlers/waste.rs#L29) · [`routes` · waste.rs:30](../../../src/http/handlers/waste.rs#L30) · [`routes` · waste.rs:31](../../../src/http/handlers/waste.rs#L31) · [`routes` · waste.rs:38](../../../src/http/handlers/waste.rs#L38)

**Ruxsat** · Faqat C va waste.receive. Joriy sikl, visible units, checked expected bo‘lsa ayni qiymat, biriktirilgan chiqindi ombori.

**ERP, domen va saqlash** · [`is_receiver` · waste.rs:138](../../../src/http/handlers/waste.rs#L138) · [`receiver` · waste.rs:155](../../../src/http/handlers/waste.rs#L155) · [`receive` · waste.rs:606](../../../src/http/handlers/waste.rs#L606) · [`receive_with_expected` · postgres_waste_bins.rs:570](../../../src/db/postgres_waste_bins.rs#L570) · [`receive` · waste.rs:601](../../../src/http/handlers/waste.rs#L601) · [`can_inspect_all` · waste.rs:146](../../../src/http/handlers/waste.rs#L146) · [`operator_scope` · waste.rs:202](../../../src/http/handlers/waste.rs#L202) · [`operator_capability` · waste.rs:234](../../../src/http/handlers/waste.rs#L234) · [`allows` · rezka_master.rs:77](../../../src/http/router/mobile/rezka_master.rs#L77) · [`detail` · waste.rs:359](../../../src/http/handlers/waste.rs#L359) · [`receive_with_expected` · postgres_waste_bins.rs:542](../../../src/db/postgres_waste_bins.rs#L542) · [`receive_with_expected` · postgres_waste_bins.rs:587](../../../src/db/postgres_waste_bins.rs#L587) · [`assigned_warehouse` · warehouse.rs:16](../../../src/db/postgres_waste_bins/warehouse.rs#L16) · [`stock_receipt` · warehouse.rs:39](../../../src/db/postgres_waste_bins/warehouse.rs#L39) · [`SQL · 0210_waste_warehouses` · 0210_waste_warehouses.sql:1](../../../migrations/postgres/0210_waste_warehouses.sql#L1) · [`list_with_scope` · read.rs:376](../../../src/db/postgres_waste_bins/read.rs#L376) · [`operator_snapshot` · postgres_waste_bins.rs:109](../../../src/db/postgres_waste_bins.rs#L109)

**Yaqin testlar** · [`waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` · waste_warehouse.rs:83](../../../tests/waste_warehouse.rs#L83) · [`test · weighing requires a destination and a reason for a difference outside tolerance` · waste_bins_test.dart:249](../../../../accord_mobile_v2/test/waste_bins_test.dart#L249) · [`test · camera codes are reserved and receive/reset target one exact cycle` · waste_bins_test.dart:123](../../../../accord_mobile_v2/test/waste_bins_test.dart#L123) · [`test · the waste receiver has its own capability-gated system workspace` · waste_bins_test.dart:73](../../../../accord_mobile_v2/test/waste_bins_test.dart#L73) · [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:280](../../../tests/metalayzer_role.rs#L280)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-WEIGH-001](../operations/10-boyoq-va-chiqindi.md#cr-weigh-001) | A1 → C1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-WEIGH-002](../operations/10-boyoq-va-chiqindi.md#cr-weigh-002) | A1 → C1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-WEIGH-003](../operations/10-boyoq-va-chiqindi.md#cr-weigh-003) | A1 → C1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-WEIGH-004](../operations/10-boyoq-va-chiqindi.md#cr-weigh-004) | A1 → C1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-WEIGH-005](../operations/10-boyoq-va-chiqindi.md#cr-weigh-005) | A1 → A2 → C1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WEIGH-006](../operations/10-boyoq-va-chiqindi.md#cr-weigh-006) | T1 → C1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WEIGH-007](../operations/10-boyoq-va-chiqindi.md#cr-weigh-007) | M1 → C1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WEIGH-008](../operations/10-boyoq-va-chiqindi.md#cr-weigh-008) | H1 → C1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WEIGH-009](../operations/10-boyoq-va-chiqindi.md#cr-weigh-009) | R1 → C1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WEIGH-010](../operations/10-boyoq-va-chiqindi.md#cr-weigh-010) | C1 → C1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-WEIGH-011](../operations/10-boyoq-va-chiqindi.md#cr-weigh-011) | C1 → C2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WEIGH-012](../operations/10-boyoq-va-chiqindi.md#cr-weigh-012) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WEIGH-013](../operations/10-boyoq-va-chiqindi.md#cr-weigh-013) | A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-WEIGH-014](../operations/10-boyoq-va-chiqindi.md#cr-weigh-014) | A1 → C1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WEIGH-015](../operations/10-boyoq-va-chiqindi.md#cr-weigh-015) | A1 → A2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-WEIGH-016](../operations/10-boyoq-va-chiqindi.md#cr-weigh-016) | C1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-WEIGH-001

**aparatchi#1 → chiqindi_qabulchi#1** · P0 · COVERED

**Given** aparatchi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Ochiq quti. Expected 20, gross 23, tara 5, izoh bor.

**When** chiqindi_qabulchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** Net 18, farq −2, sealed_on_receipt=true. Net=gross−tara manfiy bo‘lmaydi. Me’yordan katta farqda izoh zarur. Open bo‘lsa seal, bitta receipt, net bo‘yicha bitta warehouse credit. C receipt va ombor qoldig‘ini o‘qiydi. Faqat keyin Reset.

**Amal ijrochisi** C1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal C1.

**So‘rov** · `POST /v1/mobile/waste/bins/receive`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#weigh).

Aniq dalil — [`waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` · waste_warehouse.rs:304](../../../tests/waste_warehouse.rs#L304).

#### CR-WEIGH-002

**aparatchi#1 → chiqindi_qabulchi#1** · P0 · COVERED

**Given** aparatchi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Expected ko‘rishda 18, amalda 20.

**When** chiqindi_qabulchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** ExpectedWeightChanged. Open qoladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/receive`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#weigh).

Aniq dalil — [`waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` · waste_warehouse.rs:238](../../../tests/waste_warehouse.rs#L238).

#### CR-WEIGH-003

**aparatchi#1 → chiqindi_qabulchi#1** · P0 · COVERED

**Given** aparatchi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Farq me’yordan tashqari va izoh yo‘q.

**When** chiqindi_qabulchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** DiscrepancyNoteRequired. Ombor krediti yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/receive`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#weigh).

Aniq dalil — [`waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` · waste_warehouse.rs:252](../../../tests/waste_warehouse.rs#L252).

#### CR-WEIGH-004

**aparatchi#1 → chiqindi_qabulchi#1** · P0 · COVERED

**Given** aparatchi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Manzil biriktirilmagan yoki chiqindi ombori emas.

**When** chiqindi_qabulchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** Quti ochiq qoladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/receive`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#weigh).

Aniq dalil — [`waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` · waste_warehouse.rs:282](../../../tests/waste_warehouse.rs#L282).

#### CR-WEIGH-005

**aparatchi#1 → aparatchi#2 → chiqindi_qabulchi#1** · P0 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Aynan shu cycle da tegishli production yozuvlari mavjud. Qabul qiluvchiga ombor berilgan.

**When** chiqindi_qabulchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — C jamini qayta tekshiradi. R oldingi hisoboti bilan qatnasha oladi. Net=gross−tara manfiy bo‘lmaydi. Me’yordan katta farqda izoh zarur. Open bo‘lsa seal, bitta receipt, net bo‘yicha bitta warehouse credit. C receipt va ombor qoldig‘ini o‘qiydi. Faqat keyin Reset.

**Amal ijrochisi** C1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal C1.

**So‘rov** · `POST /v1/mobile/waste/bins/receive`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#weigh).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:560](../../../tests/waste_warehouse.rs#L560). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WEIGH-006

**tayyorlov_masteri#1 → chiqindi_qabulchi#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** tayyorlov_masteri#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Aynan shu cycle da tegishli production yozuvlari mavjud. Qabul qiluvchiga ombor berilgan.

**When** chiqindi_qabulchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — C jamini qayta tekshiradi. R oldingi hisoboti bilan qatnasha oladi. Net=gross−tara manfiy bo‘lmaydi. Me’yordan katta farqda izoh zarur. Open bo‘lsa seal, bitta receipt, net bo‘yicha bitta warehouse credit. C receipt va ombor qoldig‘ini o‘qiydi. Faqat keyin Reset.

**Amal ijrochisi** C1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal C1.

**So‘rov** · `POST /v1/mobile/waste/bins/receive`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#weigh).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:560](../../../tests/waste_warehouse.rs#L560).

#### CR-WEIGH-007

**metalayzer#1 → chiqindi_qabulchi#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** metalayzer#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Aynan shu cycle da tegishli production yozuvlari mavjud. Qabul qiluvchiga ombor berilgan.

**When** chiqindi_qabulchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — C jamini qayta tekshiradi. R oldingi hisoboti bilan qatnasha oladi. Net=gross−tara manfiy bo‘lmaydi. Me’yordan katta farqda izoh zarur. Open bo‘lsa seal, bitta receipt, net bo‘yicha bitta warehouse credit. C receipt va ombor qoldig‘ini o‘qiydi. Faqat keyin Reset.

**Amal ijrochisi** C1 · **Avval** oldingi yozuv yoki obyekt M1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal C1.

**So‘rov** · `POST /v1/mobile/waste/bins/receive`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#weigh).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:560](../../../tests/waste_warehouse.rs#L560).

#### CR-WEIGH-008

**homashyo_rezkachi#1 → chiqindi_qabulchi#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** homashyo_rezkachi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Aynan shu cycle da tegishli production yozuvlari mavjud. Qabul qiluvchiga ombor berilgan.

**When** chiqindi_qabulchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — C jamini qayta tekshiradi. R oldingi hisoboti bilan qatnasha oladi. Net=gross−tara manfiy bo‘lmaydi. Me’yordan katta farqda izoh zarur. Open bo‘lsa seal, bitta receipt, net bo‘yicha bitta warehouse credit. C receipt va ombor qoldig‘ini o‘qiydi. Faqat keyin Reset.

**Amal ijrochisi** C1 · **Avval** oldingi yozuv yoki obyekt H1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal C1.

**So‘rov** · `POST /v1/mobile/waste/bins/receive`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#weigh).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:560](../../../tests/waste_warehouse.rs#L560).

#### CR-WEIGH-009

**rezka_master#1 → chiqindi_qabulchi#1** · P0 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** rezka_master#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Aynan shu cycle da tegishli production yozuvlari mavjud. Qabul qiluvchiga ombor berilgan.

**When** chiqindi_qabulchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — C jamini qayta tekshiradi. R oldingi hisoboti bilan qatnasha oladi. Net=gross−tara manfiy bo‘lmaydi. Me’yordan katta farqda izoh zarur. Open bo‘lsa seal, bitta receipt, net bo‘yicha bitta warehouse credit. C receipt va ombor qoldig‘ini o‘qiydi. Faqat keyin Reset.

**Amal ijrochisi** C1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal C1.

**So‘rov** · `POST /v1/mobile/waste/bins/receive`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#weigh).

Yaqin test — [`verify_bin_race_and_scope` · waste_warehouse.rs:560](../../../tests/waste_warehouse.rs#L560).

#### CR-WEIGH-010

**chiqindi_qabulchi#1 → chiqindi_qabulchi#1** · P0 · COVERED

**Given** chiqindi_qabulchi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Avvalgi receipt bilan aynan bir xil gross, manzil, usul, izoh va qabul qiluvchi.

**When** chiqindi_qabulchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** Idempotent natija. Yangi credit yo‘q. Oldingi receipt qaytadi. C receipt va ombor qoldig‘ini o‘qiydi. Faqat keyin Reset.

**Amal ijrochisi** C1 · **Avval** oldingi yozuv yoki obyekt C1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal C1.

**So‘rov** · `POST /v1/mobile/waste/bins/receive`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#weigh).

Aniq dalil — [`waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` · waste_warehouse.rs:286](../../../tests/waste_warehouse.rs#L286).

#### CR-WEIGH-011

**chiqindi_qabulchi#1 → chiqindi_qabulchi#2** · P0 · PARTIALLY_COVERED

**Given** chiqindi_qabulchi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Oldin C1 qabul qilgan. Qolgan maydonlar aynan teng.

**When** chiqindi_qabulchi#2 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** received_by_ref boshqa. Conflict. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C2 · **Avval** oldingi yozuv yoki obyekt C1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/receive`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#weigh).

Yaqin test — [`waste_bin_lifecycle` · tests.rs:318](../../../src/db/postgres_waste_bins/tests.rs#L318).

#### CR-WEIGH-012

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Operator yoki admin qabul qilmoqda.

**When** aparatchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** C ning o‘rnini bosmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/receive`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#weigh).

Yaqin test — [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:376](../../../tests/metalayzer_role.rs#L376).

#### CR-WEIGH-013

**aparatchi#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. Operator yoki admin qabul qilmoqda.

**When** admin#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** C ning o‘rnini bosmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/receive`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#weigh).

Yaqin test — [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:376](../../../tests/metalayzer_role.rs#L376).

#### CR-WEIGH-014

**aparatchi#1 → chiqindi_qabulchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. C olgan eski quti. A qaytadan receive qilmoqchi.

**When** aparatchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** Aktiv sikl yoki berilgan apparat qabul vakolati bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/receive`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#weigh).

Yaqin test — [`waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` · waste_warehouse.rs:83](../../../tests/waste_warehouse.rs#L83) · [`test · weighing requires a destination and a reason for a difference outside tolerance` · waste_bins_test.dart:249](../../../../accord_mobile_v2/test/waste_bins_test.dart#L249). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WEIGH-015

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. A keyingi og‘irlikni qabul qilmoqchi.

**When** aparatchi#2 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Quti operatori qabulchi C rolini almashtirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/receive`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#weigh).

Yaqin test — [`waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` · waste_warehouse.rs:83](../../../tests/waste_warehouse.rs#L83) · [`test · weighing requires a destination and a reason for a difference outside tolerance` · waste_bins_test.dart:249](../../../../accord_mobile_v2/test/waste_bins_test.dart#L249). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-WEIGH-016

**chiqindi_qabulchi#1 → aparatchi#1** · P0 · NOT_COVERED · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 qo‘lida bo‘lgan quti tortish uchun tayyor. A keyingi og‘irlikni qabul qilmoqchi.

**When** aparatchi#1 receive da gross, manba, kutilgan og‘irlik, izoh va manzil yuboradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Quti operatori qabulchi C rolini almashtirmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt C1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/receive`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#weigh).

Yaqin test — [`waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` · waste_warehouse.rs:83](../../../tests/waste_warehouse.rs#L83) · [`test · weighing requires a destination and a reason for a difference outside tolerance` · waste_bins_test.dart:249](../../../../accord_mobile_v2/test/waste_bins_test.dart#L249). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## BINRESET

### Eski kirimga ombor berish va qutini bo‘shatish

**Flutter va state** · [`_editBin` · waste_receiving_screen.dart:119](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_receiving_screen.dart#L119) · [`_receive` · waste_receiving_screen.dart:337](../../../../accord_mobile_v2/lib/src/features/waste/presentation/waste_receiving_screen.dart#L337) · [`assignWasteReceiptDestination` · mobile_api_waste.dart:372](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L372) · [`resetWasteBin` · mobile_api_waste.dart:381](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L381)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/waste/bins/destination` · `POST /v1/mobile/waste/bins/reset`

**Router** · [`routes` · waste.rs:41](../../../src/http/handlers/waste.rs#L41) · [`routes` · waste.rs:44](../../../src/http/handlers/waste.rs#L44)

**Ruxsat** · Faqat C. Receipt bo‘lishi shart. Birinchi reset uchun receipt.warehouse_id va joriy qabul qiluvchining ombor doirasi qayta tekshiriladi.

**ERP, domen va saqlash** · [`is_receiver` · waste.rs:138](../../../src/http/handlers/waste.rs#L138) · [`receiver` · waste.rs:155](../../../src/http/handlers/waste.rs#L155) · [`reset` · postgres_waste_bins.rs:635](../../../src/db/postgres_waste_bins.rs#L635) · [`record_legacy_destination` · warehouse.rs:101](../../../src/db/postgres_waste_bins/warehouse.rs#L101) · [`record_destination` · waste.rs:632](../../../src/http/handlers/waste.rs#L632) · [`reset` · waste.rs:653](../../../src/http/handlers/waste.rs#L653) · [`record_legacy_destination` · warehouse.rs:84](../../../src/db/postgres_waste_bins/warehouse.rs#L84) · [`reset` · postgres_waste_bins.rs:618](../../../src/db/postgres_waste_bins.rs#L618)

**Yaqin testlar** · [`waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` · waste_warehouse.rs:83](../../../tests/waste_warehouse.rs#L83) · [`test · an old receipt retains its measured kg when a destination is assigned` · waste_bins_test.dart:210](../../../../accord_mobile_v2/test/waste_bins_test.dart#L210) · [`test · camera codes are reserved and receive/reset target one exact cycle` · waste_bins_test.dart:123](../../../../accord_mobile_v2/test/waste_bins_test.dart#L123)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · qaytim yoki chiqindi ID, actor, holat, kg yoki m, cycle, qabul va stock.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-BINRESET-001](../operations/10-boyoq-va-chiqindi.md#cr-binreset-001) | C1 → C1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-BINRESET-002](../operations/10-boyoq-va-chiqindi.md#cr-binreset-002) | C1 → C2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-BINRESET-003](../operations/10-boyoq-va-chiqindi.md#cr-binreset-003) | C1 → C2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-BINRESET-004](../operations/10-boyoq-va-chiqindi.md#cr-binreset-004) | C1 → C2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINRESET-005](../operations/10-boyoq-va-chiqindi.md#cr-binreset-005) | A1 → C1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINRESET-006](../operations/10-boyoq-va-chiqindi.md#cr-binreset-006) | C1 → C2 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINRESET-007](../operations/10-boyoq-va-chiqindi.md#cr-binreset-007) | C1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-BINRESET-008](../operations/10-boyoq-va-chiqindi.md#cr-binreset-008) | C1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-BINRESET-001

**chiqindi_qabulchi#1 → chiqindi_qabulchi#1** · P1 · COVERED

**Given** chiqindi_qabulchi#1 qabul qilgan quti. Manzil mos.

**When** chiqindi_qabulchi#1 Reset qiladi.

**Then** Oldingi tarix o‘qiladi. reset_by va vaqt saqlanadi. Quti bo‘shaydi, olingan kg va receipt tarixi saqlanadi. Boshqa operator shu kod bilan yangi cycle ochishi mumkin.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/reset`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#binreset).

Aniq dalil — [`waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` · waste_warehouse.rs:315](../../../tests/waste_warehouse.rs#L315).

#### CR-BINRESET-002

**chiqindi_qabulchi#1 → chiqindi_qabulchi#2** · P1 · COVERED

**Given** chiqindi_qabulchi#1 qabul qilgan quti. C2 da kerakli ombor yo‘q.

**When** chiqindi_qabulchi#2 Reset qiladi.

**Then** Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** C2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reset`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#binreset).

Aniq dalil — [`waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` · waste_warehouse.rs:311](../../../tests/waste_warehouse.rs#L311).

#### CR-BINRESET-003

**chiqindi_qabulchi#1 → chiqindi_qabulchi#2** · P1 · NOT_COVERED · [Q25](../open-questions/README.md#q25)

**Given** chiqindi_qabulchi#1 qabul qilgan quti. Ikkalasi shu omborga biriktirilgan.

**When** chiqindi_qabulchi#2 Reset qiladi.

**Then** Biznes qarori ochiq (Q25). Tekshiriladigan kod natijasi — Avvalgi receiver_ref tengligi talab qilinmaydi. reset_by va vaqt saqlanadi. Quti bo‘shaydi, olingan kg va receipt tarixi saqlanadi. Boshqa operator shu kod bilan yangi cycle ochishi mumkin.

**Amal ijrochisi** C2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/reset`

**Talab asosi** · Ochiq qaror Q25. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binreset).

Yaqin test — [`waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` · waste_warehouse.rs:83](../../../tests/waste_warehouse.rs#L83) · [`test · an old receipt retains its measured kg when a destination is assigned` · waste_bins_test.dart:210](../../../../accord_mobile_v2/test/waste_bins_test.dart#L210). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-BINRESET-004

**chiqindi_qabulchi#1 → chiqindi_qabulchi#2** · P1 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 qabul qilgan quti. Eski manzilsiz, reset qilinmagan receipt.

**When** chiqindi_qabulchi#2 destination beradi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — C2 ruxsatli chiqindi omborini tanlashi kerak. Bitta manzil va credit, bir xil destination takrori dublikat bermaydi. Boshqa manzilga o‘tish conflict. Boshqa operator shu kod bilan yangi cycle ochishi mumkin.

**Amal ijrochisi** C2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/destination`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binreset).

Yaqin test — [`waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` · waste_warehouse.rs:363](../../../tests/waste_warehouse.rs#L363).

#### CR-BINRESET-005

**aparatchi#1 → chiqindi_qabulchi#1 → aparatchi#2** · P1 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** aparatchi#1 qabul qilgan quti. C qabul qildi, reset va access mos.

**When** aparatchi#2 eski QR ni yangi ishga assign qiladi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Oldingi sikl qayta ochilmaydi. Yangi cycle identifikatori. Oldingi kg tarixda qoladi. Boshqa operator shu kod bilan yangi cycle ochishi mumkin.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/reset`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binreset).

Yaqin test — [`waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` · waste_warehouse.rs:319](../../../tests/waste_warehouse.rs#L319).

#### CR-BINRESET-006

**chiqindi_qabulchi#1 → chiqindi_qabulchi#2 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q47](../open-questions/README.md#q47)

**Given** chiqindi_qabulchi#1 qabul qilgan quti. C qabul qildi, reset va access mos.

**When** aparatchi#1 eski QR ni yangi ishga assign qiladi.

**Then** Biznes qarori ochiq (Q47). Tekshiriladigan kod natijasi — Oldingi sikl qayta ochilmaydi. Yangi cycle identifikatori. Oldingi kg tarixda qoladi. Boshqa operator shu kod bilan yangi cycle ochishi mumkin.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/waste/bins/reset`

**Talab asosi** · Ochiq qaror Q47. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#binreset).

Yaqin test — [`waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history` · waste_warehouse.rs:319](../../../tests/waste_warehouse.rs#L319).

#### CR-BINRESET-007

**chiqindi_qabulchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** chiqindi_qabulchi#1 qabul qilgan quti. A yoki D eski qutini bo‘shatmoqda.

**When** aparatchi#1 Reset qiladi.

**Then** Native receiver kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reset`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#binreset).

Yaqin test — [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:376](../../../tests/metalayzer_role.rs#L376).

#### CR-BINRESET-008

**chiqindi_qabulchi#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** chiqindi_qabulchi#1 qabul qilgan quti. A yoki D eski qutini bo‘shatmoqda.

**When** admin#1 Reset qiladi.

**Then** Native receiver kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/waste/bins/reset`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#binreset).

Yaqin test — [`waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus` · metalayzer_role.rs:376](../../../tests/metalayzer_role.rs#L376).
