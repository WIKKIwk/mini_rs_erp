# Tayyorlov kesimi · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-cut) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/cut.md) · [Kirish va SQL](../trace/cut.md) · [Sinovlar](../coverage/cut.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-CUT-001

[BR-CUT-001](../rules/cut.md#br-cut-001) Bichim topshirish · ERP asosiy · [Test](../coverage/cut.md#br-cut-001)

- **Ijrochi va qaytarish** Topshiruvchi master va jamoa alohida kalit qismlari. Ishchi reja yaratmaydi. Bekor qilish faqat tegishli pending holatda [BR-CUT-007](../rules/cut.md#br-cut-007).
- **Takror va parallel amal** Jamoa navbati qulflanadi. Teng payload da joriy job qaytadi. Eski formulasiz reja uchun tanlangan variant olib tashlangach qolgan so‘rov eski nusxaga teng bo‘lishi talab qilinadi.
- **V2 konteksti** [`AppRoutes.preparationWorkMap`](../navigation.md#route-preparationworkmap)
- **So‘rov va qabul** [API-263](../http/part-11.md#api-263) `POST /v1/mobile/preparation/cutting/submit`
- **ERP tekshiruvi** [`validate`:108](../../../src/core/preparation_parts/cutting_work.rs#L108) · [`resolve`:145](../../../src/core/preparation_parts/cutting_work.rs#L145)
- **Tranzaksiya belgilari** [`FOR SHARE`:444](../../../src/db/postgres_preparation/workers.rs#L444) · [`COMMIT`:468](../../../src/db/postgres_preparation/cutting_work.rs#L468) · [`Jamoa navbatiga advisory lock`:1142](../../../src/db/postgres_preparation/cutting_work.rs#L1142) · [`Retsept egasiga advisory lock`:12](../../../src/db/postgres_preparation/formula_shares.rs#L12)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_apparatus_settings`](../db/part-06.md#db-068) | [`SELECT`:444](../../../src/db/postgres_preparation/workers.rs#L444) |
| [`mini_preparation_cutting_jobs`](../db/part-06.md#db-070) | [`SELECT`:457](../../../src/db/postgres_preparation/cutting_work.rs#L457) · [`UPDATE`:490](../../../src/db/postgres_preparation/cutting_work.rs#L490) · [`INSERT`:501](../../../src/db/postgres_preparation/cutting_work.rs#L501) |
| [`mini_preparation_material_responsibilities`](../db/part-06.md#db-076) | [`SELECT`:223](../../../src/db/postgres_preparation/cutting_work.rs#L223) |

**Boshqa murojaatlar** [BR-ACCESS-005](../rules/access.md#br-access-005) · [BR-HISTORY-005](../rules/history.md#br-history-005) · [BR-PREP-003](../rules/prep.md#br-prep-003)

## BR-CUT-002

[BR-CUT-002](../rules/cut.md#br-cut-002) Bichim va Seriyoni tahrirlash · ERP asosiy · [Test](../coverage/cut.md#br-cut-002)

- **Ijrochi va qaytarish** Jamoa masteri ishchi boshlashidan oldin rejani o‘zgartiradi. Oldingi va keyingi reja saqlanadi. Tahrirni qaytarish yana joriy revision talab qiladigan tahrir.
- **Takror va parallel amal** PUT takrorini job, request_id, master_ref va so‘rov bilan solishtirish joriy pending va revisiondan oldin. Mos bo‘lsa hozirgi job qaytadi. Bu tartib Seriyo yoki legacy ombor PATCH ga avtomatik o‘tmaydi.
- **V2 konteksti** [`AppRoutes.preparationWorkMap`](../navigation.md#route-preparationworkmap)
- **So‘rov va qabul** [API-266](../http/part-12.md#api-266) `GET /v1/mobile/preparation/cutting/work-map/{id}/edit` · [API-268](../http/part-12.md#api-268) `PUT /v1/mobile/preparation/cutting/work-map/{id}/edit` · [API-269](../http/part-12.md#api-269) `POST /v1/mobile/preparation/cutting/work-map/{id}/seriyo` · [API-267](../http/part-12.md#api-267) `PATCH /v1/mobile/preparation/cutting/work-map/{id}/edit`
- **Tranzaksiya belgilari** [`COMMIT`:549](../../../src/db/postgres_preparation/cutting_work.rs#L549) · [`BEGIN`:594](../../../src/db/postgres_preparation/cutting_work.rs#L594) · [`Jamoa navbatiga advisory lock`:1142](../../../src/db/postgres_preparation/cutting_work.rs#L1142) · [`Retsept egasiga advisory lock`:12](../../../src/db/postgres_preparation/formula_shares.rs#L12)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_cutting_jobs`](../db/part-06.md#db-070) | [`UPDATE`:421](../../../src/db/postgres_preparation/cutting_work.rs#L421) |
| [`mini_preparation_cutting_plan_edits`](../db/part-06.md#db-071) | [`INSERT`:424](../../../src/db/postgres_preparation/cutting_work.rs#L424) · [`SELECT`:538](../../../src/db/postgres_preparation/cutting_work.rs#L538) |

## BR-CUT-003

[BR-CUT-003](../rules/cut.md#br-cut-003) Bichim navbatini siljitish · ERP asosiy · [Test](../coverage/cut.md#br-cut-003)

- **Ijrochi va qaytarish** Master o‘z jamoasi tartibini almashtiradi. Ishchi egasi va boshlangan vaqt o‘zgarmaydi. Teskari surish uchun navbatning joriy versiyasi kerak.
- **Takror va parallel amal** Qulf olingach ro‘yxat qayta o‘qiladi. Tartib yoki to‘siq o‘zgargan bo‘lsa eski sequence_version rad etiladi. Joyini o‘zgartirmagan so‘rov muvaffaqiyatli tugashi mumkin.
- **V2 konteksti** [`AppRoutes.preparationWorkMap`](../navigation.md#route-preparationworkmap)
- **So‘rov va qabul** [API-264](../http/part-11.md#api-264) `GET /v1/mobile/preparation/cutting/work-map` · [API-271](../http/part-12.md#api-271) `POST /v1/mobile/preparation/cutting/work-map/sequence`
- **Tranzaksiya belgilari** [`BEGIN`:682](../../../src/db/postgres_preparation/cutting_work.rs#L682) · [`COMMIT`:712](../../../src/db/postgres_preparation/cutting_work.rs#L712) · [`Jamoa navbatiga advisory lock`:1142](../../../src/db/postgres_preparation/cutting_work.rs#L1142)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_cutting_jobs`](../db/part-06.md#db-070) | [`UPDATE`:719](../../../src/db/postgres_preparation/cutting_work.rs#L719) |

**Boshqa murojaatlar** [BR-PREP-006](../rules/prep.md#br-prep-006)

## BR-CUT-004

[BR-CUT-004](../rules/cut.md#br-cut-004) Bichim Start va Resume · ERP + V2 · [Test](../coverage/cut.md#br-cut-004)

- **Ijrochi va qaytarish** Birinchi Start ishni bitta worker_id ga bog‘laydi. Ayni jamoa, boshqa jamoa yoki master uni Resume bilan egallay olmaydi. Pause va Detach egani tozalamaydi.
- **Takror va parallel amal** Team navbati qulflanadi. Begona ega tekshiruvi replaydan ham oldin. Mos worker, job, request_id va command bo‘lsa joriy job qaytadi. recorded_rolls server qo‘shimchasi, mijozning asl rolls qiymatlari solishtiriladi.
- **V2 konteksti** [`AppRoutes.preparationWorkerQueue`](../navigation.md#route-preparationworkerqueue)
- **So‘rov va qabul** [API-260](../http/part-11.md#api-260) `GET /v1/mobile/preparation/cutting/queue` · [API-261](../http/part-11.md#api-261) `POST /v1/mobile/preparation/cutting/queue/{id}/action`
- **ERP tekshiruvi** [`next`:420](../../../src/core/preparation_parts/cutting_work.rs#L420)
- **Tranzaksiya belgilari** [`BEGIN`:994](../../../src/db/postgres_preparation/cutting_work.rs#L994) · [`COMMIT`:1016](../../../src/db/postgres_preparation/cutting_work.rs#L1016) · [`Jamoa navbatiga advisory lock`:1142](../../../src/db/postgres_preparation/cutting_work.rs#L1142)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_cutting_events`](../db/part-06.md#db-069) | [`SELECT`:1011](../../../src/db/postgres_preparation/cutting_work.rs#L1011) · [`INSERT`:1087](../../../src/db/postgres_preparation/cutting_work.rs#L1087) |
| [`mini_preparation_cutting_jobs`](../db/part-06.md#db-070) | [`UPDATE`:1073](../../../src/db/postgres_preparation/cutting_work.rs#L1073) |

**Boshqa murojaatlar** [BR-ACCESS-008](../rules/access.md#br-access-008) · [BR-CUT-003](../rules/cut.md#br-cut-003)

## BR-CUT-005

[BR-CUT-005](../rules/cut.md#br-cut-005) Bichim Pause va astatka · ERP + V2 · [Test](../coverage/cut.md#br-cut-005)

- **Ijrochi va qaytarish** Faqat job egasi pauza yoki qoldiqni yozadi. Remainder yangi ijrochi tayinlamaydi. Resume uchun [BR-CUT-004](../rules/cut.md#br-cut-004), uskunani bo‘shatish uchun [BR-CUT-006](../rules/cut.md#br-cut-006) shartlari bor.
- **Takror va parallel amal** Xuddi shu buyruq uchun eski event o‘qiladi. Boshqa worker, mazmun yoki yangi buyruq bilan eski revision o‘tmaydi. Remainder ish holatini saqlasa ham revision yangilanadi.
- **V2 konteksti** [`AppRoutes.preparationWorkerQueue`](../navigation.md#route-preparationworkerqueue)
- **So‘rov va qabul** [API-261](../http/part-11.md#api-261) `POST /v1/mobile/preparation/cutting/queue/{id}/action`
- **ERP tekshiruvi** [`next`:420](../../../src/core/preparation_parts/cutting_work.rs#L420) · [`validate`:471](../../../src/core/preparation_parts/cutting_work.rs#L471)
- **Tranzaksiya belgilari** [`BEGIN`:994](../../../src/db/postgres_preparation/cutting_work.rs#L994) · [`COMMIT`:1016](../../../src/db/postgres_preparation/cutting_work.rs#L1016) · [`Jamoa navbatiga advisory lock`:1142](../../../src/db/postgres_preparation/cutting_work.rs#L1142)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_cutting_events`](../db/part-06.md#db-069) | [`SELECT`:1011](../../../src/db/postgres_preparation/cutting_work.rs#L1011) · [`INSERT`:1087](../../../src/db/postgres_preparation/cutting_work.rs#L1087) |
| [`mini_preparation_cutting_jobs`](../db/part-06.md#db-070) | [`UPDATE`:1073](../../../src/db/postgres_preparation/cutting_work.rs#L1073) |

## BR-CUT-006

[BR-CUT-006](../rules/cut.md#br-cut-006) Rulonni ajratish va bichimni tugatish · ERP + V2 · [Test](../coverage/cut.md#br-cut-006)

- **Ijrochi va qaytarish** Ajratish worker_id ni saqlaydi. Nazorat kutilganda boshqa xodim yoki master ishchining o‘rniga detach qila olmaydi. Yechilgan yangi rulonni qayta o‘rnatish bilan job Resume turli tushunchalar.
- **Takror va parallel amal** Bir xil buyruqdan keyin yangi kirim yozilmaydi. Yangi ID bilan ajratilgan holatda yana rolls yuborish rad. Control so‘rovi avval kelsa detach uning turiga ko‘ra frozen yoki early_closed bilan tugaydi.
- **V2 konteksti** [`AppRoutes.preparationWorkerQueue`](../navigation.md#route-preparationworkerqueue)
- **So‘rov va qabul** [API-261](../http/part-11.md#api-261) `POST /v1/mobile/preparation/cutting/queue/{id}/action`
- **ERP tekshiruvi** [`validate`:487](../../../src/core/preparation_parts/cutting_work.rs#L487)
- **Tranzaksiya belgilari** [`BEGIN`:994](../../../src/db/postgres_preparation/cutting_work.rs#L994) · [`COMMIT`:1016](../../../src/db/postgres_preparation/cutting_work.rs#L1016) · [`Jamoa navbatiga advisory lock`:1142](../../../src/db/postgres_preparation/cutting_work.rs#L1142)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_cutting_events`](../db/part-06.md#db-069) | [`SELECT`:1011](../../../src/db/postgres_preparation/cutting_work.rs#L1011) · [`INSERT`:1087](../../../src/db/postgres_preparation/cutting_work.rs#L1087) |
| [`mini_preparation_cutting_jobs`](../db/part-06.md#db-070) | [`UPDATE`:1073](../../../src/db/postgres_preparation/cutting_work.rs#L1073) |

**Boshqa murojaatlar** [BR-CUT-005](../rules/cut.md#br-cut-005)

## BR-CUT-007

[BR-CUT-007](../rules/cut.md#br-cut-007) Bichimni muzlatish, erta yopish yoki bekor qilish · ERP asosiy · [Test](../coverage/cut.md#br-cut-007)

- **Ijrochi va qaytarish** Master boshqaruvni o‘zgartiradi, band rulonni ish egasi yechadi. Freeze so‘rovini qaytarish va allaqachon muzlagan ishni ochish boshqa-boshqa amallar. Bekor qilish pending bilan cheklangan.
- **Takror va parallel amal** Team qulfi olingach joriy revision solishtiriladi. Birinchi o‘zgarishdan keyin eski revisionli ikkinchi qaror rad. Ishchi detach yuborgan vaqtga qarab CancelFreeze o‘rniga Unfreeze talab qilinishi mumkin.
- **V2 konteksti** [`AppRoutes.preparationWorkMap`](../navigation.md#route-preparationworkmap)
- **So‘rov va qabul** [API-265](../http/part-12.md#api-265) `POST /v1/mobile/preparation/cutting/work-map/{id}/control`
- **Tranzaksiya belgilari** [`BEGIN`:786](../../../src/db/postgres_preparation/cutting_work.rs#L786) · [`COMMIT`:837](../../../src/db/postgres_preparation/cutting_work.rs#L837) · [`Jamoa navbatiga advisory lock`:1142](../../../src/db/postgres_preparation/cutting_work.rs#L1142)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_cutting_events`](../db/part-06.md#db-069) | [`INSERT`:830](../../../src/db/postgres_preparation/cutting_work.rs#L830) · [`SELECT`:1011](../../../src/db/postgres_preparation/cutting_work.rs#L1011) |
| [`mini_preparation_cutting_jobs`](../db/part-06.md#db-070) | [`UPDATE`:824](../../../src/db/postgres_preparation/cutting_work.rs#L824) |

## BR-CUT-008

[BR-CUT-008](../rules/cut.md#br-cut-008) Bichim natijasini kirim qilish · ERP asosiy · [Test](../coverage/cut.md#br-cut-008)

- **Ijrochi va qaytarish** Job egasi ishlab chiqaruvchi, master kirimdagi actor. Ombor joriy masterga bog‘liq. Olingan EPC ni almashtirish yoki kirimni o‘chirish shu buyruqqa kirmaydi.
- **Takror va parallel amal** Qayta yuborilgan bir xil buyruqdan oldingi label barkodi qaytishi mumkin. receipt_scope qayta yaratilmaydi. Harakat saqlanishi ishchi, reja, ombor va rulon tekshiruvidan keyin bitta tx da.
- **V2 konteksti** [`AppRoutes.preparationWorkerQueue`](../navigation.md#route-preparationworkerqueue)
- **So‘rov va qabul** [API-261](../http/part-11.md#api-261) `POST /v1/mobile/preparation/cutting/queue/{id}/action`
- **ERP tekshiruvi** [`validate`:514](../../../src/core/preparation_parts/cutting_work.rs#L514) · [`MIN_BATCH_QTY_KG`:20](../../../crates/mini_rs_gscale_domain/src/service.rs#L20)
- **Tranzaksiya belgilari** [`FOR SHARE`:313](../../../src/db/postgres_preparation/cutting_work.rs#L313) · [`BEGIN`:994](../../../src/db/postgres_preparation/cutting_work.rs#L994) · [`COMMIT`:1016](../../../src/db/postgres_preparation/cutting_work.rs#L1016) · [`ON CONFLICT`:105](../../../src/db/postgres_gscale_receipt.rs#L105) · [`Jamoa navbatiga advisory lock`:1142](../../../src/db/postgres_preparation/cutting_work.rs#L1142)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_gscale_receipts`](../db/part-03.md#db-028) | [`SELECT`:202](../../../src/db/postgres_gscale_receipt.rs#L202) · [`INSERT`:160](../../../src/db/postgres_gscale_receipt.rs#L160) |
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:308](../../../src/db/postgres_preparation/cutting_work.rs#L308) |
| [`mini_preparation_cutting_events`](../db/part-06.md#db-069) | [`SELECT`:1011](../../../src/db/postgres_preparation/cutting_work.rs#L1011) · [`INSERT`:1087](../../../src/db/postgres_preparation/cutting_work.rs#L1087) |
| [`mini_preparation_cutting_jobs`](../db/part-06.md#db-070) | [`UPDATE`:1073](../../../src/db/postgres_preparation/cutting_work.rs#L1073) · [`SELECT`:203](../../../src/db/postgres_gscale_receipt.rs#L203) |
| [`mini_preparation_team_memberships`](../db/part-07.md#db-086) | [`SELECT`:204](../../../src/db/postgres_gscale_receipt.rs#L204) |
| [`mini_preparation_worker_credentials`](../db/part-07.md#db-089) | [`SELECT`:207](../../../src/db/postgres_gscale_receipt.rs#L207) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`INSERT`:95](../../../src/db/postgres_gscale_receipt.rs#L95) |
| [`mini_workers`](../db/part-14.md#db-174) | [`SELECT`:206](../../../src/db/postgres_gscale_receipt.rs#L206) |

**Boshqa murojaatlar** [BR-CUT-002](../rules/cut.md#br-cut-002) · [BR-CUT-006](../rules/cut.md#br-cut-006) · [BR-FORMULA-008](../rules/formula.md#br-formula-008)

## BR-CUT-009

[BR-CUT-009](../rules/cut.md#br-cut-009) Bichim yorlig‘ini chop etish · ERP asosiy · [Test](../coverage/cut.md#br-cut-009)

- **Ijrochi va qaytarish** Rulonni ilgari chop etganlik yoki bir xil jamoada turishning o‘zi boshqa ishchiga qayta yorliq olish vakolatini bermaydi. Chop qilingan qog‘ozni tizim orqaga qaytarmaydi.
- **Takror va parallel amal** Tarmoq javobi yoki Bluetooth xatosidan keyin ayni barkod bo‘yicha payloadni olish mumkin. Bu jismoniy nusxa avval chiqmaganiga dalil emas. Bir nechta printer o‘rtasidagi takroriy chop sinalmagan.
- **V2 konteksti** [`AppRoutes.preparationWorkerQueue`](../navigation.md#route-preparationworkerqueue)
- **So‘rov va qabul** [API-261](../http/part-11.md#api-261) `POST /v1/mobile/preparation/cutting/queue/{id}/action` · [API-262](../http/part-11.md#api-262) `POST /v1/mobile/preparation/cutting/queue/{id}/label`
- **ERP tekshiruvi** [`validate`:477](../../../src/core/preparation_parts/cutting_work.rs#L477)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_gscale_receipts`](../db/part-03.md#db-028) | [`SELECT`:202](../../../src/db/postgres_gscale_receipt.rs#L202) |
| [`mini_preparation_cutting_jobs`](../db/part-06.md#db-070) | [`SELECT`:203](../../../src/db/postgres_gscale_receipt.rs#L203) |
| [`mini_preparation_team_memberships`](../db/part-07.md#db-086) | [`SELECT`:204](../../../src/db/postgres_gscale_receipt.rs#L204) |
| [`mini_preparation_worker_credentials`](../db/part-07.md#db-089) | [`SELECT`:207](../../../src/db/postgres_gscale_receipt.rs#L207) |
| [`mini_workers`](../db/part-14.md#db-174) | [`SELECT`:206](../../../src/db/postgres_gscale_receipt.rs#L206) |

## BR-CUT-010

[BR-CUT-010](../rules/cut.md#br-cut-010) Eski rulon uchun Rezka sxemasi · ERP alohida · [Test](../coverage/cut.md#br-cut-010)

- **Ijrochi va qaytarish** Yangi masterga ombor tayinlansa ham eski master topshirgan reja va receipt orqali egalik sharti saqlanadi. Sxemani tasdiqlash uni o‘chirish yo‘lini bermaydi.
- **Takror va parallel amal** Preview va tasdiq orasida boshqa oqim stockni yangilasa eski revision yaramaydi. Yozishda stock qulfi va sozlama o‘qish qulfi olinadi. Birinchi tasdiqdan keyin sxemasiz bo‘lish sharti buziladi.
- **V2 konteksti** [`AppRoutes.preparationApparatusWorkers`](../navigation.md#route-preparationapparatusworkers)
- **So‘rov va qabul** [API-319](../http/part-14.md#api-319) `GET /v1/mobile/preparation/rezka-machines` · [API-317](../http/part-14.md#api-317) `GET /v1/mobile/preparation/rezka-layout` · [API-318](../http/part-14.md#api-318) `PUT /v1/mobile/preparation/rezka-layout`
- **V2 yo‘li tasdiqlanmagan** [API-319](../http/part-14.md#api-319) · [API-317](../http/part-14.md#api-317) · [API-318](../http/part-14.md#api-318)
- **ERP tekshiruvi** [`build_guided_roll`:297](../../../src/core/preparation_parts/cutting_work.rs#L297)
- **Tranzaksiya belgilari** [`BEGIN`:16](../../../src/db/postgres_preparation/guided_rezka.rs#L16) · [`FOR UPDATE`:18](../../../src/db/postgres_preparation/guided_rezka.rs#L18) · [`FOR SHARE`:65](../../../src/db/postgres_preparation/guided_rezka.rs#L65) · [`COMMIT`:83](../../../src/db/postgres_preparation/guided_rezka.rs#L83)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_gscale_receipts`](../db/part-03.md#db-028) | [`SELECT`:25](../../../src/db/postgres_preparation/guided_rezka.rs#L25) |
| [`mini_preparation_apparatus_settings`](../db/part-06.md#db-068) | [`SELECT`:65](../../../src/db/postgres_preparation/guided_rezka.rs#L65) |
| [`mini_preparation_cutting_jobs`](../db/part-06.md#db-070) | [`SELECT`:26](../../../src/db/postgres_preparation/guided_rezka.rs#L26) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:32](../../../src/db/postgres_preparation/guided_rezka.rs#L32) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:24](../../../src/db/postgres_preparation/guided_rezka.rs#L24) · [`UPDATE`:75](../../../src/db/postgres_preparation/guided_rezka.rs#L75) |
| [`mini_warehouse_assignments`](../db/part-13.md#db-162) | [`SELECT`:34](../../../src/db/postgres_preparation/guided_rezka.rs#L34) |

**Boshqa murojaatlar** [BR-CUT-008](../rules/cut.md#br-cut-008) · [BR-SPLIT-003](../rules/split.md#br-split-003)

## BR-CUT-011

[BR-CUT-011](../rules/cut.md#br-cut-011) Bichim tarixi va kunlik ish · ERP asosiy · [Test](../coverage/cut.md#br-cut-011)

- **Ijrochi va qaytarish** Jamoa tarixida boshqa ishchining hodisasi ko‘rinishi uni o‘zgartirish yoki davom ettirish huquqini bermaydi. Shaxsiy kunlik natija jamoa ro‘yxatidan farqlanadi.
- **Takror va parallel amal** Parallel o‘zgarish delta va to‘liq snapshot orasida bo‘lishi mumkin. Eski yoki mos kelmagan revision bilan delta qabul qilinmaydi. Takror GET ish yozuvlarini ko‘paytirmaydi.
- **V2 konteksti** [`AppRoutes.preparationWorkerDaily`](../navigation.md#route-preparationworkerdaily) · [`AppRoutes.preparationWorkMap`](../navigation.md#route-preparationworkmap)
- **So‘rov va qabul** [API-258](../http/part-11.md#api-258) `GET /v1/mobile/preparation/cutting/history` · [API-257](../http/part-11.md#api-257) `GET /v1/mobile/preparation/cutting/daily` · [API-270](../http/part-12.md#api-270) `GET /v1/mobile/preparation/cutting/work-map/completed` · [API-259](../http/part-11.md#api-259) `GET /v1/mobile/preparation/cutting/live`
- **ERP tekshiruvi** [`stream_cutting`:185](../../../src/http/handlers/preparation/cutting_work.rs#L185) · [`cutting_history`:286](../../../src/http/handlers/preparation/cutting_work.rs#L286)
- **Tranzaksiya belgilari** [`BEGIN`:886](../../../src/db/postgres_preparation/cutting_work.rs#L886) · [`COMMIT`:910](../../../src/db/postgres_preparation/cutting_work.rs#L910)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_cutting_events`](../db/part-06.md#db-069) | [`SELECT`:891](../../../src/db/postgres_preparation/cutting_work.rs#L891) |
| [`mini_preparation_cutting_jobs`](../db/part-06.md#db-070) | [`SELECT`:975](../../../src/db/postgres_preparation/cutting_work.rs#L975) |
| [`mini_raw_material_splits`](../db/part-11.md#db-140) | [`SELECT`:930](../../../src/db/postgres_preparation/cutting_work.rs#L930) |

## BR-CUT-012

[BR-CUT-012](../rules/cut.md#br-cut-012) Kadr va variant rejasini tanlash · ERP + V2 · [Test](../coverage/cut.md#br-cut-012)

- **Ijrochi va qaytarish** Variant tanlash master rejasiga kiradi. Ishchi chiqish kirimida variant_index bilan rejani qayta tanlay olmaydi. Yozilgan rejaga o‘zgartirish [BR-CUT-002](../rules/cut.md#br-cut-002) orqali.
- **Takror va parallel amal** Bir xil kirishda lokal hisob yozuv yaratmaydi. Saqlashda joriy sozlamalar va reja solishtiriladi. Boshqa qurilmadagi sozlama o‘zgarishi oldingi taklifni yaroqsiz qilishi mumkin.
- **V2 konteksti** [`AppRoutes.preparationWorkMap`](../navigation.md#route-preparationworkmap)
- **V2 holati yoki taqdimot** [`planCuttingRuns`:234](../../../../accord_mobile_v2/lib/src/features/preparation/logic/preparation_cutting.dart#L234) · [`_planCuttingVariants`:442](../../../../accord_mobile_v2/lib/src/features/preparation/logic/preparation_cutting.dart#L442)
- **So‘rov va qabul** [API-263](../http/part-11.md#api-263) `POST /v1/mobile/preparation/cutting/submit` · [API-268](../http/part-12.md#api-268) `PUT /v1/mobile/preparation/cutting/work-map/{id}/edit`
- **ERP tekshiruvi** [`resolve`:145](../../../src/core/preparation_parts/cutting_work.rs#L145) · [`guided_roll`:233](../../../src/core/preparation_parts/cutting_work.rs#L233) · [`automatic_guided_roll`:257](../../../src/core/preparation_parts/cutting_work.rs#L257)
- **Tranzaksiya belgilari** [`FOR SHARE`:224](../../../src/db/postgres_preparation/cutting_work.rs#L224)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_material_responsibilities`](../db/part-06.md#db-076) | [`SELECT`:223](../../../src/db/postgres_preparation/cutting_work.rs#L223) |

**Boshqa murojaatlar** [BR-CUT-010](../rules/cut.md#br-cut-010) · [BR-PLAN-005](../rules/plan.md#br-plan-005)
