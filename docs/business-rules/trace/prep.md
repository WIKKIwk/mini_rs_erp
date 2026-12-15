# Tayyorlov ishlab chiqarishi · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-prep) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/prep.md) · [Kirish va SQL](../trace/prep.md) · [Sinovlar](../coverage/prep.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-PREP-001

[BR-PREP-001](../rules/prep.md#br-prep-001) Material mas’ulini tayinlash va yechish · ERP asosiy · [Test](../coverage/prep.md#br-prep-001)

- **Ijrochi va qaytarish** Tayinlovdagi master shu vakolatni boshqa masterga berolmaydi. Yechish alohida DELETE, avvalgi yozilgan sarf va receiptlar boshqa shaxsga o‘tmaydi.
- **Takror va parallel amal** POST bir xil rol, ref va materialda nomni yangilaydi. DELETE kodni registrsiz solishtiradi. Ikkinchi DELETE topilmagan yozuvga tushadi. Parallel POST hamda DELETE uchun oxirgi holat ketma-ketlikka bog‘liq.
- **V2 konteksti** [`AppRoutes.adminWorkerSettings`](../navigation.md#route-adminworkersettings)
- **So‘rov va qabul** [API-066](../http/part-03.md#api-066) `GET /v1/mobile/admin/preparation/responsibilities` · [API-067](../http/part-03.md#api-067) `POST /v1/mobile/admin/preparation/responsibilities` · [API-065](../http/part-03.md#api-065) `DELETE /v1/mobile/admin/preparation/responsibilities`
- **ERP tekshiruvi** [`authorize_admin`:78](../../../src/http/handlers/preparation.rs#L78) · [`responsibilities_assign`:266](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L266)
- **Tranzaksiya belgilari** [`ON CONFLICT`:40](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L40)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_material_responsibilities`](../db/part-06.md#db-076) | [`INSERT`:37](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L37) · [`DELETE`:59](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L59) |
| [`mini_system_users`](../db/part-12.md#db-151) | [`SELECT`:23](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L23) |

**Boshqa murojaatlar** [BR-HISTORY-007](../rules/history.md#br-history-007)

## BR-PREP-002

[BR-PREP-002](../rules/prep.md#br-prep-002) Tayyorlov buyurtmasini tanlash · ERP asosiy · [Test](../coverage/prep.md#br-prep-002)

- **Ijrochi va qaytarish** Tizimdagi roli bir xil bo‘lgan boshqa master shu orderni faqat unga mos qatlam bo‘lsa ko‘radi. Buyurtmani ko‘rish sarfni saqlash yoki orderni ochish vakolati emas.
- **Takror va parallel amal** Order massasi, mas’uliyat yoki formula o‘zgarsa hisob qayta olinadi. Live kursori eskirsa ro‘yxatni yangilash kerak. [BR-PREP-014](../rules/prep.md#br-prep-014) kiritilgan massani yozish paytida yana tekshiradi.
- **V2 konteksti** [`AppRoutes.preparation`](../navigation.md#route-preparation)
- **So‘rov va qabul** [API-301](../http/part-13.md#api-301) `GET /v1/mobile/preparation/orders` · [API-302](../http/part-13.md#api-302) `GET /v1/mobile/preparation/orders/{order_id}` · [API-300](../http/part-13.md#api-300) `GET /v1/mobile/preparation/order-materials` · [API-303](../http/part-13.md#api-303) `GET /v1/mobile/preparation/orders/live`
- **ERP tekshiruvi** [`require_preparation_access`:66](../../../src/http/handlers/preparation.rs#L66) · [`enrich`:5](../../../src/http/handlers/preparation/order_estimates.rs#L5)
- **Tranzaksiya belgilari** [`BEGIN`:254](../../../src/db/postgres_preparation/orders.rs#L254) · [`COMMIT`:268](../../../src/db/postgres_preparation/orders.rs#L268)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:172](../../../src/db/postgres_preparation/orders.rs#L172) |
| [`mini_order_products`](../db/part-05.md#db-056) | [`SELECT`:146](../../../src/db/postgres_preparation/orders.rs#L146) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:170](../../../src/db/postgres_preparation/orders.rs#L170) |
| [`mini_preparation_material_responsibilities`](../db/part-06.md#db-076) | [`SELECT`:98](../../../src/db/postgres_preparation/orders.rs#L98) |
| [`mini_print_preflight_holds`](../db/part-07.md#db-090) | [`SELECT`:174](../../../src/db/postgres_preparation/orders.rs#L174) |
| [`mini_production_map_nodes`](../db/part-08.md#db-092) | [`SELECT`:179](../../../src/db/postgres_preparation/orders.rs#L179) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:177](../../../src/db/postgres_preparation/orders.rs#L177) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:176](../../../src/db/postgres_preparation/orders.rs#L176) |
| [`mini_queue_sequences`](../db/part-10.md#db-126) | [`SELECT`:113](../../../src/db/postgres_preparation/orders.rs#L113) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:171](../../../src/db/postgres_preparation/orders.rs#L171) |
| [`mini_quick_order_templates`](../db/part-10.md#db-129) | [`SELECT`:157](../../../src/db/postgres_preparation/orders.rs#L157) |
| [`mini_stage_order_controls`](../db/part-12.md#db-150) | [`SELECT`:173](../../../src/db/postgres_preparation/orders.rs#L173) |

## BR-PREP-003

[BR-PREP-003](../rules/prep.md#br-prep-003) Apparat sozlamasini saqlash · ERP asosiy · [Test](../coverage/prep.md#br-prep-003)

- **Ijrochi va qaytarish** owner_ref boshqa master sozlamasini ajratadi. Xodimga apparat tanlash alohida [BR-PREP-006](../rules/prep.md#br-prep-006). Avvalgi sozlamani qaytarish yangi yozish so‘rovidir.
- **Takror va parallel amal** PG owner_ref to‘qnashuvida mavjud JSON bilan yangi maydonlarni birlashtiradi. Ayni maydon uchun keyingi yozuv ustun kelishi mumkin. Eski bitta en va yangi diapazon o‘rtasida alohida shart bor.
- **V2 konteksti** [`AppRoutes.preparationApparatusWorkers`](../navigation.md#route-preparationapparatusworkers)
- **So‘rov va qabul** [API-253](../http/part-11.md#api-253) `GET /v1/mobile/preparation/apparatus-settings` · [API-255](../http/part-11.md#api-255) `PUT /v1/mobile/preparation/apparatus-settings` · [API-254](../http/part-11.md#api-254) `PATCH /v1/mobile/preparation/apparatus-settings`
- **ERP tekshiruvi** [`validate_and_normalize`:57](../../../src/core/preparation_parts/apparatus_settings.rs#L57)
- **Tranzaksiya belgilari** [`ON CONFLICT`:31](../../../src/db/postgres_preparation/apparatus_settings.rs#L31)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_apparatus_settings`](../db/part-06.md#db-068) | [`INSERT`:29](../../../src/db/postgres_preparation/apparatus_settings.rs#L29) |

**Boshqa murojaatlar** [BR-CUT-012](../rules/cut.md#br-cut-012)

## BR-PREP-004

[BR-PREP-004](../rules/prep.md#br-prep-004) Ishchi ochish va tahrirlash · ERP asosiy · [Test](../coverage/prep.md#br-prep-004)

- **Ijrochi va qaytarish** Boshqa masterning ayni request_id si boshqa worker ID ga kiradi. Tahrir hozirgi a’zolikka bog‘liq. Jamoa almashtirish va login berish alohida amallar.
- **Takror va parallel amal** Bir xil ID da oldingi worker faol, preparation_only hamda ayni jamoa, ism va darajaga mos bo‘lishi kerak. Yangi nusxa qo‘shilmaydi. Tahrirda jamoa va faol worker qulflanadi.
- **V2 konteksti** [`AppRoutes.preparationWorkers`](../navigation.md#route-preparationworkers)
- **So‘rov va qabul** [API-326](../http/part-14.md#api-326) `GET /v1/mobile/preparation/workers` · [API-327](../http/part-14.md#api-327) `POST /v1/mobile/preparation/workers` · [API-328](../http/part-14.md#api-328) `PATCH /v1/mobile/preparation/workers/{worker_id}`
- **ERP tekshiruvi** [`create_worker`:184](../../../src/http/handlers/preparation/apparatus_settings.rs#L184)
- **Tranzaksiya belgilari** [`BEGIN`:171](../../../src/db/postgres_preparation/workers.rs#L171) · [`ON CONFLICT`:178](../../../src/db/postgres_preparation/workers.rs#L178) · [`COMMIT`:204](../../../src/db/postgres_preparation/workers.rs#L204) · [`Faol ishchi FOR UPDATE`:502](../../../src/db/postgres_preparation/workers.rs#L502) · [`Jamoa FOR SHARE`:475](../../../src/db/postgres_preparation/workers.rs#L475)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_team_memberships`](../db/part-07.md#db-086) | [`SELECT`:191](../../../src/db/postgres_preparation/workers.rs#L191) · [`UPDATE`:253](../../../src/db/postgres_preparation/workers.rs#L253) |
| [`mini_workers`](../db/part-14.md#db-174) | [`INSERT`:175](../../../src/db/postgres_preparation/workers.rs#L175) · [`SELECT`:190](../../../src/db/postgres_preparation/workers.rs#L190) · [`UPDATE`:241](../../../src/db/postgres_preparation/workers.rs#L241) |

## BR-PREP-005

[BR-PREP-005](../rules/prep.md#br-prep-005) Ishchi loginini boshqarish · ERP asosiy · [Test](../coverage/prep.md#br-prep-005)

- **Ijrochi va qaytarish** Master almashganda joriy a’zolikning o‘zi yetmaydi. Telefonni qaytarib yozish avvalgi kodni qaytarmaydi. Ishchi boshqa shaxsning kodini boshqara olmaydi.
- **Takror va parallel amal** Jamoa o‘qish va worker yozish uchun qulflanadi. Telefon o‘zgarmasa credential qayta yaratilmaydi. Kod saqlanishi va sessiyalar bekor bo‘lishini ikkita alohida natija sifatida tekshiring.
- **V2 konteksti** [`AppRoutes.preparationWorkers`](../navigation.md#route-preparationworkers)
- **So‘rov va qabul** [API-330](../http/part-14.md#api-330) `GET /v1/mobile/preparation/workers/{worker_id}/login` · [API-331](../http/part-14.md#api-331) `PATCH /v1/mobile/preparation/workers/{worker_id}/login`
- **ERP tekshiruvi** [`worker_login_profile`:26](../../../src/http/handlers/preparation/worker_login.rs#L26) · [`change_worker_login`:56](../../../src/http/handlers/preparation/worker_login.rs#L56) · [`change_worker_login`:88](../../../src/http/handlers/preparation/worker_login.rs#L88)
- **Tranzaksiya belgilari** [`BEGIN`:58](../../../src/db/postgres_preparation/worker_credentials.rs#L58) · [`ON CONFLICT`:89](../../../src/db/postgres_preparation/worker_credentials.rs#L89) · [`COMMIT`:146](../../../src/db/postgres_preparation/worker_credentials.rs#L146) · [`Faol ishchi FOR UPDATE`:502](../../../src/db/postgres_preparation/workers.rs#L502) · [`Jamoa FOR SHARE`:475](../../../src/db/postgres_preparation/workers.rs#L475)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_team_memberships`](../db/part-07.md#db-086) | [`SELECT`:68](../../../src/db/postgres_preparation/worker_credentials.rs#L68) |
| [`mini_preparation_worker_credentials`](../db/part-07.md#db-089) | [`SELECT`:70](../../../src/db/postgres_preparation/worker_credentials.rs#L70) · [`INSERT`:88](../../../src/db/postgres_preparation/worker_credentials.rs#L88) · [`UPDATE`:115](../../../src/db/postgres_preparation/worker_credentials.rs#L115) |
| [`mini_workers`](../db/part-14.md#db-174) | [`SELECT`:67](../../../src/db/postgres_preparation/worker_credentials.rs#L67) |

**Boshqa murojaatlar** [BR-ACCESS-013](../rules/access.md#br-access-013) · [BR-ACCESS-015](../rules/access.md#br-access-015) · [BR-PREP-004](../rules/prep.md#br-prep-004)

## BR-PREP-006

[BR-PREP-006](../rules/prep.md#br-prep-006) Ishchini kesimga o‘tkazish · ERP asosiy · [Test](../coverage/prep.md#br-prep-006)

- **Ijrochi va qaytarish** Master faol a’zoni sozlaydi. Ishchi qaysi uskuna berilganini o‘qiydi. Qayta tayyorlovga o‘tish ham amaldagi kesim tekshiruvidan o‘tadi.
- **Takror va parallel amal** Ayni tanlov active cutting va yangi Rezka sozlamasini tekshirishdan oldin natijasiz tugaydi. O‘zgarishda team hamda worker qulflangach joriy a’zolik va ish holati ko‘riladi.
- **V2 konteksti** [`AppRoutes.preparationApparatusWorkers`](../navigation.md#route-preparationapparatusworkers)
- **So‘rov va qabul** [API-329](../http/part-14.md#api-329) `PATCH /v1/mobile/preparation/workers/{worker_id}/apparatus` · [API-325](../http/part-14.md#api-325) `GET /v1/mobile/preparation/worker-apparatus`
- **ERP tekshiruvi** [`set_worker_apparatus`:164](../../../src/http/handlers/preparation/apparatus_settings.rs#L164) · [`worker_apparatus`:305](../../../src/http/handlers/preparation/cutting_work.rs#L305)
- **Tranzaksiya belgilari** [`BEGIN`:110](../../../src/db/postgres_preparation/workers.rs#L110) · [`COMMIT`:145](../../../src/db/postgres_preparation/workers.rs#L145) · [`Faol ishchi FOR UPDATE`:502](../../../src/db/postgres_preparation/workers.rs#L502) · [`Jamoa FOR SHARE`:475](../../../src/db/postgres_preparation/workers.rs#L475)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_cutting_jobs`](../db/part-06.md#db-070) | [`SELECT`:399](../../../src/db/postgres_preparation/workers.rs#L399) |
| [`mini_preparation_team_memberships`](../db/part-07.md#db-086) | [`SELECT`:115](../../../src/db/postgres_preparation/workers.rs#L115) · [`UPDATE`:137](../../../src/db/postgres_preparation/workers.rs#L137) |
| [`mini_workers`](../db/part-14.md#db-174) | [`SELECT`:116](../../../src/db/postgres_preparation/workers.rs#L116) |

**Boshqa murojaatlar** [BR-PREP-007](../rules/prep.md#br-prep-007) · [BR-CUT-004](../rules/cut.md#br-cut-004)

## BR-PREP-007

[BR-PREP-007](../rules/prep.md#br-prep-007) Jamoa ishchisi va masterini almashtirish · ERP asosiy · [Test](../coverage/prep.md#br-prep-007)

- **Ijrochi va qaytarish** Bu admin qarori. Jamoa masterining o‘zgarishi boshlovchi started_by ni almashtirmaydi. Ishchini qaytarish ham yangi a’zolik davridir. [BR-PREP-005](../rules/prep.md#br-prep-005).
- **Takror va parallel amal** Hozirgi team va level allaqachon so‘ralgan bo‘lsa expected_team solishtirilmaydi. Boshqa tanlovda joriy holatni qulf ostida kutilgan qiymat bilan solishtirish bor. Master almashtirishda ham ayni nishon oldin taniladi.
- **V2 konteksti** [`AppRoutes.adminWorkerSettings`](../navigation.md#route-adminworkersettings)
- **So‘rov va qabul** [API-062](../http/part-03.md#api-062) `GET /v1/mobile/admin/preparation-teams` · [API-064](../http/part-03.md#api-064) `PUT /v1/mobile/admin/preparation-teams/workers/{worker_id}` · [API-063](../http/part-03.md#api-063) `PUT /v1/mobile/admin/preparation-teams/{team_id}`
- **ERP tekshiruvi** [`authorize_team_admin`:228](../../../src/http/handlers/preparation/apparatus_settings.rs#L228) · [`admin_assign_team_worker`:256](../../../src/http/handlers/preparation/apparatus_settings.rs#L256)
- **Tranzaksiya belgilari** [`BEGIN`:305](../../../src/db/postgres_preparation/workers.rs#L305) · [`COMMIT`:349](../../../src/db/postgres_preparation/workers.rs#L349) · [`FOR UPDATE`:362](../../../src/db/postgres_preparation/workers.rs#L362)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_team_memberships`](../db/part-07.md#db-086) | [`SELECT`:309](../../../src/db/postgres_preparation/workers.rs#L309) · [`UPDATE`:339](../../../src/db/postgres_preparation/workers.rs#L339) |
| [`mini_preparation_teams`](../db/part-07.md#db-087) | [`SELECT`:362](../../../src/db/postgres_preparation/workers.rs#L362) · [`UPDATE`:376](../../../src/db/postgres_preparation/workers.rs#L376) |

**Boshqa murojaatlar** [BR-PREP-004](../rules/prep.md#br-prep-004)

## BR-PREP-008

[BR-PREP-008](../rules/prep.md#br-prep-008) Seriyo ochish, nomlash va o‘chirish · ERP asosiy · [Test](../coverage/prep.md#br-prep-008)

- **Ijrochi va qaytarish** Tegishli master nomni yangilaydi. Bir xil nom yoki item_code boshqa egaga boshqaruv bermaydi. DELETE faqat bog‘liqlik tekshiruvlaridan keyin, sarflangan materialni orqaga qaytarmaydi.
- **Takror va parallel amal** Yaratishda egaga qulf va saqlangan so‘rovni tekshirish ombor doirasidan oldin. Nomlash va o‘chirish katalog jadvallarini SHARE ROW EXCLUSIVE bilan qulflaydi. Nomni o‘zgartirishga yaratish kaliti tatbiq etilmaydi.
- **V2 konteksti** [`AppRoutes.preparationWarehouse`](../navigation.md#route-preparationwarehouse)
- **So‘rov va qabul** [API-295](../http/part-13.md#api-295) `GET /v1/mobile/preparation/materials` · [API-297](../http/part-13.md#api-297) `POST /v1/mobile/preparation/materials` · [API-296](../http/part-13.md#api-296) `PATCH /v1/mobile/preparation/materials` · [API-294](../http/part-13.md#api-294) `DELETE /v1/mobile/preparation/materials`
- **ERP tekshiruvi** [`material`:289](../../../src/http/handlers/preparation.rs#L289)
- **Tranzaksiya belgilari** [`BEGIN`:20](../../../src/db/postgres_preparation_parts/create_material.rs#L20) · [`COMMIT`:80](../../../src/db/postgres_preparation_parts/create_material.rs#L80) · [`SHARE ROW EXCLUSIVE`:392](../../../src/db/postgres_preparation/materials.rs#L392) · [`Egaga advisory lock`:302](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L302)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_customer_items`](../db/part-02.md#db-022) | [`SELECT`:335](../../../src/db/postgres_preparation/materials.rs#L335) |
| [`mini_finished_goods_stock`](../db/part-03.md#db-027) | [`SELECT`:330](../../../src/db/postgres_preparation/materials.rs#L330) |
| [`mini_gscale_receipts`](../db/part-03.md#db-028) | [`SELECT`:331](../../../src/db/postgres_preparation/materials.rs#L331) |
| [`mini_inventory_transfer_lines`](../db/part-03.md#db-035) | [`SELECT`:334](../../../src/db/postgres_preparation/materials.rs#L334) |
| [`mini_items`](../db/part-03.md#db-039) | [`INSERT`:35](../../../src/db/postgres_preparation_parts/create_material.rs#L35) · [`UPDATE`:106](../../../src/db/postgres_preparation/materials.rs#L106) · [`DELETE`:378](../../../src/db/postgres_preparation/materials.rs#L378) |
| [`mini_order_products`](../db/part-05.md#db-056) | [`SELECT`:340](../../../src/db/postgres_preparation/materials.rs#L340) |
| [`mini_orders`](../db/part-05.md#db-059) | [`SELECT`:339](../../../src/db/postgres_preparation/materials.rs#L339) |
| [`mini_preparation_formulas`](../db/part-06.md#db-075) | [`UPDATE`:116](../../../src/db/postgres_preparation/materials.rs#L116) · [`SELECT`:342](../../../src/db/postgres_preparation/materials.rs#L342) |
| [`mini_preparation_material_warehouse_scopes`](../db/part-06.md#db-077) | [`INSERT`:57](../../../src/db/postgres_preparation_parts/create_material.rs#L57) |
| [`mini_preparation_materials`](../db/part-06.md#db-078) | [`SELECT`:26](../../../src/db/postgres_preparation_parts/create_material.rs#L26) · [`INSERT`:46](../../../src/db/postgres_preparation_parts/create_material.rs#L46) · [`UPDATE`:100](../../../src/db/postgres_preparation/materials.rs#L100) · [`DELETE`:372](../../../src/db/postgres_preparation/materials.rs#L372) |
| [`mini_preparation_operations`](../db/part-07.md#db-079) | [`SELECT`:344](../../../src/db/postgres_preparation/materials.rs#L344) |
| [`mini_preparation_warehouse_history_names`](../db/part-07.md#db-088) | [`DELETE`:363](../../../src/db/postgres_preparation/materials.rs#L363) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:341](../../../src/db/postgres_preparation/materials.rs#L341) |
| [`mini_qolip_checkouts`](../db/part-08.md#db-103) | [`SELECT`:337](../../../src/db/postgres_preparation/materials.rs#L337) |
| [`mini_qolip_locations`](../db/part-09.md#db-105) | [`SELECT`:336](../../../src/db/postgres_preparation/materials.rs#L336) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:338](../../../src/db/postgres_preparation/materials.rs#L338) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:333](../../../src/db/postgres_preparation/materials.rs#L333) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:329](../../../src/db/postgres_preparation/materials.rs#L329) |
| [`mini_rps_batches`](../db/part-12.md#db-148) | [`SELECT`:332](../../../src/db/postgres_preparation/materials.rs#L332) |

**Boshqa murojaatlar** [BR-PREP-016](../rules/prep.md#br-prep-016)

## BR-PREP-009

[BR-PREP-009](../rules/prep.md#br-prep-009) Material omborlarini tanlash · ERP asosiy · [Test](../coverage/prep.md#br-prep-009)

- **Ijrochi va qaytarish** O‘chirilgan doirani qayta faollashtirish migration yoki shu master yaratgan bog‘lanish bilan cheklanadi. Oldingi ro‘yxatni tiklash yangi tahrir, ishlatilgan joyni istalgancha ajratib bo‘lmaydi.
- **Takror va parallel amal** Avval omborlar SHARE, so‘ng materiallar EXCLUSIVE qulfiga olinadi. Kalit bo‘yicha tekshiriladigan body da kod, kutilgan versiya va asl ro‘yxat bor. Ayni to‘plamni boshqacha tartibda yuborish ham teng bo‘lmasligi mumkin.
- **V2 konteksti** [`AppRoutes.preparationWarehouse`](../navigation.md#route-preparationwarehouse)
- **So‘rov va qabul** [API-298](../http/part-13.md#api-298) `GET /v1/mobile/preparation/materials/warehouses` · [API-299](../http/part-13.md#api-299) `PATCH /v1/mobile/preparation/materials/warehouses`
- **V2 yo‘li tasdiqlanmagan** [API-298](../http/part-13.md#api-298)
- **Tranzaksiya belgilari** [`BEGIN`:139](../../../src/db/postgres_preparation/materials.rs#L139) · [`COMMIT`:165](../../../src/db/postgres_preparation/materials.rs#L165) · [`ON CONFLICT`:276](../../../src/db/postgres_preparation/materials.rs#L276) · [`SHARE`:145](../../../src/db/postgres_preparation/materials.rs#L145) · [`EXCLUSIVE`:151](../../../src/db/postgres_preparation/materials.rs#L151)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_finished_goods_stock`](../db/part-03.md#db-027) | [`SELECT`:246](../../../src/db/postgres_preparation/materials.rs#L246) |
| [`mini_gscale_receipts`](../db/part-03.md#db-028) | [`SELECT`:248](../../../src/db/postgres_preparation/materials.rs#L248) |
| [`mini_inventory_transfer_lines`](../db/part-03.md#db-035) | [`SELECT`:251](../../../src/db/postgres_preparation/materials.rs#L251) |
| [`mini_inventory_transfers`](../db/part-03.md#db-036) | [`SELECT`:250](../../../src/db/postgres_preparation/materials.rs#L250) |
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:45](../../../src/db/postgres_preparation/materials.rs#L45) |
| [`mini_material_warehouse_receipts`](../db/part-04.md#db-046) | [`SELECT`:159](../../../src/db/postgres_preparation/materials.rs#L159) · [`INSERT`:302](../../../src/db/postgres_preparation/materials.rs#L302) |
| [`mini_preparation_material_warehouse_scopes`](../db/part-06.md#db-077) | [`SELECT`:21](../../../src/db/postgres_preparation/materials.rs#L21) · [`UPDATE`:261](../../../src/db/postgres_preparation/materials.rs#L261) · [`INSERT`:273](../../../src/db/postgres_preparation/materials.rs#L273) |
| [`mini_preparation_materials`](../db/part-06.md#db-078) | [`SELECT`:45](../../../src/db/postgres_preparation/materials.rs#L45) · [`UPDATE`:295](../../../src/db/postgres_preparation/materials.rs#L295) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:244](../../../src/db/postgres_preparation/materials.rs#L244) |
| [`mini_warehouse_assignments`](../db/part-13.md#db-162) | [`SELECT`:29](../../../src/db/postgres_preparation/materials.rs#L29) |
| [`mini_warehouses`](../db/part-13.md#db-163) | [`SELECT`:22](../../../src/db/postgres_preparation/materials.rs#L22) |

**Boshqa murojaatlar** [BR-PREP-010](../rules/prep.md#br-prep-010) · [BR-STOCK-004](../rules/stock.md#br-stock-004)

## BR-PREP-010

[BR-PREP-010](../rules/prep.md#br-prep-010) Ichki omborni boshqarish · ERP asosiy · [Test](../coverage/prep.md#br-prep-010)

- **Ijrochi va qaytarish** Nomni almashtirish yoki o‘chirish yangi egaga huquq bermaydi. Farzand ombor foydalanishga kirsa o‘chirishdan oldin bog‘liqliklar qayta tekshiriladi.
- **Takror va parallel amal** Yaratish ombor va tayinlovni, tahrir hamda o‘chirish bog‘liq jadvallarni ham qulflaydi. Javob yo‘qolsa takror nom, eski manzil yoki topilmagan yozuv holatini tekshiring. Alohida replay kaliti ko‘rinmadi.
- **V2 konteksti** [`AppRoutes.preparationWarehouse`](../navigation.md#route-preparationwarehouse)
- **So‘rov va qabul** [API-324](../http/part-14.md#api-324) `POST /v1/mobile/preparation/warehouses` · [API-323](../http/part-14.md#api-323) `PATCH /v1/mobile/preparation/warehouses` · [API-322](../http/part-14.md#api-322) `DELETE /v1/mobile/preparation/warehouses`
- **ERP tekshiruvi** [`clean`:420](../../../src/core/preparation.rs#L420)
- **Tranzaksiya belgilari** [`BEGIN`:11](../../../src/db/postgres_preparation/warehouses.rs#L11) · [`COMMIT`:32](../../../src/db/postgres_preparation/warehouses.rs#L32) · [`SHARE ROW EXCLUSIVE`:198](../../../src/db/postgres_preparation/warehouses.rs#L198)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_finished_goods_stock`](../db/part-03.md#db-027) | [`SELECT`:149](../../../src/db/postgres_preparation/warehouses.rs#L149) |
| [`mini_gscale_receipts`](../db/part-03.md#db-028) | [`SELECT`:170](../../../src/db/postgres_preparation/warehouses.rs#L170) |
| [`mini_inventory_locations`](../db/part-03.md#db-030) | [`SELECT`:152](../../../src/db/postgres_preparation/warehouses.rs#L152) |
| [`mini_inventory_placements`](../db/part-03.md#db-032) | [`SELECT`:151](../../../src/db/postgres_preparation/warehouses.rs#L151) |
| [`mini_inventory_transfers`](../db/part-03.md#db-036) | [`UPDATE`:101](../../../src/db/postgres_preparation/warehouses.rs#L101) · [`SELECT`:166](../../../src/db/postgres_preparation/warehouses.rs#L166) |
| [`mini_preparation_material_warehouse_scopes`](../db/part-06.md#db-077) | [`SELECT`:158](../../../src/db/postgres_preparation/warehouses.rs#L158) |
| [`mini_preparation_materials`](../db/part-06.md#db-078) | [`SELECT`:159](../../../src/db/postgres_preparation/warehouses.rs#L159) |
| [`mini_preparation_warehouse_history_names`](../db/part-07.md#db-088) | [`SELECT`:173](../../../src/db/postgres_preparation/warehouses.rs#L173) |
| [`mini_qolip_cell_qrs`](../db/part-08.md#db-102) | [`SELECT`:172](../../../src/db/postgres_preparation/warehouses.rs#L172) |
| [`mini_qolip_checkouts`](../db/part-08.md#db-103) | [`SELECT`:171](../../../src/db/postgres_preparation/warehouses.rs#L171) |
| [`mini_qolip_locations`](../db/part-09.md#db-105) | [`SELECT`:150](../../../src/db/postgres_preparation/warehouses.rs#L150) |
| [`mini_qolip_product_specs`](../db/part-09.md#db-115) | [`SELECT`:50](../../../src/db/postgres_preparation/warehouses.rs#L50) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:148](../../../src/db/postgres_preparation/warehouses.rs#L148) |
| [`mini_rps_batches`](../db/part-12.md#db-148) | [`SELECT`:169](../../../src/db/postgres_preparation/warehouses.rs#L169) |
| [`mini_warehouse_assignments`](../db/part-13.md#db-162) | [`INSERT`:24](../../../src/db/postgres_preparation/warehouses.rs#L24) · [`UPDATE`:76](../../../src/db/postgres_preparation/warehouses.rs#L76) · [`DELETE`:178](../../../src/db/postgres_preparation/warehouses.rs#L178) |
| [`mini_warehouses`](../db/part-13.md#db-163) | [`INSERT`:17](../../../src/db/postgres_preparation/warehouses.rs#L17) · [`UPDATE`:63](../../../src/db/postgres_preparation/warehouses.rs#L63) · [`SELECT`:138](../../../src/db/postgres_preparation/warehouses.rs#L138) · [`DELETE`:181](../../../src/db/postgres_preparation/warehouses.rs#L181) |

## BR-PREP-011

[BR-PREP-011](../rules/prep.md#br-prep-011) Kirim va GScale oddiy kirimi · ERP asosiy · [Test](../coverage/prep.md#br-prep-011)

- **Ijrochi va qaytarish** Ombor doirasi kirim qiluvchiga tekshiriladi. Boshqa master bir xil kalit bilan avvalgi receiptni ololmaydi. Qaytarish egasi va zaxira shartlari [BR-PREP-013](../rules/prep.md#br-prep-013) da.
- **Takror va parallel amal** Bir egadagi o‘zgarishlar qulf bilan tartiblanadi. Ayni kalitni boshqa mazmun bilan ishlatish conflict. Oddiy va GScale yo‘llari ombor ruxsati bekor qilingandan keyin turli javob berishi mumkin.
- **V2 konteksti** [`AppRoutes.preparationWarehouse`](../navigation.md#route-preparationwarehouse) · [`AppRoutes.gscaleMode`](../navigation.md#route-gscalemode)
- **So‘rov va qabul** [API-316](../http/part-14.md#api-316) `POST /v1/mobile/preparation/receipts` · [API-243](../http/part-11.md#api-243) `POST /v1/mobile/gscale/material-receipt/simple`
- **ERP tekshiruvi** [`decimal`:281](../../../src/core/preparation.rs#L281)
- **Tranzaksiya belgilari** [`BEGIN`:94](../../../src/db/postgres_preparation_parts/create_material.rs#L94) · [`COMMIT`:152](../../../src/db/postgres_preparation_parts/create_material.rs#L152) · [`Egaga advisory lock`:302](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L302)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_operations`](../db/part-07.md#db-079) | [`INSERT`:258](../../../src/db/postgres_preparation_parts/material_name_in_warehouse.rs#L258) |
| [`mini_preparation_receipts`](../db/part-07.md#db-085) | [`INSERT`:136](../../../src/db/postgres_preparation_parts/create_material.rs#L136) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`INSERT`:107](../../../src/db/postgres_preparation_parts/create_material.rs#L107) |

**Boshqa murojaatlar** [BR-PREP-009](../rules/prep.md#br-prep-009) · [BR-PADDON-012](../rules/paddon.md#br-paddon-012) · [BR-BATCH-002](../rules/batch.md#br-batch-002) · [BR-BATCH-007](../rules/batch.md#br-batch-007)

## BR-PREP-012

[BR-PREP-012](../rules/prep.md#br-prep-012) Transferni tayyorlovga qabul qilish · ERP asosiy · [Test](../coverage/prep.md#br-prep-012)

- **Ijrochi va qaytarish** Transferni yetkazgan shaxs bilan tayyorlovga kirim qiluvchi shaxs boshqa bo‘lishi mumkin. Oldingi natija shu master va transfer bo‘yicha. Keyin qaytarish uchun [BR-PREP-013](../rules/prep.md#br-prep-013) ni tekshiring.
- **Takror va parallel amal** Transfer qulfi va material doirasidan keyin lotlar stock ID bo‘yicha qulflanadi. Hali moslari qabul qilinadi. Birortasi qolmasa faqat ayni egaga avval yozilgan transfer receipt takrorni qoplaydi.
- **V2 konteksti** [`AppRoutes.preparationTransfers`](../navigation.md#route-preparationtransfers) · [`AppRoutes.preparationWarehouse`](../navigation.md#route-preparationwarehouse)
- **So‘rov va qabul** [API-321](../http/part-14.md#api-321) `POST /v1/mobile/preparation/transfers/{transfer_id}/accept`
- **ERP tekshiruvi** [`accept_received_transfer`:380](../../../src/http/handlers/preparation.rs#L380)
- **Tranzaksiya belgilari** [`BEGIN`:34](../../../src/db/postgres_preparation/transfer_receipts.rs#L34) · [`FOR UPDATE`:38](../../../src/db/postgres_preparation/transfer_receipts.rs#L38) · [`COMMIT`:100](../../../src/db/postgres_preparation/transfer_receipts.rs#L100) · [`ROW SHARE`:48](../../../src/db/postgres_preparation/transfer_receipts.rs#L48)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_inventory_transfers`](../db/part-03.md#db-036) | [`SELECT`:36](../../../src/db/postgres_preparation/transfer_receipts.rs#L36) |
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:16](../../../src/db/postgres_preparation/paddons_parts/received_preparation_lot.rs#L16) |
| [`mini_preparation_materials`](../db/part-06.md#db-078) | [`SELECT`:15](../../../src/db/postgres_preparation/paddons_parts/received_preparation_lot.rs#L15) |
| [`mini_preparation_operations`](../db/part-07.md#db-079) | [`SELECT`:84](../../../src/db/postgres_preparation/transfer_receipts.rs#L84) · [`INSERT`:258](../../../src/db/postgres_preparation_parts/material_name_in_warehouse.rs#L258) |
| [`mini_preparation_receipts`](../db/part-07.md#db-085) | [`SELECT`:30](../../../src/db/postgres_preparation/paddons_parts/received_preparation_lot.rs#L30) · [`INSERT`:51](../../../src/db/postgres_preparation/paddons_parts/received_preparation_lot.rs#L51) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:12](../../../src/db/postgres_preparation/paddons_parts/received_preparation_lot.rs#L12) |
| [`mini_warehouses`](../db/part-13.md#db-163) | [`SELECT`:37](../../../src/db/postgres_preparation/transfer_receipts.rs#L37) |

## BR-PREP-013

[BR-PREP-013](../rules/prep.md#br-prep-013) Kirimni qaytarish · ERP asosiy · [Test](../coverage/prep.md#br-prep-013)

- **Ijrochi va qaytarish** Receipt egasi va sabab saqlanadi. Omborga yangi master biriktirish boshqa egaga qaytarish huquqini bermaydi. Reversal yozuvining o‘zini o‘chirish yo‘li topilmadi.
- **Takror va parallel amal** Avval saqlangan ayni so‘rov qaytadi. Yangi so‘rovda receipt hamda stock qulflanadi. Sarf, ajratish yoki bo‘lish bilan poygada ko‘rinadigan bog‘liqlik radga olib keladi. Ikki ulanish bilan sinalmagan.
- **V2 konteksti** [`AppRoutes.preparationWarehouse`](../navigation.md#route-preparationwarehouse)
- **So‘rov va qabul** [API-315](../http/part-14.md#api-315) `POST /v1/mobile/preparation/receipt-reversals`
- **ERP tekshiruvi** [`receipt_reversal`:397](../../../src/http/handlers/preparation.rs#L397)
- **Tranzaksiya belgilari** [`BEGIN`:269](../../../src/db/postgres_preparation_parts/create_material.rs#L269) · [`FOR UPDATE`:324](../../../src/db/postgres_preparation_parts/create_material.rs#L324) · [`COMMIT`:459](../../../src/db/postgres_preparation_parts/create_material.rs#L459) · [`Egaga advisory lock`:302](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L302)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_inventory_locations`](../db/part-03.md#db-030) | [`SELECT`:298](../../../src/db/postgres_preparation_parts/create_material.rs#L298) |
| [`mini_inventory_placements`](../db/part-03.md#db-032) | [`SELECT`:297](../../../src/db/postgres_preparation_parts/create_material.rs#L297) |
| [`mini_preparation_allocations`](../db/part-06.md#db-067) | [`SELECT`:285](../../../src/db/postgres_preparation_parts/create_material.rs#L285) |
| [`mini_preparation_receipt_reversals`](../db/part-07.md#db-084) | [`SELECT`:318](../../../src/db/postgres_preparation_parts/create_material.rs#L318) · [`INSERT`:447](../../../src/db/postgres_preparation_parts/create_material.rs#L447) |
| [`mini_preparation_receipts`](../db/part-07.md#db-085) | [`SELECT`:321](../../../src/db/postgres_preparation_parts/create_material.rs#L321) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:281](../../../src/db/postgres_preparation_parts/create_material.rs#L281) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:312](../../../src/db/postgres_preparation_parts/create_material.rs#L312) · [`INSERT`:393](../../../src/db/postgres_preparation_parts/create_material.rs#L393) |
| [`mini_raw_material_split_outputs`](../db/part-11.md#db-139) | [`SELECT`:292](../../../src/db/postgres_preparation_parts/create_material.rs#L292) |
| [`mini_raw_material_splits`](../db/part-11.md#db-140) | [`SELECT`:289](../../../src/db/postgres_preparation_parts/create_material.rs#L289) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:322](../../../src/db/postgres_preparation_parts/create_material.rs#L322) · [`UPDATE`:368](../../../src/db/postgres_preparation_parts/create_material.rs#L368) |
| [`mini_warehouses`](../db/part-13.md#db-163) | [`SELECT`:300](../../../src/db/postgres_preparation_parts/create_material.rs#L300) |

**Boshqa murojaatlar** [BR-PREP-010](../rules/prep.md#br-prep-010)

## BR-PREP-014

[BR-PREP-014](../rules/prep.md#br-prep-014) Tayyorlov sarfini ajratish · ERP + V2 · [Test](../coverage/prep.md#br-prep-014)

- **Ijrochi va qaytarish** Cheklov owner_ref va order kesimida. Bir orderdagi boshqa masterning tegishliligi va zaxirasi alohida tekshiriladi. Sarflangan lotni oddiy kirim reversal bilan tiklab bo‘lmaydi.
- **Takror va parallel amal** Replay joriy order va ombor tekshiruvidan oldin. Yangi kalit oldingi sarf cheklovini chetlab o‘tmaydi. PG order, keyin lotlarni qulflaydi. Miqdor yetmasa bajarilgan qisman ajratishlar ham commit qilinmaydi.
- **V2 konteksti** [`AppRoutes.preparation`](../navigation.md#route-preparation)
- **So‘rov va qabul** [API-256](../http/part-11.md#api-256) `POST /v1/mobile/preparation/consumptions`
- **ERP tekshiruvi** [`required_kg`:308](../../../src/core/preparation.rs#L308) · [`quantities`:390](../../../src/core/preparation.rs#L390)
- **Tranzaksiya belgilari** [`BEGIN`:10](../../../src/db/postgres_preparation_parts/consume.rs#L10) · [`FOR UPDATE`:18](../../../src/db/postgres_preparation_parts/consume.rs#L18) · [`COMMIT`:146](../../../src/db/postgres_preparation_parts/consume.rs#L146) · [`Egaga advisory lock`:302](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L302)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:53](../../../src/db/postgres_preparation_parts/consume.rs#L53) |
| [`mini_preparation_allocations`](../db/part-06.md#db-067) | [`INSERT`:143](../../../src/db/postgres_preparation_parts/consume.rs#L143) |
| [`mini_preparation_operations`](../db/part-07.md#db-079) | [`SELECT`:37](../../../src/db/postgres_preparation_parts/consume.rs#L37) · [`INSERT`:258](../../../src/db/postgres_preparation_parts/material_name_in_warehouse.rs#L258) |
| [`mini_preparation_receipts`](../db/part-07.md#db-085) | [`SELECT`:62](../../../src/db/postgres_preparation_parts/consume.rs#L62) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:18](../../../src/db/postgres_preparation_parts/consume.rs#L18) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:62](../../../src/db/postgres_preparation_parts/consume.rs#L62) · [`UPDATE`:104](../../../src/db/postgres_preparation_parts/consume.rs#L104) |

**Boshqa murojaatlar** [BR-PREP-013](../rules/prep.md#br-prep-013) · [BR-FORMULA-007](../rules/formula.md#br-formula-007)

## BR-PREP-015

[BR-PREP-015](../rules/prep.md#br-prep-015) Tayyorlov so‘rovini tiklash · ERP + V2 · [Test](../coverage/prep.md#br-prep-015)

- **Ijrochi va qaytarish** Kalit egasi o‘zgarsa oldingi javob qo‘llanmaydi. V2 da saqlangan jo‘natma ayni hisob bilan tiklanadi. Mahalliy pending ni yo‘qotish server operatsiyasini bekor qilmaydi.
- **Takror va parallel amal** Advisory lock faqat bitta request_id uchun emas, shu master uchun olinadi. Bir egadagi turli kalitlar ham kutishi mumkin. Boshqa egalar umumiy order va ombor qulflarida uchrashadi.
- **V2 konteksti** [`AppRoutes.preparation`](../navigation.md#route-preparation)
- **So‘rov va qabul** [API-297](../http/part-13.md#api-297) `POST /v1/mobile/preparation/materials` · [API-316](../http/part-14.md#api-316) `POST /v1/mobile/preparation/receipts` · [API-243](../http/part-11.md#api-243) `POST /v1/mobile/gscale/material-receipt/simple` · [API-315](../http/part-14.md#api-315) `POST /v1/mobile/preparation/receipt-reversals` · [API-256](../http/part-11.md#api-256) `POST /v1/mobile/preparation/consumptions`
- **Tranzaksiya belgilari** [`BEGIN`:298](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L298) · [`PG_ADVISORY_XACT_LOCK`:302](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L302)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_operations`](../db/part-07.md#db-079) | [`SELECT`:320](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L320) · [`INSERT`:258](../../../src/db/postgres_preparation_parts/material_name_in_warehouse.rs#L258) |

## BR-PREP-016

[BR-PREP-016](../rules/prep.md#br-prep-016) Tayyorlov zaxirasi va harakatlarini ko‘rish · ERP asosiy · [Test](../coverage/prep.md#br-prep-016)

- **Ijrochi va qaytarish** Bir omborni ko‘rish uning barcha materiallarini olishga yetmaydi. Boshqa hisobga o‘tganda doira yangidan aniqlanadi. Jurnalni ko‘rish stockni bekor qilmaydi.
- **Takror va parallel amal** Yangi receipt, sarf yoki ko‘chirish sahifa va summani o‘zgartiradi. Turli sahifa so‘rovlarida bitta o‘zgarmas holat saqlanishi tasdiqlanmagan. has_more ni umumiy qoldiq deb qabul qilmang.
- **V2 konteksti** [`AppRoutes.preparationWarehouse`](../navigation.md#route-preparationwarehouse) · [`AppRoutes.preparationTransferHistory`](../navigation.md#route-preparationtransferhistory)
- **So‘rov va qabul** [API-320](../http/part-14.md#api-320) `GET /v1/mobile/preparation/snapshot` · [API-292](../http/part-13.md#api-292) `GET /v1/mobile/preparation/history` · [API-293](../http/part-13.md#api-293) `GET /v1/mobile/preparation/material-stock`
- **V2 yo‘li tasdiqlanmagan** [API-293](../http/part-13.md#api-293)
- **ERP tekshiruvi** [`warehouse_material_scopes`:187](../../../src/http/handlers/preparation.rs#L187) · [`history`:273](../../../src/http/handlers/preparation.rs#L273) · [`material_stock`:3](../../../src/http/handlers/preparation/material_stock.rs#L3)
- **Tranzaksiya belgilari** [`BEGIN`:23](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L23) · [`COMMIT`:346](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L346)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_item_groups`](../db/part-03.md#db-037) | [`SELECT`:83](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L83) |
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:112](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L112) |
| [`mini_order_products`](../db/part-05.md#db-056) | [`SELECT`:304](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L304) |
| [`mini_preparation_material_responsibilities`](../db/part-06.md#db-076) | [`SELECT`:263](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L263) |
| [`mini_preparation_material_warehouse_scopes`](../db/part-06.md#db-077) | [`SELECT`:97](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L97) |
| [`mini_preparation_materials`](../db/part-06.md#db-078) | [`SELECT`:113](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L113) |
| [`mini_preparation_operations`](../db/part-07.md#db-079) | [`SELECT`:296](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L296) |
| [`mini_preparation_receipts`](../db/part-07.md#db-085) | [`SELECT`:146](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L146) |
| [`mini_preparation_warehouse_history_names`](../db/part-07.md#db-088) | [`SELECT`:65](../../../src/db/postgres_preparation/material_stock.rs#L65) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:298](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L298) |
| [`mini_quick_order_templates`](../db/part-10.md#db-129) | [`SELECT`:318](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L318) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`SELECT`:60](../../../src/db/postgres_preparation/material_stock.rs#L60) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:145](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L145) |
| [`mini_warehouse_assignments`](../db/part-13.md#db-162) | [`SELECT`:36](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L36) |
| [`mini_warehouses`](../db/part-13.md#db-163) | [`SELECT`:29](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L29) |

**Boshqa murojaatlar** [BR-SYNC-009](../rules/sync.md#br-sync-009)
