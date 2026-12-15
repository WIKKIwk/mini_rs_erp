# Rollar va ruxsatlar · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-access) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/access.md) · [Kirish va SQL](../trace/access.md) · [Sinovlar](../coverage/access.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-ACCESS-001

[BR-ACCESS-001](../rules/access.md#br-access-001) Rol huquqini aniqlash · ERP asosiy · [Test](../coverage/access.md#br-access-001)

- **Ijrochi va qaytarish** Rol nomi bir xil bo‘lganda ham tayinlangan paket va xodim ref bo‘yicha natija farq qiladi. Vakolatni almashtirish uchun [BR-ACCESS-008](../rules/access.md#br-access-008) ga qarang.
- **Takror va parallel amal** O‘qish ruxsatni band qilib qo‘ymaydi. So‘rovlar orasida tayinlov o‘zgarsa keyingi hisob yangi doirani beradi. Ilovaga qaytib kelgan eski profil server qarorini yangilamaydi.
- **V2 konteksti** [`AppRoutes.adminRoles`](../navigation.md#route-adminroles)
- **V2 holati yoki taqdimot** [`UserRole`:4](../../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L4)
- **Kirish** Mustaqil HTTP yo‘li ajratilmadi.
- **ERP tekshiruvi** [`PrincipalRole`:7](../../../src/core/auth/models.rs#L7) · [`principal_has_capability`:113](../../../src/core/admin/service/roles.rs#L113) · [`role_key`:105](../../../src/core/authz/normalize.rs#L105) · [`Capability::ApparatusQueueRead`:310](../../../src/core/authz_catalog.rs#L310)

**Boshqa murojaatlar** [BR-ACCESS-007](../rules/access.md#br-access-007) · [BR-ACCESS-008](../rules/access.md#br-access-008) · [BR-ACCESS-013](../rules/access.md#br-access-013)

## BR-ACCESS-002

[BR-ACCESS-002](../rules/access.md#br-access-002) Navbatni ochish · ERP + V2 · [Test](../coverage/access.md#br-access-002)

- **Ijrochi va qaytarish** Biriktirilgan hamkasb ko‘rish huquqi bilan yozuvchi shaxs o‘rniga o‘tmaydi. Boshlangan ishni o‘tkazish shartlari [BR-PAUSE-002](../rules/pause.md#br-pause-002) da.
- **Takror va parallel amal** Ekranni qayta ochish takroriy Start bermaydi. Ochiq sahifada tayinlov eskirsa submitdagi server javobi va [BR-SYNC-004](../rules/sync.md#br-sync-004) orqali olingan yangi holatni solishtiring.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`validate_queue_action_request`:22](../../../src/core/production_map/queue/support.rs#L22) · [`is_apparatus_operator`:28](../../../src/core/auth/models.rs#L28)

**Boshqa murojaatlar** [BR-ACCESS-004](../rules/access.md#br-access-004) · [BR-ACCESS-006](../rules/access.md#br-access-006) · [BR-CANCEL-004](../rules/cancel.md#br-cancel-004) · [BR-CLOSE-007](../rules/close.md#br-close-007)

## BR-ACCESS-003

[BR-ACCESS-003](../rules/access.md#br-access-003) Brigader ish maydoni · ERP + V2 · [Test](../coverage/access.md#br-access-003)

- **Ijrochi va qaytarish** Brigader bilan admin bir modulga kira olsa ham URL va usul cheklovlari saqlanadi. Paket almashtirish tizimdagi rolni avtomatik o‘zgartirmaydi.
- **Takror va parallel amal** Ikki so‘rovda ham rol filtri va tegishli handler tekshiruvi bor. Ro‘yxatni o‘qishga ruxsat olganlik keyingi PUT yoki boshqa sessiyada yozishga dalil bermaydi.
- **V2 konteksti** [`AppRoutes.brigaderHome`](../navigation.md#route-brigaderhome)
- **So‘rov va qabul** [API-109](../http/part-05.md#api-109) `GET /v1/mobile/admin/production-maps/order-page` · [API-161](../http/part-07.md#api-161) `GET /v1/mobile/admin/production-maps/wip-batches` · [API-162](../http/part-07.md#api-162) `PUT /v1/mobile/admin/production-maps/with-order`
- **ERP tekshiruvi** [`principal_has_admin_workspace_access`:92](../../../src/core/admin/service/roles.rs#L92)

**Boshqa murojaatlar** [BR-ACCESS-002](../rules/access.md#br-access-002)

## BR-ACCESS-004

[BR-ACCESS-004](../rules/access.md#br-access-004) Rezka ish maydoni · ERP + V2 · [Test](../coverage/access.md#br-access-004)

- **Ijrochi va qaytarish** Master boshqa master ochgan navbatga faol Rezka doirasida kira olishi mumkin. Muayyan ishni qaytarishda ijrochi va nazorat alohida tekshiriladi. [BR-PAUSE-006](../rules/pause.md#br-pause-006) · [BR-CANCEL-001](../rules/cancel.md#br-cancel-001).
- **Takror va parallel amal** Har bir so‘rov usuli bilan tekshiriladi. Parallel ravishda ulangan boshqa qurilma ham shu rol chegarasida. Masterga ochiq yo‘lning o‘zi takror yozuvdan himoya qilmaydi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-410](../http/part-18.md#api-410) `GET /v1/mobile/rezka-master/orders` · [API-156](../http/part-07.md#api-156) `GET /v1/mobile/admin/production-maps/sequence`
- **ERP tekshiruvi** [`enforce_scope`:34](../../../src/http/router/mobile/brigader.rs#L34) · [`allows`:28](../../../src/http/router/mobile/rezka_master.rs#L28)

**Boshqa murojaatlar** [BR-WIP-003](../rules/wip.md#br-wip-003) · [BR-QR-004](../rules/qr.md#br-qr-004) · [BR-HISTORY-013](../rules/history.md#br-history-013) · [BR-SYNC-003](../rules/sync.md#br-sync-003) · [BR-SYNC-010](../rules/sync.md#br-sync-010)

## BR-ACCESS-005

[BR-ACCESS-005](../rules/access.md#br-access-005) Tayyorlov ishchisi yo‘llari · ERP + V2 · [Test](../coverage/access.md#br-access-005)

- **Ijrochi va qaytarish** Ishchi uchun shaxsiy navbatda master yoki boshqa ishchi profilini ishlatib bo‘lmaydi. Ishchi o‘zgarganda avvalgi vazifani davom ettirish sharti [BR-CUT-004](../rules/cut.md#br-cut-004) · [BR-CUT-005](../rules/cut.md#br-cut-005) da.
- **Takror va parallel amal** Stale profil vaqtincha route ni ochsa ham alohida so‘rovga amaldagi login, rol va navbat ID si kerak. Qayta navigatsiya rad etilgan buyruqni saqlamaydi.
- **V2 konteksti** [`AppRoutes.preparationWorkerQueue`](../navigation.md#route-preparationworkerqueue) · [`AppRoutes.preparationWorkerDaily`](../navigation.md#route-preparationworkerdaily) · [`AppRoutes.workerDailyWaste`](../navigation.md#route-workerdailywaste)
- **So‘rov va qabul** [API-325](../http/part-14.md#api-325) `GET /v1/mobile/preparation/worker-apparatus` · [API-261](../http/part-11.md#api-261) `POST /v1/mobile/preparation/cutting/queue/{id}/action`
- **ERP tekshiruvi** [`principal_has_capability`:118](../../../src/core/admin/service/roles.rs#L118)

**Boshqa murojaatlar** [BR-ACCESS-013](../rules/access.md#br-access-013) · [BR-PREP-005](../rules/prep.md#br-prep-005) · [BR-SYNC-003](../rules/sync.md#br-sync-003)

## BR-ACCESS-006

[BR-ACCESS-006](../rules/access.md#br-access-006) Savdodan ishlab chiqarishga kirish · ERP + V2 · [Test](../coverage/access.md#br-access-006)

- **Ijrochi va qaytarish** Savdo xodimi ochgan xaritada ishlab chiqarish ishini operator o‘z huquqi bilan boshlaydi. Savdo filtri shu vazifani orqaga qaytarish huquqini ham bermaydi.
- **Takror va parallel amal** QR ni qayta izlash chop etishni chaqirmaydi. Parallel order tahriri va ishlab chiqarish yozuvini tekshirish uchun [BR-MAP-001](../rules/map.md#br-map-001) · [BR-MAP-002](../rules/map.md#br-map-002) chegaralarini ko‘ring.
- **V2 konteksti** [`AppRoutes.salesHome`](../navigation.md#route-saleshome)
- **So‘rov va qabul** [API-107](../http/part-05.md#api-107) `PUT /v1/mobile/admin/production-maps/order-edit` · [API-134](../http/part-06.md#api-134) `POST /v1/mobile/admin/production-maps/progress-qr/lookup` · [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`allows`:37](../../../src/http/router/mobile/sales.rs#L37) · [`allows`:121](../../../src/http/router/mobile/sales.rs#L121) · [`allows`:127](../../../src/http/router/mobile/sales.rs#L127)

**Boshqa murojaatlar** [BR-PLAN-001](../rules/plan.md#br-plan-001)

## BR-ACCESS-007

[BR-ACCESS-007](../rules/access.md#br-access-007) Rol va huquq to‘plamini saqlash · ERP asosiy · [Test](../coverage/access.md#br-access-007)

- **Ijrochi va qaytarish** To‘plamni o‘zgartirgan boshqaruvchi va undan foydalanuvchi boshqa shaxslar. Biriktirilgan paket tarkibi o‘zgarsa shu ID ga tayanadigan boshqa profillarni ham tekshiring.
- **Takror va parallel amal** Lokal qulf ichida ID bo‘yicha yozuv almashtirilib, keyin fayl saqlanadi. Eski versiyani solishtirish ko‘rinmadi. Diskka yozish yiqilganda xotira va keyingi ochilish natijasini ajrating.
- **V2 konteksti** [`AppRoutes.adminRoles`](../navigation.md#route-adminroles)
- **So‘rov va qabul** [API-017](../http/part-01.md#api-017) `GET /v1/mobile/admin/capabilities` · [API-186](../http/part-08.md#api-186) `GET /v1/mobile/admin/roles` · [API-187](../http/part-08.md#api-187) `PUT /v1/mobile/admin/roles`
- **ERP tekshiruvi** [`normalize_custom_role`:12](../../../src/core/authz/normalize.rs#L12) · [`upsert_role_definition`:49](../../../src/core/admin/service/roles.rs#L49) · [`system_role_ids`:126](../../../src/core/authz/normalize.rs#L126) · [`system_role_definitions`:38](../../../src/core/authz/queries.rs#L38)

## BR-ACCESS-008

[BR-ACCESS-008](../rules/access.md#br-access-008) Rol, guruh va apparatni tayinlash · ERP asosiy · [Test](../coverage/access.md#br-access-008)

- **Ijrochi va qaytarish** Xodimni boshqa apparatga ko‘chirish ochiq sessiya egasini yangilamaydi. Teskari tayinlashda ham yangi to‘liq ro‘yxat yuboriladi. Masterga xos cheklovlar [BR-MACHINE-002](../rules/machine.md#br-machine-002) da.
- **Takror va parallel amal** Fayl saqlagichi bitta nusxadagi yozuvlarni qulf bilan ketma-ket qiladi. Bir xil rol va ref uchun keyingi ro‘yxat avvalgisini almashtiradi. O‘qilgan previous qiymatni umumiy PUT tekshirmaydi.
- **V2 konteksti** [`AppRoutes.adminRoles`](../navigation.md#route-adminroles) · [`AppRoutes.adminWorkerSettings`](../navigation.md#route-adminworkersettings)
- **So‘rov va qabul** [API-184](../http/part-08.md#api-184) `GET /v1/mobile/admin/role-assignments` · [API-185](../http/part-08.md#api-185) `PUT /v1/mobile/admin/role-assignments`
- **ERP tekshiruvi** [`normalize_role_assignment`:64](../../../src/core/authz/normalize.rs#L64) · [`normalize_assigned_apparatus`:147](../../../src/core/authz/normalize.rs#L147) · [`upsert_role_assignment`:62](../../../src/core/admin/service/roles.rs#L62)

**Boshqa murojaatlar** [BR-ACCESS-009](../rules/access.md#br-access-009) · [BR-ACCESS-011](../rules/access.md#br-access-011) · [BR-ACCESS-012](../rules/access.md#br-access-012) · [BR-ACCESS-014](../rules/access.md#br-access-014) · [BR-MACHINE-001](../rules/machine.md#br-machine-001) · [BR-MACHINE-006](../rules/machine.md#br-machine-006) · [BR-MACHINE-009](../rules/machine.md#br-machine-009)

## BR-ACCESS-009

[BR-ACCESS-009](../rules/access.md#br-access-009) Tizim xodimini ro‘yxatga olish · ERP asosiy · [Test](../coverage/access.md#br-access-009)

- **Ijrochi va qaytarish** Tizim profilini o‘zgartirish bilan boshqa xodimning ishlab chiqarish tarixi qayta tayinlanmaydi. Apparat va rol paketi alohida saqlanadi.
- **Takror va parallel amal** Bir xil ID yangilashga tushadi. Yangi ID hosil qilinadigan so‘rovda takror telefon tekshiruvi bor. Javob yo‘qolganda faqat ismga qarab ikki yozuvni bitta deb bo‘lmaydi.
- **V2 konteksti** [`AppRoutes.adminUserCreate`](../navigation.md#route-adminusercreate)
- **So‘rov va qabul** [API-188](../http/part-08.md#api-188) `GET /v1/mobile/admin/system-users` · [API-189](../http/part-08.md#api-189) `POST /v1/mobile/admin/system-users` · [API-190](../http/part-08.md#api-190) `PUT /v1/mobile/admin/system-users` · [API-192](../http/part-08.md#api-192) `GET /v1/mobile/admin/system-users/detail` · [API-191](../http/part-08.md#api-191) `POST /v1/mobile/admin/system-users/code/regenerate`
- **V2 yo‘li tasdiqlanmagan** [API-188](../http/part-08.md#api-188)
- **ERP tekshiruvi** [`upsert_user`:85](../../../src/core/system_users.rs#L85) · [`validate_role`:139](../../../src/core/system_users.rs#L139)
- **Tranzaksiya belgilari** [`ON CONFLICT`:75](../../../src/db/postgres_system_user.rs#L75)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_system_users`](../db/part-12.md#db-151) | [`INSERT`:73](../../../src/db/postgres_system_user.rs#L73) |

## BR-ACCESS-010

[BR-ACCESS-010](../rules/access.md#br-access-010) Aparatchi profilini saqlash · ERP asosiy · [Test](../coverage/access.md#br-access-010)

- **Ijrochi va qaytarish** Profil egasi ID orqali ajratiladi. Telefon yoki ism tuzatish jihozdagi ishni ismiga o‘xshash boshqa xodimga bermaydi. Faoliyatni tugatish [BR-ACCESS-011](../rules/access.md#br-access-011) orqali.
- **Takror va parallel amal** Ism va telefon alohida tarmoqlarda saqlanadi. Parallel so‘rovlarda eski formadagi maydonlar saqlanib qolishi sinov bilan to‘liq yopilmagan. Telefon va aliasni birga tekshiring.
- **V2 konteksti** [`AppRoutes.adminWorkerSettings`](../navigation.md#route-adminworkersettings) · [`AppRoutes.adminWorkerDetail`](../navigation.md#route-adminworkerdetail)
- **So‘rov va qabul** [API-224](../http/part-10.md#api-224) `GET /v1/mobile/admin/workers` · [API-225](../http/part-10.md#api-225) `POST /v1/mobile/admin/workers` · [API-226](../http/part-10.md#api-226) `PUT /v1/mobile/admin/workers` · [API-229](../http/part-10.md#api-229) `GET /v1/mobile/admin/workers/detail` · [API-230](../http/part-10.md#api-230) `GET /v1/mobile/admin/workers/profile-detail` · [API-227](../http/part-10.md#api-227) `POST /v1/mobile/admin/workers/code/regenerate`
- **ERP tekshiruvi** [`workers`:75](../../../src/http/handlers/admin/workers.rs#L75) · [`workers`:118](../../../src/http/handlers/admin/workers.rs#L118) · [`worker_detail`:79](../../../src/http/handlers/admin/workers_profiles.rs#L79)
- **Tranzaksiya belgilari** [`BEGIN`:84](../../../src/db/postgres_worker.rs#L84) · [`ON CONFLICT`:90](../../../src/db/postgres_worker.rs#L90) · [`COMMIT`:113](../../../src/db/postgres_worker.rs#L113)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_worker_identity_aliases`](../db/part-14.md#db-173) | [`UPDATE`:266](../../../src/db/postgres_worker.rs#L266) · [`INSERT`:283](../../../src/db/postgres_worker.rs#L283) · [`SELECT`:289](../../../src/db/postgres_worker.rs#L289) |
| [`mini_workers`](../db/part-14.md#db-174) | [`INSERT`:88](../../../src/db/postgres_worker.rs#L88) · [`UPDATE`:182](../../../src/db/postgres_worker.rs#L182) |

**Boshqa murojaatlar** [BR-QR-003](../rules/qr.md#br-qr-003)

## BR-ACCESS-011

[BR-ACCESS-011](../rules/access.md#br-access-011) Aparatchini faol ro‘yxatdan chiqarish · ERP asosiy · [Test](../coverage/access.md#br-access-011)

- **Ijrochi va qaytarish** Boshqa foydalanuvchiga biriktirish yo‘li bilan oldingi checkout yo‘qolmaydi. Deaktivatsiyani bekor qiluvchi va barcha bog‘lanishlarni tiklovchi yagona yo‘l aniqlanmadi.
- **Takror va parallel amal** Bog‘lanishlar qayta o‘qiladi. Tekshiruvdan oldin paydo bo‘lgan ochiq ish rad sababidir. Ketma-ket tozalashda uzilishdan keyin sessiya, guruh va profilni alohida o‘qish kerak.
- **V2 konteksti** [`AppRoutes.adminWorkerSettings`](../navigation.md#route-adminworkersettings)
- **So‘rov va qabul** [API-228](../http/part-10.md#api-228) `GET /v1/mobile/admin/workers/delete-check` · [API-223](../http/part-10.md#api-223) `DELETE /v1/mobile/admin/workers`
- **ERP tekshiruvi** [`queue_action_guard`:91](../../../src/core/production_map/service_parts/resolve_canonical_apparatus.rs#L91) · [`scoped`:51](../../../src/core/production_map/service_mutation_guard.rs#L51) · [`queue_progress_action_guard`:171](../../../src/core/production_map/service_parts/resolve_canonical_apparatus.rs#L171)
- **Tranzaksiya belgilari** [`BEGIN`:213](../../../src/db/postgres_worker.rs#L213) · [`COMMIT`:254](../../../src/db/postgres_worker.rs#L254)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_team_memberships`](../db/part-07.md#db-086) | [`UPDATE`:234](../../../src/db/postgres_worker.rs#L234) |
| [`mini_worker_identity_aliases`](../db/part-14.md#db-173) | [`UPDATE`:246](../../../src/db/postgres_worker.rs#L246) |
| [`mini_workers`](../db/part-14.md#db-174) | [`UPDATE`:220](../../../src/db/postgres_worker.rs#L220) |

**Boshqa murojaatlar** [BR-ACCESS-010](../rules/access.md#br-access-010) · [BR-MACHINE-006](../rules/machine.md#br-machine-006)

## BR-ACCESS-012

[BR-ACCESS-012](../rules/access.md#br-access-012) Ta’minotchi va material guruhini boshqarish · ERP asosiy · [Test](../coverage/access.md#br-access-012)

- **Ijrochi va qaytarish** Guruh tarkibi o‘zgarsa kelgusi vazifalar ko‘rinishi ham o‘zgaradi. Umumiy rol tahriri va maxsus guruh yo‘lining rol ID siga ta’siri bir xil bo‘lmasligi mumkin.
- **Takror va parallel amal** Oldingi apparatlar o‘qilib keyingi assignmentga qo‘shiladi. Shu orada boshqa tayinlov yozilsa ikkalasini birlashtirish kafolati topilmadi. Shaxs va assignmentni qayta o‘qing.
- **V2 konteksti** [`AppRoutes.adminSuppliers`](../navigation.md#route-adminsuppliers) · [`AppRoutes.adminUserCreate`](../navigation.md#route-adminusercreate)
- **So‘rov va qabul** [API-054](../http/part-03.md#api-054) `GET /v1/mobile/admin/material-taminotchilar` · [API-055](../http/part-03.md#api-055) `POST /v1/mobile/admin/material-taminotchilar` · [API-057](../http/part-03.md#api-057) `GET /v1/mobile/admin/material-taminotchilar/detail` · [API-058](../http/part-03.md#api-058) `PUT /v1/mobile/admin/material-taminotchilar/item-groups` · [API-059](../http/part-03.md#api-059) `PUT /v1/mobile/admin/material-taminotchilar/phone` · [API-056](../http/part-03.md#api-056) `POST /v1/mobile/admin/material-taminotchilar/code/regenerate`
- **V2 yo‘li tasdiqlanmagan** [API-054](../http/part-03.md#api-054)
- **ERP tekshiruvi** [`create_material_taminotchi`:5](../../../src/core/admin/service/mutations/material_taminotchilar.rs#L5) · [`update_material_taminotchi_item_groups`:96](../../../src/core/admin/service/mutations/material_taminotchilar.rs#L96) · [`ensure_system_role_assignment_uses_native_principal`:283](../../../src/core/admin/service/roles.rs#L283) · [`expand_item_groups_with_descendants`:304](../../../src/core/admin/service/roles.rs#L304)
- **Tranzaksiya belgilari** [`ON CONFLICT`:303](../../../src/db/postgres_auth.rs#L303) · [`commit`:311](../../../src/db/postgres_auth.rs#L311)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_auth_accounts`](../db/part-01.md#db-011) | [`INSERT`:302](../../../src/db/postgres_auth.rs#L302) · [`SELECT`:317](../../../src/db/postgres_auth.rs#L317) |
| [`mini_auth_code_vault`](../db/part-01.md#db-013) | [`INSERT`:212](../../../src/db/postgres_auth.rs#L212) · [`SELECT`:317](../../../src/db/postgres_auth.rs#L317) |

**Boshqa murojaatlar** [BR-ACCESS-014](../rules/access.md#br-access-014) · [BR-CATALOG-001](../rules/catalog.md#br-catalog-001) · [BR-CATALOG-006](../rules/catalog.md#br-catalog-006)

## BR-ACCESS-013

[BR-ACCESS-013](../rules/access.md#br-access-013) Ishlab chiqarish hisobiga kirish · ERP asosiy · [Test](../coverage/access.md#br-access-013)

- **Ijrochi va qaytarish** Tayyorlov ishchisi master hisobini meros qilib olmaydi. Kirish muvaffaqiyatli bo‘lsa ham oldingi smena ishini davom ettirish uchun tegishli domen sharti qoladi.
- **Takror va parallel amal** Kirish vaqtida ishchi holati o‘zgarsa ikkinchi tekshiruv yangi loginni bekor qilishi mumkin. Keyingi maydonlarni yig‘ishdagi xato hamma oldingi yozuvni qaytargani tasdiqlanmagan.
- **V2 konteksti** [`AppRoutes.login`](../navigation.md#route-login)
- **V2 holati yoki taqdimot** [`setSession`:235](../../../../accord_mobile_v2/lib/src/core/session/state/app_session.dart#L235)
- **So‘rov va qabul** [API-232](../http/part-10.md#api-232) `POST /v1/mobile/auth/login`
- **ERP tekshiruvi** [`login_preparation_worker`:8](../../../src/core/auth/service/worker_login.rs#L8) · [`create`:74](../../../src/core/session/manager.rs#L74) · [`put`:103](../../../src/core/session/store/lmdb.rs#L103) · [`put`:134](../../../src/core/session/store/json.rs#L134)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_auth_accounts`](../db/part-01.md#db-011) | [`SELECT`:376](../../../src/db/postgres_auth.rs#L376) |
| [`mini_auth_builtin_identities`](../db/part-01.md#db-012) | [`SELECT`:187](../../../src/db/postgres_auth.rs#L187) |
| [`mini_preparation_worker_credentials`](../db/part-07.md#db-089) | [`SELECT`:159](../../../src/db/postgres_preparation/worker_credentials.rs#L159) · [`UPDATE`:189](../../../src/db/postgres_preparation/worker_credentials.rs#L189) |
| [`mini_workers`](../db/part-14.md#db-174) | [`SELECT`:160](../../../src/db/postgres_preparation/worker_credentials.rs#L160) |

**Boshqa murojaatlar** [BR-ACCESS-016](../rules/access.md#br-access-016)

## BR-ACCESS-014

[BR-ACCESS-014](../rules/access.md#br-access-014) Profil va tayinlovni yangilash · ERP + V2 · [Test](../coverage/access.md#br-access-014)

- **Ijrochi va qaytarish** A1 uchun boshlangan profil javobi A2 ga yozilmaydi. Profilni yangilash oldin rad etilgan domen amalini avtomatik davom ettirmaydi.
- **Takror va parallel amal** Sessiya hali borligi va muddati qayta tekshiriladi. Faqat apparat o‘zgarishiga qaralgan yangilashda boshqa profil maydonlari o‘zgargani yetmaydi. Shu sabab amaldagi assignmentni ham solishtiring.
- **V2 konteksti** [`AppRoutes.profile`](../navigation.md#route-profile)
- **V2 holati yoki taqdimot** [`updateProfile`:288](../../../../accord_mobile_v2/lib/src/core/session/state/app_session.dart#L288)
- **So‘rov va qabul** [API-334](../http/part-14.md#api-334) `GET /v1/mobile/profile` · [API-249](../http/part-11.md#api-249) `GET /v1/mobile/me`
- **V2 yo‘li tasdiqlanmagan** [API-249](../http/part-11.md#api-249)
- **ERP tekshiruvi** [`update`:186](../../../src/core/session/manager.rs#L186) · [`update`:202](../../../src/core/session/manager.rs#L202) · [`put`:134](../../../src/core/session/store/json.rs#L134) · [`put`:103](../../../src/core/session/store/lmdb.rs#L103)

**Boshqa murojaatlar** [BR-ACCESS-015](../rules/access.md#br-access-015)

## BR-ACCESS-015

[BR-ACCESS-015](../rules/access.md#br-access-015) Sessiya muddatini va bekor qilinishini tekshirish · ERP alohida · [Test](../coverage/access.md#br-access-015)

- **Ijrochi va qaytarish** Blokni yechish uchun ruxsatli boshqaruvchi holatni o‘zgartiradi. Xodim yangi login olishi kerak bo‘lishi mumkin. Ish joyidagi navbatga qaytish boshqa amal.
- **Takror va parallel amal** Muddat tekshiruvi vaqtida yozuv yangilansa eski o‘qish bilan yangi yozuvni o‘chirishdan himoya bor. Profil holatini saqlash va bir nechta sessiyani bekor qilish bir butun yozuv sifatida tasdiqlanmagan.
- **V2 konteksti** [`AppRoutes.profile`](../navigation.md#route-profile)
- **Kirish** Mustaqil HTTP yo‘li ajratilmadi.
- **ERP tekshiruvi** [`is_expired`:44](../../../src/core/session/models.rs#L44) · [`get`:85](../../../src/core/session/manager.rs#L85) · [`require_unexpired`:125](../../../src/core/session/manager.rs#L125) · [`delete_for_principal`:160](../../../src/core/session/manager.rs#L160)
- **Tranzaksiya belgilari** [`ON CONFLICT`:303](../../../src/db/postgres_auth.rs#L303) · [`commit`:311](../../../src/db/postgres_auth.rs#L311)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_auth_accounts`](../db/part-01.md#db-011) | [`SELECT`:251](../../../src/db/postgres_auth.rs#L251) · [`INSERT`:302](../../../src/db/postgres_auth.rs#L302) |
| [`mini_auth_code_vault`](../db/part-01.md#db-013) | [`INSERT`:212](../../../src/db/postgres_auth.rs#L212) |

**Boshqa murojaatlar** [BR-ACCESS-016](../rules/access.md#br-access-016)

## BR-ACCESS-016

[BR-ACCESS-016](../rules/access.md#br-access-016) Hisobdan chiqish · ERP asosiy · [Test](../coverage/access.md#br-access-016)

- **Ijrochi va qaytarish** Tanlangan hisobdan chiqish saqlangan boshqa hisobni ish egasiga aylantirmaydi. Shu hisob bilan qaytish uchun serverdagi login holati alohida tekshiriladi.
- **Takror va parallel amal** Ilovadagi navbat bir saqlagichdagi hisob almashuvi va chiqishni tartiblaydi. Aloqa uzilganda lokal natija masofadagi token o‘chirilganini tasdiqlamaydi. Keyingi so‘rov eski tokenni qayta tekshiradi.
- **V2 konteksti** [`AppRoutes.profile`](../navigation.md#route-profile)
- **V2 holati yoki taqdimot** [`_clearMemoryPreservingLegacySession`:317](../../../../accord_mobile_v2/lib/src/core/session/state/app_session.dart#L317) · [`logoutCurrent`:88](../../../../accord_mobile_v2/lib/src/core/session/accounts/account_switch_controller.dart#L88) · [`logoutCurrent`:110](../../../../accord_mobile_v2/lib/src/core/session/accounts/account_switch_controller.dart#L110)
- **So‘rov va qabul** [API-233](../http/part-10.md#api-233) `POST /v1/mobile/auth/logout`
- **ERP tekshiruvi** [`delete`:149](../../../src/core/session/manager.rs#L149) · [`delete_record`:155](../../../src/core/session/manager.rs#L155) · [`delete`:112](../../../src/core/session/store/lmdb.rs#L112) · [`delete`:144](../../../src/core/session/store/json.rs#L144)

**Boshqa murojaatlar** [BR-SYNC-013](../rules/sync.md#br-sync-013)
