# Xomashyoni bo‘lish · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-split) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/split.md) · [Kirish va SQL](../trace/split.md) · [Sinovlar](../coverage/split.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-SPLIT-001

[BR-SPLIT-001](../rules/split.md#br-split-001) Bo‘linadigan rulonni skanerlash · ERP asosiy · [Test](../coverage/split.md#br-split-001)

- **Ijrochi va qaytarish** Master ombori va topshirgan partiya bilan mos ishchi uchun yo‘l, homashyo_rezkachi uchun o‘z ombori tekshiriladi. Boshqa masterga o‘tish eski kelib chiqishni almashtirmaydi. Skan bandlik bermaydi.
- **Takror va parallel amal** Skan va saqlash orasida rulon ombordan ketishi, band bo‘lishi yoki yangilanishi mumkin. Oldingi preview saqlash uchun kafolat emas. Yangilangan revision olinadi.
- **V2 konteksti** [`AppRoutes.rawMaterialSplit`](../navigation.md#route-rawmaterialsplit) · [`AppRoutes.rawMaterialSplitHistory`](../navigation.md#route-rawmaterialsplithistory)
- **V2 holati yoki taqdimot** [`_sourceLookup`:158](../../../../accord_mobile_v2/lib/src/features/raw_material_split/presentation/raw_material_split_screen.dart#L158)
- **So‘rov va qabul** [API-399](../http/part-17.md#api-399) `GET /v1/mobile/raw-material-split/snapshot` · [API-400](../http/part-17.md#api-400) `GET /v1/mobile/raw-material-split/source`
- **ERP tekshiruvi** [`allows_preparation_cutting`:54](../../../src/http/router/mobile/brigader.rs#L54) · [`authorize`:20](../../../src/http/handlers/raw_material_split.rs#L20) · [`source`:76](../../../src/http/handlers/raw_material_split.rs#L76)
- **Tranzaksiya belgilari** [`BEGIN`:247](../../../src/db/postgres_raw_material_split.rs#L247) · [`COMMIT`:263](../../../src/db/postgres_raw_material_split.rs#L263)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_raw_material_paddon_units`](../db/part-11.md#db-136) | [`SELECT`:24](../../../src/db/postgres_raw_material_split.rs#L24) |
| [`mini_raw_material_paddons`](../db/part-11.md#db-137) | [`SELECT`:25](../../../src/db/postgres_raw_material_split.rs#L25) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:251](../../../src/db/postgres_raw_material_split.rs#L251) |
| [`mini_warehouses`](../db/part-13.md#db-163) | [`SELECT`:26](../../../src/db/postgres_raw_material_split.rs#L26) |

**Boshqa murojaatlar** [BR-MATERIAL-003](../rules/material.md#br-material-003) · [BR-HISTORY-005](../rules/history.md#br-history-005) · [BR-PREP-013](../rules/prep.md#br-prep-013) · [BR-CUT-008](../rules/cut.md#br-cut-008) · [BR-CUT-010](../rules/cut.md#br-cut-010)

## BR-SPLIT-002

[BR-SPLIT-002](../rules/split.md#br-split-002) Oddiy rulonni bo‘lish · ERP + V2 · [Test](../coverage/split.md#br-split-002)

- **Ijrochi va qaytarish** Oddiy kesimda tor chiqish mavjudligi barcha rollarga istisno bermaydi. Buyurtma va asl bichimga moslik alohida tekshiriladi. O‘lchov validatsiyasida qaytariladigan stock yo‘q.
- **Takror va parallel amal** Ayni o‘lchov va ayni shartlarda birlik hisoblari takrorlanadi. Ikki yozuvchi manba bilan poygaga kirsa [BR-SPLIT-005](../rules/split.md#br-split-005) dagi yozish nazorati qo‘llanadi.
- **V2 konteksti** [`AppRoutes.rawMaterialSplit`](../navigation.md#route-rawmaterialsplit)
- **So‘rov va qabul** [API-401](../http/part-17.md#api-401) `POST /v1/mobile/raw-material-split/split`
- **ERP tekshiruvi** [`validate`:136](../../../src/core/raw_material_split.rs#L136) · [`validate_outputs`:154](../../../src/core/raw_material_split.rs#L154)
- **Tranzaksiya belgilari** [`BEGIN`:287](../../../src/db/postgres_raw_material_split.rs#L287) · [`PG_ADVISORY_XACT_LOCK`:291](../../../src/db/postgres_raw_material_split.rs#L291) · [`FOR UPDATE`:335](../../../src/db/postgres_raw_material_split.rs#L335) · [`FOR SHARE`:348](../../../src/db/postgres_raw_material_split.rs#L348) · [`COMMIT`:597](../../../src/db/postgres_raw_material_split.rs#L597)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:376](../../../src/db/postgres_raw_material_split.rs#L376) · [`INSERT`:525](../../../src/db/postgres_raw_material_split.rs#L525) · [`DELETE`:535](../../../src/db/postgres_raw_material_split.rs#L535) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:461](../../../src/db/postgres_raw_material_split.rs#L461) · [`INSERT`:576](../../../src/db/postgres_raw_material_split.rs#L576) |
| [`mini_raw_material_split_issues`](../db/part-11.md#db-138) | [`SELECT`:315](../../../src/db/postgres_raw_material_split.rs#L315) |
| [`mini_raw_material_split_outputs`](../db/part-11.md#db-139) | [`INSERT`:553](../../../src/db/postgres_raw_material_split.rs#L553) |
| [`mini_raw_material_splits`](../db/part-11.md#db-140) | [`SELECT`:298](../../../src/db/postgres_raw_material_split.rs#L298) · [`INSERT`:545](../../../src/db/postgres_raw_material_split.rs#L545) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:335](../../../src/db/postgres_raw_material_split.rs#L335) · [`UPDATE`:467](../../../src/db/postgres_raw_material_split.rs#L467) · [`INSERT`:509](../../../src/db/postgres_raw_material_split.rs#L509) |
| [`mini_warehouse_assignments`](../db/part-13.md#db-162) | [`SELECT`:346](../../../src/db/postgres_raw_material_split.rs#L346) |
| [`mini_warehouses`](../db/part-13.md#db-163) | [`SELECT`:345](../../../src/db/postgres_raw_material_split.rs#L345) |

**Boshqa murojaatlar** [BR-SPLIT-001](../rules/split.md#br-split-001) · [BR-SPLIT-007](../rules/split.md#br-split-007) · [BR-METAL-002](../rules/metal.md#br-metal-002)

## BR-SPLIT-003

[BR-SPLIT-003](../rules/split.md#br-split-003) Katta va kichik Rezka yo‘li · ERP asosiy · [Test](../coverage/split.md#br-split-003)

- **Ijrochi va qaytarish** Joriy large yoki small biriktiruvi va tegishli master kelib chiqishi zarur. Birinchi kesimdan keyin mos oraliq rulon boshqa tayinlangan ishchiga o‘tishi mumkin. Bir kadrli bolada keyingi kesim taklif qilinmaydi.
- **Takror va parallel amal** Sxema va uskuna saqlashda yana solishtiriladi. Manba bilan chalkashtirib birinchi kalitni bola rulonida qayta ishlatish mazmunni o‘zgartiradi. Oraliq requires_rezka ishlab chiqarishga bevosita ulanishga ta’sir qiladi. [BR-MATERIAL-002](../rules/material.md#br-material-002)
- **V2 konteksti** [`AppRoutes.preparationWorkerQueue`](../navigation.md#route-preparationworkerqueue)
- **So‘rov va qabul** [API-400](../http/part-17.md#api-400) `GET /v1/mobile/raw-material-split/source` · [API-401](../http/part-17.md#api-401) `POST /v1/mobile/raw-material-split/split`
- **ERP tekshiruvi** [`LARGE_APPARATUS_ID`:20](../../../src/core/raw_material_split/guided.rs#L20) · [`cut`:70](../../../src/core/raw_material_split/guided.rs#L70)
- **Tranzaksiya belgilari** [`BEGIN`:287](../../../src/db/postgres_raw_material_split.rs#L287) · [`PG_ADVISORY_XACT_LOCK`:291](../../../src/db/postgres_raw_material_split.rs#L291) · [`FOR UPDATE`:335](../../../src/db/postgres_raw_material_split.rs#L335) · [`FOR SHARE`:348](../../../src/db/postgres_raw_material_split.rs#L348) · [`COMMIT`:597](../../../src/db/postgres_raw_material_split.rs#L597)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:376](../../../src/db/postgres_raw_material_split.rs#L376) · [`INSERT`:525](../../../src/db/postgres_raw_material_split.rs#L525) · [`DELETE`:535](../../../src/db/postgres_raw_material_split.rs#L535) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:461](../../../src/db/postgres_raw_material_split.rs#L461) · [`INSERT`:576](../../../src/db/postgres_raw_material_split.rs#L576) |
| [`mini_raw_material_split_issues`](../db/part-11.md#db-138) | [`SELECT`:315](../../../src/db/postgres_raw_material_split.rs#L315) |
| [`mini_raw_material_split_outputs`](../db/part-11.md#db-139) | [`INSERT`:553](../../../src/db/postgres_raw_material_split.rs#L553) |
| [`mini_raw_material_splits`](../db/part-11.md#db-140) | [`SELECT`:298](../../../src/db/postgres_raw_material_split.rs#L298) · [`INSERT`:545](../../../src/db/postgres_raw_material_split.rs#L545) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:335](../../../src/db/postgres_raw_material_split.rs#L335) · [`UPDATE`:467](../../../src/db/postgres_raw_material_split.rs#L467) · [`INSERT`:509](../../../src/db/postgres_raw_material_split.rs#L509) |
| [`mini_warehouse_assignments`](../db/part-13.md#db-162) | [`SELECT`:346](../../../src/db/postgres_raw_material_split.rs#L346) |
| [`mini_warehouses`](../db/part-13.md#db-163) | [`SELECT`:345](../../../src/db/postgres_raw_material_split.rs#L345) |

**Boshqa murojaatlar** [BR-SPLIT-001](../rules/split.md#br-split-001)

## BR-SPLIT-004

[BR-SPLIT-004](../rules/split.md#br-split-004) Vazn tafovutini qayd qilish va qo‘llash · ERP asosiy · [Test](../coverage/split.md#br-split-004)

- **Ijrochi va qaytarish** Faqat homashyo_rezkachi qayd etadi. Ayni ombordagi boshqa xodim muammo raqami orqali o‘zga yozuvni ishlatolmaydi. Muammoni yozishning o‘zi kesishni qaytarish amali emas.
- **Takror va parallel amal** Saqlangan qayd owner_ref va request_id bilan tekshiriladi. Manba issue yaratishda FOR SHARE, bo‘lishda FOR UPDATE bilan o‘qiladi. Orada order yoki o‘lchov o‘zgarsa oldingi qayd mos kelmaydi.
- **V2 konteksti** [`AppRoutes.rawMaterialSplit`](../navigation.md#route-rawmaterialsplit)
- **So‘rov va qabul** [API-397](../http/part-17.md#api-397) `POST /v1/mobile/raw-material-split/issues` · [API-401](../http/part-17.md#api-401) `POST /v1/mobile/raw-material-split/split`
- **ERP tekshiruvi** [`validate_recorded_issue`:100](../../../src/core/raw_material_split.rs#L100) · [`validate`:286](../../../src/core/raw_material_split.rs#L286)
- **Tranzaksiya belgilari** [`BEGIN`:287](../../../src/db/postgres_raw_material_split.rs#L287) · [`PG_ADVISORY_XACT_LOCK`:291](../../../src/db/postgres_raw_material_split.rs#L291) · [`FOR UPDATE`:335](../../../src/db/postgres_raw_material_split.rs#L335) · [`FOR SHARE`:348](../../../src/db/postgres_raw_material_split.rs#L348) · [`COMMIT`:597](../../../src/db/postgres_raw_material_split.rs#L597)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:376](../../../src/db/postgres_raw_material_split.rs#L376) · [`INSERT`:525](../../../src/db/postgres_raw_material_split.rs#L525) · [`DELETE`:535](../../../src/db/postgres_raw_material_split.rs#L535) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:461](../../../src/db/postgres_raw_material_split.rs#L461) · [`INSERT`:576](../../../src/db/postgres_raw_material_split.rs#L576) |
| [`mini_raw_material_split_issues`](../db/part-11.md#db-138) | [`SELECT`:315](../../../src/db/postgres_raw_material_split.rs#L315) · [`INSERT`:670](../../../src/db/postgres_raw_material_split.rs#L670) |
| [`mini_raw_material_split_outputs`](../db/part-11.md#db-139) | [`INSERT`:553](../../../src/db/postgres_raw_material_split.rs#L553) |
| [`mini_raw_material_splits`](../db/part-11.md#db-140) | [`SELECT`:298](../../../src/db/postgres_raw_material_split.rs#L298) · [`INSERT`:545](../../../src/db/postgres_raw_material_split.rs#L545) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:335](../../../src/db/postgres_raw_material_split.rs#L335) · [`UPDATE`:467](../../../src/db/postgres_raw_material_split.rs#L467) · [`INSERT`:509](../../../src/db/postgres_raw_material_split.rs#L509) |
| [`mini_warehouse_assignments`](../db/part-13.md#db-162) | [`SELECT`:346](../../../src/db/postgres_raw_material_split.rs#L346) |
| [`mini_warehouses`](../db/part-13.md#db-163) | [`SELECT`:345](../../../src/db/postgres_raw_material_split.rs#L345) |

## BR-SPLIT-005

[BR-SPLIT-005](../rules/split.md#br-split-005) Bo‘lishni saqlash va qayta yuborish · ERP + V2 · [Test](../coverage/split.md#br-split-005)

- **Ijrochi va qaytarish** Boshqa roldagi bir xil ref uchun ERP javob kaliti alohida, V2 pending kalitida rol yo‘q. Sarflangan parentni tiklash bu POST vazifasiga kirmaydi. [BR-PREP-013](../rules/prep.md#br-prep-013) dagi bog‘liqlikni tekshiring.
- **Takror va parallel amal** PG advisory lock ref va request_id bo‘yicha, saqlangan javob esa rolni ham ajratadi. Turli kalitlar bir stock qulfida uchrashadi. Yangi holatdagi parent bo‘yicha ikkinchi kesim avtomatik takror hisoblanmaydi.
- **V2 konteksti** [`AppRoutes.rawMaterialSplit`](../navigation.md#route-rawmaterialsplit)
- **So‘rov va qabul** [API-401](../http/part-17.md#api-401) `POST /v1/mobile/raw-material-split/split`
- **ERP tekshiruvi** [`split`:110](../../../src/http/handlers/raw_material_split.rs#L110)
- **Tranzaksiya belgilari** [`BEGIN`:287](../../../src/db/postgres_raw_material_split.rs#L287) · [`PG_ADVISORY_XACT_LOCK`:291](../../../src/db/postgres_raw_material_split.rs#L291) · [`FOR UPDATE`:335](../../../src/db/postgres_raw_material_split.rs#L335) · [`FOR SHARE`:348](../../../src/db/postgres_raw_material_split.rs#L348) · [`COMMIT`:597](../../../src/db/postgres_raw_material_split.rs#L597)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:376](../../../src/db/postgres_raw_material_split.rs#L376) · [`INSERT`:525](../../../src/db/postgres_raw_material_split.rs#L525) · [`DELETE`:535](../../../src/db/postgres_raw_material_split.rs#L535) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:461](../../../src/db/postgres_raw_material_split.rs#L461) · [`INSERT`:576](../../../src/db/postgres_raw_material_split.rs#L576) |
| [`mini_raw_material_split_issues`](../db/part-11.md#db-138) | [`SELECT`:315](../../../src/db/postgres_raw_material_split.rs#L315) |
| [`mini_raw_material_split_outputs`](../db/part-11.md#db-139) | [`INSERT`:553](../../../src/db/postgres_raw_material_split.rs#L553) |
| [`mini_raw_material_splits`](../db/part-11.md#db-140) | [`SELECT`:298](../../../src/db/postgres_raw_material_split.rs#L298) · [`INSERT`:545](../../../src/db/postgres_raw_material_split.rs#L545) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:335](../../../src/db/postgres_raw_material_split.rs#L335) · [`UPDATE`:467](../../../src/db/postgres_raw_material_split.rs#L467) · [`INSERT`:509](../../../src/db/postgres_raw_material_split.rs#L509) |
| [`mini_warehouse_assignments`](../db/part-13.md#db-162) | [`SELECT`:346](../../../src/db/postgres_raw_material_split.rs#L346) |
| [`mini_warehouses`](../db/part-13.md#db-163) | [`SELECT`:345](../../../src/db/postgres_raw_material_split.rs#L345) |

**Boshqa murojaatlar** [BR-SPLIT-002](../rules/split.md#br-split-002) · [BR-SPLIT-003](../rules/split.md#br-split-003) · [BR-SPLIT-004](../rules/split.md#br-split-004) · [BR-PADDON-014](../rules/paddon.md#br-paddon-014)

## BR-SPLIT-006

[BR-SPLIT-006](../rules/split.md#br-split-006) Bola rulon yorlig‘ini qayta olish · ERP asosiy · [Test](../coverage/split.md#br-split-006)

- **Ijrochi va qaytarish** Saqlangan split egasi, roli va ayni bola barkodi tekshiriladi. Bir omborda boshqa kesuvchi ishlayotgani unga eski yorliqni bermaydi. Qayta chop parent holatini o‘zgartirmaydi.
- **Takror va parallel amal** Takror bir xil saqlangan o‘lchovdan foydalanadi. Birinchi yuborish printerga yetib javob yo‘qolsa keyingi urinishda ikkinchi fizik yorliq chiqishi mumkin.
- **V2 konteksti** [`AppRoutes.rawMaterialSplitHistory`](../navigation.md#route-rawmaterialsplithistory) · [`AppRoutes.rawMaterialSplitHistory`](../navigation.md#route-rawmaterialsplithistory)
- **So‘rov va qabul** [API-398](../http/part-17.md#api-398) `POST /v1/mobile/raw-material-split/print`
- **ERP tekshiruvi** [`print`:145](../../../src/http/handlers/raw_material_split.rs#L145) · [`saved_print_request`:186](../../../src/http/handlers/raw_material_split.rs#L186)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_raw_material_splits`](../db/part-11.md#db-140) | [`SELECT`:268](../../../src/db/postgres_raw_material_split.rs#L268) |

**Boshqa murojaatlar** [BR-PADDON-015](../rules/paddon.md#br-paddon-015)

## BR-SPLIT-007

[BR-SPLIT-007](../rules/split.md#br-split-007) Eski Rezka Repack · ERP asosiy · [Test](../coverage/split.md#br-split-007)

- **Ijrochi va qaytarish** Legacy RezkaSplitManage ruxsati yangi split egasi vakolatini bermaydi. Sinovdagi draftni o‘chirish urinishini haqiqiy stockni qaytarish kafolati sifatida ishlatib bo‘lmaydi.
- **Takror va parallel amal** Ulanmagan repack_store uchun takroriy tasdiq ham saqlashni yoqmaydi. Ishlaydigan adapterdagi bir vaqtda yuborilgan tasdiqlarning haqiqiy natijasi noma’lum.
- **V2 konteksti** [`AppRoutes.rezkaSplit`](../navigation.md#route-rezkasplit)
- **V2 holati yoki taqdimot** [`_submit`:397](../../../../accord_mobile_v2/lib/src/features/rezka/presentation/rezka_split_screen__RezkaSplitScreenState_methods_01.dart#L397)
- **So‘rov va qabul** [API-414](../http/part-18.md#api-414) `GET /v1/mobile/rezka/source` · [API-415](../http/part-18.md#api-415) `POST /v1/mobile/rezka/split` · [API-417](../http/part-18.md#api-417) `POST /v1/mobile/rezka/split/client-print/prepare` · [API-416](../http/part-18.md#api-416) `POST /v1/mobile/rezka/split/client-print/confirm`
- **ERP tekshiruvi** [`new`:31](../../../src/core/rezka/service.rs#L31) · [`from_request`:17](../../../src/core/rezka/service/normalize.rs#L17) · [`confirm_client_split`:19](../../../src/core/rezka/service/flow.rs#L19) · [`split`:58](../../../src/core/rezka/service/flow.rs#L58)
