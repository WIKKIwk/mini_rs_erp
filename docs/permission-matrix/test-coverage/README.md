# Test qoplamasi

Kod nusxalari · ERP `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` · Mobile V2 `ed74dd5c68f6323dffef7c03e2caa32de1453fa9`.

Manba indeksida 2 396 Rust va 3 238 Dart test deklaratsiyasi yoki dinamik guruh joyi ko‘rib chiqildi. Bu repodagi testlarning aniq jami emas. 102 ta qoidalar oilasiga 433 ta turli ERP va 425 ta V2 joyi bog‘landi. Rust ro‘yxatida 45 ta joyda `#[ignore]` bor. Test mavjudligi uning CI da yurganini bildirmaydi.

[Har amal bo‘yicha 12 katak](rules.csv) · [Oilalar](families.csv) · [Funksiya va test nomlari](tests.csv) · [Qidiruv dalillari](literal-candidates.csv) · [Yetishmayotgan ssenariylar](../missing-scenarios/scenarios.csv)

## Natijani o‘qish

Tartib **P N B R C X** — ijobiy, salbiy, chegara, aniq rol, custom grant, yaqin regressiya. `+` ushbu darajada dalil bor. `~` tegishli oilada test bor, aynan amal va o‘sha shartga tatbiqi tasdiqlanmadi. `-` ko‘rilgan dalillarda topilmadi. X ayni oiladagi yaqin regressiyani bildiradi. Bitta test bir nechta qoida yoki handlerga tegishi mumkin. `+` barcha rollar va barcha holatlarni qamramaydi. V2 route testi API ga yozish huquqini, ERP fixture esa widget mavjudligini isbotlamaydi.

Jadval qiymatlari **yetishmayotgan yoki aniq tasdiqlanmagan** holatlar. Bunday holatga test spetsifikatsiyasi berildi. Haqiqiy test yo‘q degan global da’vo qilinmadi.

### Amal darajasi

| O‘lchov | ERP | V2 | Kamida bir tomonda |
| --- | --- | --- | --- |
| Ijobiy | 437 | 440 | 458 |
| Rad | 566 | 603 | 606 |
| Chegara | 558 | 583 | 592 |
| Rol | 470 | 564 | 567 |
| Custom | 612 | 617 | 617 |
| Qo‘shni regressiya | 19 | 61 | 63 |

### Qoida oilasi darajasi

| O‘lchov | ERP | V2 | Kamida bir tomonda |
| --- | --- | --- | --- |
| Ijobiy | 8 | 7 | 11 |
| Rad | 15 | 46 | 51 |
| Chegara | 15 | 24 | 32 |
| Rol | 20 | 50 | 55 |
| Custom | 91 | 95 | 97 |
| Qo‘shni regressiya | 7 | 17 | 18 |

Ikki tomonda ham olti turdagi alohida dalil topilgan oilalar — `map`, `metal`, `sign`. Bu yagona ikki tizimli integratsiya testi degani emas. 2903 ta amal–o‘lchov uchun kamida bitta tomon ochiq. Savdo va werka regressiyalari faqat umumiy operatsiyalarda ishlatildi.

### Izlash va chegaralar

Rustda test atributi hamda funksiya nomi, Dartda test va testWidgets hamda satrda yozilgan test nomlari bo‘yicha indeks tuzildi. Interpolatsiya va dinamik parametrli testlar har bir runtime varianti bo‘yicha sanalmadi. Matnli yordamchi qidiruvda aniq URL, iloji bo‘lsa HTTP usuli, Dart API nomi va yaqin assert topildi. Faqat faylda uchrashi, tasodifiy yaqin URL, umumiy mock yoki yonidagi status qoplamaga avtomatik ball bermadi. Literal ro‘yxatdagi test bloklari ba’zan qo‘shni helperlarni ham oladi. Shu sabab ushbu ro‘yxat nomzodlar sifatida alohida saqlandi.

## Haqiqatan bajarilgan test tanalari

Quyidagi 23 ta mavjud Rust test tanasi vaqtinchalik sinov muhitida o‘tdi. HTTP qatlamidan sof allowlistlar, domen qismidan haqiqiy parser, policy va qaror funksiyalari olingan. Bog‘liqliklar uchun kichik adapterlar ishlatildi. Bu cargo, Flutter widget, Postgres yoki server sinovi emas. Dart hisoblari [qaror jadvallarida](../decision-tables/README.md).

| Guruh | Test nomi | Natija |
| --- | --- | --- |
| Rust authz va middleware | brigader::tests::brigader_reuses_requested_admin_operations_and_closes_system_administration | OK |
| Rust authz va middleware | brigader::tests::preparation_rezka_workers_can_read_save_and_print_guided_cuts | OK |
| Rust authz va middleware | brigader::tests::preparation_worker_can_read_their_apparatus | OK |
| Rust authz va middleware | brigader::tests::preparation_worker_history_is_read_only_and_separate_from_master_history | OK |
| Rust authz va middleware | core::authz::tests::aparatchi_system_role_assigns_to_aparatchi_principal | OK |
| Rust authz va middleware | core::authz::tests::aparatchi_system_role_assigns_to_customer_principal | OK |
| Rust authz va middleware | core::authz::tests::apparatus_scope_is_exact_id_and_rejects_titles | OK |
| Rust authz va middleware | core::authz::tests::core_system_role_rejects_wrong_principal_role | OK |
| Rust authz va middleware | core::authz::tests::material_taminotchi_assignment_keeps_item_group_scope | OK |
| Rust authz va middleware | core::authz::tests::material_taminotchi_assignment_requires_item_group_scope | OK |
| Rust authz va middleware | core::authz::tests::material_taminotchi_system_role_has_raw_material_and_gscale_capabilities | OK |
| Rust authz va middleware | core::authz::tests::qolipchi_system_role_has_qolip_capability | OK |
| Rust authz va middleware | core::authz::tests::raw_material_split_role_has_only_its_independent_workspace_capability | OK |
| Rust authz va middleware | core::authz::tests::sales_manager_system_role_has_only_sales_planning_and_catalog_capabilities | OK |
| Rust authz va middleware | sales::tests::sales_scope_allows_planning_and_rejects_operational_methods | OK |
| Rust queue policy va canonical ID | policy::tests::requeued_pending_resume_is_explicit_exception | OK |
| Rust queue policy va canonical ID | policy::tests::runtime_facts_only_narrow_state_compatible_actions | OK |
| Rust queue policy va canonical ID | policy::tests::standard_controls_follow_execution_transition_order | OK |
| Rust queue policy va canonical ID | policy::tests::training_profile_preserves_its_explicit_action_contract | OK |
| Rust queue policy va canonical ID | queue_state::tests::queue_identity_does_not_match_titles_or_instance_suffixes | OK |
| Rust queue policy va canonical ID | queue_state::tests::queue_identity_requires_canonical_ids | OK |
| Rust queue policy va canonical ID | queue_state::tests::search_key_is_canonical_id_only | OK |
| Rust queue policy va canonical ID | queue_state::tests::storage_resolution_is_exact_and_fails_closed_for_legacy_keys | OK |

## Manbalar

