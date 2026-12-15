# Uskuna va xodim · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-machine) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/machine.md) · [Kirish va SQL](../trace/machine.md) · [Sinovlar](../coverage/machine.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-MACHINE-001

[BR-MACHINE-001](../rules/machine.md#br-machine-001) Uskuna doirasini olish · ERP asosiy · [Test](../coverage/machine.md#br-machine-001)

- **Ijrochi va qaytarish** Ayni uskunada master doirasi faollikdan, aparatchiniki shaxsiy tayinlovdan keladi. Bir xodimga uskunani berish boshqa xodimdan uni olib tashlashni anglatmaydi.
- **Takror va parallel amal** Har yangi tekshiruv hozirgi ro‘yxatga bog‘liq. Oldin olingan tab yoki eski customer tayinlovi yaqin oradagi yozish vakolatini kafolatlamaydi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue) · [`AppRoutes.adminApparatusSettings`](../navigation.md#route-adminapparatussettings)
- **So‘rov va qabul** [API-412](../http/part-18.md#api-412) `GET /v1/mobile/rezka-master/workers` · [API-156](../http/part-07.md#api-156) `GET /v1/mobile/admin/production-maps/sequence`
- **ERP tekshiruvi** [`principal_assigned_apparatus`:193](../../../src/core/admin/service/roles.rs#L193) · [`principal_assignment`:273](../../../src/core/admin/service/roles.rs#L273)

**Boshqa murojaatlar** [BR-ACCESS-001](../rules/access.md#br-access-001) · [BR-ACCESS-013](../rules/access.md#br-access-013) · [BR-MACHINE-007](../rules/machine.md#br-machine-007) · [BR-QUEUE-003](../rules/queue.md#br-queue-003) · [BR-RUN-001](../rules/run.md#br-run-001) · [BR-MAP-011](../rules/map.md#br-map-011) · [BR-MATERIAL-007](../rules/material.md#br-material-007) · [BR-HISTORY-008](../rules/history.md#br-history-008) · [BR-TRAIN-001](../rules/train.md#br-train-001)

## BR-MACHINE-002

[BR-MACHINE-002](../rules/machine.md#br-machine-002) Kesuvchini biriktirish · ERP + V2 · [Test](../coverage/machine.md#br-machine-002)

- **Ijrochi va qaytarish** Master kesuvchining faqat kesish uskunalarini boshqaradi. A dan B ga o‘tkazib yana A ga qaytarish uchun B dagi joriy tanlov va shu ishchining ochiq ishi tekshiriladi.
- **Takror va parallel amal** Bir ERP service ichidagi umumiy qulf va Start resurslari o‘zaro kutadi. Qulf mexanizmi sinalgan. Ikki HTTP so‘rovi, alohida jarayonlar va [BR-ACCESS-008](../rules/access.md#br-access-008) ning umumiy PUT yo‘li shu test bilan yopilmagan.
- **V2 konteksti** [`AppRoutes.adminWorkerSettings`](../navigation.md#route-adminworkersettings)
- **V2 holati yoki taqdimot** [`_saveWorkerApparatus`:189](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart#L189)
- **So‘rov va qabul** [API-412](../http/part-18.md#api-412) `GET /v1/mobile/rezka-master/workers` · [API-413](../http/part-18.md#api-413) `PUT /v1/mobile/rezka-master/workers`
- **ERP tekshiruvi** [`queue_action_guard`:91](../../../src/core/production_map/service_parts/resolve_canonical_apparatus.rs#L91) · [`scoped`:51](../../../src/core/production_map/service_mutation_guard.rs#L51) · [`queue_progress_action_guard`:171](../../../src/core/production_map/service_parts/resolve_canonical_apparatus.rs#L171)

**Boshqa murojaatlar** [BR-ACCESS-008](../rules/access.md#br-access-008) · [BR-SYNC-002](../rules/sync.md#br-sync-002) · [BR-STOCK-011](../rules/stock.md#br-stock-011)

## BR-MACHINE-003

[BR-MACHINE-003](../rules/machine.md#br-machine-003) Rezka parametrlarini saqlash · ERP asosiy · [Test](../coverage/machine.md#br-machine-003)

- **Ijrochi va qaytarish** Ikki master bitta buyurtmaning umumiy parametrini tahrirlaydi. Avvalgi qiymatga qaytish uchun yangi so‘rov kerak. Tarixiy nettoni yangidan chiqarishda [BR-CALC-001](../rules/calc.md#br-calc-001) manbasini tekshiring.
- **Takror va parallel amal** Birinchi master kerakli juftlikni saqlagan bo‘lsa ikkinchisining bir xil takrori ruxsatli. Boshqa qiymat uchun eski previous bilan yozish bloklanadi. Bu ikki parametr o‘zgarishi [BR-CANCEL-002](../rules/cancel.md#br-cancel-002) da istisno.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **V2 holati yoki taqdimot** [`_saveRezkaOrderOptions`:35](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/order_helpers.dart#L35)
- **So‘rov va qabul** [API-408](../http/part-17.md#api-408) `GET /v1/mobile/rezka-master/order-settings` · [API-409](../http/part-18.md#api-409) `PUT /v1/mobile/rezka-master/order-settings`
- **ERP tekshiruvi** [`includes_bobina_in_output_net`:78](../../../src/core/production_map/catalog/definition.rs#L78)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_production_maps`](../db/part-08.md#db-093) | [`DDL`:139](../../../migrations/postgres/0001_mini_erp_foundation.sql#L139) |

**Boshqa murojaatlar** [BR-MACHINE-004](../rules/machine.md#br-machine-004) · [BR-CANCEL-002](../rules/cancel.md#br-cancel-002)

## BR-MACHINE-004

[BR-MACHINE-004](../rules/machine.md#br-machine-004) Bosma tomonini tanlash · ERP + V2 · [Test](../coverage/machine.md#br-machine-004)

- **Ijrochi va qaytarish** Yozuvchi master uchun maqsad buyurtmadagi mos bosqich bilan chegaralangan. Oldingi tomonni qayta tanlash ham amaldagi qiymat bilan solishtiriladi.
- **Takror va parallel amal** Order va satr qulfidan keyin ayni so‘ralgan qiymatga moslik qabul qilinadi. Begona yangi qiymatga eski previous bilan yozib bo‘lmaydi. Andoza mos bo‘lsa xarita bilan birga saqlanadi.
- **V2 konteksti** [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders)
- **V2 holati yoki taqdimot** [`_confirmChange`:1296](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/module_pages.dart#L1296)
- **So‘rov va qabul** [API-411](../http/part-18.md#api-411) `PUT /v1/mobile/rezka-master/print-side`
- **ERP tekshiruvi** [`validate_print_side_update`:60](../../../src/core/production_map/catalog/definition.rs#L60) · [`set_order_print_side`:303](../../../src/core/production_map/catalog/service_parts/next_order_number.rs#L303)
- **Tranzaksiya belgilari** [`BEGIN`:8](../../../src/db/postgres_production_map_trait_impl_parts/postgres_map_catalog.rs#L8) · [`FOR UPDATE`:13](../../../src/db/postgres_production_map_trait_impl_parts/postgres_map_catalog.rs#L13) · [`COMMIT`:31](../../../src/db/postgres_production_map_trait_impl_parts/postgres_map_catalog.rs#L31)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_orders`](../db/part-05.md#db-059) | [`SELECT`:12](../../../src/db/postgres_production_map_trait_impl_parts/postgres_map_catalog.rs#L12) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:12](../../../src/db/postgres_production_map_trait_impl_parts/postgres_map_catalog.rs#L12) · [`UPDATE`:21](../../../src/db/postgres_production_map_trait_impl_parts/postgres_map_catalog.rs#L21) |

**Boshqa murojaatlar** [BR-PLAN-009](../rules/plan.md#br-plan-009)

## BR-MACHINE-005

[BR-MACHINE-005](../rules/machine.md#br-machine-005) Laminatsiya yorliqlarini sozlash · ERP asosiy · [Test](../coverage/machine.md#br-machine-005)

- **Ijrochi va qaytarish** Bu bitta umumiy sozlama. O‘quvchi rol maydonlarni ko‘rishi mumkin, uni o‘zgartirish esa boshqaruv vakolatini talab qiladi. Teskari qiymat ham shu PUT orqali yoziladi.
- **Takror va parallel amal** Turli kalitlar qisman yangilansa yuborilmagan kalit COALESCE orqali joriy qiymatini oladi. Ikkala xodim bir kalitni yozsa bu so‘rovda oldingi qiymatni taqqoslaydigan mezon yo‘q.
- **V2 konteksti** [`AppRoutes.adminAdditionalSettings`](../navigation.md#route-adminadditionalsettings)
- **So‘rov va qabul** [API-086](../http/part-04.md#api-086) `GET /v1/mobile/admin/production-maps/lamination-settings` · [API-087](../http/part-04.md#api-087) `PUT /v1/mobile/admin/production-maps/lamination-settings`
- **ERP tekshiruvi** [`update_lamination_label_settings`:347](../../../src/core/production_map/layer_remainder.rs#L347)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_lamination_settings`](../db/part-04.md#db-041) | [`UPDATE`:33](../../../src/db/postgres_production_map/lamination_settings.rs#L33) |

## BR-MACHINE-006

[BR-MACHINE-006](../rules/machine.md#br-machine-006) Ishchi guruhini tuzish yoki qayta nomlash · ERP asosiy · [Test](../coverage/machine.md#br-machine-006)

- **Ijrochi va qaytarish** Guruhdan chiqarish bilan ishchi profilini o‘chirish alohida jarayonlar. Boshqa guruhga o‘tishda bandlik, yangi nomda esa guruh kaliti tekshiriladi.
- **Takror va parallel amal** Guruh yozuvi va deaktivatsiya bitta PostgreSQL maslahat qulfidan foydalanadi. Qulfdan keyin eski guruhlar qayta o‘qiladi, a’zolarning faolligi tekshiriladi.
- **V2 konteksti** [`AppRoutes.adminWorkerSettings`](../navigation.md#route-adminworkersettings)
- **So‘rov va qabul** [API-221](../http/part-10.md#api-221) `GET /v1/mobile/admin/worker-groups` · [API-222](../http/part-10.md#api-222) `PUT /v1/mobile/admin/worker-groups`
- **ERP tekshiruvi** [`normalize_input`:7](../../../src/core/worker_groups/normalize.rs#L7) · [`normalize_time`:74](../../../src/core/worker_groups/normalize.rs#L74) · [`apply_worker_group_mutation`:172](../../../src/core/worker_groups.rs#L172)
- **Tranzaksiya belgilari** [`BEGIN`:42](../../../src/db/postgres_worker_group.rs#L42) · [`COMMIT`:53](../../../src/db/postgres_worker_group.rs#L53) · [`ON CONFLICT`:195](../../../src/db/postgres_worker_group.rs#L195) · [`PG_ADVISORY_XACT_LOCK`:74](../../../src/db/postgres_worker_group.rs#L74)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:193](../../../src/db/postgres_worker_group.rs#L193) |
| [`mini_worker_groups`](../db/part-14.md#db-172) | [`INSERT`:190](../../../src/db/postgres_worker_group.rs#L190) |
| [`mini_workers`](../db/part-14.md#db-174) | [`SELECT`:118](../../../src/db/postgres_worker_group.rs#L118) |

**Boshqa murojaatlar** [BR-ACCESS-010](../rules/access.md#br-access-010)

## BR-MACHINE-007

[BR-MACHINE-007](../rules/machine.md#br-machine-007) Uskuna yaratish, tahrirlash va faoliyatini tugatish · ERP asosiy · [Test](../coverage/machine.md#br-machine-007)

- **Ijrochi va qaytarish** Uskunani tark etgan xodim o‘rniga boshqasini biriktirish fizik aktiv ID sini o‘zgartirmaydi. Retire avvalgi revisionlar tarixini saqlaydi. Retired qurilmani oddiy tahrir bilan tiklash yo‘li ko‘rinmadi.
- **Takror va parallel amal** Bir xil ID li qayta yaratish AlreadyExists, eski revision bilan tahrir RevisionConflict beradi. Aktuallik xatosi artefakt va yangi joriy versiyani yozishdan oldin tekshiriladi.
- **V2 konteksti** [`AppRoutes.adminApparatusSettings`](../navigation.md#route-adminapparatussettings) · [`AppRoutes.adminApparatusCreate`](../navigation.md#route-adminapparatuscreate)
- **So‘rov va qabul** [API-001](../http/part-01.md#api-001) `GET /v1/mobile/admin/apparatus` · [API-013](../http/part-01.md#api-013) `GET /v1/mobile/admin/apparatus/options` · [API-002](../http/part-01.md#api-002) `POST /v1/mobile/admin/apparatus` · [API-008](../http/part-01.md#api-008) `GET /v1/mobile/admin/apparatus/{id}` · [API-010](../http/part-01.md#api-010) `PUT /v1/mobile/admin/apparatus/{id}` · [API-009](../http/part-01.md#api-009) `PATCH /v1/mobile/admin/apparatus/{id}` · [API-007](../http/part-01.md#api-007) `DELETE /v1/mobile/admin/apparatus/{id}`
- **V2 yo‘li tasdiqlanmagan** [API-010](../http/part-01.md#api-010) · [API-007](../http/part-01.md#api-007)
- **ERP tekshiruvi** [`materialize_revision`:195](../../../src/core/apparatus_standard/service/repository.rs#L195)
- **Tranzaksiya belgilari** [`BEGIN`:39](../../../src/db/postgres_canonical_apparatus/mutations.rs#L39) · [`PG_ADVISORY_XACT_LOCK`:47](../../../src/db/postgres_canonical_apparatus/mutations.rs#L47) · [`COMMIT`:118](../../../src/db/postgres_canonical_apparatus/mutations.rs#L118) · [`ON CONFLICT`:38](../../../src/db/postgres_canonical_apparatus/projections.rs#L38)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`INSERT`:28](../../../src/db/postgres_canonical_apparatus/projections.rs#L28) |
| [`mini_canonical_apparatus_change_outbox`](../db/part-02.md#db-016) | [`INSERT`:336](../../../src/db/postgres_canonical_apparatus/mutations.rs#L336) |
| [`mini_canonical_apparatus_heads`](../db/part-02.md#db-017) | [`UPDATE`:289](../../../src/db/postgres_canonical_apparatus/mutations.rs#L289) · [`INSERT`:303](../../../src/db/postgres_canonical_apparatus/mutations.rs#L303) |
| [`mini_canonical_apparatus_identities`](../db/part-02.md#db-018) | [`INSERT`:217](../../../src/db/postgres_canonical_apparatus/mutations.rs#L217) |
| [`mini_canonical_apparatus_revisions`](../db/part-02.md#db-019) | [`INSERT`:245](../../../src/db/postgres_canonical_apparatus/mutations.rs#L245) |

**Boshqa murojaatlar** [BR-MACHINE-010](../rules/machine.md#br-machine-010) · [BR-MATERIAL-009](../rules/material.md#br-material-009)

## BR-MACHINE-008

[BR-MACHINE-008](../rules/machine.md#br-machine-008) Uskuna AASX faylini olish va almashtirish · ERP alohida · [Test](../coverage/machine.md#br-machine-008)

- **Ijrochi va qaytarish** Yangi paketni kim yuborishidan qat’i nazar apparat va jismoniy aktiv mos qolishi kerak. Avvalgi paketni qayta yuklash ham yangi import sifatida baholanadi.
- **Takror va parallel amal** Ikki import ayni revisionga tayansa oldingi muvaffaqiyatdan keyin keyingisi eskiradi. Javob yo‘qolsa paketni qayta yuborishdan oldin head, revision va hashni solishtirish mumkin.
- **V2 konteksti** [`AppRoutes.adminApparatusSettings`](../navigation.md#route-adminapparatussettings)
- **So‘rov va qabul** [API-011](../http/part-01.md#api-011) `GET /v1/mobile/admin/apparatus/{id}/aasx` · [API-012](../http/part-01.md#api-012) `POST /v1/mobile/admin/apparatus/{id}/aasx`
- **V2 yo‘li tasdiqlanmagan** [API-011](../http/part-01.md#api-011) · [API-012](../http/part-01.md#api-012)
- **ERP tekshiruvi** [`replace_from_aasx`:232](../../../src/core/apparatus_standard/service/mod.rs#L232) · [`materialize_revision`:214](../../../src/core/apparatus_standard/service/repository.rs#L214)
- **Tranzaksiya belgilari** [`BEGIN`:39](../../../src/db/postgres_canonical_apparatus/mutations.rs#L39) · [`PG_ADVISORY_XACT_LOCK`:47](../../../src/db/postgres_canonical_apparatus/mutations.rs#L47) · [`COMMIT`:118](../../../src/db/postgres_canonical_apparatus/mutations.rs#L118) · [`ON CONFLICT`:38](../../../src/db/postgres_canonical_apparatus/projections.rs#L38)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`INSERT`:28](../../../src/db/postgres_canonical_apparatus/projections.rs#L28) |
| [`mini_canonical_apparatus_change_outbox`](../db/part-02.md#db-016) | [`INSERT`:336](../../../src/db/postgres_canonical_apparatus/mutations.rs#L336) |
| [`mini_canonical_apparatus_revisions`](../db/part-02.md#db-019) | [`INSERT`:245](../../../src/db/postgres_canonical_apparatus/mutations.rs#L245) |

## BR-MACHINE-009

[BR-MACHINE-009](../rules/machine.md#br-machine-009) Apparatlar to‘plamini boshqarish · ERP asosiy · [Test](../coverage/machine.md#br-machine-009)

- **Ijrochi va qaytarish** To‘plamni olib tashlash a’zolarning uskunalar katalogidagi tarixini o‘chirmaydi. Boshqa boshqaruvchi qayta tarkib tuzsa joriy revision zarur.
- **Takror va parallel amal** Yangilash va o‘chirishda ID va revision birga tekshiriladi. Mos satr bo‘lmasa tarkib almashtirilmaydi. Bitta so‘rovdagi takror ID bilan ikkita takroriy so‘rovni ajrating.
- **V2 konteksti** [`AppRoutes.adminApparatusGroups`](../navigation.md#route-adminapparatusgroups)
- **So‘rov va qabul** [API-003](../http/part-01.md#api-003) `GET /v1/mobile/admin/apparatus-collections` · [API-004](../http/part-01.md#api-004) `POST /v1/mobile/admin/apparatus-collections` · [API-006](../http/part-01.md#api-006) `PUT /v1/mobile/admin/apparatus-collections/{id}` · [API-005](../http/part-01.md#api-005) `DELETE /v1/mobile/admin/apparatus-collections/{id}`
- **ERP tekshiruvi** [`resolve_apparatus`:152](../../../src/core/apparatus_collections.rs#L152)
- **Tranzaksiya belgilari** [`BEGIN`:112](../../../src/db/postgres_apparatus_collection.rs#L112) · [`COMMIT`:141](../../../src/db/postgres_apparatus_collection.rs#L141)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus_collection_members`](../db/part-01.md#db-004) | [`DELETE`:133](../../../src/db/postgres_apparatus_collection.rs#L133) |
| [`mini_apparatus_collections`](../db/part-01.md#db-005) | [`UPDATE`:116](../../../src/db/postgres_apparatus_collection.rs#L116) · [`DELETE`:168](../../../src/db/postgres_apparatus_collection.rs#L168) · [`DDL`:1](../../../migrations/postgres/0075_apparatus_collections.sql#L1) |

## BR-MACHINE-010

[BR-MACHINE-010](../rules/machine.md#br-machine-010) Ishlab chiqarish joyini apparatga bog‘lash · ERP asosiy · [Test](../coverage/machine.md#br-machine-010)

- **Ijrochi va qaytarish** Bo‘sh tarkib orqali bog‘lanish yechiladi. Bu yerda xodimning apparat doirasi ham, ombor aktivining joyi ham o‘zgarmaydi.
- **Takror va parallel amal** Almashtirishda joy yangilanadi, eski linklar o‘chiriladi va yangi tarkib bitta tranzaksiyada yoziladi. UPDATE shartida joy ID si bor, oldingi tarkib versiyasi yo‘q.
- **V2 konteksti** [`AppRoutes.adminFactoryLocations`](../navigation.md#route-adminfactorylocations)
- **So‘rov va qabul** [API-027](../http/part-02.md#api-027) `GET /v1/mobile/admin/factory-locations` · [API-028](../http/part-02.md#api-028) `POST /v1/mobile/admin/factory-locations` · [API-029](../http/part-02.md#api-029) `PUT /v1/mobile/admin/factory-locations/{id}` · [API-030](../http/part-02.md#api-030) `PUT /v1/mobile/admin/factory-locations/{id}/apparatus`
- **ERP tekshiruvi** [`update`:110](../../../src/core/factory_locations_parts/part_01.rs#L110) · [`resolve_apparatus`:163](../../../src/core/factory_locations_parts/part_01.rs#L163)
- **Tranzaksiya belgilari** [`BEGIN`:97](../../../src/db/postgres_factory_location.rs#L97) · [`COMMIT`:122](../../../src/db/postgres_factory_location.rs#L122)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_factory_location_apparatus_links`](../db/part-02.md#db-025) | [`DELETE`:114](../../../src/db/postgres_factory_location.rs#L114) |
| [`mini_factory_locations`](../db/part-02.md#db-026) | [`UPDATE`:101](../../../src/db/postgres_factory_location.rs#L101) |

## BR-MACHINE-011

[BR-MACHINE-011](../rules/machine.md#br-machine-011) Zavod xaritasi obyektini bog‘lash · V2 · [Test](../coverage/machine.md#br-machine-011)

- **Ijrochi va qaytarish** Obyekt oldin boshqa apparatga bog‘langan bo‘lsa ikkinchi foydalanuvchi undan yangi nishon sifatida foydalana olmaydi. Obyektni yechish va apparatni retire qilish turlicha.
- **Takror va parallel amal** Aynan bir maqsadga takror yozuv yuborilmaydi. Parallel tahrirda boshqa maydon o‘zgargan bo‘lsa bir marta takrorlash mumkin. O‘zgargan joylashuv ustidan yozilmaydi.
- **V2 konteksti** [`AppRoutes.adminFactoryMap`](../navigation.md#route-adminfactorymap)
- **V2 holati yoki taqdimot** [`initState`:68](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_factory_map_screen_helpers_part_01.dart#L68) · [`FactoryMapBindings`:19](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_bindings.dart#L19) · [`save`:105](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_bindings.dart#L105)
- **So‘rov va qabul** [API-001](../http/part-01.md#api-001) `GET /v1/mobile/admin/apparatus` · [API-008](../http/part-01.md#api-008) `GET /v1/mobile/admin/apparatus/{id}` · [API-009](../http/part-01.md#api-009) `PATCH /v1/mobile/admin/apparatus/{id}`
- **ERP tekshiruvi** [`materialize_revision`:195](../../../src/core/apparatus_standard/service/repository.rs#L195)
- **Tranzaksiya belgilari** [`BEGIN`:39](../../../src/db/postgres_canonical_apparatus/mutations.rs#L39) · [`PG_ADVISORY_XACT_LOCK`:47](../../../src/db/postgres_canonical_apparatus/mutations.rs#L47) · [`COMMIT`:118](../../../src/db/postgres_canonical_apparatus/mutations.rs#L118) · [`ON CONFLICT`:38](../../../src/db/postgres_canonical_apparatus/projections.rs#L38)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`INSERT`:28](../../../src/db/postgres_canonical_apparatus/projections.rs#L28) |
| [`mini_canonical_apparatus_change_outbox`](../db/part-02.md#db-016) | [`INSERT`:336](../../../src/db/postgres_canonical_apparatus/mutations.rs#L336) |
| [`mini_canonical_apparatus_revisions`](../db/part-02.md#db-019) | [`INSERT`:245](../../../src/db/postgres_canonical_apparatus/mutations.rs#L245) |

## BR-MACHINE-012

[BR-MACHINE-012](../rules/machine.md#br-machine-012) Zavod xaritasida rulonni sanash · V2 · [Test](../coverage/machine.md#br-machine-012)

- **Ijrochi va qaytarish** Sanash joriy hisobga ko‘rinadigan joylarga tegishli. Ikki hisob uchun turli son chiqishi o‘zicha qoldiq buzilganini anglatmaydi. Qaytarish haqiqiy inventar harakati bilan amalga oshadi.
- **Takror va parallel amal** Bir fizik aktiv takror sahifalarga tushsa takror sanalmasligi tekshiriladi. Hisoblash paytida yangi xabar kelgan eski natija yangilangan qiymat o‘rniga qo‘yilmaydi.
- **V2 konteksti** [`AppRoutes.adminFactoryMap`](../navigation.md#route-adminfactorymap)
- **V2 holati yoki taqdimot** [`initState`:72](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_factory_map_screen_helpers_part_01.dart#L72) · [`FactoryMapStock`:23](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_stock.dart#L23) · [`freshness`:36](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_stock.dart#L36) · [`refresh`:129](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_stock.dart#L129) · [`isRoll`:253](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_stock.dart#L253) · [`stateRollInventory`:275](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_stock.dart#L275)
- **So‘rov va qabul** [API-033](../http/part-02.md#api-033) `GET /v1/mobile/admin/inventory/locations` · [API-031](../http/part-02.md#api-031) `GET /v1/mobile/admin/inventory/assets` · [API-045](../http/part-02.md#api-045) `GET /v1/mobile/admin/items` · [API-044](../http/part-02.md#api-044) `GET /v1/mobile/admin/item-groups/tree` · [API-219](../http/part-10.md#api-219) `GET /v1/mobile/admin/warehouses/live`

## BR-MACHINE-013

[BR-MACHINE-013](../rules/machine.md#br-machine-013) Xaritada apparat tayyorligini ko‘rsatish · V2 · [Test](../coverage/machine.md#br-machine-013)

- **Ijrochi va qaytarish** Rang yoki filtrlash xodimni ishga tayinlamaydi. Nazorat mos kelganda ham amaliy ruxsatni o‘sha foydalanuvchining queue so‘rovi oladi.
- **Takror va parallel amal** Bir xil nusxani qayta hisoblash navbatga yozmaydi. Bir apparatning bir necha bosqichi bir paytda ko‘rinsa nazoratni aynan shu bosqich yoki muqobil guruh bilan solishtirish kerak.
- **V2 konteksti** [`AppRoutes.adminFactoryMap`](../navigation.md#route-adminfactorymap)
- **V2 holati yoki taqdimot** [`payload`:125](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_live.dart#L125) · [`build`:214](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_factory_map_screen_models_part_02.dart#L214) · [`productionQueueDisplayStatus`:61](../../../../accord_mobile_v2/lib/src/features/production/logic/factory_map_status.dart#L61) · [`productionMapStageDisplayStatus`:206](../../../../accord_mobile_v2/lib/src/features/production/logic/factory_map_status.dart#L206) · [`factoryMapMachineStatus`:273](../../../../accord_mobile_v2/lib/src/features/production/logic/factory_map_status.dart#L273) · [`factoryMapOrderMatchesFilter`:22](../../../../accord_mobile_v2/lib/src/features/admin/logic/factory_map_order_filter.dart#L22)
- **So‘rov va qabul** [API-156](../http/part-07.md#api-156) `GET /v1/mobile/admin/production-maps/sequence` · [API-093](../http/part-04.md#api-093) `GET /v1/mobile/admin/production-maps/live`
