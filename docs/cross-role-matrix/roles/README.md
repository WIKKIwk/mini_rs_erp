# Rollar va ularning vakolat chegaralari

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

ERP va V2 da 16 ta identifikator bor. Bevosita ijro yoki ishlab chiqarish boshqaruvida 12 profil, faqat chegarada 2 profil bor. Supplier va Customer uchun shu jarayonlarda mustaqil ijro yo‘li aniqlanmadi. Faollik ushbu kodda ishlaydigan yo‘l borligini anglatadi. Real xodimlar soni yoki loginlar holati o‘qilmadi.

[`models` · models.rs:7](../../../src/core/auth/models.rs#L7) · [`is_apparatus_operator` · models.rs:28](../../../src/core/auth/models.rs#L28) · [`system_role_definitions` · queries.rs:28](../../../src/core/authz/queries.rs#L28) · [`capability_codes_for_role` · queries.rs:90](../../../src/core/authz/queries.rs#L90) · [`principal_has_admin_workspace_access` · roles.rs:93](../../../src/core/admin/service/roles.rs#L93) · [`principal_has_capability` · roles.rs:113](../../../src/core/admin/service/roles.rs#L113) · [`principal_assignment` · roles.rs:273](../../../src/core/admin/service/roles.rs#L273) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`UserRole` · app_models_declarations_part_01.dart:4](../../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L4) · [`UserRole` · app_models_declarations_part_01.dart:27](../../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L27) · [`allows` · route_access.dart:25](../../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L25) · [`role_routes` · role_routes.dart:3](../../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L3) · [`route_capabilities` · route_capabilities.dart:159](../../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L159)

Profil kodi boshlang‘ich kalit. Faol hisob, capability, serverdagi amaldagi assignment, router va obyekt holati birga tekshiriladi. I mustaqil worker login bilan keladi. Uni standart rol tanlovida topmaslik ishlamaydi degani emas. A maxsus apparat ro‘yxatiga bog‘liq. Legacy fallback profilining nomi bilan haqiqiy ijrochi almashtirilmadi. G, R, S, M va C uchun maxsus rol tekshiruvlarini boshqa profildagi qo‘shimcha capability almashtirmaydi. Alias alohida rol sifatida sanalmaydi.

| Belgi | Server kodi | Rol | Ssenariyda qatnashishi |
|---|---|---|---|
| [A](#a) | `aparatchi` | Aparatchi | 1088 |
| [R](#r) | `rezka_master` | Rezka master | 688 |
| [G](#g) | `brigader` | Brigader | 471 |
| [D](#d) | `admin` | Admin | 599 |
| [T](#t) | `tayyorlov_masteri` | Tayyorlov masteri | 383 |
| [I](#i) | `tayyorlov_ishchisi` | Tayyorlov ishchisi | 142 |
| [H](#h) | `homashyo_rezkachi` | Homashyo rezkachisi | 85 |
| [P](#p) | `material_taminotchi` | Material ta’minotchi | 285 |
| [Q](#q) | `qolipchi` | Qolipchi | 160 |
| [B](#b) | `boyoqchi` | Bo‘yoqchi | 26 |
| [M](#m) | `metalayzer` | Metalayzer | 65 |
| [C](#c) | `chiqindi_qabulchi` | Chiqindi qabulchi | 53 |
| [S](#s) | `sales_manager` | Sales Manager · chegara | 48 |
| [W](#w) | `werka` | Omborchi · chegara | 82 |

Bitta ssenariyda bir nechta rol bo‘lishi mumkin. Oxirgi ustun jamlanmaydi.

## A

**Aparatchi** · `aparatchi`

| Kesim | Chegara |
|---|---|
| Vazifa va obyekt | Biriktirilgan ishlab chiqarish uskunasida order, smena, WIP, rulon, material va hisobot bilan ishlaydi. |
| Boshlaydi | Ishchi navbatidan Start, Bosma rang sinovi, material so‘rovi, tegishli paytda Freeze muammosi. |
| Davom ettiradi | Mos A yoki Cutdagi R dan oddiy Resume. Vaqtinchalik qaytishda avvalgi rezerv saqlanadi. Bichimdagi I kabi team.worker_id bog‘lanishi yo‘q. |
| Yakunlaydi | Pause, rulonni yechish, kadr va sikl, Complete. Nol chiqishda boshqaruvchi qarori talab qilinishi mumkin. |
| Bekor qilish yoki qaytarish | O‘zining ishlatilmagan Starti, yaroqli claim, o‘zi bajargan Resume, o‘zi qayta ochgan hali boshlanmagan continuation. |
| Kimga topshiradi | Keyingi operatorga ishlab chiqarilgan QR yoki pauzadagi ish. P ga material, Q ga qolip, B ga qaytim, C ga quti, W ga final mahsulot. |
| Kimdan oladi | P/T material, Q fizik komplekt, avvalgi bosqich yoki opening WIP, D/G tayyorlagan navbat. |
| Boshqa rolga ta’siri | A darajasi Brigader bo‘lsa ombor assignmenti mumkin. Bu alohida brigader loginiga teng emas. |

[`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`is_apparatus_operator` · models.rs:28](../../../src/core/auth/models.rs#L28) · [`UserRole` · app_models_declarations_part_01.dart:27](../../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L27)

[Start va bandlik](../operations/01-sessiya.md#start) · [Oddiy Resume](../operations/01-sessiya.md#resume) · [Re-pause vakolati va tarix](../operations/01-sessiya.md#repause) · [Tegilmagan Startni bekor qilish](../operations/01-sessiya.md#cancel) · [Order yoki bosqichni muzlatish va xavfsiz to‘xtash](../operations/02-bosqich.md#freeze) · [Bosqichlar orasida WIP va QR da’vosi](../operations/04-wip.md#wip) · [Ombor mas’uli, apparat scope va olib tashlash](../operations/14-inventar.md#whassign)

Tekshiruv namunasi · [CR-START-015](../operations/01-sessiya.md#cr-start-015) · [`configured_free_pick_bosma_can_run_a_nonadjacent_urgent_order` · temporary_pause.rs:487](../../../tests/temporary_pause.rs#L487)

## R

**Rezka master** · `rezka_master`

| Kesim | Chegara |
|---|---|
| Vazifa va obyekt | Faol Cut apparatlari, ishchilar ro‘yxati, kadrlar, QR va paddonlar. |
| Boshlaydi | Cut ishini o‘zi boshlashi va master menyusida Cut assignment, order flag, print-side, sharing ni o‘zgartirishi mumkin. |
| Davom ettiradi | A yoki R ning pauzadagi mos Cut ishini Resume qiladi. Boshqa texnologiya vakolati berilmaydi. |
| Yakunlaydi | Kadr, Roll Complete, Cut Complete, Reclose uchun o‘z continuationi. |
| Bekor qilish yoki qaytarish | O‘z Resume ini Re-pause. Cancel Start va input return marshruti bor, yangi PG kalitlari bo‘yicha F1 va F2. |
| Kimga topshiradi | Keyingi Cut operatoriga ish yoki QR, W ga yakuniy paddon, A ga uskunalar doirasi. |
| Kimdan oladi | A yoki R dan pauzadagi ish. Oldingi bosqichdan yaroqli WIP. Opening lookup bo‘yicha F9. |
| Boshqa rolga ta’siri | R1 ning ishchi ro‘yxati va umumiy paddon sozlamasi R2 va A kartalarini o‘zgartiradi. |

[`allows` · rezka_master.rs:28](../../../src/http/router/mobile/rezka_master.rs#L28) · [`allows` · rezka_master.rs:84](../../../src/http/router/mobile/rezka_master.rs#L84) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`build` · production_orders_state.dart:511](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/production_orders_state.dart#L511)

[Apparat biriktirish va olib tashlash](../operations/02-bosqich.md#machine) · [Rezka yorlig‘i, tara rejimi va bosma tomoni](../operations/03-reja.md#rezset) · [Rezka kadrini o‘qish, yozish va qayta yuklash](../operations/03-reja.md#rezframe) · [Roll Complete va waste chegarasi](../operations/03-reja.md#roll) · [Paddon ko‘rinishi va erkin ko‘chirish](../operations/12-paddon.md#palpolicy) · [Finishdan keyin Preview va Reopen](../operations/01-sessiya.md#reopen)

Tekshiruv namunasi · [CR-MACHINE-001](../operations/02-bosqich.md#cr-machine-001) · [`rezka_master_changes_only_cut_worker_access_and_detects_stale_choices` · rezka_master.rs:171](../../../src/http/admin_route_tests/rezka_master.rs#L171)

## G

**Brigader** · `brigader`

| Kesim | Chegara |
|---|---|
| Vazifa va obyekt | Reja, order, xarita, uskunalar, navbat va nazorat talablari. |
| Boshlaydi | Xarita, navbat o‘zgarishi, hold, Freeze, Opening WIP va ruxsatli standart sozlamalar. |
| Davom ettiradi | Admin tuzgan rejani amaldagi revision bilan tahrirlash, holdni yechish yoki tegishli apparatlar orasida ko‘chirish. |
| Yakunlaydi | Ruxsatli yakun, shu jumladan erta yopish yoki tegishli qaror. Faol ishda operatorning xavfsiz stopi kutiladi. |
| Bekor qilish yoki qaytarish | Unfreeze yoki pending requestni bekor qilish, unused opening yozuvini void. |
| Kimga topshiradi | A/R ga reja, assignment yoki stop so‘rovi. P/Q ga yangilangan order talabi. |
| Kimdan oladi | D yoki S ning xaritasi, A/R hisobotlari va qaror kutayotgan ishlar. |
| Boshqa rolga ta’siri | Router bilan chegaralangan boshqaruvchi. D bilan barcha yo‘llari bir xil deb qaralmaydi. |

[`enforce_scope` · brigader.rs:16](../../../src/http/router/mobile/brigader.rs#L16) · [`allows` · brigader.rs:79](../../../src/http/router/mobile/brigader.rs#L79) · [`principal_has_admin_workspace_access` · roles.rs:93](../../../src/core/admin/service/roles.rs#L93) · [`allows` · route_access.dart:32](../../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L32)

[Production Map saqlash va tahrir](../operations/03-reja.md#map) · [Navbatni tartiblash va siyosat](../operations/03-reja.md#queue) · [Muddatidan oldin yopish](../operations/02-bosqich.md#early) · [Order yoki bosqichni muzlatish va xavfsiz to‘xtash](../operations/02-bosqich.md#freeze) · [Opening WIP bekor qilish](../operations/04-wip.md#void) · [Ochilgan order tahriri, material himoyasi va Flexo Lak](../operations/15-qarorlar.md#editorder)

Tekshiruv namunasi · [CR-VOID-001](../operations/04-wip.md#cr-void-001) · [`opening_wip_delete_voids_only_unused_batches_and_cancels_last_intake` · opening_wip.rs:829](../../../src/core/production_map/tests/opening_wip.rs#L829)

## D

**Admin** · `admin`

| Kesim | Chegara |
|---|---|
| Vazifa va obyekt | Ishlab chiqarishga tegishli boshqaruv, master va apparat doirasi, inventar va trening. |
| Boshlaydi | Order, map, Opening WIP, jamoa, ombor assignmenti, schedule, training workspace. |
| Davom ettiradi | Reja va doirani yangilash, approval, transfer, shartli qayta ochish. |
| Yakunlaydi | Early close yoki completion decision, boshqariladigan orderni arxivga chiqarish. |
| Bekor qilish yoki qaytarish | Freeze so‘rovini bekor qilish, unused openingni void, schedule cancel, tegishli transferni bekor qilish. |
| Kimga topshiradi | G va operatorlarga reja. T ga jamoa va order. Ombor mas’ullariga doira. |
| Kimdan oladi | A yoki R ning yakun so‘rovi, S yoki G rejasi, T/I holati. |
| Boshqa rolga ta’siri | D rolida barcha ishchilar o‘rniga Re-pause, W receive yoki C receive qilish vakolati yo‘q. |

[`is_admin_workspace_manager` · models.rs:32](../../../src/core/auth/models.rs#L32) · [`role_assignments` · roles.rs:89](../../../src/http/handlers/admin/system/roles.rs#L89) · [`upsert_role_assignment` · roles.rs:62](../../../src/core/admin/service/roles.rs#L62) · [`authorize` · preparation.rs:55](../../../src/http/handlers/preparation.rs#L55)

[Kutilayotgan orderni ochish va ishlab chiqarishga uzatish](../operations/03-reja.md#order) · [Nol chiqish bilan tugatish so‘rovi va qaror](../operations/02-bosqich.md#approve) · [Apparat biriktirish va olib tashlash](../operations/02-bosqich.md#machine) · [A’zolik, kesim va master almashinuvi](../operations/05-tayyorlov-va-bichim.md#team) · [Ombor mas’uli, apparat scope va olib tashlash](../operations/14-inventar.md#whassign) · [O‘quv rejimi, xarita va virtual kirim](../operations/17-oquv.md#train)

Tekshiruv namunasi · [CR-APPROVE-001](../operations/02-bosqich.md#cr-approve-001) · [`queue_complete_without_output_creates_admin_completion_request` · completion_requests.rs:4](../../../src/http/admin_route_tests/completion_requests.rs#L4) · [`admin_approves_zero_output_completion_request_and_closes_order_with_issue_history` · completion_requests.rs:246](../../../src/http/admin_route_tests/completion_requests.rs#L246)

## T

**Tayyorlov masteri** · `tayyorlov_masteri`

| Kesim | Chegara |
|---|---|
| Vazifa va obyekt | Mas’ul order, jamoa, apparat, qabul, retsept, material, bichim rejasi va jurnal. |
| Boshlaydi | Kirim, retsept, sarf, kesish rejasi, belgilangan omborga xomashyo transferi. |
| Davom ettiradi | Ruxsatli orderda pending rejani yangilash, o‘z ishchisini boshqarish, tayyorlov ombori va retseptidan foydalanish. |
| Yakunlaydi | Order yoki bichimni boshqarish doirasida muzlatish va erta yopish. Ishchi boshlagan rulonlarni zarur bo‘lsa I yechadi. |
| Bekor qilish yoki qaytarish | Ishlanmagan receipt reversal va pending bichimni bekor qilish. Ishlangan sarfga cheklov bor. |
| Kimga topshiradi | I ga reja va uskuna, A/P/H/R ga material va mos skan izohi, boshqa mas’ulga transfer. |
| Kimdan oladi | D bergan order va jamoa. Boshqa ombordan qabul. I dan haqiqiy rulonlar va bichim jurnali. |
| Boshqa rolga ta’siri | Master almashuvi login, eski jurnal va ishchilar a’zoligiga bir xil ta’sir qilmaydi. |

[`authorize` · preparation.rs:55](../../../src/http/handlers/preparation.rs#L55) · [`worker_has_active_cutting` · workers.rs:397](../../../src/db/postgres_preparation/workers.rs#L397) · [`cutting_worker` · cutting_work.rs:24](../../../src/http/handlers/preparation/cutting_work.rs#L24) · [`_readQueue` · preparation_work_map_screen.dart:193](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_work_map_screen.dart#L193)

[A’zolik, kesim va master almashinuvi](../operations/05-tayyorlov-va-bichim.md#team) · [Ishchi profili va loginni kim boshqaradi](../operations/05-tayyorlov-va-bichim.md#worker) · [Bichim va formula suratini jamoaga topshirish](../operations/05-tayyorlov-va-bichim.md#cutplan) · [Bichimni muzlatish, erta yopish va bekor qilish](../operations/05-tayyorlov-va-bichim.md#cutctrl) · [Orderga tayyorlov sarfi va FIFO](../operations/06-tayyorlov-materiali.md#pconsume) · [Tayyorlov jurnali, tarixiy vazn va partiya](../operations/06-tayyorlov-materiali.md#pjournal)

Tekshiruv namunasi · [CR-TEAM-001](../operations/05-tayyorlov-va-bichim.md#cr-team-001) · [`check_settings` · preparation_apparatus_settings.rs:427](../../../src/http/admin_route_tests/preparation_apparatus_settings.rs#L427)

## I

**Tayyorlov ishchisi** · `tayyorlov_ishchisi`

| Kesim | Chegara |
|---|---|
| Vazifa va obyekt | Jamoasidagi katta yoki kichik Rezka, ishchi navbat va o‘z bichim rulonlari. |
| Boshlaydi | O‘z jamoasi va uskunasidagi bo‘sh bichimni Start. Tegishli guided split. |
| Davom ettiradi | Avval biriktirilgan worker_id bilan Resume. Xuddi shu jamoaning ikkinchi a’zosi egani avtomatik almashtirmaydi. |
| Yakunlaydi | DetachRoll va Complete, master stopiga javob, yaroqli split va yorliq. |
| Bekor qilish yoki qaytarish | O‘z ishini pauza qilish mumkin. Master Cancel yoki boshqa ishchining ochiq claimini yechish vakolati tasdiqlanmadi. |
| Kimga topshiradi | T ga haqiqiy chiqish, qoldiq va tarix. Navbatdagi bosqichga belgilangan bola rulon. |
| Kimdan oladi | T rejasi, amaldagi kesim, mos xomashyo. Oldingi bosqich bajarilgan bo‘lsa keyingi guided bo‘lak. |
| Boshqa rolga ta’siri | Kundalik chiqindi va live obunada F6, F8. A/R ning umumiy queue-actionidan alohida router. |

[`enforce_scope` · brigader.rs:29](../../../src/http/router/mobile/brigader.rs#L29) · [`allows_preparation_cutting` · brigader.rs:54](../../../src/http/router/mobile/brigader.rs#L54) · [`require_cutting_worker` · cutting_work.rs:35](../../../src/http/handlers/preparation/cutting_work.rs#L35) · [`_activeWarehouse` · preparation_cutting_work_screen.dart:67](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_cutting_work_screen.dart#L67)

[Bichimni olish](../operations/05-tayyorlov-va-bichim.md#cutstart) · [Bichim pauzasi, astatka va davom ettirish](../operations/05-tayyorlov-va-bichim.md#cutpause) · [Bichim rulonini kirim qilish va yopish](../operations/05-tayyorlov-va-bichim.md#cutroll) · [Katta kesimdan kichikka yo‘naltirilgan rulon](../operations/07-rulon-kesish.md#guided) · [Kunlik chiqindi va bichim astatkasi](../operations/10-boyoq-va-chiqindi.md#dailywaste) · [Jonli ko‘rinish, sessiya va o‘zgargan doira](../operations/16-jonli-navbat.md#live)

Tekshiruv namunasi · [CR-CUTSTART-001](../operations/05-tayyorlov-va-bichim.md#cr-cutstart-001) · [`preparation_cutting_handoff_serializes_claims_and_records_actual_rolls` · preparation_orders.rs:474](../../../src/http/admin_route_tests/preparation_orders.rs#L474)

## H

**Homashyo rezkachisi** · `homashyo_rezkachi`

| Kesim | Chegara |
|---|---|
| Vazifa va obyekt | Mustaqil xomashyo qirqimi, ona va bola rulon, tarozi, chiqindi. |
| Boshlaydi | Scope bo‘yicha manbani skan qilish, mustaqil split va farq sababini kiritish. |
| Davom ettiradi | O‘z saqlangan qirqimini o‘qish va chopni retry qilish. I guided rejasini shu huquq bilan olmaydi. |
| Yakunlaydi | Qirqim summa va idempotency bilan yoziladi. Tasdiqlangan bola rulonlar chopga o‘tadi. |
| Bekor qilish yoki qaytarish | Saqlangan qirqimni boshqa xodim nomidan qaytaradigan umumiy amal topilmadi. Xatoda qisman yozuv qolmasligi kerak. |
| Kimga topshiradi | Ombor yoki keyingi operatorga yangi QR, C ga ruxsatli quti, T ga izohli harakat. |
| Kimdan oladi | P/T tomondan berilgan yaroqli ona rulon, tegishli ombor va uskuna. |
| Boshqa rolga ta’siri | Avvalgi QRning qayta sarflanishi va I bilan aralashishi oldi olinishi kerak. |

[`report_issue` · raw_material_split.rs:145](../../../src/http/handlers/raw_material_split.rs#L145) · [`guided` · guided.rs:20](../../../src/core/raw_material_split/guided.rs#L20) · [`operator_capability` · waste.rs:234](../../../src/http/handlers/waste.rs#L234)

[Mustaqil xomashyo rulonini bo‘lish](../operations/07-rulon-kesish.md#split) · [Qirqim vaznidagi tafovut va sabab](../operations/07-rulon-kesish.md#diff) · [Bo‘lingan rulon yorlig‘ini tiklash](../operations/07-rulon-kesish.md#splitqr) · [Jurnal izohi, auditoriya va QR orqali ko‘rish](../operations/06-tayyorlov-materiali.md#notes) · [Qutini ro‘yxatga olish va umumiy sikl](../operations/10-boyoq-va-chiqindi.md#bin)

Tekshiruv namunasi · [CR-SPLIT-001](../operations/07-rulon-kesish.md#cr-split-001) · [`raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage` · raw_material_split.rs:249](../../../src/db/tests/raw_material_split.rs#L249)

## P

**Material ta’minotchi** · `material_taminotchi`

| Kesim | Chegara |
|---|---|
| Vazifa va obyekt | Ta’minot vazifasi, ombor, order materiali, assignment, RPS, EPC va transfer. |
| Boshlaydi | Material qabul, bog‘lash, print, joy almashtirish va transfer. |
| Davom ettiradi | Tegishli scope bilan o‘z batchi hamda o‘ziga biriktirilgan mover so‘rovini davom ettirish. |
| Yakunlaydi | Jismoniy kirim, topshiriq bo‘yicha tanlangan materialni tasdiqlash yoki transferni tugatish. |
| Bekor qilish yoki qaytarish | Bo‘sh bog‘lanishni yechish, ruxsatli transfer bekori, ishlatilmagan stock tuzatishi. |
| Kimga topshiradi | A/R ga tayyor material, T yoki boshqa mas’ulga transfer. |
| Kimdan oladi | A signal yoki so‘rov, order talabi, ruxsatli omborga kirim. |
| Boshqa rolga ta’siri | P2 ning ombori bir xil bo‘lsa ham P1 mover qarorini egallamaydi. |

[`raw_material_unlink_stock_guard` · raw_material_intake_candidates.rs:297](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_intake_candidates.rs#L297) · [`from_principal` · service.rs:259](../../../src/core/rps_batch/service.rs#L259) · [`transfer_action` · postgres_inventory_movements_trait_impl.rs:72](../../../src/db/postgres_inventory_movements_trait_impl.rs#L72)

[Ta’minot va qolip vazifalarini ajratish](../operations/08-material-topshirish.md#tasks) · [Rulonni order va apparatga bog‘lash](../operations/08-material-topshirish.md#link) · [Ishchi so‘rovi, ta’minotchi yoki rahbar qarori](../operations/08-material-topshirish.md#request) · [GScale katalogi, RPS siklini ochish va yangilash](../operations/09-partiya-va-metallash.md#batch) · [Mavjud xomashyoni tuzatish yoki yashirish](../operations/14-inventar.md#stockedit) · [Ikki tomonlama tasdiq, jo‘natish va qabul](../operations/14-inventar.md#transit)

Tekshiruv namunasi · [CR-TASKS-001](../operations/08-material-topshirish.md#cr-tasks-001) · [`supply_tasks_auth_rejects_wrong_role_kind_bad_limits_and_empty_scope_leaks` · supply_tasks.rs:225](../../../src/http/admin_route_tests/supply_tasks.rs#L225)

## Q

**Qolipchi** · `qolipchi`

| Kesim | Chegara |
|---|---|
| Vazifa va obyekt | Fizik qolip komplekti, warehouse, checkout, rework, metraj va qolip paddoni. |
| Boshlaydi | Biriktirish, chiqarish, joylashtirish va rework uchun ruxsatli harakatlar. |
| Davom ettiradi | Mavjud fizik setni qaytarish, tanlangan elementlarni qayta ishlashdan olish. |
| Yakunlaydi | Haqiqiy to‘liq set bo‘lsa ish davomiga asos. Qaytarish va mahsulot ko‘chirish alohida. |
| Bekor qilish yoki qaytarish | Checkout return uchun mos tanlov va warehouse. Operatorning sessiyasini Q yopmaydi. |
| Kimga topshiradi | A ga fizik qolip, ta’minot yoki transferda tegishli omborga aktiv. |
| Kimdan oladi | A dan qolip so‘rovi va ishlatilgan qolip, ombordan mos komplekt. |
| Boshqa rolga ta’siri | Boshqa ishdagi checkout yoki rework muqobil to‘plam bilan ham Startni to‘sishi mumkin. |

[`qolip-automatic-start` · qolip-automatic-start.md:3](../../../docs/qolip-automatic-start.md#L3) · [`qolip-paddons-and-archive` · qolip-paddons-and-archive.md:3](../../../docs/qolip-paddons-and-archive.md#L3) · [`capability_codes_for_role` · queries.rs:90](../../../src/core/authz/queries.rs#L90)

[Katak, QR va qolipni ishchiga berish](../operations/11-qolip.md#issue) · [Bosma Start va avtomatik qolip tasdig‘i](../operations/11-qolip.md#toolstart) · [Fizik qolipni qaytarish va Resume](../operations/11-qolip.md#toolback) · [Mahsulot, to‘plam va katalog bo‘yicha ko‘chirish](../operations/11-qolip.md#toolset) · [Qolipni qayta ishlash va metraj sikli](../operations/11-qolip.md#rework) · [Qolip paddoni, arxiv va ma’lumot](../operations/11-qolip.md#toolstore)

Tekshiruv namunasi · [CR-REWORK-001](../operations/11-qolip.md#cr-rework-001) · [`rework_partial_returns_enable_only_selected_mileage_and_stale_ids_do_not_reset_later_visits` · rework_tests.rs:90](../../../src/core/qolip/rework_tests.rs#L90)

## B

**Bo‘yoqchi** · `boyoqchi`

| Kesim | Chegara |
|---|---|
| Vazifa va obyekt | Bosma qaytimi, rasm, aralashma, spirt va sof bo‘yoq hisobi. |
| Boshlaydi | Yuborilgan qaytimni ochib hisoblash. |
| Davom ettiradi | Rasmli pending yozuvni to‘ldirish. B1 va B2 alohida login, ikki martalik yakun tekshiriladi. |
| Yakunlaydi | Mazkur qaytimning complete amali. |
| Bekor qilish yoki qaytarish | Yakunlangan qaytimni bekor qilish yoki ikkinchi marta hisoblash uchun alohida rollback yo‘li topilmadi. |
| Kimga topshiradi | Bosma hisobotiga yakuniy miqdorlar va o‘qiladigan natija. |
| Kimdan oladi | A yoki ruxsatli G/D yuborgan qaytim. |
| Boshqa rolga ta’siri | B ga mo‘ljallangan ro‘yxat huquqi rasm yuklagan operatornikidan farq qiladi. |

[`prepare_request` · returned_paint.rs:220](../../../src/core/returned_paint.rs#L220) · [`requests` · returned_paint.rs:38](../../../src/http/handlers/returned_paint.rs#L38) · [`_openReturnedPaintInput` · boyoqchi_astatka_screen.dart:67](../../../../accord_mobile_v2/lib/src/features/boyoqchi/presentation/boyoqchi_astatka_screen.dart#L67)

[Bosma qaytimini bo‘yoqchiga topshirish](../operations/10-boyoq-va-chiqindi.md#paint) · [Qaytim hisobini yakunlash va dublikat](../operations/10-boyoq-va-chiqindi.md#paintdone) · [Rasm va profilga bog‘liq qoralama](../operations/10-boyoq-va-chiqindi.md#paintimg) · [Bosma astatka, qaytim va interval](../operations/13-hisobot.md#bosreport)

Tekshiruv namunasi · [CR-PAINT-001](../operations/10-boyoq-va-chiqindi.md#cr-paint-001) · [`aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it` · boyoqchi_returned_paint.rs:127](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L127)

## M

**Metalayzer** · `metalayzer`

| Kesim | Chegara |
|---|---|
| Vazifa va obyekt | Skan qilingan xomashyo va metallash tarixi. |
| Boshlaydi | Yaroqli barcode ni tekshirish va metallash belgisi qo‘yish. |
| Davom ettiradi | Oldin belgilangan materialni qayta o‘qish, o‘z doirasidagi tarix. |
| Yakunlaydi | Metallashni qayd etish. Bu alohida ombor kirimi yoki miqdor sarfi emas. |
| Bekor qilish yoki qaytarish | Begona profilga o‘tkazish yoki belgini o‘chirish uchun umumiy amal isbotlanmadi. |
| Kimga topshiradi | Keyingi operator va ta’minotchiga shu identifikatorning yangilangan belgisi, C ga mos quti. |
| Kimdan oladi | Ombordan ruxsatli QR. |
| Boshqa rolga ta’siri | Metallash va orderda in_use bo‘lishi alohida holat. Q22 qarori kerak. |

[`operator_capability` · waste.rs:234](../../../src/http/handlers/waste.rs#L234) · [`capability_codes_for_role` · queries.rs:90](../../../src/core/authz/queries.rs#L90)

[Metallash, qayta skan va tarix](../operations/09-partiya-va-metallash.md#metal) · [Xomashyo qoldig‘i, voqealar va orderga nomzod](../operations/14-inventar.md#stock) · [Qutini ro‘yxatga olish va umumiy sikl](../operations/10-boyoq-va-chiqindi.md#bin) · [Qutini topshirish, almashtirish va retry](../operations/10-boyoq-va-chiqindi.md#binswap)

Tekshiruv namunasi · [CR-METAL-001](../operations/09-partiya-va-metallash.md#cr-metal-001) · [`scan_mark_rescan_is_role_scoped_and_does_not_change_stock` · metalayzer.rs:370](../../../tests/metalayzer.rs#L370)

## C

**Chiqindi qabulchi** · `chiqindi_qabulchi`

| Kesim | Chegara |
|---|---|
| Vazifa va obyekt | Quti, tara, tolerans, manba, sikl, real vazn va chiqindi ombori. |
| Boshlaydi | Bo‘sh qutini register/configure, tegishli apparatlar va tarani belgilash. |
| Davom ettiradi | Topshirilgan qutini tekshirish, zarur tafovut sababini olish va qabul omborini tanlash. |
| Yakunlaydi | Gross va tara bilan qabul, yaroqli sikl bo‘yicha bir martalik stock kirimi. |
| Bekor qilish yoki qaytarish | Mos shartda reset. Oldingi ombor kirimi bekor qilinadigan umumiy vakolat sifatida qaralmaydi. |
| Kimga topshiradi | Operatorga bo‘sh quti, chiqindi omboriga tasdiqlangan miqdor. |
| Kimdan oladi | A yoki boshqa qo‘llanadigan operatordan sealed quti. R uchun F7, I astatkasi m birligida alohida. |
| Boshqa rolga ta’siri | Tara yoki access o‘zgarishi band qutini va kutilgan kg ni buzmasligi kerak. |

[`is_receiver` · waste.rs:138](../../../src/http/handlers/waste.rs#L138) · [`receiver` · waste.rs:155](../../../src/http/handlers/waste.rs#L155) · [`operator_capability` · waste.rs:234](../../../src/http/handlers/waste.rs#L234) · [`reconcile` · entries.rs:213](../../../src/db/postgres_waste_bins/entries.rs#L213)

[Qutini ro‘yxatga olish va umumiy sikl](../operations/10-boyoq-va-chiqindi.md#bin) · [Ishlab chiqarish chiqindisi va pending yozuv](../operations/10-boyoq-va-chiqindi.md#wentry) · [Qutini topshirish, almashtirish va retry](../operations/10-boyoq-va-chiqindi.md#binswap) · [Tortish, tara, tafovut va chiqindi ombori](../operations/10-boyoq-va-chiqindi.md#weigh) · [Eski kirimga ombor berish va qutini bo‘shatish](../operations/10-boyoq-va-chiqindi.md#binreset)

Tekshiruv namunasi · [CR-BIN-001](../operations/10-boyoq-va-chiqindi.md#cr-bin-001) · [`verify_bin_race_and_scope` · waste_warehouse.rs:432](../../../tests/waste_warehouse.rs#L432)

## S

**Sales Manager · chegara** · `sales_manager`

| Kesim | Chegara |
|---|---|
| Vazifa va obyekt | Faqat ishlab chiqarishga boruvchi order, reja va rasm. |
| Boshlaydi | with-order, yaroqli map tahriri. |
| Davom ettiradi | Ruxsatli original order va map. |
| Yakunlaydi | Savdo doirasida saqlash. |
| Bekor qilish yoki qaytarish | Worker stop yoki rollback vakolati yo‘q. |
| Kimga topshiradi | G/D ga saqlangan order va xarita. |
| Kimdan oladi | Ruxsatli reja va order o‘qishi. |
| Boshqa rolga ta’siri | Navbat mutatsiyasi alohida yopiq. |

[`sales_scope_allows_planning_and_rejects_operational_methods` · sales.rs:136](../../../src/http/router/mobile/sales.rs#L136) · [`sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations` · sales_permissions.rs:4](../../../src/http/admin_route_tests/sales_permissions.rs#L4)

[Kutilayotgan orderni ochish va ishlab chiqarishga uzatish](../operations/03-reja.md#order) · [Production Map saqlash va tahrir](../operations/03-reja.md#map) · [Navbatni tartiblash va siyosat](../operations/03-reja.md#queue) · [Ochilgan order tahriri, material himoyasi va Flexo Lak](../operations/15-qarorlar.md#editorder)

Tekshiruv namunasi · [CR-ORDER-021](../operations/03-reja.md#cr-order-021) · [`sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations` · sales_permissions.rs:31](../../../src/http/admin_route_tests/sales_permissions.rs#L31)

## W

**Omborchi · chegara** · `werka`

| Kesim | Chegara |
|---|---|
| Vazifa va obyekt | Faqat ishlab chiqarishdan omborga yakuniy mahsulot va ishlab chiqarishga kiruvchi ombor harakati. |
| Boshlaydi | Preview yoki ruxsatli transfer. |
| Davom ettiradi | Previewdan keyin o‘ziga tayinlangan omborga kirim. |
| Yakunlaydi | WIP yoki paddon receive. |
| Bekor qilish yoki qaytarish | Kirimdan keyin operator unlocki yoki takroriy kirim bloklanadi. |
| Kimga topshiradi | Qabul natijasi va bandlikni operatorlarga ko‘rsatadi. |
| Kimdan oladi | A/R yakuniy QR va paddoni. |
| Boshqa rolga ta’siri | werka kodi, omborchi eski alias. |

[`models` · models.rs:9](../../../src/core/auth/models.rs#L9) · [`warehouse-qr-preview` · warehouse-qr-preview.md:3](../../../docs/warehouse-qr-preview.md#L3) · [`isApparatusOperator` · app_models_declarations_part_01.dart:32](../../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L32)

[Bitta WIPni tayyor mahsulotga olish](../operations/12-paddon.md#singlein) · [Yakuniy mahsulotni paddon bilan omborga topshirish](../operations/12-paddon.md#palin) · [Muhrni ochish va ko‘chirishga qaytish](../operations/12-paddon.md#unseal) · [Ikki tomonlama tasdiq, jo‘natish va qabul](../operations/14-inventar.md#transit)

Tekshiruv namunasi · [CR-SINGLEIN-007](../operations/12-paddon.md#cr-singlein-007) · [`warehouse_qr_preview_never_receives_and_explicit_receipt_is_scoped` · warehouse_qr.rs:483](../../../tests/warehouse_qr.rs#L483)