| Oila | Amal soni | ERP | V2 | Izoh |
| --- | --- | --- | --- | --- |
| [rolecat](#rolecat) | 4 | `++++++` | `++-++-` | Admin va supplier katalog, takroriy kod va eski system ID filtri. Flutterda route hamda CRUD alohida. |
| [rolemap](#rolemap) | 12 | `++++++` | `+-+++-` | Assignment custom role, login va brigader subset. V2 rol saqlash mock. Bir xil end-to-end fixture ko‘rsatilmagan. |
| [worker](#worker) | 11 | `++++-+` | `+-++-+` | Ochiq ish, aloqa tasdig‘i, dublikat, eski ref va brigaderning rezerv targeti. Detail ekran testlari API huquqini isbotlamaydi. |
| [worker-group](#worker-group) | 2 | `++++-+` | `+-+---` | Takroriy worker va guruh nomi, id mosligi. |
| [team](#team) | 3 | `------` | `------` | Admin team endpointining ikki tomondagi aynan bir xil huquq testi tasdiqlanmadi. |
| [cut-worker](#cut-worker) | 2 | `++++-+` | `++++-+` | Cut scope, oldingi tanlov va bo‘sh ro‘yxat. Admin assignment bilan tenglashtirilmasin. |
| [native](#native) | 5 | `++++++` | `++-+-+` | Shaxsiy rol va himoyalangan identity. Har bir system role uchun alohida test emas. |
| [mach](#mach) | 33 | `++++++` | `+-+--+` | Queue reader ko‘radi, yarata olmaydi. Model ID, revision va projection testlari. |
| [factory](#factory) | 4 | `+-+---` | `+++++-` | Joy identifikatori saqlanishi, dublikat va route. |
| [cap](#cap) | 6 | `------` | `------` | Yaqin canonical navbat sinovlari. Quvvat va rezervni yozish huquqi alohida tasdiqlanmagan. |
| [settings](#settings) | 4 | `++++-+` | `+-+--+` | Yorliq sozlamalari va avtomatik qolip qoidasi. Manba testi DBga ulangani yo‘q. |
| [qp](#qp) | 2 | `------` | `--+---` | Sequence reorder testi navbat siyosati PUT huquqini tasdiqlamaydi. |
| [map](#map) | 7 | `++++++` | `++++++` | Read-only queue, manage yoki admin, sales mavjud xarita, o‘zgarmas order raqami. Bitta map.edit bo‘yicha to‘liq oqim yo‘q. |
| [create](#create) | 4 | `++++-+` | `+-----` | Creator principal, avtomatik marshrut va atomik saqlash xatosi. UI alohida hisob. |
| [edit](#edit) | 4 | `++++-+` | `+-++-+` | Stale form va material cheklovi, sales/brigader. Widget xato dialogi 403 kontraktini to‘liq tekshirmaydi. |
| [doc](#doc) | 2 | `------` | `+-+--+` | Yaqin order-edit testlari alohida order-document-number yo‘lining sales holatini isbotlamaydi. Oddiy order raqami va bekor qilish sinovi bor, S va haqiqiy middleware jufti topilmadi. |
| [template](#template) | 6 | `++++-+` | `++++-+` | SQLite umumiy va begona shablon/rasm. PostgreSQLda shu holatlar bajarilmadi. |
| [pending](#pending) | 2 | `++++-+` | `+-----` | Worker deny va atomik completion. Flutter API va widget. |
| [page](#page) | 7 | `+-++-+` | `+-+--+` | Sahifa va detail, noaniq snapshot va qayta yuklash, scope qisman. |
| [participants](#participants) | 1 | `++++--` | `+-----` | Bosqich identifikatori, noto‘g‘ri rol va UI. Brigader uchun alohida tasdiq kerak. |
| [rzorder](#rzorder) | 4 | `++++-+` | `++-+--` | Uskuna va order flag. Alohida print-side kombinatsiyalariga to‘liq emas. |
| [seq](#seq) | 11 | `++++++` | `++++-+` | Read, reorder va sales chegarasi. Operator hamda maxsus paketlarning har biriga reorder widget sinovi tasdiqlanmadi. |
| [control](#control) | 10 | `+++--+` | `++++-+` | Order/stage izolyatsiyasi va chat kartasi. Read-only custom tasdig‘i yo‘q. |
| [confirm](#confirm) | 6 | `+++--+` | `------` | Nol chiqim, sabab va tasdiq/rad. Panelda read-only ruxsatga alohida test kerak. |
| [queue](#queue) | 11 | `++++++` | `+-+--+` | Policy va ID testlari izolyatsiyada. Read-only POST cheklovi uchun qo‘shni backend test. Widgetda faqat read berilgan biriktirilgan operatorning barcha tugmalari tekshirilmagan. |
| [alert](#alert) | 2 | `++++-+` | `+++--+` | Print, material va qolip. Xato, dedup, disabled hamda test mode. Maxsus qm-only juftlik topilmadi. |
| [cancel](#cancel) | 1 | `++++-+` | `++++-+` | Boshlangan ishni orqaga olish va checkpoint. R va A ref bir xil bo‘ladigan holat ochiq. |
| [temp](#temp) | 1 | `++++-+` | `+++--+` | Token, assignment, state va oldingi rollni saqlash. Boshqa real ref bilan birinchi marta to‘xtatish alohida sinov. |
| [rePause](#repause) | 1 | `++++-+` | `++++-+` | Davom ettirgan actor, wrong owner, chiqim poygasi. A → A va A → R mavjud. R → A hamda R → R alohida tasdiqlanmagan. |
| [reactivate](#reactivate) | 5 | `++++-+` | `++++-+` | Cut va print, qayta yopish, receipt va downstream. Faqat read bilan preview yoki reclose sinovi topilmadi. |
| [scanned](#scanned) | 2 | `++++-+` | `+++--+` | Ishlatilgan, boshqa xodim, stale, double return. R uchun legacy claim va checkpoint alohida kerak. |
| [wip](#wip) | 4 | `++++-+` | `++++-+` | Assigned, boshqa smena, mapdan foydalanish, begona apparat, paged. O‘sha orderdagi boshqa producer chegarasi kerak. |
| [opening](#opening) | 8 | `++++-+` | `+++--+` | Waiting, locked, QR exact, idempotency. Faqat production.map.manage bilan delete to‘liq juftlik emas. |
| [reportQR](#reportqr) | 3 | `++++-+` | `+++--+` | Order frozen, report, lineage, own va other reprint. Lookup va report turli ruxsatlar. |
| [reprint](#reprint) | 4 | `+-++-+` | `++++-+` | ERP src/http/admin_route_tests/queue_progress/report.rs:508–571 boshqa xodim yorlig‘i ham OK. UI tarixida own-only. Boshqa UI kirish nuqtasi alohida. |
| [daily](#daily) | 3 | `++++-+` | `++++-+` | Rezka team va shaxsiy, paginatsiya, vaqt chegaralari. Brigader to‘g‘ridan-to‘g‘ri route juftligi tasdiqlanmagan. |
| [correction](#correction) | 1 | `+++--+` | `+--+--` | Egasi, waiting, revision, yalpi va tara. Faqat qr bilan write uchun biznes tasdig‘i kerak. |
| [bootstrap](#bootstrap) | 3 | `++++++` | `+++--+` | Top-level scope, bo‘limlar, assignment, authorization o‘zgarishi va typed fallback. |
| [stats](#stats) | 1 | `++++-+` | `------` | ERP assignment va vaqt zonasi. V2 da mos literal yo‘l chiqmadi. |
| [preflight](#preflight) | 6 | `+++--+` | `++++-+` | Revision, faol ish, qo‘shni order, hold va admin reopen. Faqat pm bilan assignment masalasi ochiq. |
| [moldstart](#moldstart) | 2 | `++++-+` | `+++--+` | Automatic confirmation, stale, band qolip, rework va resume. Manual validate UI bo‘yicha alohida custom sinov kerak. |
| [astatka](#astatka) | 7 | `+++--+` | `+++--+` | Session, retry va hisob-kitoblar. Uch xil uskuna uchun bir xil rol/paket sinovi yo‘q. |
| [layer](#layer) | 3 | `+++--+` | `+++--+` | Qoldiq, tarozi, kg, receipt va reprint. Alohida POST helper UI bilan bog‘lanmadi. |
| [journal](#journal) | 6 | `++++-+` | `+++--+` | Owner joriy hisoblagichni o‘zgartiradi. Almashtiruvchi yakuniy qiymatni kiritishi mumkin. History readOnly. |
| [supply](#supply) | 5 | `++++-+` | `+++--+` | Assign, deliverer va frozen. Aktiv intake va yetkazish ikkita yo‘l. |
| [link](#link) | 6 | `++++-+` | `++++-+` | Requester, mover, admin, explicit subset, pending va stale. Custom rolda qo‘shimcha qaror kerak. |
| [use](#use) | 2 | `+++--+` | `+++--+` | Uskuna ruxsati, placement version, scanner va boshqa akkaunt. Role va custom alohida takrorlanmagan. |
| [raw](#raw) | 12 | `++++-+` | `++++-+` | Active, groups, pastki scope, width, frozen, duplicate, unlink va stale. Scope bo‘yicha bir-biriga mosligi alohida sinov emas. |
| [stock](#stock) | 6 | `++++-+` | `------` | M tuzatish, ruxsatli ombor va admin reprint. V2 assignment yaqin, stock write huquqini isbotlamaydi. |
| [materialRules](#materialrules) | 5 | `++++-+` | `+++--+` | Materiallar tartibi va raw qoida bu bir xil permission emas. Rule-only custom alohida kerak. |
| [paddon](#paddon) | 12 | `++++-+` | `++++-+` | Actor, apparat, visibility va delete. src/http/admin_route_tests/active_paddon.rs:158 dagi create dan so‘ng har bir Cut o‘z ro‘yxatini ko‘radi. O‘chirishda tasdiq, bekor qilish va 409 alohida. UI create yoki batch uchun read-only holati alohida tasdiqlanmagan. Create FAB va muvaffaqiyatli javob sinovi mavjud. Snapshotda can_manage_items va can_unlock alohida tekshiriladi. can_unlock yo‘q holat yopiq. Yo‘q can_manage_items uchun alohida assert tasdiqlanmadi. |
| [paddonItems](#paddonitems) | 6 | `++++-+` | `++++-+` | Free movement, assigned, boshqa apparat, seal va QR. R boshqa egadan transfer holati uchun juft sinov kerak. |
| [paddonPrint](#paddonprint) | 5 | `++++-+` | `++++-+` | Qayta chop etishga kirish va tasdiqlash alohida. V2 sinovi bevosita detaildan kiradi, scan report orqali kirish tasdiqlanmadi. Lock egasi, printer, retry. Unlock, permission rad etilishi, egasi almashishi va yo‘q can_unlock bo‘yicha alohida testlar bor. |
| [receive](#receive) | 5 | `++++-+` | `+----+` | Faqat tayyor mahsulot/WIP va paddon qabuliga tutash yo‘llar. Warehouse projection tekshirilgan. |
| [supplyTask](#supplytask) | 4 | `++++-+` | `++++-+` | Kind, role, actor, missing contract va stale. Compact view grant queue write bermaydi. |
| [metal](#metal) | 3 | `++++++` | `++++++` | Custom grant, wrong role, ombor kesimi, yuborish va idempotency. |
| [split](#split) | 11 | `++++-+` | `++++-+` | Width, guided, issue, retry va printer. Tayinlangan ishchi uchun erkin split taqiqlangan. |
| [rawp](#rawp) | 10 | `++++-+` | `+--+-+` | Rolga tegishli paddonlar va packing. Material read, print, inv va pack kombinatsiyasini to‘liq ajratgan widget sinovi tasdiqlanmadi. |
| [inv](#inv) | 19 | `++++-+` | `++++-+` | T scope, ikki ombor, internal, stale va chat model. Chat target bilan ombor vakilini alohida taqqoslash kerak. |
| [ware](#ware) | 18 | `++++-+` | `++++-+` | M va Werka assignment, delete, chiqindi ombori va faol Q. Non-catalog custom huquqi uchun widget+server juftligi topilmadi. |
| [pset](#pset) | 12 | `++-+-+` | `+-++-+` | Master sozlamasi, ombor va navigatsiya. Eski layout uchun yangi chaqiruv topilmadi. |
| [pteam](#pteam) | 12 | `++-+-+` | `+-++-+` | Ishchi uchun scope va apparat, master onboarding. Boshqa masterga tegishli login hamda credential almashtirishning to‘liq juftligi noma’lum. |
| [presp](#presp) | 3 | `--+--+` | `-----+` | Responsibility key normallashuvi va yaqin ombor tahriri. Brigader → master detali uchun to‘liq test aniqlanmadi. |
| [pj](#pj) | 13 | `++++-+` | `+-++-+` | Owner ajratish, output note va sync delta. Eslatma auditoriyasining barcha custom kesishmalari qoplanmagan. |
| [pscan](#pscan) | 1 | `++++-+` | `+--+-+` | Scan viewer/assignment va rol bo‘yicha null natija alohida. Journal testlari yaqin nazorat. 401, Customer uchun 403 va A/R/H o‘qiganidan so‘ng PATCH bloklanadi. src/http/admin_route_tests/preparation.rs:197–221 da turli viewerlar uchun matn va null ajratiladi. A/R skanida GET va dialog, mutation bo‘lmasligi tasdiqlanadi. |
| [pord](#pord) | 3 | `++++-+` | `+----+` | Sahifa, scope almashishi, faol rol va apparat. Kirish va custom grantli ikkala tomon birga ishlatilmagan. |
| [pcut](#pcut) | 23 | `++++-+` | `+-++-+` | Master reja, ishchi va navbat. Har command uchun boshqa owner, stale, head va releaseRequested juft tekshiruvi zarur. |
| [plive](#plive) | 2 | `++-+-+` | `++++-+` | Mavjud scope, mock socket va umumiy ticket testlari bor. I + cutting/live ticket 200 ni tasdiqlovchi juft test ko‘rilmadi. Private live ticket boshqa roldagi scope testi, tayyorlov ishchisida aynan shu POST emas. |
| [formula](#formula) | 14 | `+++--+` | `+-+--+` | Owner, alohida material scopes, saqlangan retsept va bir xil snapshot. Custom role bo‘yicha UI + HTTP isboti yo‘q. |
| [variant](#variant) | 9 | `+++--+` | `+++--+` | Nom, reuse, order va share uchun variant ID. Role gate uchun maxsus test deb sanalmadi. |
| [pmat](#pmat) | 9 | `++++-+` | `++++-+` | Owned material, root/shared warehouse va o‘z bolasi. Custom T foydalanuvchi + noto‘g‘ri grant holati alohida. |
| [prec](#prec) | 3 | `++++-+` | `+-++-+` | Receipt replay, reversal, material contract va qabul qilingan transfer. O‘zganing stocki hamda eskirgan KG juftligini tekshirish kerak. |
| [ink](#ink) | 7 | `++++-+` | `+-+--+` | A va Y standart, boshqa reader, image-only va Bosma. Model/draft testlari Y custom read yo‘qligini isbotlamaydi. |
| [gc](#gc) | 5 | `++++-+` | `+-++-+` | Order material, micron, T manzil hamda katalog. Bitta katalog granti va RPS start birga tekshirilmagan. |
| [rp](#rp) | 8 | `++++-+` | `+-+--+` | Active batch, owner, stale, duplicate, confirm va payload. RPS-only, scale-only va print-only ajratilgan juftlik kerak. |
| [rep](#rep) | 4 | `+-+--+` | `++-+++` | Repack, scrap, kg balansi, route custom va Brigader yopilishi. Rezka master nomi split capability o‘rnini bosmaydi. |
| [stk](#stk) | 1 | `+-+--+` | `+-+--+` | Invalid barcode, mavjud/not found, source tanlovi. Ishlab chiqarish actorida werka.access yo‘q holatga maxsus test kerak. |
| [wdaily](#wdaily) | 1 | `-+-+-+` | `+--+-+` | ERP src/http/admin_route_tests/preparation_orders.rs:701–703 I va T uchun 403 kutadi. V2 A kg va I metrni mock 200 bilan kutadi. Qaysi qaror biznes talabi ekanligi noma’lum. |
| [wop](#wop) | 6 | `++++-+` | `++-+-+` | T, H, operatorning biriktirilmagan apparati, qabulchi flagi. R yopiq middleware va A faqat qr bo‘yicha maxsus juftlik topilmadi. |
| [wrecv](#wrecv) | 11 | `++++-+` | `++++-+` | Native qabulchi, quti, bo‘shatish, assigned warehouse va expected KG. Custom paketdagi har bir kombinatsiya sinov bilan isbotlanmagan. |
| [qcat](#qcat) | 6 | `++++-+` | `+-+--+` | Catalog scope, native Q, exact va revalidation. Admin workspace bilan V2 direct route farqi uchun juft test kerak. |
| [qinfo](#qinfo) | 9 | `++-+-+` | `+-+--+` | Paddon va product visibility qo‘shni guardlar. Axborot va attachmentga boshqa owner bilan alohida test kerak. |
| [qspec](#qspec) | 6 | `+++--+` | `+++--+` | Bir nechta mahsulot, kod, takroriy tanlov va UI. Admin hamda material fallback coverage cheklangan. |
| [qedit](#qedit) | 7 | `+++--+` | `+++--+` | To‘plamni nomlash, bir nechta stock va variant. Boshqa ombordan setni o‘zgartirish uchun role-custom fixture aniqlanmadi. |
| [qtransfer](#qtransfer) | 1 | `++++-+` | `++++-+` | Qolipchi va admin ajratiladi, EPC va bandlik nazorati bor. |
| [qrepair](#qrepair) | 4 | `++++-+` | `+-+--+` | Rework, partial return, shared mold va qaytarishda metraj. Har bir kodning assigned scope juftligi qoladi. |
| [qps](#qps) | 14 | `++++-+` | `+++--+` | Unrelated role, warehouse, locked, expected_revision, selection va duplicate request. Empty lock/archive uchun UI testi kerak. |
| [qar](#qar) | 3 | `++++-+` | `+++--+` | Archive restore ID, eski server fallback, versiya va tashriflar. Yangi grantga alohida juft test yo‘q. |
| [qblock](#qblock) | 8 | `+++--+` | `+++--+` | Rename, stock joylari, eski server cross block va batch. Alohida non-owner assignment bilan qo‘shimcha test kerak. |
| [qqr](#qqr) | 6 | `++++-+` | `+-+--+` | Forbidden block, legacy code, offline tayyorlash va uyani ajratish. M istisnosi hamda custom direct print holati alohida. |
| [qchk](#qchk) | 6 | `++++-+` | `+-+--+` | Physical issue/return, print activity, rollback va daftar. Har bir block va code kesishmasi uchun mobil test aniqlanmadi. |
| [people](#people) | 8 | `++++++` | `+-++-+` | Standart M, assignment custom va guruh tahriri alohida. Guruhni tahrirlash custom paketni saqlaydimi degan integratsiya aniqlanmadi. 404 bo‘lganda material guruhi assignment orqali saqlanadi, custom rolning oldingi va keyingi holati tasdiqlanmagan. Material guruhlari, ombor va apparat saqlanishi tekshiriladi. |
| [lookups](#lookups) | 6 | `++-+-+` | `+--+-+` | Katalog sahifalari va rolling mock. Bir grant yetishmasa Future.wait rad etilishini ko‘rsatadigan yagona fixture kerak. |
| [combo](#combo) | 2 | `++++-+` | `++++-+` | Order va katalog identity, unauthorized va unassigned tooling, workerga yopiq. O‘zi create huquqisiz combo saqlashni solishtirish kerak. |
| [icat](#icat) | 19 | `++++-+` | `+++--+` | Cover, finished goods, group parent, selection, bulk. M va faqat catalog.item.read uchun dialog va endpoint parity to‘liq emas. Cover upload permission va payload testi mavjud. |
| [cfg](#cfg) | 3 | `---+-+` | `+----+` | Yaqin rol va route testlari. Faqat settings.read bo‘lganda Save ni turli tomonda tekshiruvchi test topilmadi. Settings read va write JSON testi ham bor. |
| [reset](#reset) | 1 | `+--+-+` | `++-+-+` | Faqat test kodi o‘qildi. Haqiqiy backup, reset, restore yoki DB operatsiyasi bajarilmadi. |
| [sign](#sign) | 2 | `++++++` | `++++++` | Principal, login, custom grants, session parse va route tekshiruvlari alohida. Real hisob va token ishlatilmadi. |
| [instr](#instr) | 1 | `+--+--` | `+-++--` | Katalog uchun endpoint sinovlari va biriktirilgan apparat bo‘yicha yo‘riqnoma. Worker manage-only va katalogning rad qilinishi bilan birgalikda tekshirilmagan. |
| [picker](#picker) | 2 | `+--+-+` | `+-+---` | Sales mijoz va tayyor mahsulotlari hamda combo picker. Bitta create kodi bilan CustomerDirectoryRead yo‘qligi qamralmagan. |
| [paintlabels](#paintlabels) | 1 | `---+-+` | `++-+-+` | Login, returned-paint va route nazorati. Boyoqchi + admin/apparatus javobiga bevosita test aniqlanmadi. |
| [consume](#consume) | 2 | `++++-+` | `+-+--+` | FIFO, takroran yozish va eskirgan expected_order_kg Rust fixtureda. V2 testi ekranni bevosita quradi. Faol menyudan birinchi kirish ochiq masala. |

## rolecat

[X001](../end-to-end/02.md#x001) · [X002](../end-to-end/02.md#x002) · [X004](../end-to-end/02.md#x004) · [X005](../end-to-end/02.md#x005)

`ERP ++++++ / V2 ++-++-` · Admin va supplier katalog, takroriy kod va eski system ID filtri. Flutterda route hamda CRUD alohida.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/auth_roles.rs:60` | admin_capabilities_returns_role_builder_catalog | manba |
| `src/http/admin_route_tests/auth_roles.rs:103` | admin_roles_can_list_system_roles_and_save_custom_packages | manba |
| `src/http/admin_route_tests/auth_roles.rs:164` | admin_roles_hide_legacy_custom_roles_that_conflict_with_system_roles | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/app_route_capability_test.dart:79` | admin role route only opens with role capability | manba |
| `test/admin_roles_screen_test_helpers_part_01.dart:25` | admin role screen loads roles and saves a custom role | manba |
| `test/admin_roles_screen_test_helpers_part_01.dart:159` | admin role screen edits an existing custom role | manba |

## rolemap

[X003](../end-to-end/02.md#x003) · [X006](../end-to-end/02.md#x006) · [X007](../end-to-end/02.md#x007) · [X008](../end-to-end/02.md#x008) · [X019](../end-to-end/03.md#x019) · [X020](../end-to-end/03.md#x020) · [X576](../end-to-end/02.md#x576) · [X597](../end-to-end/30.md#x597) · [X598](../end-to-end/30.md#x598) · [X599](../end-to-end/30.md#x599) · [X600](../end-to-end/30.md#x600) · [X603](../end-to-end/16.md#x603)

`ERP ++++++ / V2 +-+++-` · Assignment custom role, login va brigader subset. V2 rol saqlash mock. Bir xil end-to-end fixture ko‘rsatilmagan.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/auth_roles.rs:199` | admin_rejects_material_system_role_on_customer_directory_ref | manba |
| `src/http/admin_route_tests/auth_roles.rs:382` | admin_role_assignment_limits_runtime_capabilities | manba |
| `src/http/admin_route_tests/auth_roles.rs:465` | login_returns_effective_capabilities_for_assigned_custom_role | manba |
| `src/http/admin_route_tests/brigader_permissions.rs:147` | brigader_cannot_escalate_its_fixed_role_or_enter_unlisted_admin_pages | manba |
| `src/http/admin_route_tests/brigader_permissions.rs:215` | brigader_user_creation_assigns_staff_system_roles_and_safe_custom_roles | manba |
| `src/core/authz_tests.rs:32` | aparatchi_system_role_assigns_to_customer_principal | manba |
| `src/core/authz_tests.rs:67` | aparatchi_system_role_assigns_to_aparatchi_principal | manba |
| `src/core/authz_tests.rs:86` | apparatus_scope_is_exact_id_and_rejects_titles | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_roles_screen_test_helpers_part_01.dart:106` | admin role assignments save selected user role | manba |
| `test/admin_roles_screen_test_helpers_part_01.dart:216` | admin role assignments save selected system user role | manba |
| `test/app_session_capability_test.dart:19` | session profile stores capabilities from login response | manba |
| `test/app_session_capability_test.dart:45` | admin role assignment stores material item group scope | manba |
| `test/app_session_capability_test.dart:268` | empty capability profile has no client-side role fallback | manba |

## worker

[X009](../end-to-end/03.md#x009) · [X010](../end-to-end/03.md#x010) · [X011](../end-to-end/03.md#x011) · [X012](../end-to-end/03.md#x012) · [X013](../end-to-end/03.md#x013) · [X014](../end-to-end/03.md#x014) · [X015](../end-to-end/03.md#x015) · [X016](../end-to-end/03.md#x016) · [X017](../end-to-end/03.md#x017) · [X018](../end-to-end/03.md#x018) · [X601](../end-to-end/30.md#x601)

`ERP ++++-+ / V2 +-++-+` · Ochiq ish, aloqa tasdig‘i, dublikat, eski ref va brigaderning rezerv targeti. Detail ekran testlari API huquqini isbotlamaydi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/workers.rs:12` | admin_workers_are_separate_from_users_and_persist_level | manba |
| `src/http/admin_route_tests/workers.rs:79` | admin_worker_phone_update_accepts_nine_digit_local_phone | manba |
| `src/http/admin_route_tests/workers.rs:113` | admin_worker_phone_update_returns_duplicate_phone_error | manba |
| `src/http/admin_route_tests/workers.rs:161` | admin_worker_delete_requires_connection_confirmation_and_cleans_assignments | manba |
| `src/http/admin_route_tests/workers.rs:269` | admin_worker_delete_is_blocked_by_active_work_even_when_confirmed | manba |
| `src/http/admin_route_tests/workers.rs:334` | admin_worker_delete_is_blocked_by_open_qolip_checkout | manba |
| `src/http/admin_route_tests/workers.rs:685` | worker_login_receives_worker_assigned_apparatus | manba |
| `src/http/admin_route_tests/workers.rs:759` | admin_worker_detail_regenerates_login_code_like_customer | manba |
| `src/http/admin_route_tests/workers.rs:820` | admin_worker_profile_detail_returns_assignments_and_activity | manba |
| `src/http/admin_route_tests/workers.rs:944` | replacement_worker_with_same_name_does_not_inherit_old_history | manba |
| `src/http/admin_route_tests/workers.rs:1025` | brigader_cannot_alias_builtin_account_credentials_through_native_user_ids | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_worker_detail_screen_test.dart:16` | worker profile detail keeps canonical group apparatus id | manba |
| `test/admin_worker_detail_screen_test.dart:127` | worker profile detail resolves exact apparatus ids to names | manba |
| `test/brigader_role_test.dart:77` | all requested admin components and their nested action routes are open | manba |
| `test/brigader_role_test.dart:116` | omitted administration stays closed even with stale admin grants | manba |

## worker-group

[X021](../end-to-end/03.md#x021) · [X022](../end-to-end/03.md#x022)

`ERP ++++-+ / V2 +-+---` · Takroriy worker va guruh nomi, id mosligi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/workers.rs:420` | admin_worker_groups_save_custom_codes_schedule_and_reject_duplicate_worker | manba |
| `src/http/admin_route_tests/workers.rs:632` | admin_worker_group_can_be_renamed_without_leaving_the_old_group | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_canonical_apparatus_contract_test.dart:401` | worker group projection requires canonical apparatus id | manba |

## team

[X023](../end-to-end/03.md#x023) · [X024](../end-to-end/03.md#x024) · [X025](../end-to-end/03.md#x025)

`ERP ------ / V2 ------` · Admin team endpointining ikki tomondagi aynan bir xil huquq testi tasdiqlanmadi.

**ERP** — ayni oilada dalil topilmadi.

**V2** — ayni oilada dalil topilmadi.

## cut-worker

[X031](../end-to-end/03.md#x031) · [X032](../end-to-end/03.md#x032)

`ERP ++++-+ / V2 ++++-+` · Cut scope, oldingi tanlov va bo‘sh ro‘yxat. Admin assignment bilan tenglashtirilmasin.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/rezka_master.rs:90` | rezka_master_login_grants_only_cut_apparatus_and_scoped_routes | manba |
| `src/http/admin_route_tests/rezka_master.rs:171` | rezka_master_changes_only_cut_worker_access_and_detects_stale_choices | manba |
| `src/http/admin_route_tests/rezka_master.rs:477` | rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/rezka_master_role_test.dart:20` | Rezka master enters the reused operator workspace and scoped settings | manba |
| `test/rezka_master_role_test.dart:65` | master can move or add cutting apparatus and cannot save none | manba |

## native

[X026](../end-to-end/03.md#x026) · [X027](../end-to-end/03.md#x027) · [X028](../end-to-end/03.md#x028) · [X029](../end-to-end/03.md#x029) · [X030](../end-to-end/03.md#x030)

`ERP ++++++ / V2 ++-+-+` · Shaxsiy rol va himoyalangan identity. Har bir system role uchun alohida test emas.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/brigader_permissions.rs:4` | brigader_personal_system_user_has_a_93_code_and_logs_in_to_its_own_role | manba |
| `src/http/admin_route_tests/brigader_permissions.rs:215` | brigader_user_creation_assigns_staff_system_roles_and_safe_custom_roles | manba |
| `src/http/admin_route_tests/workers.rs:1025` | brigader_cannot_alias_builtin_account_credentials_through_native_user_ids | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/brigader_role_test.dart:53` | native brigader identity survives session and directory decoding | manba |
| `test/brigader_role_test.dart:77` | all requested admin components and their nested action routes are open | manba |
| `test/brigader_role_test.dart:116` | omitted administration stays closed even with stale admin grants | manba |

## mach

[X033](../end-to-end/04.md#x033) · [X034](../end-to-end/04.md#x034) · [X035](../end-to-end/04.md#x035) · [X036](../end-to-end/04.md#x036) · [X037](../end-to-end/04.md#x037) · [X038](../end-to-end/04.md#x038) · [X039](../end-to-end/04.md#x039) · [X040](../end-to-end/04.md#x040) · [X041](../end-to-end/04.md#x041) · [X042](../end-to-end/04.md#x042) · [X043](../end-to-end/04.md#x043) · [X044](../end-to-end/04.md#x044) · [X045](../end-to-end/04.md#x045) · [X046](../end-to-end/04.md#x046) · [X047](../end-to-end/04.md#x047) · [X578](../end-to-end/04.md#x578) · [X579](../end-to-end/05.md#x579) · [X580](../end-to-end/03.md#x580) · [X581](../end-to-end/09.md#x581) · [X582](../end-to-end/13.md#x582) · [X583](../end-to-end/13.md#x583) · [X584](../end-to-end/09.md#x584) · [X585](../end-to-end/12.md#x585) · [X587](../end-to-end/12.md#x587) · [X588](../end-to-end/16.md#x588) · [X589](../end-to-end/04.md#x589) · [X590](../end-to-end/04.md#x590) · [X591](../end-to-end/06.md#x591) · [X592](../end-to-end/09.md#x592) · [X593](../end-to-end/09.md#x593) · [X594](../end-to-end/06.md#x594) · [X595](../end-to-end/05.md#x595) · [X596](../end-to-end/30.md#x596)

`ERP ++++++ / V2 +-+--+` · Queue reader ko‘radi, yarata olmaydi. Model ID, revision va projection testlari.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/warehouses_groups.rs:194` | admin_apparatus_options_and_metadata_validation_are_enforced | manba |
| `src/http/admin_route_tests/warehouses_groups.rs:266` | admin_can_create_list_and_rename_canonical_apparatus | manba |
| `src/http/admin_route_tests/warehouses_groups.rs:421` | apparatus_compatibility_scope_survives_display_name_rename | manba |
| `src/http/admin_route_tests/warehouses_groups.rs:528` | apparatus_queue_reader_can_list_but_cannot_create_apparatus | manba |
| `src/http/admin_route_tests/apparatus_aasx.rs:14` | authenticated_canonical_apparatus_routes_commit_only_through_postgres_service | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_apparatus_master_data_test_cases_resplit_part_01.dart:5` | apparatus master options expose canonical picker values | manba |
| `test/admin_apparatus_master_data_test_cases_resplit_part_01.dart:17` | apparatus settings shows canonical derived groups | manba |
| `test/admin_apparatus_master_data_test_cases_resplit_part_01.dart:69` | custom apparatus collections CRUD does not mutate canonical apparatus | manba |
| `test/admin_canonical_apparatus_contract_test.dart:48` | runtime projection uses stable canonical identity and metadata | manba |
| `test/admin_canonical_apparatus_contract_test.dart:167` | legacy display-only apparatus cannot synthesize an identity | manba |
| `test/admin_canonical_apparatus_contract_test.dart:317` | principal apparatus scopes fail closed on legacy names | manba |

## factory

[X048](../end-to-end/04.md#x048) · [X049](../end-to-end/04.md#x049) · [X050](../end-to-end/04.md#x050) · [X051](../end-to-end/04.md#x051)

`ERP +-+--- / V2 +++++-` · Joy identifikatori saqlanishi, dublikat va route.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/factory_locations.rs:6` | admin_factory_location_flow_keeps_identity_when_apparatus_changes | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_factory_locations_test.dart:82` | apparatus replacement preserves state identity and name | manba |
| `test/admin_factory_locations_test.dart:100` | ordinary state has no apparatus and duplicate name is rejected | manba |
| `test/admin_factory_locations_test.dart:121` | factory state route requires its dedicated capability | manba |
| `test/admin_factory_locations_test.dart:138` | state editor selects apparatus from a bottom sheet | manba |

## cap

[X054](../end-to-end/04.md#x054) · [X055](../end-to-end/04.md#x055) · [X056](../end-to-end/04.md#x056) · [X057](../end-to-end/04.md#x057) · [X058](../end-to-end/04.md#x058) · [X059](../end-to-end/04.md#x059)

`ERP ------ / V2 ------` · Yaqin canonical navbat sinovlari. Quvvat va rezervni yozish huquqi alohida tasdiqlanmagan.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/production_map_save_order.rs:1080` | production_map_sequence_rejects_unknown_and_wrong_apparatus_orders | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_canonical_apparatus_contract_test.dart:225` | queue and capacity projections remain keyed by apparatus id | manba |

## settings

[X060](../end-to-end/04.md#x060) · [X061](../end-to-end/04.md#x061) · [X062](../end-to-end/04.md#x062) · [X063](../end-to-end/04.md#x063)

`ERP ++++-+ / V2 +-+--+` · Yorliq sozlamalari va avtomatik qolip qoidasi. Manba testi DBga ulangani yo‘q.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `tests/lamination_settings.rs:96` | only_managers_change_independent_labels_while_reporting_stays_available | manba |
| `src/db/postgres_production_map/qolip_start_settings.rs:74` | automatic_policy_persists_and_toggle_waits_for_admitted_start | #[ignore] |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/lamination_layer_remainder_api_test.dart:125` | two-field protocol support and independent label settings are explicit | manba |
| `test/admin_production_map_qolip_automatic_test_part.dart:238` | automatic mold start: $outcome | manba |

## qp

[X052](../end-to-end/04.md#x052) · [X053](../end-to-end/04.md#x053)

`ERP ------ / V2 --+---` · Sequence reorder testi navbat siyosati PUT huquqini tasdiqlamaydi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/run_capabilities.rs:175` | qolipchi_and_material_taminotchi_can_read_order_sequence_but_not_reorder | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_canonical_apparatus_contract_test.dart:225` | queue and capacity projections remain keyed by apparatus id | manba |
| `test/admin_canonical_apparatus_contract_test.dart:256` | queue projections reject display-name identity keys | manba |

## map

[X071](../end-to-end/05.md#x071) · [X072](../end-to-end/05.md#x072) · [X073](../end-to-end/05.md#x073) · [X074](../end-to-end/05.md#x074) · [X075](../end-to-end/05.md#x075) · [X076](../end-to-end/05.md#x076) · [X110](../end-to-end/06.md#x110)

`ERP ++++++ / V2 ++++++` · Read-only queue, manage yoki admin, sales mavjud xarita, o‘zgarmas order raqami. Bitta map.edit bo‘yicha to‘liq oqim yo‘q.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/run_capabilities.rs:4` | production_map_manage_capability_can_save_maps | manba |
| `src/http/admin_route_tests/run_capabilities.rs:76` | apparatus_queue_read_capability_can_only_read_production_maps | manba |
| `src/http/admin_route_tests/run_capabilities.rs:223` | admin_access_capability_can_save_production_maps | manba |
| `src/http/admin_route_tests/sales_permissions.rs:4` | sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations | manba |
| `src/http/admin_route_tests/production_map_save_order.rs:1325` | production_map_order_number_is_immutable_on_update | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/app_route_capability_test.dart:96` | production map route opens with production map capability | manba |
| `test/app_route_capability_test.dart:155` | production map route stays open for admin access | manba |
| `test/app_route_capability_test.dart:170` | apparatus queue route opens read-only with queue capability | manba |
| `test/sales_manager_work_map_test_part.dart:4` | sales manager work map preserves edits and hides operational actions | manba |
| `test/admin_canonical_apparatus_contract_test.dart:277` | production map save boundary rejects title-only apparatus nodes | manba |

## create

[X064](../end-to-end/05.md#x064) · [X077](../end-to-end/05.md#x077) · [X078](../end-to-end/05.md#x078) · [X079](../end-to-end/05.md#x079)

`ERP ++++-+ / V2 +-----` · Creator principal, avtomatik marshrut va atomik saqlash xatosi. UI alohida hisob.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/production_map_save_order.rs:33` | order_creator_comes_from_the_authenticated_principal_for_all_creator_roles | manba |
| `src/http/admin_route_tests/production_map_save_order.rs:86` | production_map_save_with_order_rejects_package_for_rulon_only | manba |
| `src/http/admin_route_tests/production_map_save_order.rs:139` | production_map_save_with_order_saves_map_and_template | manba |
| `src/http/admin_route_tests/production_map_save_order.rs:298` | production_map_auto_open_reuses_automatic_routing_and_saves_order | manba |
| `src/http/admin_route_tests/production_map_save_order.rs:1262` | production_map_save_with_order_rejects_invalid_template_before_saving_map | manba |
| `src/http/admin_route_tests/production_map_save_order.rs:1368` | production_map_save_with_order_rolls_back_map_when_template_store_fails | manba |
| `src/http/admin_route_tests/sales_permissions.rs:4` | sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/production_order_calculation_test.dart:33` | an explicit link wins over suffix, code and product matching | manba |
| `test/admin_calculate_screen_quick_order_http_tests.dart:123` | saved quick order opens without a preliminary template write: $role | manba |

## edit

[X084](../end-to-end/05.md#x084) · [X087](../end-to-end/05.md#x087) · [X088](../end-to-end/05.md#x088) · [X089](../end-to-end/05.md#x089)

`ERP ++++-+ / V2 +-++-+` · Stale form va material cheklovi, sales/brigader. Widget xato dialogi 403 kontraktini to‘liq tekshirmaydi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/order_edit.rs:68` | order_summary_reads_saved_calculation_when_editing_is_blocked | manba |
| `src/http/admin_route_tests/order_edit.rs:142` | order_edit_route_authorization_stale_form_and_existing_order_update | manba |
| `src/http/admin_route_tests/order_edit.rs:147` | sales_order_edit_preserves_stale_form_and_material_guards | manba |
| `src/http/admin_route_tests/order_edit.rs:152` | brigader_order_edit_preserves_stale_form_and_material_guards | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/opened_order_edit_api_test.dart:44` | opened order edit uses dedicated authenticated endpoint and exact snapshot | manba |
| `test/opened_order_edit_api_test.dart:75` | opened order material restrictions round trip with the exact snapshot | manba |
| `test/opened_order_edit_api_test.dart:137` | edit preserves a business reason for HTTP $status | manba |
| `test/opened_order_edit_api_test.dart:237` | actual API business reason reaches the edit dialog | manba |
| `test/sales_manager_work_map_test_part.dart:4` | sales manager work map preserves edits and hides operational actions | manba |

## doc

[X090](../end-to-end/05.md#x090) · [X091](../end-to-end/05.md#x091)

`ERP ------ / V2 +-+--+` · Yaqin order-edit testlari alohida order-document-number yo‘lining sales holatini isbotlamaydi. Oddiy order raqami va bekor qilish sinovi bor, S va haqiqiy middleware jufti topilmadi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/sales_permissions.rs:4` | sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations | manba |
| `src/http/admin_route_tests/order_edit.rs:142` | order_edit_route_authorization_stale_form_and_existing_order_update | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_production_map_test_screen_test_cases_resplit_part_06.dart:5` | production map order flow confirms automatic order number | manba |
| `test/admin_production_map_test_screen_test_cases_resplit_part_06.dart:166` | opened order can skip, add and edit its document number | manba |
| `test/sales_manager_work_map_test_part.dart:4` | sales manager work map preserves edits and hides operational actions | manba |

## template

[X065](../end-to-end/05.md#x065) · [X066](../end-to-end/05.md#x066) · [X067](../end-to-end/05.md#x067) · [X068](../end-to-end/05.md#x068) · [X069](../end-to-end/05.md#x069) · [X070](../end-to-end/05.md#x070)

`ERP ++++-+ / V2 ++++-+` · SQLite umumiy va begona shablon/rasm. PostgreSQLda shu holatlar bajarilmadi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/store/calculate_order_store/tests.rs:125` | calculate_order_sqlite_store_exposes_telegram_orders_to_admins | manba |
| `src/store/calculate_order_store/tests.rs:157` | calculate_order_sqlite_store_exposes_telegram_images_to_admins | manba |
| `src/store/calculate_order_store/tests.rs:524` | sales_can_read_admin_templates_and_their_images_without_mutating_them | manba |
| `src/store/calculate_order_store/tests.rs:564` | brigader_quick_orders_share_admin_telegram_and_staff_templates_without_reassigning_owners | manba |
| `src/http/admin_route_tests/sales_permissions.rs:4` | sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_calculate_orders_screen_test.dart:45` | quick orders list shows templates regardless of source map | manba |
| `test/admin_calculate_orders_screen_test.dart:73` | saved templates load without any production-map access | manba |
| `test/admin_calculate_orders_screen_test.dart:192` | sales manager saved orders hide delete | manba |
| `test/admin_calculate_orders_screen_test.dart:207` | quick order image opens profile preview on long press | manba |

## pending

[X080](../end-to-end/05.md#x080) · [X081](../end-to-end/05.md#x081)

`ERP ++++-+ / V2 +-----` · Worker deny va atomik completion. Flutter API va widget.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/pending_orders.rs:13` | pending_orders_deny_workers_list_image_and_completion | manba |
| `src/http/admin_route_tests/pending_orders.rs:49` | pending_orders_postgres_atomic_completion_and_worker_isolation | #[ignore] |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/pending_orders_api_test.dart:38` | pending list and image are authenticated; completion sends same identity | manba |
| `test/pending_order_widgets_test.dart:81` | worker list never requests or renders incomplete orders / admin pending order is purple with a cover and opens completion | manba |

## page

[X082](../end-to-end/05.md#x082) · [X083](../end-to-end/05.md#x083) · [X086](../end-to-end/05.md#x086) · [X099](../end-to-end/06.md#x099) · [X108](../end-to-end/06.md#x108) · [X111](../end-to-end/06.md#x111) · [X116](../end-to-end/06.md#x116)

`ERP +-++-+ / V2 +-+--+` · Sahifa va detail, noaniq snapshot va qayta yuklash, scope qisman.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/order_pages.rs:83` | admin_order_detail_loads_creation_time_only_for_the_requested_order | manba |
| `src/http/admin_route_tests/order_pages.rs:244` | admin_order_pages_reject_intake_read_invalidated_during_list | manba |
| `src/http/admin_route_tests/order_pages.rs:1001` | admin_order_pages_archive_uses_summaries_and_loads_one_history | manba |
| `src/http/admin_route_tests/order_pages.rs:1111` | admin_order_pages_socket_preserves_delta_without_loading_1000_orders | manba |
| `src/http/admin_route_tests/sales_permissions.rs:4` | sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_order_page_api_test.dart:73` | closed detail fetches one order only | manba |
| `test/admin_order_page_api_test.dart:88` | audit page keeps complete counts while decoding twenty findings | manba |
| `test/admin_production_map_admin_paging_test_part.dart:465` | admin paging uses the original delta socket without polling | manba |
| `test/admin_production_map_admin_paging_test_part.dart:588` | admin paging delta gap repairs only twenty rows and ignores stale deltas | manba |

## participants

[X085](../end-to-end/05.md#x085)

`ERP ++++-- / V2 +-----` · Bosqich identifikatori, noto‘g‘ri rol va UI. Brigader uchun alohida tasdiq kerak.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/order_pages.rs:10` | stage_participants_is_admin_only_and_scoped_to_the_order_stage | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_production_map_stage_participants_test_part.dart:5` | admin stage participants long press in $tab | manba |

## rzorder

[X092](../end-to-end/05.md#x092) · [X093](../end-to-end/05.md#x093) · [X094](../end-to-end/05.md#x094) · [X095](../end-to-end/05.md#x095)

`ERP ++++-+ / V2 ++-+--` · Uskuna va order flag. Alohida print-side kombinatsiyalariga to‘liq emas.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/rezka_master.rs:90` | rezka_master_login_grants_only_cut_apparatus_and_scoped_routes | manba |
| `src/http/admin_route_tests/rezka_master.rs:477` | rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/rezka_master_role_test.dart:20` | Rezka master enters the reused operator workspace and scoped settings | manba |

## seq

[X096](../end-to-end/06.md#x096) · [X097](../end-to-end/06.md#x097) · [X098](../end-to-end/06.md#x098) · [X100](../end-to-end/06.md#x100) · [X101](../end-to-end/06.md#x101) · [X102](../end-to-end/06.md#x102) · [X103](../end-to-end/06.md#x103) · [X104](../end-to-end/06.md#x104) · [X105](../end-to-end/06.md#x105) · [X106](../end-to-end/06.md#x106) · [X107](../end-to-end/06.md#x107)

`ERP ++++++ / V2 ++++-+` · Read, reorder va sales chegarasi. Operator hamda maxsus paketlarning har biriga reorder widget sinovi tasdiqlanmadi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/run_capabilities.rs:76` | apparatus_queue_read_capability_can_only_read_production_maps | manba |
| `src/http/admin_route_tests/run_capabilities.rs:175` | qolipchi_and_material_taminotchi_can_read_order_sequence_but_not_reorder | manba |
| `src/http/admin_route_tests/production_map_save_order.rs:967` | production_map_sequence_round_trips_on_server | manba |
| `src/http/admin_route_tests/production_map_save_order.rs:1025` | production_map_sequence_move_versions_retries_and_strict_input | manba |
| `src/http/admin_route_tests/production_map_save_order.rs:1080` | production_map_sequence_rejects_unknown_and_wrong_apparatus_orders | manba |
| `src/http/admin_route_tests/production_map_save_order.rs:1143` | production_map_sequence_blocks_reorder_before_active_order | manba |
| `src/http/admin_route_tests/sales_permissions.rs:4` | sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations | manba |
| `src/http/admin_route_tests/sales_permissions.rs:301` | private_live_streams_enforce_the_same_scope_for_headers_and_path_tickets | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_production_map_sequence_reorder_test_part.dart:20` | admin reorder uses server placement: $scenario | manba |
| `test/admin_production_map_sequence_reorder_test_part.dart:295` | sequence move validates replies and sends only an idempotent operation | manba |
| `test/sales_manager_work_map_test_part.dart:4` | sales manager work map preserves edits and hides operational actions | manba |

## control

[X117](../end-to-end/06.md#x117) · [X118](../end-to-end/06.md#x118) · [X119](../end-to-end/06.md#x119) · [X120](../end-to-end/06.md#x120) · [X121](../end-to-end/06.md#x121) · [X122](../end-to-end/06.md#x122) · [X123](../end-to-end/06.md#x123) · [X124](../end-to-end/06.md#x124) · [X125](../end-to-end/06.md#x125) · [X138](../end-to-end/07.md#x138)

`ERP +++--+ / V2 ++++-+` · Order/stage izolyatsiyasi va chat kartasi. Read-only custom tasdig‘i yo‘q.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `tests/scoped_freeze.rs:262` | worker_issue_freezes_only_its_stage_and_ten_healthy_rolls_remain_usable | manba |
| `tests/scoped_freeze.rs:520` | global_freeze_accepts_multiple_running_stages_and_requires_each_safe_stop | manba |
| `tests/scoped_freeze.rs:585` | global_cancel_after_one_safe_stop_restores_only_stopped_work | manba |
| `tests/scoped_freeze.rs:657` | explicit_stage_identity_never_freezes_a_different_route_occurrence | manba |
| `src/core/production_map/tests/order_control.rs:13` | early_close_unstarted_order_is_immediate_archived_and_not_deletable | manba |
| `src/core/production_map/tests/order_control.rs:114` | early_close_frozen_and_paused_orders_preserves_original_events | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_order_early_close_test.dart:23` | early close card requires comment and returns trimmed reason | manba |
| `test/admin_order_early_close_test.dart:47` | early close cancel returns no reason | manba |
| `test/admin_order_early_close_test.dart:63` | early close API sends only order action and comment: $state | manba |
| `test/admin_production_map_stage_freeze_test_part.dart:5` | admin stage menus keep local holds separate from global actions paged=$paged | manba |
| `test/admin_production_map_order_delete_test_part.dart:11` | order delete from $tab: $outcome with immutable sequences | manba |
| `test/chat_order_freeze_request_card_test.dart:23` | freeze card permissions: ${entry.name} | manba |

## confirm

[X109](../end-to-end/06.md#x109) · [X112](../end-to-end/06.md#x112) · [X113](../end-to-end/06.md#x113) · [X114](../end-to-end/06.md#x114) · [X115](../end-to-end/06.md#x115) · [X134](../end-to-end/07.md#x134)

`ERP +++--+ / V2 ------` · Nol chiqim, sabab va tasdiq/rad. Panelda read-only ruxsatga alohida test kerak.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/completion_requests.rs:4` | queue_complete_without_output_creates_admin_completion_request | manba |
| `src/http/admin_route_tests/completion_requests.rs:118` | queue_complete_with_zero_metric_requires_reason_and_creates_admin_request | manba |
| `src/http/admin_route_tests/completion_requests.rs:246` | admin_approves_zero_output_completion_request_and_closes_order_with_issue_history | manba |
| `src/http/admin_route_tests/completion_rejections.rs:4` | admin_rejects_zero_output_completion_request_and_notifies_worker | manba |

**V2** — ayni oilada dalil topilmadi.

## queue

[X126](../end-to-end/07.md#x126) · [X127](../end-to-end/07.md#x127) · [X128](../end-to-end/07.md#x128) · [X129](../end-to-end/07.md#x129) · [X130](../end-to-end/07.md#x130) · [X131](../end-to-end/07.md#x131) · [X132](../end-to-end/07.md#x132) · [X133](../end-to-end/07.md#x133) · [X135](../end-to-end/07.md#x135) · [X136](../end-to-end/07.md#x136) · [X137](../end-to-end/07.md#x137)

`ERP ++++++ / V2 +-+--+` · Policy va ID testlari izolyatsiyada. Read-only POST cheklovi uchun qo‘shni backend test. Widgetda faqat read berilgan biriktirilgan operatorning barcha tugmalari tekshirilmagan.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/core/production_map/queue/policy.rs:118` | standard_controls_follow_execution_transition_order | manba |
| `src/core/production_map/queue/policy.rs:140` | runtime_facts_only_narrow_state_compatible_actions | manba |
| `src/core/production_map/queue/policy.rs:191` | requeued_pending_resume_is_explicit_exception | manba |
| `src/core/production_map/queue/apparatus_identity.rs:41` | queue_identity_requires_canonical_ids | manba |
| `src/core/production_map/queue/apparatus_identity.rs:55` | queue_identity_does_not_match_titles_or_instance_suffixes | manba |
| `src/http/admin_route_tests/run_capabilities.rs:76` | apparatus_queue_read_capability_can_only_read_production_maps | manba |
| `tests/order_scan_bootstrap.rs:1382` | queue_action_ack_cursor_covers_committed_state_and_rejected_replay_does_not_write | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_queue_action_cursor_test.dart:32` | queue ACK optional cursor $cursor preserves committed payload | manba |
| `test/admin_queue_action_cursor_test.dart:75` | queue ACK opt-in control tolerates legacy/malformed presentation: ${entry.$1} | manba |
| `test/admin_queue_action_cursor_test.dart:97` | control signature covers unknown fields, repeated stages and rezka reports | manba |
| `test/admin_queue_action_cursor_test.dart:121` | thin control read sends no material scan values and remains scoped | manba |
| `test/admin_production_map_merge_confirmation_test_part.dart:5` | worker merge requires explicit confirmation: $outcome | manba |

## alert

[X139](../end-to-end/07.md#x139) · [X140](../end-to-end/07.md#x140)

`ERP ++++-+ / V2 +++--+` · Print, material va qolip. Xato, dedup, disabled hamda test mode. Maxsus qm-only juftlik topilmadi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/order_alerts.rs:78` | order_alert_material_routes_by_role_and_reuses_retry_id | manba |
| `src/http/admin_route_tests/order_alerts.rs:113` | order_alert_qolip_skips_blocked_and_removed_recipients | manba |
| `src/http/admin_route_tests/order_alerts.rs:170` | order_alert_partial_failure_can_retry_without_duplicate_messages | manba |
| `src/http/admin_route_tests/order_alerts.rs:206` | order_alert_reports_missing_recipients_and_rejects_invalid_targets | manba |
| `src/http/admin_route_tests/order_alerts.rs:321` | order_alert_queues_telegram_by_role_with_dedup_and_internal_delivery | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_production_map_order_alert_test_part.dart:96` | order alerts remain visible when missing resources block start | manba |
| `test/admin_production_map_order_alert_test_part.dart:118` | order alerts require print apparatus and empty assignments:  | manba |
| `test/order_alert_button_test.dart:57` | order alert $kind sends directly without resource selection | manba |
| `test/order_alert_button_test.dart:103` | disabled alert blocks both taps and an earlier callback | manba |
| `test/order_alert_button_test.dart:130` | failed delivery retries with the same ID and never claims success early | manba |
| `test/order_alert_button_test.dart:158` | no recipient is displayed as an error | manba |
| `test/order_alert_button_test.dart:173` | test mode cannot send a real alert | manba |

## cancel

[X141](../end-to-end/08.md#x141)

`ERP ++++-+ / V2 ++++-+` · Boshlangan ishni orqaga olish va checkpoint. R va A ref bir xil bo‘ladigan holat ochiq.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `tests/cancel_start.rs:226` | all_wip_operators_can_undo_only_their_untouched_start_and_retry_safely | #[ignore] |
| `tests/cancel_start.rs:304` | later_work_stale_resources_and_missing_checkpoints_cannot_be_undone | #[ignore] |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_production_map_cancel_start_test_part.dart:55` | cancel start returns WIP through long press on $station | manba |
| `test/admin_production_map_cancel_start_test_part.dart:97` | cancel start is hidden for $scenario | manba |
| `test/cancel_start_api_test.dart:52` | cancel start is additive, with strict authority and state validation | manba |

## temp

[X142](../end-to-end/08.md#x142)

`ERP ++++-+ / V2 +++--+` · Token, assignment, state va oldingi rollni saqlash. Boshqa real ref bilan birinchi marta to‘xtatish alohida sinov.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `tests/temporary_pause.rs:206` | urgent_order_output_does_not_close_or_restart_the_temporarily_removed_roll | manba |
| `tests/temporary_pause.rs:307` | strict_sequence_uses_current_priority_for_pending_and_multiple_paused_orders | manba |
| `tests/temporary_pause.rs:520` | temporary_pause_revalidates_worker_assignment_token_and_frozen_state | manba |
| `tests/temporary_pause.rs:640` | repeated_temporary_pauses_preserve_the_roll_but_ordinary_pause_still_requires_output | manba |
| `tests/temporary_pause.rs:702` | rezka_temporary_pause_preserves_claimed_input_and_partially_recorded_output_cycle | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_production_map_temporary_pause_test_part.dart:183` | temporary removal is offered when switching by another order QR | manba |
| `test/admin_production_map_temporary_pause_test_part.dart:221` | temporary removal absent authority stays hidden | manba |
| `test/admin_production_map_temporary_pause_test_part.dart:232` | temporary removal stale response reconciles without replay | manba |
| `test/temporary_pause_api_test.dart:59` | temporary pause is additive and retains normal action vocabulary | manba |

## rePause

[X143](../end-to-end/08.md#x143)

`ERP ++++-+ / V2 ++++-+` · Davom ettirgan actor, wrong owner, chiqim poygasi. A → A va A → R mavjud. R → A hamda R → R alohida tasdiqlanmagan.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `tests/resume_re_pause.rs:325` | re_pause_preserves_outputs_retries_and_repeated_resumes | #[ignore] |
| `tests/resume_re_pause.rs:389` | re_pause_belongs_to_the_worker_who_resumed_another_workers_session | #[ignore] |
| `tests/resume_re_pause.rs:453` | rezka_master_can_re_pause_after_resuming_an_apparatchi_run | #[ignore] |
| `tests/resume_re_pause.rs:584` | re_pause_rejects_work_materials_reports_admin_changes_and_wrong_owner | #[ignore] |
| `tests/resume_re_pause.rs:653` | re_pause_and_output_race_commits_exactly_one_effect | #[ignore] |
| `tests/resume_re_pause.rs:686` | re_pause_http_authorizes_worker_and_rejects_client_metrics | #[ignore] |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/resume_re_pause_api_test.dart:57` | re-pause decodes the Rezka master and matches both role and ref | manba |
| `test/resume_re_pause_api_test.dart:82` | re-pause command sends only identity and the expected resume | manba |
| `test/resume_re_pause_api_test.dart:122` | re-pause rejects training and test-mode mutations locally | manba |
| `test/admin_production_map_re_pause_test_part.dart:159` | Rezka master can re-pause from the order menu | manba |
| `test/admin_production_map_re_pause_test_part.dart:297` | re-pause rejected stale checkpoint refreshes without replay | manba |

## reactivate

[X144](../end-to-end/08.md#x144) · [X145](../end-to-end/08.md#x145) · [X146](../end-to-end/08.md#x146) · [X147](../end-to-end/08.md#x147) · [X148](../end-to-end/08.md#x148)

`ERP ++++-+ / V2 ++++-+` · Cut va print, qayta yopish, receipt va downstream. Faqat read bilan preview yoki reclose sinovi topilmadi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `tests/work_reactivation.rs:323` | rezka_master_can_reopen_and_reclose_eligible_cutting_work | #[ignore] |
| `tests/work_reactivation.rs:390` | reactivation_preserves_history_reserves_wip_and_retries_once | #[ignore] |
| `tests/work_reactivation.rs:531` | reactivation_rejects_stale_unassigned_busy_and_final_closure | #[ignore] |
| `tests/work_reactivation.rs:603` | reactivation_compensates_material_consumption_without_duplicate_stock | #[ignore] |
| `tests/work_reactivation.rs:768` | opening_wip_reactivation_validates_intake_status_and_exact_route | #[ignore] |
| `tests/work_reactivation.rs:853` | cutting_continuation_records_frames_and_releases_previous_output_once | #[ignore] |
| `tests/work_reactivation.rs:930` | http_reactivation_retry_after_another_completion_acknowledges_original_receipt | #[ignore] |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_production_map_reactivation_test_part.dart:196` | assigned next shift can reopen completed work on $station | manba |
| `test/admin_production_map_reactivation_test_part.dart:240` | completed reactivation requires exact confirmation on $station | manba |
| `test/admin_production_map_reactivation_reclose_test_part.dart:179` | ordinary finish recloses unstarted work without reports on $station, detail=$detail, lost=$lost | manba |
| `test/admin_production_map_reactivation_reclose_test_part.dart:231` | ordinary finish cannot reclose after resume and another pause | manba |
| `test/work_reactivation_api_test.dart:127` | reactivation target is bound to preview account | manba |
| `test/work_reactivation_api_test.dart:176` | reactivation rejects training and test mode without requests | manba |
| `test/work_reactivation_reclose_api_test.dart:41` | reclose sends only exact execution identity without production metrics | manba |

## scanned

[X149](../end-to-end/08.md#x149) · [X150](../end-to-end/08.md#x150)

`ERP ++++-+ / V2 +++--+` · Ishlatilgan, boshqa xodim, stale, double return. R uchun legacy claim va checkpoint alohida kerak.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `tests/cancel_start/scanned_wip.rs:5` | scanned_wip_opening_input_returns_original_qr_quantity_and_intake | #[ignore] |
| `tests/cancel_start/scanned_wip.rs:54` | scanned_wip_ambiguous_legacy_output_cannot_release_a_merge_contributor | #[ignore] |
| `tests/cancel_start/scanned_wip.rs:96` | rezka_settings_changes_allow_both_unused_start_rollbacks | #[ignore] |
| `tests/cancel_start/scanned_wip.rs:184` | scanned_wip_returns_wrong_first_input_after_merge_and_then_releases_last_input | #[ignore] |
| `tests/cancel_start/scanned_wip.rs:268` | scanned_wip_output_blocks_both_history_action_and_stale_return_without_partial_changes | #[ignore] |
| `tests/cancel_start/scanned_wip.rs:316` | scanned_wip_can_return_new_unused_input_after_an_earlier_input_produced_output | #[ignore] |
| `tests/cancel_start/scanned_wip.rs:362` | scanned_wip_rejects_other_workers_wrong_stages_and_corrected_inputs | #[ignore] |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_production_map_scanned_wip_test_part.dart:81` | scanned WIP pending read cannot display another account\ | manba |
| `test/admin_production_map_scanned_wip_test_part.dart:192` | scanned WIP read failure retries independently of the order sheet | manba |
| `test/admin_production_map_scanned_wip_test_part.dart:214` | scanned WIP button is absent for printing | manba |

## wip

[X160](../end-to-end/09.md#x160) · [X161](../end-to-end/09.md#x161) · [X162](../end-to-end/09.md#x162) · [X163](../end-to-end/09.md#x163)

`ERP ++++-+ / V2 ++++-+` · Assigned, boshqa smena, mapdan foydalanish, begona apparat, paged. O‘sha orderdagi boshqa producer chegarasi kerak.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/queue_progress/wip.rs:4` | scoped_progress_qr_lookup_accepts_assigned_alternative_without_claiming | manba |
| `src/http/admin_route_tests/queue_progress/wip.rs:128` | wip_batches_endpoint_lists_waiting_and_in_use_batches | manba |
| `src/http/admin_route_tests/queue_progress/wip.rs:309` | wip_batches_endpoint_lists_batches_for_assigned_next_apparatus | manba |
| `src/http/admin_route_tests/queue_progress/wip.rs:618` | wip_batches_endpoint_forbids_worker_unassigned_or_unscoped_listing | manba |
| `src/http/admin_route_tests/queue_progress/wip.rs:773` | producer_history_pages_owned_output_and_keeps_order_read_authorization | manba |
| `src/http/admin_route_tests/queue_progress/wip.rs:894` | completed_history_uses_assigned_apparatus_not_original_worker | manba |
| `src/http/admin_route_tests/progress_qr_order_control.rs:13` | worker_progress_qr_checks_global_freeze_before_downstream_route | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_production_map_worker_completed_wip_test_part.dart:9` | completed history retains downstream WIP and only reprints on $station | manba |
| `test/admin_production_map_worker_completed_wip_test_part.dart:151` | completed WIP reprint stops after account changes in printer picker | manba |
| `test/admin_production_map_worker_map_wip_test_part.dart:17` | worker map WIP details and reprint: $scenario | manba |

## opening

[X152](../end-to-end/09.md#x152) · [X153](../end-to-end/09.md#x153) · [X154](../end-to-end/09.md#x154) · [X155](../end-to-end/09.md#x155) · [X156](../end-to-end/09.md#x156) · [X157](../end-to-end/09.md#x157) · [X158](../end-to-end/09.md#x158) · [X159](../end-to-end/09.md#x159)

`ERP ++++-+ / V2 +++--+` · Waiting, locked, QR exact, idempotency. Faqat production.map.manage bilan delete to‘liq juftlik emas.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/opening_wip.rs:6` | opening_wip_admin_delete_accepts_query_without_body | manba |
| `src/http/admin_route_tests/opening_wip.rs:77` | opening_wip_qr_report_finds_batch_without_apparatus_or_order | manba |
| `src/http/admin_route_tests/opening_wip.rs:149` | opening_wip_worker_lookup_is_qr_exact_and_apparatus_scoped | manba |
| `src/http/admin_route_tests/opening_wip.rs:374` | opening_wip_from_print_source_reopens_completed_lamination | manba |
| `src/core/production_map/tests/opening_wip.rs:126` | strict_queue_rejects_opening_wip_outside_sequence_head | manba |
| `src/core/production_map/tests/opening_wip.rs:210` | opening_wip_creates_unique_batches_and_replays_idempotently | manba |
| `src/core/production_map/tests/opening_wip.rs:262` | opening_wip_requires_roll_passport_metrics_for_entry_operation | manba |
| `src/core/production_map/tests/opening_wip.rs:297` | opening_wip_location_must_be_a_real_apparatus_in_the_order_map | manba |
| `src/core/production_map/tests/opening_wip.rs:404` | opening_wip_rejects_non_entry_apparatus_and_started_order | manba |
| `src/core/production_map/tests/opening_wip.rs:439` | opening_wip_idempotency_conflict_fails_closed | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_opening_wip_api_test.dart:29` | serializes the complete Opening WIP roll passport | manba |
| `test/admin_opening_wip_api_test.dart:45` | parses the durable Opening WIP intake and batch contract | manba |
| `test/admin_opening_wip_api_test.dart:102` | test mode creates idempotently, lists, and prepares every roll QR | manba |
| `test/admin_opening_wip_wizard_test.dart:49` | admin creates distinct measured batches from selectable fields | manba |
| `test/admin_opening_wip_wizard_test.dart:263` | Opening WIP reuses illustrated order rows and searches orders | manba |
| `test/admin_opening_wip_wizard_test.dart:397` | QR action opens the shared three-device printer sheet | manba |
| `test/admin_opening_wip_wizard_test.dart:456` | successful print stays on the Opening WIP tab | manba |
| `test/admin_opening_wip_wizard_test.dart:613` | rezka Opening WIP requires diameter per roll | manba |
| `test/opening_wip_rules_test.dart:50` | deletion requires a waiting batch untouched by sessions or apparatus | manba |

## reportQR

[X167](../end-to-end/09.md#x167) · [X168](../end-to-end/09.md#x168) · [X169](../end-to-end/09.md#x169)

`ERP ++++-+ / V2 +++--+` · Order frozen, report, lineage, own va other reprint. Lookup va report turli ruxsatlar.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/queue_progress/report.rs:4` | progress_qr_report_marks_processed_qr_as_stale_and_returns_order_flow | manba |
| `src/http/admin_route_tests/queue_progress/report.rs:277` | progress_qr_history_lists_own_batches_and_reprints_existing_qr | manba |
| `src/http/admin_route_tests/queue_progress/wip.rs:4` | scoped_progress_qr_lookup_accepts_assigned_alternative_without_claiming | manba |
| `src/http/admin_route_tests/progress_qr_order_control.rs:13` | worker_progress_qr_checks_global_freeze_before_downstream_route | manba |
| `src/core/production_map/tests/progress_qr_lineage.rs:88` | progress_qr_report_excludes_split_siblings_and_same_order_histories | manba |
| `src/core/production_map/tests/progress_qr_lineage.rs:184` | progress_qr_report_includes_real_merge_contributors_without_their_other_outputs | manba |
| `src/core/production_map/tests/progress_qr_lineage.rs:219` | progress_qr_report_never_infers_legacy_merge_outputs_from_shared_session | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_progress_qr_scan_reads_test.dart:143` | scan-only opening sends no catalog GET or JSON bytes | manba |
| `test/admin_progress_qr_scan_reads_test.dart:170` | scan-only cancel, empty input and repeated routes preserve result | manba |
| `test/admin_progress_qr_scan_reads_test.dart:217` | normal scanner keeps catalog names and repeated report lookup | manba |
| `test/admin_progress_qr_scan_reads_test.dart:258` | normal scanner survives catalog and lookup errors, then retries | manba |
| `test/admin_progress_qr_scan_reads_test.dart:309` | normal scanner explains ${scenario.$1} and permits retry | manba |
| `test/admin_progress_qr_history_test.dart:25` | actual resources use exact scoped sessions and persisted plate lineage | manba |
| `test/admin_progress_qr_history_test.dart:61` | matching length correction is one fact and divergent fields remain separate | manba |
| `test/admin_progress_qr_history_test.dart:181` | legacy full-order response cannot leak unrelated batches through UI or PDF | manba |
| `test/admin_progress_qr_passport_status_test.dart:83` | QR order status is independent of $flow with order=$orderStatus | manba |

## reprint

[X174](../end-to-end/09.md#x174) · [X175](../end-to-end/09.md#x175) · [X176](../end-to-end/09.md#x176) · [X177](../end-to-end/09.md#x177)

`ERP +-++-+ / V2 ++++-+` · ERP src/http/admin_route_tests/queue_progress/report.rs:508–571 boshqa xodim yorlig‘i ham OK. UI tarixida own-only. Boshqa UI kirish nuqtasi alohida.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/queue_progress/report.rs:277` | progress_qr_history_lists_own_batches_and_reprints_existing_qr | manba |
| `src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs:146` | bobina_sale_final_roll_survives_reprint_and_order_setting_change | manba |
| `src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs:267` | single_rezka_frame_wifi_waits_for_reprint_and_dispatches_exactly_once | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_production_map_worker_completed_wip_test_part.dart:9` | completed history retains downstream WIP and only reprints on $station | manba |
| `test/admin_production_map_worker_completed_wip_test_part.dart:151` | completed WIP reprint stops after account changes in printer picker | manba |
| `test/admin_production_map_worker_map_wip_test_part.dart:17` | worker map WIP details and reprint: $scenario | manba |

## daily

[X170](../end-to-end/09.md#x170) · [X171](../end-to-end/09.md#x171) · [X172](../end-to-end/09.md#x172)

`ERP ++++-+ / V2 ++++-+` · Rezka team va shaxsiy, paginatsiya, vaqt chegaralari. Brigader to‘g‘ridan-to‘g‘ri route juftligi tasdiqlanmagan.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/rezka_master.rs:14` | rezka_master_daily_history_is_scoped_by_producer_date_and_cursor | manba |
| `src/http/admin_route_tests/queue_progress/report.rs:277` | progress_qr_history_lists_own_batches_and_reprints_existing_qr | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/aparatchi_daily_work_test.dart:54` | Rezka master loads and pages team output for the selected day | manba |
| `test/aparatchi_daily_work_test.dart:153` | personal daily history reads every page within the Tashkent day | manba |
| `test/aparatchi_daily_work_test.dart:204` | overnight WIPs include midnight in Tashkent, excluding next day | manba |
| `test/aparatchi_daily_work_test.dart:394` | daily WIP history is not restricted by apparatus name | manba |

## correction

[X173](../end-to-end/09.md#x173)

`ERP +++--+ / V2 +--+--` · Egasi, waiting, revision, yalpi va tara. Faqat qr bilan write uchun biznes tasdig‘i kerak.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/core/production_map/tests/service_flow.rs:5807` | progress_batch_correction_updates_owned_waiting_batch_with_revision | manba |
| `src/core/production_map/tests/service_flow.rs:5897` | progress_batch_correction_rejects_in_use_or_other_workers_batch | manba |
| `src/http/admin_route_tests/queue_progress/correction_integrity.rs:225` | recorded_diameter_cannot_be_cleared_by_omission_or_null | manba |
| `src/http/admin_route_tests/queue_progress/correction_integrity.rs:230` | recorded_gross_cannot_be_cleared_by_omission_or_null | manba |
| `src/http/admin_route_tests/queue_progress/correction_integrity.rs:240` | final_frame_keeps_its_measured_tare | manba |
| `src/http/admin_route_tests/queue_progress/correction_integrity.rs:275` | intermediate_zero_waste_survives_description_replacement_as_a_known_zero | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/aparatchi_daily_work_test.dart:54` | Rezka master loads and pages team output for the selected day | manba |
| `test/admin_progress_qr_history_test.dart:61` | matching length correction is one fact and divergent fields remain separate | manba |

## bootstrap

[X164](../end-to-end/09.md#x164) · [X165](../end-to-end/09.md#x165) · [X166](../end-to-end/09.md#x166)

`ERP ++++++ / V2 +++--+` · Top-level scope, bo‘limlar, assignment, authorization o‘zgarishi va typed fallback.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `tests/order_scan_bootstrap.rs:604` | bootstrap_matches_three_legacy_requests_and_reports_cold_warm_bytes_without_writes | manba |
| `tests/order_scan_bootstrap.rs:724` | admin_needs_no_assignment_and_read_only_worker_keeps_qolip_denial | manba |
| `tests/order_scan_bootstrap.rs:776` | section_errors_preserve_legacy_status_and_json_without_losing_control | manba |
| `tests/order_scan_bootstrap.rs:818` | invalid_query_missing_control_training_and_wrong_methods_are_rejected | manba |
| `tests/order_scan_bootstrap.rs:911` | session_assignment_and_capability_revocation_during_reads_discard_the_bundle | manba |
| `src/http/admin_route_tests/rezka_output_report.rs:216` | rezka_output_report_reads_only_the_active_card_and_preserves_saved_slots | manba |
| `src/http/admin_route_tests/rezka_output_report.rs:247` | rezka_output_report_respects_the_hold_on_its_own_stage | manba |
| `src/http/admin_route_tests/rezka_output_report.rs:281` | rezka_output_report_rejects_unassigned_workers_before_card_reads | manba |
| `src/http/admin_route_tests/rezka_output_report.rs:304` | rezka_output_report_rejects_paused_frozen_missing_and_changed_cycles_as_conflicts | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/order_scan_bootstrap_api_test.dart:24` | bootstrap strict complete sections retain existing decoder values | manba |
| `test/order_scan_bootstrap_api_test.dart:47` | bootstrap scoped candidate sections match independent decoders | manba |
| `test/order_scan_bootstrap_api_test.dart:86` | bootstrap explicit empty scoped candidate pages can be reused | manba |
| `test/order_scan_bootstrap_api_test.dart:101` | bootstrap $section independently falls back for $invalid | manba |
| `test/order_scan_bootstrap_api_test.dart:135` | bootstrap rejects incomplete material assignment page: $invalid | manba |
| `test/order_scan_bootstrap_api_test.dart:162` | bootstrap rejects incomplete input candidate page: $invalid | manba |
| `test/order_scan_bootstrap_api_test.dart:198` | bootstrap retains full bounded page without filtering or claiming proof | manba |

## stats

[X151](../end-to-end/09.md#x151)

`ERP ++++-+ / V2 ------` · ERP assignment va vaqt zonasi. V2 da mos literal yo‘l chiqmadi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/output_stats.rs:116` | output_stats_authentication_and_scope_are_isolated_per_request | manba |
| `src/http/admin_route_tests/output_stats.rs:162` | output_stats_rejects_bad_queries_and_mutating_methods_before_store_access | manba |
| `src/http/admin_route_tests/output_stats.rs:195` | output_stats_unsupported_store_returns_error_instead_of_empty_success | manba |
| `src/core/production_map/output_stats/tests.rs:21` | local_midnight_and_monday_boundaries_are_exclusive | manba |
| `src/core/production_map/output_stats/tests.rs:46` | spring_gap_and_fall_repetition_preserve_real_hour_offsets | manba |

**V2** — ayni oilada dalil topilmadi.

## preflight

[X178](../end-to-end/10.md#x178) · [X179](../end-to-end/10.md#x179) · [X180](../end-to-end/10.md#x180) · [X181](../end-to-end/10.md#x181) · [X182](../end-to-end/10.md#x182) · [X183](../end-to-end/10.md#x183)

`ERP +++--+ / V2 ++++-+` · Revision, faol ish, qo‘shni order, hold va admin reopen. Faqat pm bilan assignment masalasi ochiq.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/core/production_map/tests/print_preflight.rs:62` | reopen_passed_colour_restores_outcomes_without_moving_the_order | manba |
| `src/core/production_map/tests/print_preflight.rs:107` | reopen_colour_rejects_started_work_and_stale_persistence_requests | manba |
| `src/core/production_map/tests/print_preflight.rs:138` | passed_colour_freeze_keeps_detail_controls_without_starting_production | manba |
| `src/core/production_map/tests/print_preflight.rs:280` | repeated_colour_transition_returns_committed_hold_without_invalidation | manba |
| `src/core/production_map/tests/print_preflight.rs:313` | another_orders_preflight_blocks_start_with_a_distinct_reason | manba |
| `src/core/production_map/tests/print_preflight.rs:386` | color_button_starts_preflight_and_locks_order_operations | manba |
| `src/http/admin_route_tests/production_map_canonical_snapshot.rs:4` | print_preflight_retries_cannot_overwrite_later_colour_decisions | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_production_map_print_preflight_reopen_test_part.dart:291` | print preflight reopen retains confirmed colour after ${committed ?  | manba |
| `test/admin_production_map_print_preflight_reopen_test_part.dart:345` | print preflight reopen late response preserves newer live approval | manba |
| `test/admin_production_map_print_preflight_reopen_test_part.dart:372` | print preflight reopen refuses a superseded confirmation | manba |
| `test/admin_production_map_print_preflight_reopen_test_part.dart:390` | print preflight reopen from admin $tab requires confirmation | manba |
| `test/admin_production_map_print_preflight_reopen_test_part.dart:483` | print preflight reopen is hidden for $status | manba |

## moldstart

[X184](../end-to-end/10.md#x184) · [X185](../end-to-end/10.md#x185)

`ERP ++++-+ / V2 +++--+` · Automatic confirmation, stale, band qolip, rework va resume. Manual validate UI bo‘yicha alohida custom sinov kerak.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/qolip_automatic_start.rs:208` | qolip_automatic_start_settings_default_roundtrip_and_strict_admin_access | manba |
| `src/http/admin_route_tests/qolip_automatic_start.rs:271` | qolip_automatic_start_ready_read_is_non_mutating_and_start_records_physical_set | manba |
| `src/http/admin_route_tests/qolip_automatic_start.rs:312` | qolip_automatic_start_bootstrap_negotiates_readiness_and_retains_legacy_scan_contract | manba |
| `src/http/admin_route_tests/qolip_automatic_start.rs:375` | qolip_automatic_start_uses_one_selected_alternative_with_product_extensions | manba |
| `src/http/admin_route_tests/qolip_automatic_start.rs:404` | qolip_automatic_start_rework_blocks_every_alternative_until_all_molds_return | manba |
| `src/http/admin_route_tests/qolip_automatic_start.rs:470` | qolip_automatic_start_missing_molds_do_not_become_implicitly_ready | manba |
| `src/http/admin_route_tests/qolip_automatic_start.rs:492` | qolip_automatic_start_rejects_disabled_stale_policy_changed_set_and_mixed_input | manba |
| `src/http/handlers/admin/production_maps/queue_action_tests.rs:113` | qolip_scan_uses_canonical_tooling_policy_not_pechat_classification | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_production_map_qolip_automatic_test_part.dart:164` | mold resume: $outcome | manba |
| `test/admin_production_map_qolip_automatic_test_part.dart:238` | automatic mold start: $outcome | manba |
| `test/admin_production_map_qolip_automatic_test_part.dart:390` | automatic mold start refreshes after $change | manba |

## astatka

[X186](../end-to-end/10.md#x186) · [X187](../end-to-end/10.md#x187) · [X188](../end-to-end/10.md#x188) · [X189](../end-to-end/10.md#x189) · [X190](../end-to-end/10.md#x190) · [X191](../end-to-end/10.md#x191) · [X192](../end-to-end/10.md#x192)

`ERP +++--+ / V2 +++--+` · Session, retry va hisob-kitoblar. Uch xil uskuna uchun bir xil rol/paket sinovi yo‘q.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/queue_progress/bosma_astatka.rs:16` | bosma_astatka_http_reports_without_changing_running_paused_or_completed_work | manba |
| `src/http/admin_route_tests/queue_progress/rezka.rs:1942` | rezka_astatka_http_captures_session_and_replays_request | manba |
| `src/core/production_map/tests/service_flow.rs:4112` | laminatsiya_astatka_uses_order_timeline_and_previous_report_anchor | manba |
| `tests/lamination_layer_remainder.rs:56` | exact_balance_identity_retry_and_reusable_wip_and_raw_stock | #[ignore] |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/bosma_astatka_api_test.dart:37` | bosma astatka sends only standalone report endpoint and validates response | manba |
| `test/bosma_astatka_api_test.dart:89` | bosma astatka backend rejection never falls back to complete or pause | manba |
| `test/bosma_astatka_api_test.dart:105` | bosma astatka rejects negative waste before sending | manba |
| `test/admin_production_map_lamination_astatka_scope_test_part.dart:106` | lamination empty layers follows material policy: $scenario | manba |
| `test/admin_production_map_lamination_astatka_scope_test_part.dart:323` | lamination layer fields scope: ${scenario.name} | manba |
| `test/admin_production_map_lamination_astatka_scope_test_part.dart:612` | lamination label policy saves before printing: $scenario | manba |
| `test/admin_production_map_rezka_astatka_safety_test_part.dart:98` | rezka astatka account switch cancels the previous actor form | manba |
| `test/admin_production_map_rezka_astatka_safety_test_part.dart:135` | rezka astatka rejects stale session then opens a new session report | manba |
| `test/admin_production_map_rezka_astatka_safety_test_part.dart:162` | rezka astatka lost response committed=$committed retains one request identity | manba |
| `test/admin_production_map_rezka_astatka_safety_test_part.dart:216` | rezka astatka denied retry retains the uncertain request | manba |

## layer

[X193](../end-to-end/10.md#x193) · [X194](../end-to-end/10.md#x194) · [X195](../end-to-end/10.md#x195)

`ERP +++--+ / V2 +++--+` · Qoldiq, tarozi, kg, receipt va reprint. Alohida POST helper UI bilan bog‘lanmadi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `tests/layer_remainder_http.rs:145` | offline_raw_reprint_preserves_original_producer_tare_and_dimensions | manba |
| `tests/layer_remainder_wip.rs:148` | remainder_keeps_lamination_open_without_counting_another_printed_roll | manba |
| `tests/layer_remainder_wip.rs:211` | waiting_remainder_keeps_roll_completion_partial_until_last_input | manba |
| `src/core/production_map/layer_remainder_tests.rs:42` | two_kg_fields_bind_to_their_original_rolls_and_preserve_zero_answers | manba |
| `src/core/production_map/layer_remainder_tests.rs:68` | kg_fields_never_guess_missing_ambiguous_or_changed_sources | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/lamination_layer_remainder_api_test.dart:146` | opening remainder keeps its QR and passport through Bluetooth printing | manba |
| `test/lamination_layer_remainder_api_test.dart:219` | two kg fields submit source revisions and the same persisted request | manba |
| `test/lamination_layer_remainder_api_test.dart:281` | lists WIP and film rolls plus auditable remainders | manba |
| `test/lamination_layer_remainder_sheet_test.dart:67` | history shows saved net weight, estimated length and both actors | manba |
| `test/lamination_layer_remainder_sheet_test.dart:95` | a print failure retries the same saved remainder only | manba |
| `test/lamination_layer_remainder_sheet_test.dart:129` | reopening history restores the saved QR without submitting a report | manba |
| `test/lamination_layer_remainder_sheet_test.dart:147` | a committed receipt keeps saved QR available when history fails | manba |

## journal

[X196](../end-to-end/10.md#x196) · [X197](../end-to-end/10.md#x197) · [X198](../end-to-end/10.md#x198) · [X199](../end-to-end/10.md#x199) · [X200](../end-to-end/10.md#x200) · [X201](../end-to-end/10.md#x201)

`ERP ++++-+ / V2 +++--+` · Owner joriy hisoblagichni o‘zgartiradi. Almashtiruvchi yakuniy qiymatni kiritishi mumkin. History readOnly.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/layer_roll_readings.rs:11` | mixed_roll_journal_postgres | #[ignore] |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/layer_roll_journal_test.dart:16` | laminator sees estimates for the accepted input length without a local roll scan | manba |
| `test/layer_roll_journal_test.dart:69` | Start preserves the normal screen for ${sameLayer ?  | manba |
| `test/layer_roll_journal_test.dart:109` | mount, switch and close PET12 + ${second.$1}${second.$2} | manba |

## supply

[X202](../end-to-end/11.md#x202) · [X203](../end-to-end/11.md#x203) · [X204](../end-to-end/11.md#x204) · [X205](../end-to-end/11.md#x205) · [X206](../end-to-end/11.md#x206)

`ERP ++++-+ / V2 +++--+` · Assign, deliverer va frozen. Aktiv intake va yetkazish ikkita yo‘l.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/material_start_receipt.rs:151` | active_material_receipt_lists_unstaged_roll_and_records_delivery_before_intake | manba |
| `src/http/admin_route_tests/material_start_receipt.rs:332` | material_start_receipt_filters_deliverers_receives_once_and_enables_start_scan | manba |
| `src/http/admin_route_tests/material_start_receipt.rs:452` | material_start_receipt_rejects_unassigned_operator_and_unassigned_barcode | manba |
| `src/http/admin_route_tests/material_start_receipt.rs:493` | material_start_receipt_rechecks_order_freeze_before_moving_material | manba |
| `src/http/admin_route_tests/material_start_receipt.rs:553` | material_start_receipt_rechecks_deliverer_permission_after_selection | manba |
| `src/http/admin_route_tests/raw_materials/assignment_flow.rs:577` | raw_material_routes_assign_and_require_scan_for_queue_start | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_production_map_material_delivery_test_part.dart:4` | material delivery: history preserves deliverer and receiving operator | manba |
| `test/admin_production_map_material_delivery_test_part.dart:29` | material delivery: ${scenario.switchAccount ?  | manba |
| `test/admin_raw_material_api_test.dart:1412` | raw material rule and assignment endpoints use backend contract | manba |
| `test/admin_raw_material_api_test.dart:1632` | raw material assignments send order scope | manba |

## link

[X209](../end-to-end/11.md#x209) · [X210](../end-to-end/11.md#x210) · [X211](../end-to-end/11.md#x211) · [X212](../end-to-end/11.md#x212) · [X213](../end-to-end/11.md#x213) · [X214](../end-to-end/11.md#x214)

`ERP ++++-+ / V2 ++++-+` · Requester, mover, admin, explicit subset, pending va stale. Custom rolda qo‘shimcha qaror kerak.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/db/tests/material_link_requests.rs:70` | material_link_permissions_and_explicit_selection | manba |
| `src/db/tests/material_link_requests.rs:103` | postgres_material_link_selection_shared_cards_and_stale_recovery | manba |
| `src/http/handlers/admin/production_maps/material_link_requests.rs:348` | material_link_worker_selection_limits_rolls_and_recipients | manba |
| `src/http/handlers/admin/production_maps/material_link_requests.rs:367` | material_link_worker_selection_rejects_empty_duplicate_and_stale_rolls | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/material_link_request_test.dart:97` | satisfied assignments hide new linking and refresh on live revisions | manba |
| `test/material_link_request_test.dart:140` | satisfied assignments retain pending tracking and approval refresh | manba |
| `test/material_link_request_test.dart:189` | assignments satisfied during $phase prevent a new request | manba |
| `test/material_link_request_test.dart:245` | worker panel defers hidden and background live updates until return | manba |
| `test/material_link_request_test.dart:649` | worker selects requested rolls and admin approves only a subset | manba |
| `test/material_link_request_test.dart:770` | roll linked while worker picks is refreshed without pending loop | manba |
| `test/material_link_request_test.dart:886` | shared card update closes actions; delayed pending cannot reopen | manba |
| `test/material_link_request_test.dart:960` | stale with no remaining rolls does not offer another doomed request | manba |

## use

[X207](../end-to-end/11.md#x207) · [X208](../end-to-end/11.md#x208)

`ERP +++--+ / V2 +++--+` · Uskuna ruxsati, placement version, scanner va boshqa akkaunt. Role va custom alohida takrorlanmagan.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/db/tests/worker_material_use.rs:36` | worker_material_use_rechecks_permission_placement_dimensions_and_commits_atomically | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/worker_material_use_panel_test.dart:50` | no button without eligible material, permission=$enabled | manba |
| `test/worker_material_use_panel_test.dart:71` | precomputed material scan: $scenario | manba |
| `test/worker_material_use_panel_test.dart:171` | switching accounts while confirmation is open cannot use old material | manba |

## raw

[X220](../end-to-end/12.md#x220) · [X221](../end-to-end/12.md#x221) · [X222](../end-to-end/12.md#x222) · [X223](../end-to-end/12.md#x223) · [X224](../end-to-end/12.md#x224) · [X225](../end-to-end/12.md#x225) · [X226](../end-to-end/12.md#x226) · [X227](../end-to-end/12.md#x227) · [X228](../end-to-end/12.md#x228) · [X229](../end-to-end/12.md#x229) · [X230](../end-to-end/12.md#x230) · [X231](../end-to-end/12.md#x231)

`ERP ++++-+ / V2 ++++-+` · Active, groups, pastki scope, width, frozen, duplicate, unlink va stale. Scope bo‘yicha bir-biriga mosligi alohida sinov emas.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/raw_materials/assignment_flow.rs:5` | raw_material_assignment_orders_only_return_active_orders | manba |
| `src/http/admin_route_tests/raw_materials/assignment_flow.rs:203` | raw_material_assignment_candidates_only_return_assignable_stock | manba |
| `src/http/admin_route_tests/raw_materials/assignment_flow.rs:360` | raw_material_assignment_candidates_rank_rulons_by_smallest_leftover | manba |
| `src/http/admin_route_tests/raw_materials/assignment_flow.rs:456` | raw_material_assignment_candidate_orders_only_return_compatible_orders | manba |
| `src/http/admin_route_tests/raw_materials/assignment_flow.rs:577` | raw_material_routes_assign_and_require_scan_for_queue_start | manba |
| `src/http/admin_route_tests/raw_materials/assignment_flow.rs:1431` | material_taminotchi_raw_material_assignment_rejects_unassigned_item_group | manba |
| `src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:319` | raw_material_assignment_checks_rulon_size_for_pechat_orders | manba |
| `src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:731` | raw_material_assignment_limits_laminatsiya_roll_width_to_ten_mm_below_and_forty_mm_above_order | manba |
| `src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:884` | material_taminotchi_raw_material_assignment_allows_child_group_from_assigned_parent | manba |
| `src/http/admin_route_tests/raw_materials/unlink.rs:4` | raw_material_assignment_can_be_unlinked_before_start | manba |
| `src/http/admin_route_tests/raw_materials/unlink.rs:115` | raw_material_assignment_unlink_rejects_started_stock | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_raw_material_api_test.dart:1412` | raw material rule and assignment endpoints use backend contract | manba |
| `test/admin_raw_material_api_test.dart:1632` | raw material assignments send order scope | manba |
| `test/raw_material_assignment_scope_test.dart:17` | management view does not require supplier item groups | manba |
| `test/raw_material_assignment_scope_test.dart:23` | supply layout waits for the first assigned group | manba |
| `test/raw_material_assignment_scope_test.dart:36` | a supply-only route retains its group check while profile resets | manba |
| `test/raw_material_assignment_loading_test.dart:28` | candidate failure retains lookup and retry detects a new assignment | manba |
| `test/raw_material_assignment_loading_test.dart:94` | linked material can be unlinked even when optional names fail | manba |
| `test/raw_material_list_assignment_test.dart:6` | material linked to frozen order keeps the frozen assignment state | manba |

## stock

[X232](../end-to-end/12.md#x232) · [X233](../end-to-end/12.md#x233) · [X234](../end-to-end/12.md#x234) · [X235](../end-to-end/12.md#x235) · [X236](../end-to-end/12.md#x236) · [X237](../end-to-end/12.md#x237)

`ERP ++++-+ / V2 ------` · M tuzatish, ruxsatli ombor va admin reprint. V2 assignment yaqin, stock write huquqini isbotlamaydi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:975` | admin_raw_material_stock_lists_new_stock_model | manba |
| `src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:1000` | material_taminotchi_can_list_raw_material_stock_for_assignment | manba |
| `src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:1041` | material_taminotchi_can_correct_available_raw_material_without_changing_identity | manba |
| `src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:1124` | material_taminotchi_safely_deletes_only_available_raw_material_in_own_scope | manba |
| `src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:1210` | admin_reprints_raw_material_without_warehouse_assignment | manba |
| `src/http/admin_route_tests/raw_materials/stock_and_rolls.rs:1269` | material_taminotchi_reprints_existing_assigned_raw_material_identity | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_raw_material_api_test.dart:1412` | raw material rule and assignment endpoints use backend contract | manba |
| `test/raw_material_list_assignment_test.dart:6` | material linked to frozen order keeps the frozen assignment state | manba |

## materialRules

[X215](../end-to-end/12.md#x215) · [X216](../end-to-end/12.md#x216) · [X217](../end-to-end/12.md#x217) · [X218](../end-to-end/12.md#x218) · [X219](../end-to-end/12.md#x219)

`ERP ++++-+ / V2 +++--+` · Materiallar tartibi va raw qoida bu bir xil permission emas. Rule-only custom alohida kerak.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/raw_materials/assignment_flow.rs:577` | raw_material_routes_assign_and_require_scan_for_queue_start | manba |
| `src/http/admin_route_tests/calculate_materials.rs:4` | calculate_material_sequence_is_admin_only_and_validates_visible_ids | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_calculate_materials_screen_test.dart:41` | shows and edits material density and microns | manba |
| `test/admin_raw_material_rules_screen_test_cases_resplit_part_01.dart:5` | apparatus API uses canonical identity and draft payload | manba |
| `test/admin_raw_material_rules_screen_test_cases_resplit_part_01.dart:32` | group save preserves optional canonical material policy | manba |
| `test/admin_raw_material_rules_screen_test_cases_resplit_part_02.dart:5` | required switch does not fake success when backend ignores flag | manba |

## paddon

[X238](../end-to-end/13.md#x238) · [X239](../end-to-end/13.md#x239) · [X240](../end-to-end/13.md#x240) · [X241](../end-to-end/13.md#x241) · [X242](../end-to-end/13.md#x242) · [X243](../end-to-end/13.md#x243) · [X244](../end-to-end/13.md#x244) · [X245](../end-to-end/13.md#x245) · [X246](../end-to-end/13.md#x246) · [X258](../end-to-end/13.md#x258) · [X259](../end-to-end/13.md#x259) · [X260](../end-to-end/13.md#x260)

`ERP ++++-+ / V2 ++++-+` · Actor, apparat, visibility va delete. src/http/admin_route_tests/active_paddon.rs:158 dagi create dan so‘ng har bir Cut o‘z ro‘yxatini ko‘radi. O‘chirishda tasdiq, bekor qilish va 409 alohida. UI create yoki batch uchun read-only holati alohida tasdiqlanmagan. Create FAB va muvaffaqiyatli javob sinovi mavjud. Snapshotda can_manage_items va can_unlock alohida tekshiriladi. can_unlock yo‘q holat yopiq. Yo‘q can_manage_items uchun alohida assert tasdiqlanmadi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/paddon_unlock.rs:7` | paddon_unlock_permissions_follow_lock_owner_and_the_admin_setting | manba |
| `src/http/admin_route_tests/active_paddon.rs:7` | paddon_delete_requires_write_access_and_valid_input | manba |
| `src/http/admin_route_tests/active_paddon.rs:43` | active_paddon_is_shared_by_sessions_but_isolated_by_authenticated_user | manba |
| `src/http/admin_route_tests/active_paddon.rs:142` | active_paddon_rejects_non_cut_apparatus_even_for_admin | manba |
| `src/http/admin_route_tests/active_paddon.rs:158` | worker_paddon_inventories_and_active_selections_are_isolated_by_cut_apparatus | manba |
| `src/http/admin_route_tests/paddon_visibility.rs:7` | paddon_visibility_defaults_to_owner_and_admin_can_enable_and_revoke_sharing | manba |
| `src/http/admin_route_tests/paddon_management.rs:6` | paddon_free_movement_is_off_by_default_and_only_admin_can_toggle_it | manba |
| `src/http/admin_route_tests/rezka_master.rs:477` | rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/paddon_unlock_test.dart:198` | missing unlock permission fails closed | manba |
| `test/aparatchi_paddons_test.dart:510` | paddon list FAB exposes only create and opens the new paddon | manba |
| `test/active_rezka_paddon_test.dart:107` | two independent clients use server selection and ignore stale local data | manba |
| `test/active_rezka_paddon_test.dart:135` | failed reads and rejected writes never fall back to local selection | manba |
| `test/active_rezka_paddon_test.dart:155` | missing code or mismatched apparatus is not treated as no selection | manba |
| `test/paddon_apparatus_scope_test.dart:105` | assigned paddon apparatus uses operation and assignment | manba |
| `test/paddon_apparatus_scope_test.dart:113` | drawer has a distinct paddon destination per assigned rezka | manba |
| `test/paddon_apparatus_scope_test.dart:142` | worker queue drawer keeps assigned paddons after session refresh | manba |
| `test/aparatchi_paddons_test.dart:169` | printed paddon requires unlock before editing; free mode: $enabled | manba |
| `test/aparatchi_paddons_test.dart:722` | empty paddon deletion requires long press and confirmation | manba |
| `test/aparatchi_paddons_test.dart:769` | paddon with $count rolls remains when server rejects history | manba |
| `test/paddon_and_stock_endpoints_test.dart:26` | pallet reads and batch changes preserve the code, ordering and action | manba |
| `test/paddon_and_stock_endpoints_test.dart:61` | empty codes do not trigger HTTP | manba |

## paddonItems

[X247](../end-to-end/13.md#x247) · [X248](../end-to-end/13.md#x248) · [X249](../end-to-end/13.md#x249) · [X250](../end-to-end/13.md#x250) · [X251](../end-to-end/13.md#x251) · [X252](../end-to-end/13.md#x252)

`ERP ++++-+ / V2 ++++-+` · Free movement, assigned, boshqa apparat, seal va QR. R boshqa egadan transfer holati uchun juft sinov kerak.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/paddon_cross_apparatus.rs:57` | paddon_cross_apparatus_http_uses_current_server_scope_and_refreshes_mutation_candidates | manba |
| `src/http/admin_route_tests/paddon_management.rs:6` | paddon_free_movement_is_off_by_default_and_only_admin_can_toggle_it | manba |
| `src/http/admin_route_tests/paddon_visibility.rs:7` | paddon_visibility_defaults_to_owner_and_admin_can_enable_and_revoke_sharing | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/paddon_transfer_test.dart:157` | paddon list offers transfer only for a cutting worker: $operation | manba |
| `test/paddon_transfer_test.dart:180` | transfer API validates the confirmed source, destination and selected WIPs | manba |
| `test/paddon_transfer_test.dart:205` | invalid selections do not send a transfer request | manba |
| `test/aparatchi_paddon_qr_addition_test.dart:132` | inline scanner stages unique rolls and confirms one bulk request | manba |
| `test/aparatchi_paddon_qr_addition_test.dart:184` | each scanned roll appears in the list below the scanner | manba |
| `test/aparatchi_paddon_qr_addition_test.dart:316` | failed save preserves the pending list for retry | manba |
| `test/aparatchi_paddons_test.dart:169` | printed paddon requires unlock before editing; free mode: $enabled | manba |
| `test/paddon_and_stock_endpoints_test.dart:26` | pallet reads and batch changes preserve the code, ordering and action | manba |

## paddonPrint

[X253](../end-to-end/13.md#x253) · [X254](../end-to-end/13.md#x254) · [X255](../end-to-end/13.md#x255) · [X256](../end-to-end/13.md#x256) · [X257](../end-to-end/13.md#x257)

`ERP ++++-+ / V2 ++++-+` · Qayta chop etishga kirish va tasdiqlash alohida. V2 sinovi bevosita detaildan kiradi, scan report orqali kirish tasdiqlanmadi. Lock egasi, printer, retry. Unlock, permission rad etilishi, egasi almashishi va yo‘q can_unlock bo‘yicha alohida testlar bor.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/paddon_qr_print.rs:154` | paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon | manba |
| `src/http/admin_route_tests/paddon_qr_print.rs:221` | paddon_qr_print_still_rejects_missing_invalid_revoked_and_expired_sessions | manba |
| `src/http/admin_route_tests/paddon_qr_print.rs:259` | paddon_qr_print_requires_a_valid_existing_code_and_preserves_mutation_permissions | manba |
| `src/http/admin_route_tests/paddon_qr_print.rs:308` | paddon_qr_first_print_only_offers_closing_to_an_authorized_cut_worker | manba |
| `src/http/admin_route_tests/paddon_visibility.rs:7` | paddon_visibility_defaults_to_owner_and_admin_can_enable_and_revoke_sharing | manba |
| `src/http/admin_route_tests/paddon_unlock.rs:7` | paddon_unlock_permissions_follow_lock_owner_and_the_admin_setting | manba |
| `src/db/tests/paddon_unlock.rs:5` | paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/paddon_unlock_test.dart:114` | confirms unlock and refreshes the supplied snapshot; free mode: $freeMode | manba |
| `test/paddon_unlock_test.dart:134` | No preserves the lock and sends no mutation | manba |
| `test/paddon_unlock_test.dart:146` | uses server permission even when free mode is enabled | manba |
| `test/paddon_unlock_test.dart:161` | a revoked permission keeps the lock and refreshes the disabled action | manba |
| `test/paddon_unlock_test.dart:184` | switching profile while confirming does not unlock the old profile paddon | manba |
| `test/paddon_unlock_test.dart:198` | missing unlock permission fails closed | manba |
| `test/paddon_print_workflow_test.dart:175` | Yes seals the old paddon and selects one new paddon; reprint has no prompt | manba |
| `test/paddon_print_workflow_test.dart:197` | No keeps the old paddon sealed and leaves no active selection | manba |
| `test/paddon_print_workflow_test.dart:211` | different profiles can reprint another worker\ | manba |
| `test/paddon_bluetooth_label_test.dart:105` | Bluetooth pallet ${scenario.$1} uses authoritative summary | manba |
| `test/paddon_bluetooth_label_test.dart:153` | 20 WIPs print four distinct bobbin weights and the shared product | manba |
| `test/aparatchi_paddons_test.dart:169` | printed paddon requires unlock before editing; free mode: $enabled | manba |

## receive

[X261](../end-to-end/13.md#x261) · [X262](../end-to-end/13.md#x262) · [X263](../end-to-end/13.md#x263) · [X264](../end-to-end/13.md#x264) · [X265](../end-to-end/13.md#x265)

`ERP ++++-+ / V2 +----+` · Faqat tayyor mahsulot/WIP va paddon qabuliga tutash yo‘llar. Warehouse projection tekshirilgan.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/werka_paddon_receipt.rs:8` | werka_paddon_receipt_requires_auth_and_exact_role | manba |
| `src/http/admin_route_tests/werka_paddon_receipt.rs:33` | werka_paddon_receipt_rejects_unassigned_warehouse_before_lookup | manba |
| `tests/warehouse_qr.rs:164` | warehouse_wip_snapshot_rejects_every_nonreceivable_state | manba |
| `tests/warehouse_qr.rs:204` | warehouse_wip_scan_is_read_only_and_receipt_retries_are_bounded | manba |
| `tests/warehouse_qr.rs:313` | warehouse_wip_rejects_duplicate_qr_and_postscan_corrections | manba |
| `tests/warehouse_qr.rs:357` | warehouse_wip_independent_services_recover_one_persisted_receipt | manba |
| `src/http/admin_route_tests/queue_progress/laminatsiya.rs:672` | finished_goods_stays_free_wip_until_assigned_warehouse_accepts | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/werka_paddon_receive_test.dart:125` | warehouse groups combo rolls by product and shows child orders | manba |
| `test/werka_paddon_receive_test.dart:178` | warehouse totals each product across independent orders | manba |
| `test/werka_paddon_receive_test.dart:212` | shared details retain apparatus labels and receipt behavior | manba |

## supplyTask

[X266](../end-to-end/14.md#x266) · [X267](../end-to-end/14.md#x267) · [X268](../end-to-end/14.md#x268) · [X269](../end-to-end/14.md#x269)

`ERP ++++-+ / V2 ++++-+` · Kind, role, actor, missing contract va stale. Compact view grant queue write bermaydi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/supply_tasks.rs:167` | supply_tasks_windows_are_compact_and_preserve_prefix_then_missing_then_search | manba |
| `src/http/admin_route_tests/supply_tasks.rs:225` | supply_tasks_auth_rejects_wrong_role_kind_bad_limits_and_empty_scope_leaks | manba |
| `src/http/admin_route_tests/supply_tasks.rs:271` | supply_tasks_cache_is_scoped_by_actor_and_assignments_and_does_not_repeat_task_queries | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/supply_tasks_api_test.dart:101` | material and Qolip rows roundtrip without graph or action authority | manba |
| `test/supply_tasks_api_test.dart:121` | malformed and incomplete windows never become empty ready lists | manba |
| `test/supply_tasks_api_test.dart:152` | verified mixed delta applies atomically and preserves baseline | manba |
| `test/supply_tasks_warm_store_test.dart:106` | one-shot preparation shares page read and never loads details/images | manba |
| `test/supply_tasks_warm_store_test.dart:139` | disk baseline restores without HTTP, fresh read bypasses it | manba |
| `test/supply_tasks_widget_test.dart:303` | compact $kind tasks bootstrap only its bounded task window | manba |
| `test/supply_tasks_widget_test.dart:347` | compact tasks preserve first N before missing and search filters | manba |
| `test/supply_tasks_widget_test.dart:375` | compact Qolip tap rechecks exactly one product before locked form | manba |

## metal

[X270](../end-to-end/14.md#x270) · [X271](../end-to-end/14.md#x271) · [X272](../end-to-end/14.md#x272)

`ERP ++++++ / V2 ++++++` · Custom grant, wrong role, ombor kesimi, yuborish va idempotency.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `tests/metalayzer.rs:203` | marked_material_list_is_scoped_paginated_and_includes_consumed_stock | manba |
| `tests/metalayzer.rs:274` | scan_mark_rescan_is_role_scoped_and_does_not_change_stock | manba |
| `tests/metalayzer.rs:386` | postgres_mark_is_atomic_scoped_idempotent_and_retains_other_fields | #[ignore] |
| `tests/metalayzer_role.rs:89` | metalayzer_accounts_use_the_existing_provisioning_and_login_with_only_their_capability | manba |
| `tests/metalayzer_role.rs:133` | custom_roles_cannot_give_metalayzer_stock_or_admin_powers | manba |
| `tests/metalayzer_role.rs:186` | metalayzer_has_its_own_catalog_and_profile_identity | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/metalayzer_role_test.dart:38` | native role survives session storage and directory decoding | manba |
| `test/metalayzer_role_test.dart:62` | workspace access requires its dedicated capability | manba |
| `test/metalayzer_role_test.dart:69` | system-user demo create, code and directory preserve the new role | manba |
| `test/metalayzer_test.dart:83` | role can only open its workspace even with unrelated capabilities | manba |
| `test/metalayzer_test.dart:99` | marked materials can be paged, retried and refreshed | manba |
| `test/metalayzer_test.dart:167` | drawer opens the list and switching accounts drops pending pages | manba |

## split

[X273](../end-to-end/14.md#x273) · [X274](../end-to-end/14.md#x274) · [X275](../end-to-end/14.md#x275) · [X276](../end-to-end/14.md#x276) · [X277](../end-to-end/14.md#x277) · [X278](../end-to-end/14.md#x278) · [X279](../end-to-end/14.md#x279) · [X280](../end-to-end/14.md#x280) · [X281](../end-to-end/14.md#x281) · [X282](../end-to-end/14.md#x282) · [X283](../end-to-end/14.md#x283)

`ERP ++++-+ / V2 ++++-+` · Width, guided, issue, retry va printer. Tayinlangan ishchi uchun erkin split taqiqlangan.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/core/raw_material_split_tests.rs:3` | raw_material_split_recorded_issue_requires_unchanged_measurements | manba |
| `src/core/raw_material_split_tests.rs:34` | raw_material_split_issues_record_exact_discrepancy_without_accepting_split | manba |
| `src/core/raw_material_split_tests.rs:100` | raw_material_split_minimum_width_and_exact_cut_plan | manba |
| `src/http/handlers/raw_material_split.rs:238` | raw_material_split_reprint_uses_saved_child_name_gross_and_core | manba |
| `src/db/postgres_raw_material_split.rs:694` | dedicated_preparation_rezka_checks_assigned_stage_and_current_width | manba |
| `src/db/tests/raw_material_split.rs:52` | raw_material_split_postgres_atomic_exact_retry_concurrency_scope_and_lineage | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/raw_material_split_test.dart:164` | waste errors preserve measurements and distinguish zero, missing and excess | manba |
| `test/raw_material_split_test.dart:189` | issue retry survives lost or invalid response and stays separate from stock | manba |
| `test/raw_material_split_test.dart:231` | issue completion preserves exact net, measured waste and signed discrepancy | manba |
| `test/raw_material_split_test.dart:495` | width plans enforce 355 mm, exact total and usable remainder | manba |
| `test/raw_material_split_test.dart:981` | parallel saves blocked; auth denial keeps retry key | manba |
| `test/raw_material_split_test.dart:1003` | printer failure and reprint do not submit stock again | manba |
| `test/raw_material_split_test.dart:1200` | standalone cutter keeps their existing drawer | manba |
| `test/raw_material_split_test.dart:1229` | $label opens daily work in the assigned workspace | manba |
| `test/raw_material_split_test.dart:1385` | guided QR sets widths and prefills editable lengths | manba |
| `test/raw_material_split_test.dart:1559` | roll lookup shows preparation notes and keeps measured weights | manba |

## rawp

[X284](../end-to-end/15.md#x284) · [X285](../end-to-end/15.md#x285) · [X286](../end-to-end/15.md#x286) · [X287](../end-to-end/15.md#x287) · [X288](../end-to-end/15.md#x288) · [X289](../end-to-end/15.md#x289) · [X290](../end-to-end/15.md#x290) · [X291](../end-to-end/15.md#x291) · [X292](../end-to-end/15.md#x292) · [X293](../end-to-end/15.md#x293)

`ERP ++++-+ / V2 +--+-+` · Rolga tegishli paddonlar va packing. Material read, print, inv va pack kombinatsiyasini to‘liq ajratgan widget sinovi tasdiqlanmadi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `tests/raw_material_paddons.rs:52` | both_roles_receive_only_their_paddons_and_read_live_stock | #[ignore] |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/preparation_production_journal_test.dart:344` | material inventory packs linked and free rolls and retries once | manba |
| `test/preparation_production_journal_test.dart:2425` | manual packing displays the current paddon and attaches eligible rolls | manba |

## inv

[X294](../end-to-end/16.md#x294) · [X295](../end-to-end/16.md#x295) · [X296](../end-to-end/16.md#x296) · [X297](../end-to-end/16.md#x297) · [X298](../end-to-end/16.md#x298) · [X299](../end-to-end/16.md#x299) · [X300](../end-to-end/16.md#x300) · [X301](../end-to-end/16.md#x301) · [X302](../end-to-end/16.md#x302) · [X303](../end-to-end/16.md#x303) · [X304](../end-to-end/16.md#x304) · [X305](../end-to-end/16.md#x305) · [X306](../end-to-end/16.md#x306) · [X307](../end-to-end/16.md#x307) · [X308](../end-to-end/16.md#x308) · [X309](../end-to-end/16.md#x309) · [X310](../end-to-end/16.md#x310) · [X311](../end-to-end/16.md#x311) · [X618](../end-to-end/16.md#x618)

`ERP ++++-+ / V2 ++++-+` · T scope, ikki ombor, internal, stale va chat model. Chat target bilan ombor vakilini alohida taqqoslash kerak.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/inventory_movements.rs:16` | preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials | manba |
| `src/http/admin_route_tests/inventory_movements.rs:100` | assigned_warehouse_users_complete_bilateral_inventory_transfer | manba |
| `src/http/admin_route_tests/inventory_movements.rs:222` | state_relocation_preserves_custody_and_quantity | manba |
| `src/http/admin_route_tests/inventory_live.rs:144` | inventory_live_material_scope_deltas_resume_and_revocation | manba |
| `src/db/tests/inventory_movements.rs:22` | postgres_preparation_inventory_resolves_order_label_without_apparatus_assignment | manba |
| `src/db/tests/inventory_movements.rs:114` | postgres_material_relocations_return_committed_assets_and_replay_safely | manba |
| `src/db/tests/inventory_movements.rs:360` | postgres_inventory_transfer_preserves_six_decimal_quantity_end_to_end | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/inventory_movements_test.dart:164` | state relocation preserves quantity and custody | manba |
| `test/inventory_movements_test.dart:182` | state assets are shared regardless of who placed them | manba |
| `test/inventory_movements_test.dart:213` | state-located asset cannot be transferred from a warehouse | manba |
| `test/inventory_movements_test.dart:238` | bilateral transfer reaches received without changing quantity | manba |
| `test/inventory_movements_test.dart:276` | transfer between assigned warehouses completes immediately | manba |
| `test/inventory_live_screen_test.dart:41` | deltas preserve the page and route reentry reuses live cache | manba |
| `test/inventory_live_screen_test.dart:111` | authorization reset clears visible rows and reports permission | manba |
| `test/preparation_inventory_test.dart:388` | master transfers selected prepared rolls from the warehouse tab | manba |
| `test/preparation_inventory_test.dart:579` | master sees the order product and moves an internal transfer straight to history | manba |
| `test/chat_models_test.dart:358` | inventory transfer card keeps the destination recipient binding | manba |

## ware

[X312](../end-to-end/16.md#x312) · [X313](../end-to-end/16.md#x313) · [X314](../end-to-end/16.md#x314) · [X315](../end-to-end/16.md#x315) · [X316](../end-to-end/16.md#x316) · [X317](../end-to-end/16.md#x317) · [X318](../end-to-end/16.md#x318) · [X319](../end-to-end/16.md#x319) · [X320](../end-to-end/16.md#x320) · [X321](../end-to-end/16.md#x321) · [X322](../end-to-end/16.md#x322) · [X611](../end-to-end/16.md#x611) · [X612](../end-to-end/16.md#x612) · [X613](../end-to-end/16.md#x613) · [X614](../end-to-end/16.md#x614) · [X615](../end-to-end/16.md#x615) · [X616](../end-to-end/16.md#x616) · [X617](../end-to-end/16.md#x617)

`ERP ++++-+ / V2 ++++-+` · M va Werka assignment, delete, chiqindi ombori va faol Q. Non-catalog custom huquqi uchun widget+server juftligi topilmadi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/warehouses_groups.rs:4` | admin_warehouses_returns_real_warehouse_names | manba |
| `src/http/admin_route_tests/warehouses_groups.rs:24` | admin_warehouses_filters_by_parent | manba |
| `src/http/admin_route_tests/warehouses_groups.rs:45` | warehouse_items_are_filtered_searched_and_paginated_on_the_backend | manba |
| `src/http/admin_route_tests/warehouses_groups.rs:662` | warehouse_assignment_accepts_only_allowed_roles_and_brigader_workers | manba |
| `src/http/admin_route_tests/warehouses_groups.rs:735` | admin_can_remove_one_warehouse_assignment | manba |
| `src/http/admin_route_tests/warehouses_groups.rs:794` | admin_deletes_empty_warehouse_and_its_assignments | manba |
| `src/http/admin_route_tests/warehouses_groups.rs:845` | warehouse_products_require_confirmation_and_active_reservations_block_delete | manba |
| `src/http/admin_route_tests/warehouses_groups.rs:905` | material_taminotchi_warehouses_are_limited_to_assigned_warehouses | manba |
| `src/http/admin_route_tests/warehouses_groups.rs:949` | werka_gscale_warehouses_are_limited_to_assigned_warehouses | manba |
| `src/http/admin_route_tests/warehouses_groups.rs:1010` | werka_without_assignment_gets_an_empty_warehouse_catalog | manba |
| `src/http/admin_route_tests/warehouses_groups.rs:1032` | material_taminotchi_warehouse_summary_uses_assigned_warehouses_only | manba |
| `src/http/admin_route_tests/warehouses_groups.rs:1067` | werka_warehouse_summary_and_items_use_assigned_warehouse_scope | manba |
| `src/http/admin_route_tests/warehouses_groups.rs:1219` | material_taminotchi_sees_only_own_warehouse_assignments | manba |
| `src/http/admin_route_tests/preparation.rs:453` | preparation_warehouse_assignment_is_admin_only_and_visible_to_master | manba |
| `src/http/admin_route_tests/qolipchi_workers.rs:149` | active_qolipchi_is_returned_by_warehouse_assignee_search_filter | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_warehouses_screen_test_cases_resplit_part_01.dart:5` | warehouse stock pages filter, search, and paginate server-style | manba |
| `test/admin_warehouses_screen_test_cases_resplit_part_01.dart:41` | raw material correction preserves barcode and receipt identity | manba |
| `test/admin_warehouses_screen_test_cases_resplit_part_02.dart:5` | admin creates a waste warehouse and assigns only a receiver | manba |
| `test/admin_warehouses_screen_test_cases_resplit_part_02.dart:61` | warehouse assignee picker hides already assigned users | manba |
| `test/admin_warehouses_screen_test_cases_resplit_part_02.dart:121` | warehouse page separates products and settings tabs | manba |

## pset

[X323](../end-to-end/17.md#x323) · [X324](../end-to-end/17.md#x324) · [X325](../end-to-end/17.md#x325) · [X326](../end-to-end/17.md#x326) · [X327](../end-to-end/17.md#x327) · [X328](../end-to-end/17.md#x328) · [X329](../end-to-end/17.md#x329) · [X330](../end-to-end/17.md#x330) · [X331](../end-to-end/17.md#x331) · [X332](../end-to-end/17.md#x332) · [X345](../end-to-end/17.md#x345) · [X346](../end-to-end/17.md#x346)

`ERP ++-+-+ / V2 +-++-+` · Master sozlamasi, ombor va navigatsiya. Eski layout uchun yangi chaqiruv topilmadi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/preparation_apparatus_settings.rs:14` | preparation_apparatus_settings_persist_for_the_authenticated_master | #[ignore] |
| `src/http/admin_route_tests/preparation.rs:453` | preparation_warehouse_assignment_is_admin_only_and_visible_to_master | manba |
| `src/http/admin_route_tests/preparation.rs:527` | preparation_system_role_create_login_list_scope_and_fail_closed | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/preparation_apparatus_width_range_test.dart:17` | configures the dedicated Rezka widths without an apparatus list | manba |
| `test/preparation_dock_selection_test.dart:45` | preparation dock opens and selects the workers page | manba |
| `test/preparation_dock_selection_test.dart:134` | disabled workers are hidden when the primary action is present | manba |

## pteam

[X333](../end-to-end/17.md#x333) · [X334](../end-to-end/17.md#x334) · [X335](../end-to-end/17.md#x335) · [X336](../end-to-end/17.md#x336) · [X337](../end-to-end/17.md#x337) · [X338](../end-to-end/17.md#x338) · [X339](../end-to-end/17.md#x339) · [X340](../end-to-end/17.md#x340) · [X341](../end-to-end/17.md#x341) · [X342](../end-to-end/17.md#x342) · [X343](../end-to-end/17.md#x343) · [X344](../end-to-end/17.md#x344)

`ERP ++-+-+ / V2 +-++-+` · Ishchi uchun scope va apparat, master onboarding. Boshqa masterga tegishli login hamda credential almashtirishning to‘liq juftligi noma’lum.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/preparation_apparatus_settings.rs:14` | preparation_apparatus_settings_persist_for_the_authenticated_master | #[ignore] |
| `src/http/router/mobile/brigader.rs:171` | preparation_worker_can_read_their_apparatus | manba |
| `src/http/router/mobile/brigader.rs:182` | preparation_worker_history_is_read_only_and_separate_from_master_history | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/preparation_workers_screen_test.dart:23` | preparation creates a worker and sets up login from the profile | manba |
| `test/preparation_workers_screen_test.dart:250` | admin attaches an existing worker from the preparation teams tab | manba |

## presp

[X347](../end-to-end/17.md#x347) · [X348](../end-to-end/17.md#x348) · [X349](../end-to-end/17.md#x349)

`ERP --+--+ / V2 -----+` · Responsibility key normallashuvi va yaqin ombor tahriri. Brigader → master detali uchun to‘liq test aniqlanmadi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/core/preparation_tests.rs:3` | preparation_material_responsibility_keys_are_trimmed_and_bounded | manba |
| `src/http/admin_route_tests/brigader_permissions.rs:147` | brigader_cannot_escalate_its_fixed_role_or_enter_unlisted_admin_pages | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_worker_detail_screen_test.dart:230` | admin manages warehouses from a qolipchi profile | manba |

## pj

[X350](../end-to-end/18.md#x350) · [X351](../end-to-end/18.md#x351) · [X352](../end-to-end/18.md#x352) · [X353](../end-to-end/18.md#x353) · [X354](../end-to-end/18.md#x354) · [X355](../end-to-end/18.md#x355) · [X356](../end-to-end/18.md#x356) · [X357](../end-to-end/18.md#x357) · [X358](../end-to-end/18.md#x358) · [X359](../end-to-end/18.md#x359) · [X360](../end-to-end/18.md#x360) · [X361](../end-to-end/18.md#x361) · [X362](../end-to-end/18.md#x362)

`ERP ++++-+ / V2 +-++-+` · Owner ajratish, output note va sync delta. Eslatma auditoriyasining barcha custom kesishmalari qoplanmagan.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/preparation.rs:4` | scanned_preparation_notes_allow_rezka_roles_without_granting_note_edits | manba |
| `src/http/admin_route_tests/preparation.rs:34` | preparation_receipt_reprint_and_scanned_note_visibility_are_scoped | manba |
| `src/http/admin_route_tests/preparation.rs:224` | preparation_production_journal_requires_master_capability_and_valid_paging | manba |
| `src/http/admin_route_tests/preparation.rs:608` | preparation_production_note_requires_master_and_valid_payload | manba |
| `tests/preparation_production_journal.rs:21` | journal_groups_confirmed_rolls_by_order_preserves_recipe_and_scope_and_pages | #[ignore] |
| `src/http/handlers/preparation/production_journal_sync.rs:236` | journal_delta_keeps_the_ordered_window_and_only_sends_new_content | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/preparation_production_journal_test.dart:229` | detail reads retain page limits and validate the returned identity | manba |
| `test/preparation_production_journal_test.dart:256` | production route requires the master role and its workspace capability | manba |
| `test/preparation_production_journal_test.dart:265` | order detail separates the planned lanes, shared parent and measured child | manba |
| `test/preparation_production_journal_test.dart:344` | material inventory packs linked and free rolls and retries once | manba |

## pscan

[X363](../end-to-end/18.md#x363)

`ERP ++++-+ / V2 +--+-+` · Scan viewer/assignment va rol bo‘yicha null natija alohida. Journal testlari yaqin nazorat. 401, Customer uchun 403 va A/R/H o‘qiganidan so‘ng PATCH bloklanadi. src/http/admin_route_tests/preparation.rs:197–221 da turli viewerlar uchun matn va null ajratiladi. A/R skanida GET va dialog, mutation bo‘lmasligi tasdiqlanadi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/preparation.rs:4` | scanned_preparation_notes_allow_rezka_roles_without_granting_note_edits | manba |
| `src/http/admin_route_tests/preparation.rs:34` | preparation_receipt_reprint_and_scanned_note_visibility_are_scoped | manba |
| `src/http/admin_route_tests/preparation.rs:224` | preparation_production_journal_requires_master_capability_and_valid_paging | manba |
| `src/http/admin_route_tests/preparation.rs:608` | preparation_production_note_requires_master_and_valid_payload | manba |
| `tests/preparation_production_journal.rs:21` | journal_groups_confirmed_rolls_by_order_preserves_recipe_and_scope_and_pages | #[ignore] |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_production_map_worker_qr_window_test_part.dart:259` | ${role.name} sees preparation notes from a scanned roll | manba |
| `test/raw_material_split_test.dart:1559` | roll lookup shows preparation notes and keeps measured weights | manba |
| `test/preparation_production_journal_test.dart:344` | material inventory packs linked and free rolls and retries once | manba |

## pord

[X364](../end-to-end/19.md#x364) · [X365](../end-to-end/19.md#x365) · [X366](../end-to-end/19.md#x366)

`ERP ++++-+ / V2 +----+` · Sahifa, scope almashishi, faol rol va apparat. Kirish va custom grantli ikkala tomon birga ishlatilmagan.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/preparation_orders.rs:835` | preparation_cpp_apparatus_combines_orders_only_in_the_all_tab | manba |
| `src/http/admin_route_tests/preparation_orders.rs:968` | preparation_orders_all_apparatus_keeps_material_scope_and_legacy_pages | manba |
| `src/http/admin_route_tests/preparation_orders.rs:1145` | preparation_orders_micron_counts_cover_all_pages_and_planned_layers | manba |
| `src/http/admin_route_tests/preparation_orders.rs:1205` | preparation_orders_compact_pages_preserve_scope_position_and_cached_pagination | manba |
| `src/http/admin_route_tests/preparation_orders.rs:1348` | preparation_orders_conditional_cache_rechecks_independent_label_and_material_changes | manba |
| `src/http/admin_route_tests/preparation_orders.rs:1418` | preparation_orders_live_updates_keep_one_socket_for_checkpoints_deltas_and_reassignment | manba |
| `src/http/admin_route_tests/preparation_orders.rs:1547` | preparation_order_detail_returns_only_assigned_planned_material_layers | manba |
| `src/http/admin_route_tests/preparation_orders.rs:1627` | preparation_orders_detail_and_reassignment_recheck_current_master_scope | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/preparation_orders_list_test.dart:1118` | CPP apparatus mixes orders and formulas only in Barchasi | manba |
| `test/preparation_orders_list_test.dart:1355` | cutting waits for a configured range and retries settings inline | manba |

## pcut

[X367](../end-to-end/19.md#x367) · [X368](../end-to-end/19.md#x368) · [X369](../end-to-end/19.md#x369) · [X370](../end-to-end/19.md#x370) · [X371](../end-to-end/19.md#x371) · [X372](../end-to-end/19.md#x372) · [X373](../end-to-end/19.md#x373) · [X374](../end-to-end/19.md#x374) · [X375](../end-to-end/19.md#x375) · [X376](../end-to-end/19.md#x376) · [X377](../end-to-end/19.md#x377) · [X380](../end-to-end/19.md#x380) · [X381](../end-to-end/19.md#x381) · [X382](../end-to-end/19.md#x382) · [X383](../end-to-end/19.md#x383) · [X384](../end-to-end/19.md#x384) · [X385](../end-to-end/19.md#x385) · [X386](../end-to-end/19.md#x386) · [X387](../end-to-end/19.md#x387) · [X388](../end-to-end/19.md#x388) · [X389](../end-to-end/19.md#x389) · [X390](../end-to-end/19.md#x390) · [X391](../end-to-end/19.md#x391)

`ERP ++++-+ / V2 +-++-+` · Master reja, ishchi va navbat. Har command uchun boshqa owner, stale, head va releaseRequested juft tekshiruvi zarur.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/preparation_orders.rs:303` | preparation_cutting_handoff_serializes_claims_and_records_actual_rolls | manba |
| `src/core/preparation_parts/cutting_work.rs:546` | rezka_layout_is_saved_without_lane_confirmation_and_selects_the_machine | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/preparation_cutting_edit_screen_test.dart:18` | master edits the saved plan in place and running rolls stay read-only | manba |
| `test/preparation_cutting_work_screen_test.dart:28` | a worker opens Rezka from their assigned workspace | manba |
| `test/preparation_cutting_work_screen_test.dart:92` | worker swipes tabs, keeps the warehouse action, and reprints from QR | manba |
| `test/preparation_work_map_screen_test.dart:31` | cutting socket applies the shared Admin sequence edit and row deltas | manba |
| `test/preparation_work_map_screen_test.dart:101` | master keeps the active roll fixed and saves the new pending order | manba |

## plive

[X378](../end-to-end/19.md#x378) · [X379](../end-to-end/19.md#x379)

`ERP ++-+-+ / V2 ++++-+` · Mavjud scope, mock socket va umumiy ticket testlari bor. I + cutting/live ticket 200 ni tasdiqlovchi juft test ko‘rilmadi. Private live ticket boshqa roldagi scope testi, tayyorlov ishchisida aynan shu POST emas.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/sales_permissions.rs:301` | private_live_streams_enforce_the_same_scope_for_headers_and_path_tickets | manba |
| `src/http/router/mobile/brigader.rs:171` | preparation_worker_can_read_their_apparatus | manba |
| `src/http/router/mobile/brigader.rs:182` | preparation_worker_history_is_read_only_and_separate_from_master_history | manba |
| `src/http/router/mobile/brigader.rs:193` | preparation_rezka_workers_can_read_save_and_print_guided_cuts | manba |
| `src/http/admin_route_tests/preparation_orders.rs:303` | preparation_cutting_handoff_serializes_claims_and_records_actual_rolls | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/private_live_ticket_test.dart:42` | each connect to $route uses a fresh ticket and preserves all filters | manba |
| `test/private_live_ticket_test.dart:72` | upgrade 401 gets one fresh ticket (denied again = $deniedAgain) | manba |
| `test/preparation_work_map_screen_test.dart:31` | cutting socket applies the shared Admin sequence edit and row deltas | manba |
| `test/preparation_work_map_screen_test.dart:101` | master keeps the active roll fixed and saves the new pending order | manba |
| `test/preparation_cutting_work_screen_test.dart:28` | a worker opens Rezka from their assigned workspace | manba |
| `test/preparation_cutting_work_screen_test.dart:92` | worker swipes tabs, keeps the warehouse action, and reprints from QR | manba |

## formula

[X392](../end-to-end/20.md#x392) · [X393](../end-to-end/20.md#x393) · [X394](../end-to-end/20.md#x394) · [X395](../end-to-end/20.md#x395) · [X396](../end-to-end/20.md#x396) · [X404](../end-to-end/20.md#x404) · [X405](../end-to-end/20.md#x405) · [X406](../end-to-end/20.md#x406) · [X409](../end-to-end/20.md#x409) · [X410](../end-to-end/20.md#x410) · [X411](../end-to-end/20.md#x411) · [X412](../end-to-end/20.md#x412) · [X413](../end-to-end/20.md#x413) · [X414](../end-to-end/20.md#x414)

`ERP +++--+ / V2 +-+--+` · Owner, alohida material scopes, saqlangan retsept va bir xil snapshot. Custom role bo‘yicha UI + HTTP isboti yo‘q.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `tests/preparation_formula_sets.rs:47` | formula_sets_backfill_identity_names_scopes_and_concurrent_creation | #[ignore] |
| `tests/preparation_formula_orders.rs:52` | formula_orders_scope_edit_delete_and_shared_product | #[ignore] |
| `tests/preparation_formula_traceability.rs:22` | preparation_formula_recipe_survives_edits_and_follows_each_roll_and_history | #[ignore] |
| `src/db/tests/preparation.rs:1188` | preparation_formula_material_scope_and_order_materials | manba |
| `src/db/postgres_preparation/formula_live.rs:196` | resumes_only_the_owners_changed_products_and_resets_after_a_gap | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/preparation_formula_library_test.dart:43` | both tabs reuse one snapshot and apply live patches across reconnects | manba |
| `test/preparation_formula_orders_test.dart:72` | product lists recipes once and opens their own internal formulas | manba |
| `test/preparation_formula_orders_test.dart:224` | compact home cards, formula set list, view and edit scoped formula | manba |
| `test/preparation_formula_orders_test.dart:336` | saved formula opens details and only its pencil opens the editor | manba |
| `test/preparation_formula_orders_test.dart:388` | delete confirmation, rejected delete retained, last formula removes order from list | manba |
| `test/preparation_formula_catalog_test.dart:65` | material filter scopes saved recipes and product groups | manba |
| `test/preparation_formula_catalog_test.dart:150` | the material filter scrolls with both formula lists | manba |
| `test/preparation_formula_catalog_test.dart:194` | drawer lists one row per named recipe, including an empty recipe | manba |

## variant

[X397](../end-to-end/20.md#x397) · [X398](../end-to-end/20.md#x398) · [X399](../end-to-end/20.md#x399) · [X400](../end-to-end/20.md#x400) · [X401](../end-to-end/20.md#x401) · [X402](../end-to-end/20.md#x402) · [X403](../end-to-end/20.md#x403) · [X407](../end-to-end/20.md#x407) · [X408](../end-to-end/20.md#x408)

`ERP +++--+ / V2 +++--+` · Nom, reuse, order va share uchun variant ID. Role gate uchun maxsus test deb sanalmadi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `tests/preparation_formula_variants.rs:39` | variant_names_are_required_and_normalized | manba |
| `tests/preparation_formula_variants.rs:57` | formula_reuse_requires_source_and_target_scope | manba |
| `tests/preparation_formula_variants.rs:73` | named_variants_persist_empty_and_isolate_screws_and_shares | #[ignore] |
| `tests/preparation_formula_orders.rs:52` | formula_orders_scope_edit_delete_and_shared_product | #[ignore] |
| `src/core/preparation_tests.rs:84` | preparation_formula_sorts_alphabetically_and_validates | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/preparation_formula_variants_test.dart:135` | entry lists variants and opens only the selected variant | manba |
| `test/preparation_formula_variants_test.dart:160` | named empty variant is saved before composition and survives returning and reopening | manba |
| `test/preparation_formula_variants_test.dart:195` | cancel creates nothing and uncertain creation retries the same request | manba |
| `test/preparation_formula_variants_test.dart:232` | all formula and share operations carry the selected variant in both scopes | manba |
| `test/preparation_formula_reuse_test.dart:156` | shared product picker searches complete recipes and reuses one in the target scope | manba |
| `test/preparation_formula_reuse_test.dart:202` | closing the search does not add a variant | manba |

## pmat

[X415](../end-to-end/21.md#x415) · [X416](../end-to-end/21.md#x416) · [X417](../end-to-end/21.md#x417) · [X418](../end-to-end/21.md#x418) · [X419](../end-to-end/21.md#x419) · [X420](../end-to-end/21.md#x420) · [X421](../end-to-end/21.md#x421) · [X422](../end-to-end/21.md#x422) · [X423](../end-to-end/21.md#x423)

`ERP ++++-+ / V2 ++++-+` · Owned material, root/shared warehouse va o‘z bolasi. Custom T foydalanuvchi + noto‘g‘ri grant holati alohida.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/db/tests/preparation.rs:98` | preparation_material_warehouse_options_are_fresh_and_owner_scoped | manba |
| `tests/preparation_warehouse_management.rs:40` | preparation_warehouse_ownership_atomicity_stock_and_rename | #[ignore] |
| `src/http/admin_route_tests/preparation.rs:453` | preparation_warehouse_assignment_is_admin_only_and_visible_to_master | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/preparation_material_management_test.dart:88` | Tayyorlov home opens own-material page, excludes shared catalog, searches | manba |
| `test/preparation_material_management_test.dart:135` | new seriyo is created in an assigned warehouse $assigned | manba |
| `test/preparation_material_management_test.dart:212` | rename prefilled own material, duplicate=$duplicate | manba |
| `test/preparation_warehouse_management_test.dart:89` | long press renames own child and refreshes selected warehouse | manba |
| `test/preparation_warehouse_management_test.dart:131` | delete child confirms, reject=$reject preserves material warehouse | manba |
| `test/preparation_warehouse_management_test.dart:172` | root/shared long presses have no management menu; parent dropdown only exclusive | manba |
| `test/preparation_warehouse_management_test.dart:213` | warehouse errors are readable: $code | manba |
| `test/preparation_warehouse_layout_test.dart:119` | warehouse assignment sends and parses the preparation role | manba |
| `test/preparation_warehouse_layout_test.dart:160` | warehouse assignment preserves error ${rejection.status} | manba |

## prec

[X424](../end-to-end/21.md#x424) · [X425](../end-to-end/21.md#x425) · [X426](../end-to-end/21.md#x426)

`ERP ++++-+ / V2 +-++-+` · Receipt replay, reversal, material contract va qabul qilingan transfer. O‘zganing stocki hamda eskirgan KG juftligini tekshirish kerak.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/db/tests/preparation.rs:662` | preparation_receipt_reversal_is_append_only_and_guarded | manba |
| `src/db/tests/preparation.rs:1188` | preparation_formula_material_scope_and_order_materials | manba |
| `src/http/admin_route_tests/preparation.rs:34` | preparation_receipt_reprint_and_scanned_note_visibility_are_scoped | manba |
| `src/http/admin_route_tests/preparation.rs:278` | raw_material_receipt_keeps_preparation_order_scope_and_other_warehouse_access | manba |
| `src/http/admin_route_tests/inventory_movements.rs:16` | preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/preparation_test.dart:116` | receipt retry survives lost response and keeps request id | manba |
| `test/preparation_test.dart:161` | receipt reversal uses its dedicated preparation endpoint | manba |
| `test/preparation_test.dart:184` | receipt history long press exposes cancellation action | manba |
| `test/preparation_inventory_test.dart:388` | master transfers selected prepared rolls from the warehouse tab | manba |
| `test/preparation_inventory_test.dart:579` | master sees the order product and moves an internal transfer straight to history | manba |
| `test/preparation_material_flow_contract_test.dart:9` | receipt order and explicit apparatus travel in the batch request | manba |
| `test/preparation_material_flow_contract_test.dart:23` | server batch restores immutable order context for printing and updates | manba |
| `test/preparation_material_flow_contract_test.dart:38` | catalog keeps server-authorized apparatus choices and display labels | manba |

## ink

[X428](../end-to-end/22.md#x428) · [X429](../end-to-end/22.md#x429) · [X430](../end-to-end/22.md#x430) · [X431](../end-to-end/22.md#x431) · [X432](../end-to-end/22.md#x432) · [X433](../end-to-end/22.md#x433) · [X434](../end-to-end/22.md#x434)

`ERP ++++-+ / V2 +-+--+` · A va Y standart, boshqa reader, image-only va Bosma. Model/draft testlari Y custom read yo‘qligini isbotlamaydi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/boyoqchi_returned_paint.rs:4` | boyoqchi_is_independent_system_role_with_80_login_code | manba |
| `src/http/admin_route_tests/boyoqchi_returned_paint.rs:58` | aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it | manba |
| `src/http/admin_route_tests/boyoqchi_returned_paint.rs:132` | image_only_report_waits_for_boyoqchi_and_completes_same_record_once | manba |
| `src/http/admin_route_tests/queue_progress/bosma.rs:549` | bosma_can_complete_with_an_image_only_returned_paint_report | manba |
| `src/core/returned_paint_inline_tests.rs:6` | rasxot_and_astatka_stay_separate | manba |
| `src/core/returned_paint_inline_tests.rs:60` | minimum_returned_paint_fields_are_checked_per_usage | manba |
| `src/core/returned_paint_inline_tests.rs:93` | calculates_color_mix_and_all_solvent_fields_as_pure_alcohol | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/returned_paint_models_test.dart:6` | returned paint rejects display name as apparatus identity | manba |
| `test/returned_paint_models_test.dart:22` | returned paint keeps rasxot and astatka values separate | manba |
| `test/returned_paint_models_test.dart:68` | astatka values become the aggregate return ink amount | manba |
| `test/returned_paint_draft_store_test.dart:13` | returned paint draft restores named fields, tab and image | manba |
| `test/returned_paint_draft_store_test.dart:41` | returned paint draft rejects malformed or over-precision values | manba |
| `test/returned_paint_draft_store_test.dart:57` | pantone hybrid keeps paint and mix fields separate | manba |

## gc

[X435](../end-to-end/23.md#x435) · [X436](../end-to-end/23.md#x436) · [X437](../end-to-end/23.md#x437) · [X438](../end-to-end/23.md#x438) · [X439](../end-to-end/23.md#x439)

`ERP ++++-+ / V2 +-++-+` · Order material, micron, T manzil hamda katalog. Bitta katalog granti va RPS start birga tekshirilmagan.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/gscale_route_tests/order_materials.rs:118` | picker_reads_only_selected_order_materials_before_search_and_pagination | manba |
| `src/http/gscale_route_tests/order_materials.rs:171` | receipt_rejects_materials_and_microns_outside_selected_order | manba |
| `src/http/gscale_route_tests/order_materials.rs:203` | material_tasks_reads_window_once_with_user_group_scope | manba |
| `src/http/gscale_route_tests/material_receipt.rs:16` | tayyorlov_other_warehouse_receipt_requires_the_qr_print_workflow | manba |
| `src/http/gscale_route_tests/material_receipt.rs:55` | material_receipt_print_uses_parallel_driver_first_flow | manba |
| `src/http/gscale_route_tests/material_receipt.rs:101` | material_taminotchi_can_print_material_receipt | manba |
| `src/db/tests/gscale_receipt.rs:17` | postgres_gscale_receipt_preserves_precision_and_supports_stock_corrections | manba |
| `src/db/tests/gscale_receipt.rs:537` | postgres_gscale_consumed_transition_rejects_zero_or_mismatch_and_commits_expected_row | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/app_session_capability_test.dart:77` | workspace access wins over shared gscale capabilities | manba |
| `test/app_session_capability_test.dart:94` | admin catalog capabilities win over shared gscale capabilities | manba |
| `test/app_session_capability_test.dart:122` | gscale only capabilities still open gscale mode | manba |
| `test/gscale_catalog_test.dart:9` | gscale catalog item reads server-owned dimension requirement | manba |
| `test/gscale_catalog_test.dart:37` | customer options expose exact item warehouses only | manba |
| `test/gscale_catalog_test.dart:53` | admin supplier items map default warehouse for selected item | manba |
| `test/preparation_test.dart:143` | GScale simple receipt uses its isolated endpoint | manba |
| `test/preparation_scale_receipt_test.dart:63` | scale destinations include only assigned warehouses and support search | manba |
| `test/preparation_scale_receipt_test.dart:74` | receipt warehouse picker shows only assigned warehouses | manba |
| `test/preparation_scale_receipt_test.dart:128` | explicit scale destination overrides saved default warehouse | manba |
| `test/material_taminotchi_home_screen_test.dart:214` | material gscale mode shows print and print history tabs | manba |

## rp

[X440](../end-to-end/23.md#x440) · [X441](../end-to-end/23.md#x441) · [X442](../end-to-end/23.md#x442) · [X443](../end-to-end/23.md#x443) · [X444](../end-to-end/23.md#x444) · [X445](../end-to-end/23.md#x445) · [X446](../end-to-end/23.md#x446) · [X447](../end-to-end/23.md#x447)

`ERP ++++-+ / V2 +-+--+` · Active batch, owner, stale, duplicate, confirm va payload. RPS-only, scale-only va print-only ajratilgan juftlik kerak.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/gscale_route_tests/rps_batch.rs:18` | tayyorlov_batch_accepts_other_warehouse_but_rejects_missing_destination | manba |
| `src/http/gscale_route_tests/rps_batch.rs:45` | rps_batch_start_state_stop_is_persisted_by_rs | manba |
| `src/http/gscale_route_tests/rps_batch.rs:156` | material_taminotchi_updates_active_batch_context_in_place | manba |
| `src/http/gscale_route_tests/rps_batch.rs:288` | rps_batch_rejects_stale_print_context_before_any_side_effect | manba |
| `src/http/gscale_route_tests/rps_batch.rs:354` | rps_batch_print_uses_active_rs_batch_and_transaction_flow | manba |
| `src/http/gscale_route_tests/rps_batch.rs:476` | rps_batch_duplicate_count_records_distinct_products_and_epcs | manba |
| `src/http/gscale_route_tests/rps_batch.rs:574` | rps_batch_client_print_prepares_then_confirms_without_driver | manba |
| `src/http/gscale_route_tests/rps_batch.rs:669` | rps_batch_start_rejects_overwriting_active_cycle | manba |
| `src/http/gscale_route_tests/rps_batch.rs:766` | rps_batch_stop_waits_for_in_flight_print_and_then_closes_exact_batch | manba |
| `src/http/gscale_route_tests/rps_batch.rs:994` | rps_batch_print_requires_active_batch | manba |
| `src/http/gscale_route_tests/rps_batch.rs:1013` | rps_batch_start_requires_item_and_warehouse | manba |
| `src/http/gscale_route_tests/rps_batch.rs:1032` | rps_batch_start_requires_positive_material_length | manba |
| `src/http/admin_route_tests/raw_materials/assignment_flow.rs:87` | material_taminotchi_rps_batch_can_link_active_order | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/gscale_batch_endpoints_test.dart:53` | batch changes retain their payloads and print decodes a receipt | manba |
| `test/gscale_batch_endpoints_test.dart:77` | the server detail takes precedence and the fallback names the action | manba |
| `test/gscale_material_receipt_print_test_cases_resplit_part_01.dart:5` | material receipt print response reads RS result | manba |
| `test/gscale_material_receipt_print_test_cases_resplit_part_01.dart:39` | active batch update request serializes editable context | manba |
| `test/gscale_material_receipt_print_test_cases_resplit_part_05.dart:5` | rps batch print helper sends gross qty and driver url | manba |
| `test/gscale_material_receipt_print_test_cases_resplit_part_05.dart:85` | manual duplicate count parser defaults to one and rejects invalid input | manba |

## rep

[X448](../end-to-end/24.md#x448) · [X449](../end-to-end/24.md#x449) · [X450](../end-to-end/24.md#x450) · [X451](../end-to-end/24.md#x451)

`ERP +-+--+ / V2 ++-+++` · Repack, scrap, kg balansi, route custom va Brigader yopilishi. Rezka master nomi split capability o‘rnini bosmaydi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/rezka_route_tests.rs:24` | rezka_source_returns_current_stock_entry_piece | manba |
| `src/http/rezka_route_tests.rs:47` | rezka_split_creates_repack_and_prints_output_qrs | manba |
| `src/core/rezka/service_tests.rs:15` | split_creates_repack_prints_each_output_and_submits | manba |
| `src/core/rezka/service_tests.rs:83` | split_keeps_scrap_in_repack_without_printing_qr | manba |
| `src/core/rezka/service_tests.rs:143` | split_does_not_print_brak_warehouse_even_when_client_requests_qr | manba |
| `src/core/rezka/service_tests.rs:205` | split_rejects_output_total_that_does_not_match_source_qty | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/app_session_capability_test.dart:141` | rezka capability opens rezka split screen | manba |
| `test/app_route_capability_test.dart:239` | rezka split route opens with rezka capability | manba |
| `test/brigader_role_test.dart:116` | omitted administration stays closed even with stale admin grants | manba |

## stk

[X452](../end-to-end/24.md#x452)

`ERP +-+--+ / V2 +-+--+` · Invalid barcode, mavjud/not found, source tanlovi. Ishlab chiqarish actorida werka.access yo‘q holatga maxsus test kerak.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/stock_entry_route_tests.rs:18` | stock_entry_lookup_rejects_wrong_method_like_go | manba |
| `src/http/stock_entry_route_tests.rs:35` | stock_entry_lookup_requires_barcode_like_go | manba |
| `src/http/stock_entry_route_tests.rs:48` | stock_entry_lookup_returns_payload_like_go | manba |
| `src/http/stock_entry_route_tests.rs:69` | stock_entry_lookup_maps_not_found_and_unavailable_like_go | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/werka_stock_entry_lookup_test.dart:15` | QR result submit preserves stock entry source metadata | manba |
| `test/werka_stock_entry_lookup_test.dart:64` | QR result submit falls back to scanned barcode for source | manba |
| `test/werka_stock_entry_lookup_test.dart:99` | QR result duplicate source error is shown to user | manba |

## wdaily

[X453](../end-to-end/25.md#x453)

`ERP -+-+-+ / V2 +--+-+` · ERP src/http/admin_route_tests/preparation_orders.rs:701–703 I va T uchun 403 kutadi. V2 A kg va I metrni mock 200 bilan kutadi. Qaysi qaror biznes talabi ekanligi noma’lum.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/preparation_orders.rs:303` | preparation_cutting_handoff_serializes_claims_and_records_actual_rolls | manba |
| `src/http/router/mobile/brigader.rs:182` | preparation_worker_history_is_read_only_and_separate_from_master_history | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/worker_daily_waste_screen_test.dart:22` | daily waste for ${role.name} | manba |

## wop

[X455](../end-to-end/25.md#x455) · [X456](../end-to-end/25.md#x456) · [X462](../end-to-end/25.md#x462) · [X463](../end-to-end/25.md#x463) · [X464](../end-to-end/25.md#x464) · [X465](../end-to-end/25.md#x465)

`ERP ++++-+ / V2 ++-+-+` · T, H, operatorning biriktirilmagan apparati, qabulchi flagi. R yopiq middleware va A faqat qr bo‘yicha maxsus juftlik topilmadi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `tests/metalayzer_role.rs:280` | waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus | manba |
| `tests/waste_bin_options.rs:119` | receiver_can_configure_bins_with_apparatuses_and_no_operator_selection | manba |
| `src/db/postgres_waste_bins/tests.rs:24` | waste_bin_lifecycle | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/waste_bins_test.dart:73` | the waste receiver has its own capability-gated system workspace | manba |
| `test/waste_bins_test.dart:90` | the API does not request operator options without a token and passes QR denial through | manba |
| `test/waste_bins_test.dart:123` | camera codes are reserved and receive/reset target one exact cycle | manba |
| `test/waste_bins_test.dart:210` | an old receipt retains its measured kg when a destination is assigned | manba |

## wrecv

[X454](../end-to-end/25.md#x454) · [X457](../end-to-end/25.md#x457) · [X458](../end-to-end/25.md#x458) · [X459](../end-to-end/25.md#x459) · [X460](../end-to-end/25.md#x460) · [X461](../end-to-end/25.md#x461) · [X466](../end-to-end/25.md#x466) · [X467](../end-to-end/25.md#x467) · [X468](../end-to-end/25.md#x468) · [X469](../end-to-end/25.md#x469) · [X470](../end-to-end/25.md#x470)

`ERP ++++-+ / V2 ++++-+` · Native qabulchi, quti, bo‘shatish, assigned warehouse va expected KG. Custom paketdagi har bir kombinatsiya sinov bilan isbotlanmagan.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `tests/metalayzer_role.rs:206` | waste_receiver_is_a_native_system_account_with_only_waste_access | manba |
| `tests/metalayzer_role.rs:280` | waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus | manba |
| `tests/waste_bin_options.rs:119` | receiver_can_configure_bins_with_apparatuses_and_no_operator_selection | manba |
| `tests/waste_warehouse.rs:83` | waste_warehouse_receives_actual_kg_once_and_preserves_legacy_history | #[ignore] |
| `src/db/postgres_waste_bins/tests.rs:24` | waste_bin_lifecycle | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/waste_bins_test.dart:73` | the waste receiver has its own capability-gated system workspace | manba |
| `test/waste_bins_test.dart:90` | the API does not request operator options without a token and passes QR denial through | manba |
| `test/waste_bins_test.dart:123` | camera codes are reserved and receive/reset target one exact cycle | manba |
| `test/waste_bins_test.dart:210` | an old receipt retains its measured kg when a destination is assigned | manba |
| `test/waste_receiving_layout_test.dart:81` | receiver weighs a selected or scanned bin directly | manba |
| `test/waste_receiving_layout_test.dart:224` | receiver uses the shared list, dock and wide form on a phone | manba |
| `test/waste_receiving_layout_test.dart:341` | receiver registers, prints the QR, and updates an empty bin and its weights | manba |

## qcat

[X471](../end-to-end/26.md#x471) · [X472](../end-to-end/26.md#x472) · [X473](../end-to-end/26.md#x473) · [X474](../end-to-end/26.md#x474) · [X475](../end-to-end/26.md#x475) · [X479](../end-to-end/26.md#x479)

`ERP ++++-+ / V2 +-+--+` · Catalog scope, native Q, exact va revalidation. Admin workspace bilan V2 direct route farqi uchun juft test kerak.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/qolipchi_workers.rs:4` | qolipchi_is_a_system_user_with_qolipchi_login | manba |
| `src/http/admin_route_tests/qolipchi_workers.rs:52` | worker_cannot_login_as_qolipchi_even_with_qolipchi_assignment | manba |
| `src/http/admin_route_tests/qolipchi_workers.rs:109` | qolipchi_is_listed_as_system_user_and_never_as_worker | manba |
| `src/http/admin_route_tests/qolip_products_cache.rs:5` | qolip_catalog_revalidates_data_and_authorization_before_304 | manba |
| `src/http/admin_route_tests/qolip_exact_product_lookup.rs:10` | qolip_exact_product_lookup_ignores_search_limit_and_preserves_access | manba |
| `tests/qolip_catalog.rs:333` | qolip_catalog_postgres_pages_match_visible_inventory_and_details_are_unbounded | #[ignore] |
| `tests/qolip_catalog.rs:442` | shared_mold_checkout_reports_compatible_names_and_hold_sources | #[ignore] |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/qolip_catalog_test.dart:105` | catalog requests are bounded, scoped and reject a stuck continuation | manba |
| `test/qolip_catalog_test.dart:127` | login prepares one page and route revisits retain pages and details | manba |
| `test/qolip_catalog_test.dart:180` | catalog shows Qarzda and Apparatda for the respective holds | manba |
| `test/qolip_catalog_store_test.dart:76` | preparation and entry share the first 200; following pages stay cached | manba |
| `test/qolip_catalog_store_test.dart:109` | write replies update additions, remaining molds and last-mold removal without reads | manba |
| `test/qolip_catalog_store_test.dart:154` | a rejected write leaves the cached catalog untouched | manba |
| `test/qolip_products_cache_test.dart:70` | concurrent full reads share one request; 304 reuses parsed products | manba |
| `test/qolip_products_cache_test.dart:102` | partial searches cannot overwrite the full catalog snapshot | manba |

## qinfo

[X476](../end-to-end/26.md#x476) · [X477](../end-to-end/26.md#x477) · [X478](../end-to-end/26.md#x478) · [X499](../end-to-end/28.md#x499) · [X500](../end-to-end/28.md#x500) · [X501](../end-to-end/28.md#x501) · [X502](../end-to-end/28.md#x502) · [X503](../end-to-end/28.md#x503) · [X504](../end-to-end/28.md#x504)

`ERP ++-+-+ / V2 +-+--+` · Paddon va product visibility qo‘shni guardlar. Axborot va attachmentga boshqa owner bilan alohida test kerak.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/qolip_paddon_access.rs:16` | qolip_paddon_and_archive_routes_require_authentication | manba |
| `src/http/admin_route_tests/qolip_paddon_access.rs:29` | qolip_paddon_and_archive_routes_deny_unrelated_roles | manba |
| `src/http/admin_route_tests/qolip_paddon_access.rs:48` | qolip_paddon_and_archive_routes_reject_wrong_methods_and_malformed_json | manba |
| `tests/qolip_catalog.rs:333` | qolip_catalog_postgres_pages_match_visible_inventory_and_details_are_unbounded | #[ignore] |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/qolip_product_information_test.dart:79` | qolipchi attaches a file to an unavailable product and reopens it | manba |
| `test/qolip_archive_paddon_detail_ui_test.dart:105` | paddon information saves and reopens by archive entry ID | manba |
| `test/qolip_storage_test.dart:106` | a locked paddon can save and reopen its own information | manba |

## qspec

[X480](../end-to-end/26.md#x480) · [X481](../end-to-end/26.md#x481) · [X482](../end-to-end/26.md#x482) · [X483](../end-to-end/26.md#x483) · [X484](../end-to-end/26.md#x484) · [X485](../end-to-end/26.md#x485)

`ERP +++--+ / V2 +++--+` · Bir nechta mahsulot, kod, takroriy tanlov va UI. Admin hamda material fallback coverage cheklangan.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/qolip_alternative_sets.rs:4` | qolip_alternative_sets_accept_one_complete_batch_and_reject_mixing | manba |
| `src/core/qolip/service_tests.rs:14` | named_combo_uses_only_its_revision_tooling_not_component_molds | manba |
| `src/core/qolip/service_tests.rs:60` | multi_product_requires_a_complete_shared_mold_set | manba |
| `src/core/qolip/memory_store_inline_tests.rs:87` | products_returns_multiple_qolip_codes_for_same_container_item | manba |
| `src/core/qolip/memory_store_inline_tests.rs:126` | putting_the_same_qolip_code_twice_is_rejected_without_overwriting | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/qolip_products_selection_test.dart:99` | qolipchi safely selects, prints and deletes qolip specs | manba |
| `test/qolip_products_selection_test.dart:217` | tapping a qolip code copies it and QR tap opens details | manba |
| `test/qolip_alternative_sets_test.dart:33` | alternative set scan ${entry.key} accepted=${entry.value} | manba |
| `test/qolip_alternative_sets_test.dart:44` | wire models retain set identity and legacy owners stay distinct | manba |
| `test/qolip_alternative_sets_test.dart:102` | batches create peer sets and editing keeps membership | manba |
| `test/qolip_product_molds_api_test.dart:30` | product molds sends the exact code and keeps every returned mold | manba |
| `test/qolip_product_molds_api_test.dart:72` | product molds preserves ${failure.$2} and its server message | manba |

## qedit

[X486](../end-to-end/27.md#x486) · [X487](../end-to-end/27.md#x487) · [X488](../end-to-end/27.md#x488) · [X489](../end-to-end/27.md#x489) · [X490](../end-to-end/27.md#x490) · [X491](../end-to-end/27.md#x491) · [X492](../end-to-end/27.md#x492)

`ERP +++--+ / V2 +++--+` · To‘plamni nomlash, bir nechta stock va variant. Boshqa ombordan setni o‘zgartirish uchun role-custom fixture aniqlanmadi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/qolip_set_names.rs:7` | qolip_set_names_persist_and_enforce_unique_names_and_access | manba |
| `src/http/admin_route_tests/qolip_alternative_sets.rs:4` | qolip_alternative_sets_accept_one_complete_batch_and_reject_mixing | manba |
| `src/core/qolip/service_tests.rs:14` | named_combo_uses_only_its_revision_tooling_not_component_molds | manba |
| `src/core/qolip/service_tests.rs:60` | multi_product_requires_a_complete_shared_mold_set | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/qolip_set_names_test.dart:87` | long press assigns, reloads, prefills and searches a set name | manba |
| `test/qolip_set_names_test.dart:124` | invalid and duplicate names keep the dialog open for correction | manba |
| `test/qolip_set_names_test.dart:153` | rename wire contract persists names and preserves conflict errors | manba |
| `test/qolip_product_molds_api_test.dart:30` | product molds sends the exact code and keeps every returned mold | manba |
| `test/qolip_product_molds_api_test.dart:72` | product molds preserves ${failure.$2} and its server message | manba |
| `test/qolip_products_selection_test.dart:99` | qolipchi safely selects, prints and deletes qolip specs | manba |

## qtransfer

[X493](../end-to-end/27.md#x493)

`ERP ++++-+ / V2 ++++-+` · Qolipchi va admin ajratiladi, EPC va bandlik nazorati bor.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/qolip_product_transfer.rs:9` | qolip_product_transfer_requires_qolipchi_even_for_admin | manba |
| `src/http/admin_route_tests/qolip_product_transfer.rs:27` | qolip_product_transfer_preserves_qr_stock_history_and_is_atomic_in_postgres | #[ignore] |
| `tests/qolip_lock_scope/ownership.rs:90` | inventory_transfer_is_not_catalog_only | #[ignore] |
| `tests/qolip_lock_scope/ownership.rs:110` | pending_transfer_blocks_a_prepared_checkout | #[ignore] |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/qolip_product_transfer_test.dart:85` | only qolipchi can open the product transfer route | manba |
| `test/qolip_product_transfer_test.dart:99` | qolipchi selects EPCs and moves to another product without changing stock | manba |
| `test/qolip_product_transfer_test.dart:216` | reuses admin transfer rows and drags molds in both directions | manba |

## qrepair

[X494](../end-to-end/27.md#x494) · [X495](../end-to-end/27.md#x495) · [X496](../end-to-end/27.md#x496) · [X497](../end-to-end/27.md#x497)

`ERP ++++-+ / V2 +-+--+` · Rework, partial return, shared mold va qaytarishda metraj. Har bir kodning assigned scope juftligi qoladi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/qolip_reworks.rs:50` | qolip_rework_blocks_requirements_for_every_order_until_all_codes_return | manba |
| `src/http/admin_route_tests/qolip_reworks.rs:178` | qolip_reworks_routes_enforce_access_and_support_partial_return_contract | manba |
| `src/core/qolip/rework_tests.rs:90` | rework_partial_returns_enable_only_selected_mileage_and_stale_ids_do_not_reset_later_visits | manba |
| `src/core/qolip/rework_tests.rs:164` | rework_shared_mold_blocks_both_products_despite_an_intact_alternate_set | manba |
| `src/core/qolip/mileage.rs:173` | first_return_activates_and_retry_does_not_reset | manba |
| `src/core/qolip/mileage.rs:193` | each_mold_gets_full_meter_and_only_returned_mold_resets | manba |
| `src/core/qolip/mileage.rs:235` | pre_tracking_output_never_backfills_on_correction | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/qolip_reworks_api_test.dart:63` | wire API sends generated IDs and normalizes mold and return selections | manba |
| `test/qolip_reworks_api_test.dart:122` | $action preserves its generated ID and JSON body after transport failure | manba |
| `test/qolip_reworks_screen_test.dart:127` | canceling selection restores the normal FAB and add action | manba |
| `test/qolip_reworks_screen_test.dart:155` | mold long press exposes individual send and marks only that code away | manba |
| `test/qolip_reworks_screen_test.dart:171` | product long press sends every alternative and extension with shared codes once | manba |
| `test/qolip_reworks_incremental_catalog_test.dart:135` | send and return preserve cached name pages, details and scroll | manba |
| `test/qolip_reworks_incremental_catalog_test.dart:166` | sending updates the opened mold without reloading or scrolling | manba |

## qps

[X498](../end-to-end/28.md#x498) · [X505](../end-to-end/28.md#x505) · [X506](../end-to-end/28.md#x506) · [X507](../end-to-end/28.md#x507) · [X508](../end-to-end/28.md#x508) · [X509](../end-to-end/28.md#x509) · [X510](../end-to-end/28.md#x510) · [X511](../end-to-end/28.md#x511) · [X512](../end-to-end/28.md#x512) · [X513](../end-to-end/28.md#x513) · [X514](../end-to-end/28.md#x514) · [X515](../end-to-end/28.md#x515) · [X516](../end-to-end/28.md#x516) · [X518](../end-to-end/28.md#x518)

`ERP ++++-+ / V2 +++--+` · Unrelated role, warehouse, locked, expected_revision, selection va duplicate request. Empty lock/archive uchun UI testi kerak.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/qolip_paddon_access.rs:16` | qolip_paddon_and_archive_routes_require_authentication | manba |
| `src/http/admin_route_tests/qolip_paddon_access.rs:29` | qolip_paddon_and_archive_routes_deny_unrelated_roles | manba |
| `src/http/admin_route_tests/qolip_paddon_access.rs:48` | qolip_paddon_and_archive_routes_reject_wrong_methods_and_malformed_json | manba |
| `src/core/qolip/paddons.rs:245` | refuses_stale_unversioned_actions | manba |
| `src/core/qolip/paddons.rs:251` | canonicalizes_physical_selection | manba |
| `src/core/qolip/paddons.rs:258` | archive_restore_requires_visit_identity | manba |
| `src/core/qolip/paddons.rs:264` | unknown_actions_and_empty_selection_fail | manba |
| `src/core/qolip/paddons.rs:269` | delete_requires_a_current_revision | manba |
| `src/db/postgres_qolip/paddons/tests.rs:135` | postgres_paddon_archive_roundtrip_retry_inspection_and_snapshots | #[ignore] |
| `src/db/postgres_qolip/paddons/tests.rs:305` | postgres_standalone_archive_is_atomic_and_reversible | #[ignore] |
| `src/db/postgres_qolip/paddons/tests.rs:386` | postgres_concurrent_paddon_membership_and_idempotent_creation | #[ignore] |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/qolip_paddon_long_press_test.dart:84` | long press opens the ordinary mold picker after detail loads | manba |
| `test/qolip_paddon_long_press_test.dart:126` | freshly empty pallet requires confirmation before deletion | manba |
| `test/qolip_storage_test.dart:106` | a locked paddon can save and reopen its own information | manba |
| `test/qolip_storage_test.dart:146` | pallet contents display the linked products catalog images | manba |
| `test/qolip_storage_test.dart:232` | pallet ignores late image data after an account switch | manba |
| `test/qolip_storage_product_picker_test.dart:140` | picker hides unavailable molds and blocked-only product groups | manba |
| `test/qolip_storage_product_picker_test.dart:192` | unavailable-only pages still reach the next available mold | manba |
| `test/qolip_paddon_print_api_test.dart:42` | Bluetooth mold pallet label includes its current count and typed QR | manba |
| `test/qolip_paddon_print_api_test.dart:99` | Bluetooth mold pallet count uses a valid server value: $scenario | manba |

## qar

[X517](../end-to-end/28.md#x517) · [X519](../end-to-end/28.md#x519) · [X520](../end-to-end/28.md#x520)

`ERP ++++-+ / V2 +++--+` · Archive restore ID, eski server fallback, versiya va tashriflar. Yangi grantga alohida juft test yo‘q.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/qolip_paddon_access.rs:16` | qolip_paddon_and_archive_routes_require_authentication | manba |
| `src/http/admin_route_tests/qolip_paddon_access.rs:29` | qolip_paddon_and_archive_routes_deny_unrelated_roles | manba |
| `src/http/admin_route_tests/qolip_paddon_access.rs:48` | qolip_paddon_and_archive_routes_reject_wrong_methods_and_malformed_json | manba |
| `src/core/qolip/paddons.rs:258` | archive_restore_requires_visit_identity | manba |
| `src/core/qolip/paddons.rs:276` | validates_archive_calendar_dates_and_order | manba |
| `src/db/postgres_qolip/paddons/tests.rs:135` | postgres_paddon_archive_roundtrip_retry_inspection_and_snapshots | #[ignore] |
| `src/db/postgres_qolip/paddons/tests.rs:305` | postgres_standalone_archive_is_atomic_and_reversible | #[ignore] |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/qolip_archive_fab_test.dart:18` | archive actions are in the FAB menu and empty state is plain text | manba |
| `test/qolip_archive_legacy_compatibility_test.dart:46` | old server flattens pallet snapshots across paginated archive entries | manba |
| `test/qolip_archive_legacy_compatibility_test.dart:119` | other errors never use the compatibility fallback | manba |
| `test/qolip_archive_paddon_detail_ui_test.dart:105` | paddon information saves and reopens by archive entry ID | manba |
| `test/qolip_archive_paddon_detail_ui_test.dart:152` | archive pallet uses the standard shell, dock and back button | manba |
| `test/qolip_archive_paddon_cards_test.dart:66` | archive uses pallet cards and opens the saved pallet visit | manba |
| `test/qolip_archive_paddon_cards_test.dart:121` | history keeps visits of the same pallet separate | manba |

## qblock

[X521](../end-to-end/29.md#x521) · [X522](../end-to-end/29.md#x522) · [X523](../end-to-end/29.md#x523) · [X524](../end-to-end/29.md#x524) · [X525](../end-to-end/29.md#x525) · [X526](../end-to-end/29.md#x526) · [X527](../end-to-end/29.md#x527) · [X528](../end-to-end/29.md#x528)

`ERP +++--+ / V2 +++--+` · Rename, stock joylari, eski server cross block va batch. Alohida non-owner assignment bilan qo‘shimcha test kerak.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/qolip_blocks.rs:7` | qolip_block_rename_preserves_existing_locations | manba |
| `src/http/admin_route_tests/qolip_warehouse_ownership.rs:12` | qolip_warehouse_ownership_backfills_history_and_enforces_api_isolation | manba |
| `src/http/admin_route_tests/qolip_return_move.rs:4` | qolip_return_restores_stock_and_move_changes_cell | manba |
| `src/http/admin_route_tests/qolip_return_move.rs:125` | qolip_move_changes_only_the_location_across_existing_blocks | manba |
| `src/http/admin_route_tests/qolip_return_move.rs:216` | qolip_return_can_restore_to_selected_cell | manba |
| `src/http/admin_route_tests/qolip_return_move.rs:308` | qolip_batch_move_moves_all_selected_locations_to_one_cell_atomically | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/qolip_move_contract_test.dart:21` | old backend payload keeps moves inside the source block | manba |
| `test/qolip_move_contract_test.dart:40` | new backend enables cross-block targets | manba |
| `test/qolip_move_contract_test.dart:63` | stale backend response cannot be accepted as a cross-block move | manba |
| `test/qolip_bulk_move_flow_test.dart:56` | qolipchi moves multiple molds from a cell | manba |
| `test/qolip_home_location_revision_test.dart:18` | selected tab follows its block after reorder | manba |
| `test/qolip_home_location_revision_test.dart:70` | home reloads cached cells after product spec deletion | manba |

## qqr

[X529](../end-to-end/29.md#x529) · [X530](../end-to-end/29.md#x530) · [X531](../end-to-end/29.md#x531) · [X532](../end-to-end/29.md#x532) · [X533](../end-to-end/29.md#x533) · [X534](../end-to-end/29.md#x534)

`ERP ++++-+ / V2 +-+--+` · Forbidden block, legacy code, offline tayyorlash va uyani ajratish. M istisnosi hamda custom direct print holati alohida.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/qolip_cell_qr.rs:8` | qolip_cell_qr_print_reuses_same_payload_for_same_cell | manba |
| `src/http/admin_route_tests/qolip_cell_qr.rs:66` | qolip_cell_qr_offline_prepares_label_without_rps_driver | manba |
| `src/http/admin_route_tests/qolip_cell_qr.rs:99` | qolip_cell_qr_lookup_forbidden_block_does_not_create_qr_row | manba |
| `src/http/admin_route_tests/qolip_cell_qr.rs:120` | qolip_code_qr_print_scan_and_validate_preserve_slash_code | manba |
| `src/http/admin_route_tests/qolip_cell_qr.rs:240` | qolip_scan_distinguishes_cell_and_qolip_with_location | manba |
| `src/http/admin_route_tests/qolip_cell_qr.rs:363` | qolip_product_delete_is_blocked_by_open_checkout_and_removes_free_location | manba |
| `src/core/qolip/normalize_qr.rs:163` | preserves_opaque_qolip_codes | manba |
| `src/core/qolip/normalize_qr.rs:182` | extracts_complete_codes_from_absolute_qr_links | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/qolip_cell_qr_flow_test.dart:40` | qolip cell qr lookup resolves scanned cell address | manba |
| `test/qolip_cell_qr_flow_test.dart:58` | qolip code qr print sends qolip code as stable payload | manba |
| `test/qolip_cell_qr_flow_test.dart:91` | qolip product lookup resolves scanned qolip code | manba |
| `test/qolip_products_selection_test.dart:99` | qolipchi safely selects, prints and deletes qolip specs | manba |

## qchk

[X535](../end-to-end/29.md#x535) · [X536](../end-to-end/29.md#x536) · [X537](../end-to-end/29.md#x537) · [X538](../end-to-end/29.md#x538) · [X539](../end-to-end/29.md#x539) · [X540](../end-to-end/29.md#x540)

`ERP ++++-+ / V2 +-+--+` · Physical issue/return, print activity, rollback va daftar. Har bir block va code kesishmasi uchun mobil test aniqlanmadi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/qolip_checkout.rs:8` | qolip_checkout_decrements_location_and_rejects_overdraw | manba |
| `src/http/admin_route_tests/qolip_checkout.rs:114` | bosma_queue_start_requires_qolip_scan_even_without_product_spec | manba |
| `src/http/admin_route_tests/qolip_checkout.rs:185` | pechat_queue_start_requires_matching_qolip_code_scan | manba |
| `src/http/admin_route_tests/qolip_return_move.rs:4` | qolip_return_restores_stock_and_move_changes_cell | manba |
| `src/http/admin_route_tests/qolip_return_move.rs:216` | qolip_return_can_restore_to_selected_cell | manba |
| `src/db/tests/qolip_checkout.rs:80` | stopped_qolip_session_returns_only_its_workers_physical_checkouts_once | manba |
| `src/db/tests/qolip_checkout.rs:190` | frozen_qolip_return_failure_rolls_back_session_and_all_checkouts | manba |
| `src/db/tests/qolip_checkout/returns.rs:89` | physical_qolip_return_obeys_print_activity_and_effective_queue_head | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/qolip_bulk_issue_flow_test.dart:55` | qolipchi issues multiple selected qolips to one worker | manba |
| `test/qolip_checkout_ledger_test.dart:43` | all compatible product names find the same checkout | manba |
| `test/qolip_checkout_ledger_test.dart:92` | qarz daftari only lists and returns a physical checkout | manba |
| `test/qolip_checkout_ledger_test.dart:152` | long press selects debts and bulk return asks only for unknown cell | manba |

## people

[X545](../end-to-end/30.md#x545) · [X546](../end-to-end/30.md#x546) · [X547](../end-to-end/30.md#x547) · [X548](../end-to-end/30.md#x548) · [X549](../end-to-end/30.md#x549) · [X550](../end-to-end/30.md#x550) · [X551](../end-to-end/30.md#x551) · [X552](../end-to-end/30.md#x552)

`ERP ++++++ / V2 +-++-+` · Standart M, assignment custom va guruh tahriri alohida. Guruhni tahrirlash custom paketni saqlaydimi degan integratsiya aniqlanmadi. 404 bo‘lganda material guruhi assignment orqali saqlanadi, custom rolning oldingi va keyingi holati tasdiqlanmagan. Material guruhlari, ombor va apparat saqlanishi tekshiriladi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/auth_roles.rs:222` | admin_creates_material_taminotchi_with_seventy_prefix_code | manba |
| `src/http/admin_route_tests/users_settings.rs:136` | admin_user_list_returns_merged_paged_users_with_role_labels | manba |
| `src/http/admin_route_tests/users_settings.rs:591` | admin_user_list_filters_material_taminotchi_from_material_directory | manba |
| `src/http/admin_route_tests/users_settings.rs:647` | admin_material_taminotchi_detail_returns_material_profile | manba |
| `src/http/admin_route_tests/users_settings.rs:669` | admin_material_taminotchi_phone_and_code_management_use_material_routes | manba |
| `src/http/admin_route_tests/auth_roles.rs:199` | admin_rejects_material_system_role_on_customer_directory_ref | manba |
| `src/http/admin_route_tests/auth_roles.rs:382` | admin_role_assignment_limits_runtime_capabilities | manba |
| `src/http/admin_route_tests/auth_roles.rs:465` | login_returns_effective_capabilities_for_assigned_custom_role | manba |
| `src/http/admin_route_tests/brigader_permissions.rs:215` | brigader_user_creation_assigns_staff_system_roles_and_safe_custom_roles | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/mobile_api_auth_profile_test.dart:114` | admin material groups fall back when dedicated endpoint is missing | manba |
| `test/admin_customer_detail_screen_test_cases_resplit_part_02.dart:5` | admin edits material item groups and warehouse scope | manba |
| `test/user_creation_roles_test.dart:26` | a brigader can assign only custom roles covered by existing capabilities | manba |
| `test/user_creation_roles_test.dart:44` | material roles stay first and server roles replace built-in options | manba |
| `test/user_creation_roles_test.dart:117` | only custom preparation and raw material cutting roles need a second assignment | manba |

## lookups

[X541](../end-to-end/30.md#x541) · [X542](../end-to-end/30.md#x542) · [X543](../end-to-end/30.md#x543) · [X544](../end-to-end/30.md#x544) · [X602](../end-to-end/16.md#x602) · [X604](../end-to-end/31.md#x604)

`ERP ++-+-+ / V2 +--+-+` · Katalog sahifalari va rolling mock. Bir grant yetishmasa Future.wait rad etilishini ko‘rsatadigan yagona fixture kerak.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/users_settings.rs:136` | admin_user_list_returns_merged_paged_users_with_role_labels | manba |
| `src/http/admin_route_tests/users_settings.rs:591` | admin_user_list_filters_material_taminotchi_from_material_directory | manba |
| `src/http/admin_route_tests/suppliers_customers.rs:29` | admin_suppliers_page_filters_removed_and_counts_blocked_like_go | manba |
| `src/http/admin_route_tests/suppliers_customers.rs:165` | admin_customers_and_items_read_like_go | manba |
| `src/http/admin_route_tests/suppliers_customers.rs:243` | admin_customer_list_passes_query_to_read_port | manba |
| `src/http/admin_route_tests/auth_roles.rs:60` | admin_capabilities_returns_role_builder_catalog | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_roles_screen_test_helpers_part_01.dart:25` | admin role screen loads roles and saves a custom role | manba |
| `test/admin_roles_screen_test_helpers_part_01.dart:106` | admin role assignments save selected user role | manba |
| `test/admin_roles_screen_test_helpers_part_01.dart:159` | admin role screen edits an existing custom role | manba |
| `test/admin_roles_screen_test_helpers_part_01.dart:216` | admin role assignments save selected system user role | manba |

## combo

[X553](../end-to-end/31.md#x553) · [X554](../end-to-end/31.md#x554)

`ERP ++++-+ / V2 ++++-+` · Order va katalog identity, unauthorized va unassigned tooling, workerga yopiq. O‘zi create huquqisiz combo saqlashni solishtirish kerak.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/combos.rs:5` | combo_routes_reject_unauthorized_and_unassigned_tooling_readers | manba |
| `src/http/admin_route_tests/combos.rs:30` | combo_order_rejects_forged_primary_identity_before_hydration_without_writes | manba |
| `src/http/admin_route_tests/combos.rs:86` | combo_cannot_be_installed_through_map_only_update | manba |
| `src/http/handlers/admin/combos.rs:222` | combo_map_only_updates_preserve_typed_identity_and_physical_layout | manba |
| `src/http/handlers/admin/combos.rs:244` | combo_tooling_details_expose_layout_without_private_order_fields | manba |
| `src/db/postgres_combo/tests.rs:38` | combo_catalog_persists_revisions_and_runtime_guards | #[ignore] |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/calculate_product_picker_combo_test.dart:39` | combo is selectable as a catalog parent but not a child, customer=$customerRef | manba |
| `test/production_combo_test.dart:59` | material-only detail does not request private combo catalog metadata | manba |
| `test/production_combo_test.dart:87` | TestMode combo lookup keeps an immutable quantity-free snapshot scoped to its account | manba |
| `test/admin_orders_list_widget_test.dart:885` | combo order details expand below the date card:  | manba |
| `test/worker_compact_queue_widget_test.dart:585` | worker does not see the combo details card | manba |

## icat

[X555](../end-to-end/31.md#x555) · [X556](../end-to-end/31.md#x556) · [X557](../end-to-end/31.md#x557) · [X558](../end-to-end/31.md#x558) · [X559](../end-to-end/31.md#x559) · [X560](../end-to-end/31.md#x560) · [X561](../end-to-end/31.md#x561) · [X562](../end-to-end/31.md#x562) · [X563](../end-to-end/31.md#x563) · [X564](../end-to-end/31.md#x564) · [X565](../end-to-end/31.md#x565) · [X566](../end-to-end/31.md#x566) · [X567](../end-to-end/31.md#x567) · [X568](../end-to-end/31.md#x568) · [X586](../end-to-end/12.md#x586) · [X607](../end-to-end/31.md#x607) · [X608](../end-to-end/31.md#x608) · [X609](../end-to-end/30.md#x609) · [X610](../end-to-end/31.md#x610)

`ERP ++++-+ / V2 +++--+` · Cover, finished goods, group parent, selection, bulk. M va faqat catalog.item.read uchun dialog va endpoint parity to‘liq emas. Cover upload permission va payload testi mavjud.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/suppliers_customers.rs:4` | item_cover_upload_checks_permissions_and_payload | manba |
| `src/http/admin_route_tests/suppliers_customers.rs:165` | admin_customers_and_items_read_like_go | manba |
| `src/http/admin_route_tests/suppliers_customers.rs:209` | admin_finished_product_search_includes_combos_before_pagination_when_requested | manba |
| `src/http/admin_route_tests/item_groups.rs:4` | admin_item_group_tree_returns_parent_shape | manba |
| `src/http/admin_route_tests/item_groups.rs:23` | admin_item_group_create_returns_item_group_shape | manba |
| `src/http/admin_route_tests/item_groups.rs:60` | admin_item_group_parent_move_returns_item_group_shape | manba |
| `src/http/admin_route_tests/brigader_permissions.rs:55` | brigader_reuses_admin_pages_order_creation_and_additional_settings | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_item_detail_screen_test.dart:35` | shows full item details and edits name and code | manba |
| `test/admin_item_detail_screen_test.dart:137` | changes item group and refreshes finished goods state | manba |
| `test/admin_item_create_screen_test_cases_resplit_part_01.dart:5` | duplicate item create shows temporary top notice | manba |
| `test/admin_item_create_screen_test_cases_resplit_part_01.dart:63` | same item name with a different code is allowed | manba |
| `test/admin_item_create_screen_test_selection_part.dart:54` | item selection mode toggles rows after the first selection | manba |
| `test/admin_item_create_screen_test_selection_part.dart:144` | item selection moves hidden items and restores plus after success | manba |
| `test/admin_item_group_bulk_move_loaded_test.dart:38` | admin item group bulk move screen builds with loaded items | manba |
| `test/admin_item_group_customer_policy_test.dart:6` | finished-goods customer rule follows exact parent path | manba |
| `test/admin_item_group_customer_policy_test.dart:42` | customer rule terminates safely on cyclic group data | manba |

## cfg

[X569](../end-to-end/32.md#x569) · [X570](../end-to-end/32.md#x570) · [X571](../end-to-end/32.md#x571)

`ERP ---+-+ / V2 +----+` · Yaqin rol va route testlari. Faqat settings.read bo‘lganda Save ni turli tomonda tekshiruvchi test topilmadi. Settings read va write JSON testi ham bor.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/auth_roles.rs:60` | admin_capabilities_returns_role_builder_catalog | manba |
| `src/http/admin_route_tests/brigader_permissions.rs:147` | brigader_cannot_escalate_its_fixed_role_or_enter_unlisted_admin_pages | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/mobile_json_endpoints_test.dart:111` | read and write settings retain typed responses and do not swallow bad JSON | manba |
| `test/admin_roles_screen_test_helpers_part_01.dart:25` | admin role screen loads roles and saves a custom role | manba |
| `test/app_route_capability_test.dart:79` | admin role route only opens with role capability | manba |

## reset

[X572](../end-to-end/32.md#x572)

`ERP +--+-+ / V2 ++-+-+` · Faqat test kodi o‘qildi. Haqiqiy backup, reset, restore yoki DB operatsiyasi bajarilmadi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `tests/order_reset_e2e.rs:41` | order_reset_restores_a_real_database_to_the_pre_order_snapshot | manba |
| `src/http/admin_route_tests/brigader_permissions.rs:147` | brigader_cannot_escalate_its_fixed_role_or_enter_unlisted_admin_pages | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/admin_emergency_reset_screen_test.dart:21` | emergency reset route is admin-only | manba |
| `test/admin_emergency_reset_screen_test.dart:46` | shows reset scopes without an enabled backend action | manba |

## sign

[X573](../end-to-end/33.md#x573) · [X574](../end-to-end/33.md#x574)

`ERP ++++++ / V2 ++++++` · Principal, login, custom grants, session parse va route tekshiruvlari alohida. Real hisob va token ishlatilmadi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/auth_roles.rs:4` | login_throttle_returns_429_without_issuing_a_session | manba |
| `src/http/admin_route_tests/auth_roles.rs:382` | admin_role_assignment_limits_runtime_capabilities | manba |
| `src/http/admin_route_tests/auth_roles.rs:465` | login_returns_effective_capabilities_for_assigned_custom_role | manba |
| `src/http/profile_route_tests.rs:217` | profile_get_returns_material_scope_and_capabilities | manba |
| `src/http/admin_route_tests/qolipchi_workers.rs:4` | qolipchi_is_a_system_user_with_qolipchi_login | manba |
| `src/http/admin_route_tests/qolipchi_workers.rs:52` | worker_cannot_login_as_qolipchi_even_with_qolipchi_assignment | manba |
| `src/http/admin_route_tests/boyoqchi_returned_paint.rs:4` | boyoqchi_is_independent_system_role_with_80_login_code | manba |
| `src/http/admin_route_tests/brigader_permissions.rs:4` | brigader_personal_system_user_has_a_93_code_and_logs_in_to_its_own_role | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/route_access_test.dart:17` | signed-out callers can enter public routes but cannot reuse a stale profile | manba |
| `test/route_access_test.dart:32` | sales workspace grants cannot bypass the allowed route list | manba |
| `test/route_access_test.dart:53` | brigader and cutting workspaces retain their independent role checks | manba |
| `test/app_session_capability_test.dart:19` | session profile stores capabilities from login response | manba |
| `test/app_session_capability_test.dart:45` | admin role assignment stores material item group scope | manba |
| `test/app_session_capability_test.dart:58` | home route prefers capabilities over base role | manba |
| `test/app_session_capability_test.dart:77` | workspace access wins over shared gscale capabilities | manba |
| `test/app_session_capability_test.dart:94` | admin catalog capabilities win over shared gscale capabilities | manba |
| `test/app_session_capability_test.dart:122` | gscale only capabilities still open gscale mode | manba |
| `test/app_session_capability_test.dart:141` | rezka capability opens rezka split screen | manba |
| `test/app_session_capability_test.dart:268` | empty capability profile has no client-side role fallback | manba |

## instr

[X575](../end-to-end/04.md#x575)

`ERP +--+-- / V2 +-++--` · Katalog uchun endpoint sinovlari va biriktirilgan apparat bo‘yicha yo‘riqnoma. Worker manage-only va katalogning rad qilinishi bilan birgalikda tekshirilmagan.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/warehouses_groups.rs:194` | admin_apparatus_options_and_metadata_validation_are_enforced | manba |
| `src/http/admin_route_tests/warehouses_groups.rs:266` | admin_can_create_list_and_rename_canonical_apparatus | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/aparatchi_work_instructions_screen_test.dart:20` | shows instructions only for the worker assigned apparatus | manba |

## picker

[X605](../end-to-end/31.md#x605) · [X606](../end-to-end/31.md#x606)

`ERP +--+-+ / V2 +-+---` · Sales mijoz va tayyor mahsulotlari hamda combo picker. Bitta create kodi bilan CustomerDirectoryRead yo‘qligi qamralmagan.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/sales_permissions.rs:116` | sales_creates_only_customers_and_finished_products | manba |
| `src/http/admin_route_tests/sales_permissions.rs:268` | sales_order_creation_catalog_requests_pass_authorization | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/calculate_product_picker_combo_test.dart:39` | combo is selectable as a catalog parent but not a child, customer=$customerRef | manba |

## paintlabels

[X577](../end-to-end/22.md#x577)

`ERP ---+-+ / V2 ++-+-+` · Login, returned-paint va route nazorati. Boyoqchi + admin/apparatus javobiga bevosita test aniqlanmadi.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/http/admin_route_tests/boyoqchi_returned_paint.rs:4` | boyoqchi_is_independent_system_role_with_80_login_code | manba |
| `src/http/admin_route_tests/warehouses_groups.rs:194` | admin_apparatus_options_and_metadata_validation_are_enforced | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/app_route_capability_test.dart:275` | boyoqchi home is isolated behind boyoqchi access | manba |
| `test/app_session_capability_test.dart:200` | boyoqchi role has its own home route and capabilities | manba |

## consume

[X427](../end-to-end/21.md#x427) · [X619](../end-to-end/21.md#x619)

`ERP ++++-+ / V2 +-+--+` · FIFO, takroran yozish va eskirgan expected_order_kg Rust fixtureda. V2 testi ekranni bevosita quradi. Faol menyudan birinchi kirish ochiq masala.

| ERP manbasi | Test | Holat |
| --- | --- | --- |
| `src/db/tests/preparation.rs:289` | preparation_postgres_partial_fifo_atomic_retry_concurrency_and_scope | manba |
| `src/db/tests/preparation.rs:1100` | preparation_order_scope_ignores_stale_and_unrelated_templates | manba |

| V2 manbasi | Test | Holat |
| --- | --- | --- |
| `test/preparation_order_consumption_test.dart:28` | order consumption reviews only spendable Seriyo and retries the same command | manba |
| `test/preparation_test.dart:184` | receipt history long press exposes cancellation action | manba |
