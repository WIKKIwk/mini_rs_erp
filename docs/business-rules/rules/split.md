# Xomashyoni bo‘lish

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-split) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/split.md) · [Kirish va SQL](../trace/split.md) · [Sinovlar](../coverage/split.md)

**Har bir karta uchun oxirgi tekshiruv** — ERP `7f4bea35`, V2 `ed74dd5c`. [To‘liq SHA va talqin](../README.md). Ishtirokchi roli har bir so‘rovni bajarish huquqini anglatmaydi. [Rol doirasi](../roles.md).

## BR-SPLIT-001

**Bo‘linadigan rulonni skanerlash** — oddiy kesim va tayyorlov sxemasiga mos manbani topish. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`homashyo_rezkachi`](../roles/homashyo_rezkachi.md), [`tayyorlov_ishchisi`](../roles/tayyorlov_ishchisi.md)
- **Kirish** [`GET /v1/mobile/raw-material-split/snapshot`](../http/part-17.md#api-399) · [`GET /v1/mobile/raw-material-split/source`](../http/part-17.md#api-400)
- **Shart va natija** homashyo_rezkachi + RawMaterialSplitAccess o‘z omborida yoki faol tayyorlov_ishchisi large yoki small, team masteri sozlamasi va omborida. available yoki aynan omboridagi prepared_roll paddon birligi. Musbat kg, en va mikron.
- **Rad va istisno** Rezerv, transfer, tashqi joy, boshqa rol bergan assignment yoki noto‘g‘ri kelib chiqish bloklaydi. Master bergan assignment alohida istisno. Guidance blocked javobi muvaffaqiyatli kesim emas.
- **Ta’sir va saqlanadigan holat** Skan stockni sarflamaydi. Worker uchun eski reja manbadan tiklanishi mumkin. POST vaqtida holat qayta tekshiriladi.
- **ERP** [`src/http/router/mobile/brigader.rs:54`](../../../src/http/router/mobile/brigader.rs#L54) `allows_preparation_cutting` · [`src/http/handlers/raw_material_split.rs:20`](../../../src/http/handlers/raw_material_split.rs#L20) `authorize` · [`src/http/handlers/raw_material_split.rs:76`](../../../src/http/handlers/raw_material_split.rs#L76) `source`
- **V2** [`lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart:119`](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L119) `rawSplitSource` · [`lib/src/features/raw_material_split/presentation/raw_material_split_screen.dart:158`](../../../../accord_mobile_v2/lib/src/features/raw_material_split/presentation/raw_material_split_screen.dart#L158) `_sourceLookup`
- **Saqlash** [`src/db/postgres_raw_material_split.rs:23`](../../../src/db/postgres_raw_material_split.rs#L23) `PACKED_ROLL` · [`src/db/postgres_raw_material_split.rs:79`](../../../src/db/postgres_raw_material_split.rs#L79) `load` · [`src/db/postgres_raw_material_split.rs:246`](../../../src/db/postgres_raw_material_split.rs#L246) `read_source` · [`src/db/postgres_raw_material_split.rs:94`](../../../src/db/postgres_raw_material_split.rs#L94) `resolve_source` · [`src/db/postgres_raw_material_split.rs:115`](../../../src/db/postgres_raw_material_split.rs#L115) `resolve_source`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/split.md#br-split-001) · [Iz](../trace/split.md#br-split-001)
- **O‘zgarish ta’siri** [BR-SPLIT-002](../rules/split.md#br-split-002) Oddiy rulonni bo‘lish · [BR-SPLIT-003](../rules/split.md#br-split-003) Katta va kichik Rezka yo‘li · [BR-PADDON-001](../rules/paddon.md#br-paddon-001) Ishlab chiqarish paddoni va ko‘rinish

## BR-SPLIT-002

**Oddiy rulonni bo‘lish** — vazn va en balansini saqlash. **VERIFIED** · ERP + V2

- **Ishtirokchilar** [`homashyo_rezkachi`](../roles/homashyo_rezkachi.md)
- **Kirish** [`POST /v1/mobile/raw-material-split/split`](../http/part-17.md#api-401)
- **Shart va natija** 1–100 chiqish. Gross > bobina, ayirma netto bilan aniq teng. Oddiy rejimda musbat waste va netto yig‘indisi manba kg ga teng. Child eni odatda kamida 355 mm.
- **Rad va istisno** Qolgan en 355 mm yoki ko‘p bo‘lishi yoki enlar yig‘indisi manbadan oshishi rad. Bichimdagi orderga mos va metrli tor rulon istisno. Saqlangan muammo alohida yo‘l.
- **Ta’sir va saqlanadigan holat** O‘lchamlar 6 kasrli birlikda. Xatoda stock yozishdan oldin rad. Yangi splitda oldingi clientning o‘lchovsiz shakli qabul qilinmaydi.
- **ERP** [`src/core/raw_material_split.rs:136`](../../../src/core/raw_material_split.rs#L136) `validate` · [`src/core/raw_material_split.rs:154`](../../../src/core/raw_material_split.rs#L154) `validate_outputs`
- **V2** [`lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart:130`](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L130) `rawSplitSave`
- **Saqlash** [`src/db/postgres_raw_material_split.rs:160`](../../../src/db/postgres_raw_material_split.rs#L160) `validate_cut_orders` · [`src/db/postgres_raw_material_split.rs:326`](../../../src/db/postgres_raw_material_split.rs#L326) `split`
- **Tekshiruv** **ERP** [`raw_material_split_minimum_width_and_exact_cut_plan`:100](../../../src/core/raw_material_split_tests.rs#L100) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/split.md#br-split-002) · [Iz](../trace/split.md#br-split-002)
- **O‘zgarish ta’siri** [BR-SPLIT-004](../rules/split.md#br-split-004) Vazn tafovutini qayd qilish va qo‘llash · [BR-SPLIT-005](../rules/split.md#br-split-005) Bo‘lishni saqlash va qayta yuborish

## BR-SPLIT-003

**Katta va kichik Rezka yo‘li** — tasdiqlangan kadr tartibiga amal qilish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_ishchisi`](../roles/tayyorlov_ishchisi.md)
- **Kirish** [`GET /v1/mobile/raw-material-split/source`](../http/part-17.md#api-400) · `POST /v1/mobile/raw-material-split/start` · [`POST /v1/mobile/raw-material-split/split`](../http/part-17.md#api-401)
- **Master tanlovi** `POST /v1/mobile/preparation/rezka-plan` avval tanlangan kirimlarning umumiy usullarini va versiyalarini qaytaradi. Saqlashda shu masterga tegishli va versiyasi mos rulonlar birga yangilanadi. Ish boshlanguncha apparat va usulni tanlash mumkin. Ish ketayotganda reja qulflanadi. Yechilgan rulon pauzada bo‘lsa, master faqat qoldiqning usulini joriy apparat imkoniyatlari doirasida o‘zgartiradi. Ketma-ketlik oynasidan bitta qoldiq `paused_stock_id` va bo‘sh `receipt_names` bilan tanlanadi. Qoldiq va pauza yozuvi bitta tranzaksiyada yangi versiyaga o‘tadi. `auto` tanlovni ishchiga qaytaradi.
- **Ishchi tanlovi** Keng rulonda `halves` Kichik Rezkaga sig‘adigan, eni imkon qadar teng ikki guruhni, `direct` esa Katta Rezkada har kadr uchun alohida rulonni bildiradi. `small` Kichik Rezkada kadrlar bo‘yicha kesadi. Avtomatik rejimda tor rulon kichik navbatda turadi, Katta Rezka uni QR orqali olib yordam berishi mumkin. Yechilganda amaldagi `cut_mode` qoldiq uchun saqlanadi. Master pauzada yangi usul belgilasa, keyingi davom ettirishda yangi versiya va shu usul tekshiriladi.
- **Ish vaqti** Ishchi QR tekshiruvidan so‘ng ishni boshlaydi. Takroriy start vaqtni yangilamaydi. Shu rulon versiyasini faqat boshlagan ishchi yakunlaydi. Saqlashda boshlanish, tugash va davomiylik kesim bilan birga yoziladi.
- **Rulonni yechish** `detach=true` har bir chiqishni alohida QR bilan saqlaydi. Manba QR o‘zgarmaydi. Qolgan metrajdan parallel kesimdagi eng uzun metraj bir marta, vazndan barcha chiqishlarning netto yig‘indisi ayriladi. Ikkala qoldiq ham musbat bo‘lishi kerak. Atxot oxirida kiritiladi. Har bir kesimning hisobotida manba QR, apparat, usul, kesim joylari, chet qirqimi va chiqqan har bir QR bo‘yicha kadrlar saqlanadi. Rejani o‘zgartirish oldingi hisobotlarga ta’sir qilmaydi.
- **Davom ettirish** Faqat shu ishchi va apparat yangi versiyada `resume=true` bilan davom etadi. Vaqt har bir kesim uchun alohida yoziladi. Yechilgan holatda yana kesim saqlanmaydi.
- **Tugatish** Eng uzun chiqish metraji qolgan metrajga, netto yig‘indisi va jami atxot qolgan vaznga teng bo‘lishi kerak. Faqat tugatilganda manba yopiladi.
- **Diametr** Tayyorlov masteri `rezka_diameter_enabled` ni yoqsa har bir chiqishda musbat `diameter_mm` majburiy. Odatda o‘chiq.
- **Shart va natija** Tayyorlov manbasi va guided_roll. Bir kadrda ish tugagan. Tanlangan usul ishchi apparatiga va uning joriy en chegarasiga mos bo‘lishi shart. Kadrlar tartibi va buyurtma saqlanadi.
- **Rad va istisno** Noto‘g‘ri apparat, issue, assignment, bolada yetarli bo‘lmagan moslik, manbadan uzun metr, tugatishda trim > 0 va waste=0 rad. Trimsiz sxemada nol waste mumkin. Mustaqil kesuvchiga guided yo‘li ochilmaydi.
- **Ta’sir va saqlanadigan holat** Ko‘p kadrli bolada keyingi guided_roll, bitta kadrda tegishli order ID. Bitta rolga kirish barcha apparatlarga ruxsat bermaydi.
- **ERP** [`src/core/raw_material_split/guided.rs:20`](../../../src/core/raw_material_split/guided.rs#L20) `LARGE_APPARATUS_ID` · [`src/core/raw_material_split/guided.rs:70`](../../../src/core/raw_material_split/guided.rs#L70) `cut`
- **V2** [`lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart:119`](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L119) `rawSplitSource`
- **Saqlash** [`src/db/postgres_raw_material_split.rs:134`](../../../src/db/postgres_raw_material_split.rs#L134) `allows_cut` · [`src/db/postgres_raw_material_split.rs:379`](../../../src/db/postgres_raw_material_split.rs#L379) `split` · [`src/db/postgres_raw_material_split.rs:502`](../../../src/db/postgres_raw_material_split.rs#L502) `split` · [`src/db/postgres_raw_material_split.rs:384`](../../../src/db/postgres_raw_material_split.rs#L384) `split` · [`src/db/postgres_raw_material_split.rs:506`](../../../src/db/postgres_raw_material_split.rs#L506) `split`
- **Tekshiruv** **ERP** [`dedicated_preparation_rezka_checks_assigned_stage_and_current_width`:694](../../../src/db/postgres_raw_material_split.rs#L694) · o‘tdi [E24](../test-runs.md#e24). [Testlar va yetishmagan ssenariy](../coverage/split.md#br-split-003) · [Iz](../trace/split.md#br-split-003)
- **O‘zgarish ta’siri** [BR-CUT-010](../rules/cut.md#br-cut-010) Eski rulon uchun Rezka sxemasi · [BR-SPLIT-005](../rules/split.md#br-split-005) Bo‘lishni saqlash va qayta yuborish

## BR-SPLIT-004

**Vazn tafovutini qayd qilish va qo‘llash** — teng kelmagan o‘lchovni yo‘qotmasdan saqlash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`homashyo_rezkachi`](../roles/homashyo_rezkachi.md)
- **Kirish** [`POST /v1/mobile/raw-material-split/issues`](../http/part-17.md#api-397) · [`POST /v1/mobile/raw-material-split/split`](../http/part-17.md#api-401)
- **Shart va natija** O‘z manbasi, 1–1000 belgili izoh. invalid_waste, zero_waste, missing_weight yoki excess_weight yoziladi. Faqat o‘z issue_id si bilan keyingi saqlashda raqamli waste va ayni o‘lcham, orderlar, source hamda revision talab qilinadi.
- **Rad va istisno** Teng va to‘g‘ri hisob muammo emas. Oldingi issue ichida issue, guided manba, tayyorlov ishchisi, o‘zgargan o‘lchov yoki boshqa egada rad. Tafovut = manba − chiqish − chiqindi. Yaroqsiz chiqindi invalid_waste, nol har qanday tafovutdan oldin zero_waste. Musbat farq missing_weight, manfiy farq excess_weight. invalid_waste da saqlangan qiymat None. Uni keyin songa almashtirib eski issue bilan split qilib bo‘lmaydi.
- **Ta’sir va saqlanadigan holat** Qayd o‘zi stockni o‘zgartirmaydi. Keyingi split tafovutni ishorasi bilan saqlaydi. V2 muammo va stock uchun alohida pending ishlatadi.
- **ERP** [`src/http/handlers/raw_material_split.rs:131`](../../../src/http/handlers/raw_material_split.rs#L131) `report_issue` · [`src/core/raw_material_split.rs:100`](../../../src/core/raw_material_split.rs#L100) `validate_recorded_issue` · [`src/core/raw_material_split.rs:286`](../../../src/core/raw_material_split.rs#L286) `validate` · [`src/core/raw_material_split.rs:105`](../../../src/core/raw_material_split.rs#L105) `validate_recorded_issue` · [`src/core/raw_material_split.rs:114`](../../../src/core/raw_material_split.rs#L114) `validate_recorded_issue` · [`src/core/raw_material_split.rs:116`](../../../src/core/raw_material_split.rs#L116) `validate_recorded_issue` · [`src/core/raw_material_split.rs:303`](../../../src/core/raw_material_split.rs#L303) `validate` · [`src/core/raw_material_split.rs:306`](../../../src/core/raw_material_split.rs#L306) `validate`
- **V2** [`lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart:40`](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L40) `rawSplitReportIssue`
- **Saqlash** [`src/db/postgres_raw_material_split.rs:314`](../../../src/db/postgres_raw_material_split.rs#L314) `split` · [`src/db/postgres_raw_material_split.rs:601`](../../../src/db/postgres_raw_material_split.rs#L601) `report_issue` · [`src/db/postgres_raw_material_split.rs:623`](../../../src/db/postgres_raw_material_split.rs#L623) `report_issue` · [`src/db/postgres_raw_material_split.rs:632`](../../../src/db/postgres_raw_material_split.rs#L632) `report_issue` · [`src/db/postgres_raw_material_split.rs:640`](../../../src/db/postgres_raw_material_split.rs#L640) `report_issue`
- **Tekshiruv** **ERP** [`raw_material_split_recorded_issue_requires_unchanged_measurements`:3](../../../src/core/raw_material_split_tests.rs#L3) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/split.md#br-split-004) · [Iz](../trace/split.md#br-split-004)
- **O‘zgarish ta’siri** [BR-SPLIT-002](../rules/split.md#br-split-002) Oddiy rulonni bo‘lish · [BR-SPLIT-005](../rules/split.md#br-split-005) Bo‘lishni saqlash va qayta yuborish

## BR-SPLIT-005

**Bo‘lishni saqlash va qayta yuborish** — ota va bolalar tarixini atomar o‘tkazish. **IMPLEMENTED** · ERP + V2

- **Ishtirokchilar** [`homashyo_rezkachi`](../roles/homashyo_rezkachi.md), [`tayyorlov_ishchisi`](../roles/tayyorlov_ishchisi.md)
- **Kirish** [`POST /v1/mobile/raw-material-split/split`](../http/part-17.md#api-401)
- **Shart va natija** owner_ref va request_id lock. Rol, ref va kalit bo‘yicha replay yangi scope va o‘lchovlardan oldin. POST stockni qulflab eski revision, kg, en va mikronni qayta solishtiradi.
- **Rad va istisno** Boshqa body conflict. Eskirgan qiymat, band manba yoki boshqa order rad. V2 pending kaliti baseUrl va ref dan tuziladi, rol kalit ichida yo‘q. TestMode va boshqa payload bloklangan.
- **Ta’sir va saqlanadigan holat** Paddondan ajratish, parent consumed va qty=0, child stock, mos assignmentni bolalarga ko‘chirish, split, outputs va eventlar bitta transactionda. So‘ng live, ombor va jurnal yangilanadi. Javob yo‘qolsa kalit saqlanadi.
- **ERP** [`src/http/handlers/raw_material_split.rs:110`](../../../src/http/handlers/raw_material_split.rs#L110) `split`
- **V2** [`lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart:7`](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L7) `rawSplitScope` · [`lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart:130`](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L130) `rawSplitSave`
- **Saqlash** [`src/db/postgres_raw_material_split.rs:278`](../../../src/db/postgres_raw_material_split.rs#L278) `split` · [`src/db/postgres_raw_material_split.rs:417`](../../../src/db/postgres_raw_material_split.rs#L417) `split` · [`src/db/postgres_raw_material_split.rs:467`](../../../src/db/postgres_raw_material_split.rs#L467) `split` · [`src/db/postgres_raw_material_split.rs:518`](../../../src/db/postgres_raw_material_split.rs#L518) `split` · [`src/db/postgres_raw_material_split.rs:576`](../../../src/db/postgres_raw_material_split.rs#L576) `split` · [`src/db/postgres_raw_material_split.rs:291`](../../../src/db/postgres_raw_material_split.rs#L291) `split` · [`src/db/postgres_raw_material_split.rs:299`](../../../src/db/postgres_raw_material_split.rs#L299) `split` · [`src/db/postgres_raw_material_split.rs:301`](../../../src/db/postgres_raw_material_split.rs#L301) `split` · [`src/db/postgres_raw_material_split.rs:376`](../../../src/db/postgres_raw_material_split.rs#L376) `split`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/split.md#br-split-005) · [Iz](../trace/split.md#br-split-005)
- **O‘zgarish ta’siri** [BR-SPLIT-006](../rules/split.md#br-split-006) Bola rulon yorlig‘ini qayta olish · [BR-HISTORY-005](../rules/history.md#br-history-005) Tayyorlov jurnalini guruhlash · [BR-STOCK-012](../rules/stock.md#br-stock-012) Xomashyo qoldig‘i va hodisalarini ko‘rish · [BR-MATERIAL-002](../rules/material.md#br-material-002) Material bog‘lash

## BR-SPLIT-006

**Bola rulon yorlig‘ini qayta olish** — chop xatosidan so‘ng yangi stock yaratmaslik. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`homashyo_rezkachi`](../roles/homashyo_rezkachi.md), [`tayyorlov_ishchisi`](../roles/tayyorlov_ishchisi.md)
- **Kirish** [`POST /v1/mobile/raw-material-split/print`](../http/part-17.md#api-398)
- **Shart va natija** Amaldagi split roli va ruxsat, o‘z owner_role, owner_ref, split ID va uning output barcode si. Saqlangan child nomi, brutto va bobina ishlatiladi.
- **Rad va istisno** Boshqa child yoki egasi rad. Drayver ok va done bo‘lmasa chop xato. Oldingi warehouse va apparatni qayta tekshirish saved so‘rovida ko‘rinmaydi.
- **Ta’sir va saqlanadigan holat** Printerga chiqish qaytalanishi mumkin. Yangi split, sarf va stock yaratilmaydi.
- **ERP** [`src/http/handlers/raw_material_split.rs:145`](../../../src/http/handlers/raw_material_split.rs#L145) `print` · [`src/http/handlers/raw_material_split.rs:186`](../../../src/http/handlers/raw_material_split.rs#L186) `saved_print_request`
- **V2** [`lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart:183`](../../../../accord_mobile_v2/lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart#L183) `rawSplitPrint`
- **Saqlash** [`src/db/postgres_raw_material_split.rs:266`](../../../src/db/postgres_raw_material_split.rs#L266) `saved` · [`src/db/postgres_raw_material_split.rs:269`](../../../src/db/postgres_raw_material_split.rs#L269) `saved`
- **Tekshiruv** **ERP** [`raw_material_split_reprint_uses_saved_child_name_gross_and_core`:238](../../../src/http/handlers/raw_material_split.rs#L238) · o‘tdi [E11](../test-runs.md#e11). [Testlar va yetishmagan ssenariy](../coverage/split.md#br-split-006) · [Iz](../trace/split.md#br-split-006)
- **O‘zgarish ta’siri** [BR-SPLIT-005](../rules/split.md#br-split-005) Bo‘lishni saqlash va qayta yuborish · [BR-QR-004](../rules/qr.md#br-qr-004) QR qayta chop etish

## BR-SPLIT-007

**Eski Rezka Repack** — muqobil split yo‘lining amaldagi chegarasini aniqlash. **CONFLICT** · [C-09](../inconsistencies.md#c-09) · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md)
- **Kirish** [`GET /v1/mobile/rezka/source`](../http/part-18.md#api-414) · [`POST /v1/mobile/rezka/split`](../http/part-18.md#api-415) · [`POST /v1/mobile/rezka/split/client-print/prepare`](../http/part-18.md#api-417) · [`POST /v1/mobile/rezka/split/client-print/confirm`](../http/part-18.md#api-416)
- **Shart va natija** RezkaSplitManage va stock entry lookup. Domen kamida ikki chiqish, jami farq ≤ 0.0001. Brak va atxot QR olmaydi. Client prepare EPC beradi, confirm noyob, 30 prefiksli 24 hex EPC larni kutadi.
- **Rad va istisno** Joriy build_rezka_service faqat drayverni ulaydi. with_repack_store faqat cfg(test). Lookup o‘tsa ham write yoki confirm uchun repack_store yo‘q → NotConfigured, 503.
- **Ta’sir va saqlanadigan holat** Testdagi soxta store bilan draft, chop, submit yoki xatoda draftni o‘chirishga urinish bor. Bu test productionda repack saqlanishini isbotlamaydi. raw-material-split boshqa model.
- **ERP** [`src/http/handlers/rezka.rs:118`](../../../src/http/handlers/rezka.rs#L118) `ensure_rezka_access` · [`src/http/handlers/rezka.rs:216`](../../../src/http/handlers/rezka.rs#L216) `rezka_error` · [`src/core/rezka/service.rs:31`](../../../src/core/rezka/service.rs#L31) `new` · [`src/core/rezka/service/normalize.rs:17`](../../../src/core/rezka/service/normalize.rs#L17) `from_request` · [`src/core/rezka/service/flow.rs:19`](../../../src/core/rezka/service/flow.rs#L19) `confirm_client_split` · [`src/core/rezka/service/flow.rs:58`](../../../src/core/rezka/service/flow.rs#L58) `split` · [`src/app_parts/build_admin_service.rs:29`](../../../src/app_parts/build_admin_service.rs#L29) `build_rezka_service`
- **V2** [`lib/src/core/api/rezka/mobile_api_rezka.dart:31`](../../../../accord_mobile_v2/lib/src/core/api/rezka/mobile_api_rezka.dart#L31) `rezkaSplit` · [`lib/src/features/rezka/presentation/rezka_split_screen__RezkaSplitScreenState_methods_01.dart:397`](../../../../accord_mobile_v2/lib/src/features/rezka/presentation/rezka_split_screen__RezkaSplitScreenState_methods_01.dart#L397) `_submit`
- **Tekshiruv** [Tafovut](../inconsistencies.md#c-09). [Testlar va yetishmagan ssenariy](../coverage/split.md#br-split-007) · [Iz](../trace/split.md#br-split-007)
- **O‘zgarish ta’siri** [BR-SPLIT-002](../rules/split.md#br-split-002) Oddiy rulonni bo‘lish · [BR-REZKA-002](../rules/rezka.md#br-rezka-002) Kadr yozish
