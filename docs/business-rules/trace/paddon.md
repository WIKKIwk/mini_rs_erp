# Paddon va ombor chegarasi · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-paddon) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/paddon.md) · [Kirish va SQL](../trace/paddon.md) · [Sinovlar](../coverage/paddon.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-PADDON-001

[BR-PADDON-001](../rules/paddon.md#br-paddon-001) Ishlab chiqarish paddoni va ko‘rinish · ERP asosiy · [Test](../coverage/paddon.md#br-paddon-001)

- **Ijrochi va qaytarish** Ko‘rish, yaratish va o‘chirish alohida vakolat hamda apparat doirasidan o‘tadi. O‘zga paketni ko‘ra oladigan ishchi uni erkin o‘chira olmaydi. Harakat tarixi bo‘lsa oddiy DELETE yaramaydi.
- **Takror va parallel amal** Yaratish uchun yangi kod olinadi. Javob yo‘qolganda yangi paket ochilgan-ochilmagani ro‘yxatdan bilinadi. O‘chirishda qulf va updated_at sabab eski bo‘sh ko‘rinish yetarli emas.
- **V2 konteksti** [`AppRoutes.apparatusPaddons`](../navigation.md#route-apparatuspaddons)
- **So‘rov va qabul** [API-113](../http/part-05.md#api-113) `GET /v1/mobile/admin/production-maps/paddons` · [API-119](../http/part-05.md#api-119) `GET /v1/mobile/admin/production-maps/paddons/detail` · [API-129](../http/part-06.md#api-129) `GET /v1/mobile/admin/production-maps/paddons/qr/report` · [API-117](../http/part-05.md#api-117) `POST /v1/mobile/admin/production-maps/paddons/create` · [API-118](../http/part-05.md#api-118) `POST /v1/mobile/admin/production-maps/paddons/delete`
- **ERP tekshiruvi** [`visible_paddons`:90](../../../src/core/production_map/paddon/service.rs#L90) · [`create_paddon_for_apparatus`:172](../../../src/core/production_map/paddon/service.rs#L172)
- **Tranzaksiya belgilari** [`BEGIN`:7](../../../src/db/postgres_production_map/paddon/delete.rs#L7) · [`FOR UPDATE`:14](../../../src/db/postgres_production_map/paddon/delete.rs#L14) · [`COMMIT`:51](../../../src/db/postgres_production_map/paddon/delete.rs#L51)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_inventory_movement_events`](../db/part-03.md#db-031) | [`SELECT`:30](../../../src/db/postgres_production_map/paddon/delete.rs#L30) |
| [`mini_paddon_items`](../db/part-05.md#db-060) | [`SELECT`:27](../../../src/db/postgres_production_map/paddon/delete.rs#L27) |
| [`mini_paddon_receipt_lines`](../db/part-05.md#db-063) | [`SELECT`:28](../../../src/db/postgres_production_map/paddon/delete.rs#L28) |
| [`mini_paddon_sequence`](../db/part-05.md#db-064) | [`UPDATE`:253](../../../src/db/postgres_production_map/paddon/helpers.rs#L253) |
| [`mini_paddons`](../db/part-05.md#db-065) | [`SELECT`:14](../../../src/db/postgres_production_map/paddon/delete.rs#L14) · [`DELETE`:45](../../../src/db/postgres_production_map/paddon/delete.rs#L45) · [`INSERT`:258](../../../src/db/postgres_production_map/paddon/helpers.rs#L258) |

**Boshqa murojaatlar** [BR-CLOSE-003](../rules/close.md#br-close-003) · [BR-MATERIAL-011](../rules/material.md#br-material-011) · [BR-PREP-011](../rules/prep.md#br-prep-011) · [BR-PREP-012](../rules/prep.md#br-prep-012) · [BR-SPLIT-001](../rules/split.md#br-split-001)

## BR-PADDON-002

[BR-PADDON-002](../rules/paddon.md#br-paddon-002) Paddon boshqaruv sozlamasi · ERP asosiy · [Test](../coverage/paddon.md#br-paddon-002)

- **Ijrochi va qaytarish** Sozlama umumiy. Master yoki tegishli boshqaruvchi o‘zgartirishi boshqa aparatchilarning ko‘rish va ko‘chirish doirasiga ham tegadi. Eski qiymatni qaytarish yana vakolatli PUT.
- **Takror va parallel amal** Bir-biridan boshqa flaglar yuborilsa ko‘rsatilmagan maydonlar saqlanadi. Ayni flagga parallel yozuvlardan so‘ng oxirgi yozilgan qiymat qolishi mumkin. Muhr va receipt talabi baribir tekshiriladi.
- **V2 konteksti** [`AppRoutes.adminAdditionalSettings`](../navigation.md#route-adminadditionalsettings)
- **So‘rov va qabul** [API-125](../http/part-06.md#api-125) `GET /v1/mobile/admin/production-maps/paddons/management-settings` · [API-126](../http/part-06.md#api-126) `PUT /v1/mobile/admin/production-maps/paddons/management-settings`
- **ERP tekshiruvi** [`update_paddon_settings`:80](../../../src/core/production_map/paddon/service.rs#L80)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_paddon_management_settings`](../db/part-05.md#db-061) | [`UPDATE`:32](../../../src/db/postgres_production_map/paddon/management.rs#L32) |

**Boshqa murojaatlar** [BR-MACHINE-003](../rules/machine.md#br-machine-003)

## BR-PADDON-003

[BR-PADDON-003](../rules/paddon.md#br-paddon-003) Faol paddonni tanlash va natijaga qo‘llash · ERP + V2 · [Test](../coverage/paddon.md#br-paddon-003)

- **Ijrochi va qaytarish** Bir xodim ikki qurilmada bitta role, ref va apparat bilan bir tanlovdan foydalanadi. Boshqa rol yoki boshqa uskuna uchun alohida. Bo‘sh kod tanlovni yechadi, oldingi a’zolik tozalanmaydi.
- **Takror va parallel amal** Upsert ayni kalitni yangilaydi. Natijani yozish tranzaksiyasida ayni tanlov yana olinadi. Qurilmalarda turli paket tanlansa ekrandagi oxirgi tasvir DB dagi tanlovni isbotlamaydi.
- **V2 konteksti** [`AppRoutes.apparatusPaddons`](../navigation.md#route-apparatuspaddons) · [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-114](../http/part-05.md#api-114) `GET /v1/mobile/admin/production-maps/paddons/active` · [API-115](../http/part-05.md#api-115) `PUT /v1/mobile/admin/production-maps/paddons/active` · [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`set_active_rezka_paddon`:128](../../../src/core/production_map/paddon/service.rs#L128) · [`attach_active_paddon`:116](../../../src/core/production_map/prepared_queue_action.rs#L116)
- **Tranzaksiya belgilari** [`BEGIN`:68](../../../src/db/postgres_production_map/paddon/active.rs#L68) · [`FOR UPDATE`:74](../../../src/db/postgres_production_map/paddon/active.rs#L74) · [`ON CONFLICT`:92](../../../src/db/postgres_production_map/paddon/active.rs#L92) · [`COMMIT`:102](../../../src/db/postgres_production_map/paddon/active.rs#L102)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_active_rezka_paddons`](../db/part-01.md#db-001) | [`INSERT`:91](../../../src/db/postgres_production_map/paddon/active.rs#L91) |
| [`mini_paddons`](../db/part-05.md#db-065) | [`SELECT`:74](../../../src/db/postgres_production_map/paddon/active.rs#L74) |

**Boshqa murojaatlar** [BR-RUN-006](../rules/run.md#br-run-006) · [BR-PADDON-007](../rules/paddon.md#br-paddon-007)

## BR-PADDON-004

[BR-PADDON-004](../rules/paddon.md#br-paddon-004) WIP qo‘shish va yechish · ERP asosiy · [Test](../coverage/paddon.md#br-paddon-004)

- **Ijrochi va qaytarish** Yechuvchi va oldingi ishlab chiqaruvchi alohida shaxslar bo‘lishi mumkin. Yechish a’zolikni tarixda yopadi. Boshqasiga ko‘chirishda ikkala tomon doirasi kerak. [BR-PADDON-005](../rules/paddon.md#br-paddon-005).
- **Takror va parallel amal** Ayni joyga qayta qo‘shish bilan mavjud bo‘lmagan a’zoni yechish farq qiladi. Qulf va faqat faol yozuvga tegishli noyob indeks ikkita faol joyga qarshi turadi. Guruhdagi rad butun so‘rovga tegadi.
- **V2 konteksti** [`AppRoutes.apparatusPaddonDetail`](../navigation.md#route-apparatuspaddondetail)
- **So‘rov va qabul** [API-120](../http/part-05.md#api-120) `POST /v1/mobile/admin/production-maps/paddons/items/add` · [API-121](../http/part-06.md#api-121) `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · [API-122](../http/part-06.md#api-122) `POST /v1/mobile/admin/production-maps/paddons/items/remove` · [API-123](../http/part-06.md#api-123) `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`
- **ERP tekshiruvi** [`normalize_paddon_batch_ids`:7](../../../src/core/production_map/paddon/service.rs#L7)
- **Tranzaksiya belgilari** [`BEGIN`:355](../../../src/db/postgres_production_map/paddon/helpers.rs#L355) · [`COMMIT`:360](../../../src/db/postgres_production_map/paddon/helpers.rs#L360) · [`FOR UPDATE`:380](../../../src/db/postgres_production_map/paddon/helpers.rs#L380)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_paddon_items`](../db/part-05.md#db-060) | [`SELECT`:390](../../../src/db/postgres_production_map/paddon/helpers.rs#L390) · [`INSERT`:413](../../../src/db/postgres_production_map/paddon/helpers.rs#L413) · [`UPDATE`:36](../../../src/db/postgres_production_map/paddon/helpers_parts/remove_paddon_items.rs#L36) |
| [`mini_paddon_management_settings`](../db/part-05.md#db-061) | [`SELECT`:366](../../../src/db/postgres_production_map/paddon/helpers.rs#L366) |
| [`mini_paddons`](../db/part-05.md#db-065) | [`UPDATE`:435](../../../src/db/postgres_production_map/paddon/helpers.rs#L435) · [`SELECT`:87](../../../src/db/postgres_production_map/paddon/movement.rs#L87) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:380](../../../src/db/postgres_production_map/paddon/helpers.rs#L380) |

**Boshqa murojaatlar** [BR-WIP-005](../rules/wip.md#br-wip-005) · [BR-PADDON-001](../rules/paddon.md#br-paddon-001)

## BR-PADDON-005

[BR-PADDON-005](../rules/paddon.md#br-paddon-005) Paddonlar o‘rtasida ko‘chirish · ERP + V2 · [Test](../coverage/paddon.md#br-paddon-005)

- **Ijrochi va qaytarish** Aparatchi uchun boshqa egadagi paketni ko‘rish va erkin harakat alohida talablar. Teskari yo‘nalishda qayta ko‘chirish uchun ikkala paket ham yana yaroqli bo‘lishi lozim. Tarix o‘chmaydi.
- **Takror va parallel amal** Kod va a’zoliklar qulf bilan tekshiriladi. Birinchi ko‘chirishdan keyin rulon eski manba a’zosi bo‘lmaydi. Takror muvaffaqiyat deb olinmaydi. Noaniq javobda ikkala tomonni o‘qish muhim.
- **V2 konteksti** [`AppRoutes.apparatusPaddonDetail`](../navigation.md#route-apparatuspaddondetail)
- **So‘rov va qabul** [API-124](../http/part-06.md#api-124) `POST /v1/mobile/admin/production-maps/paddons/items/transfer`
- **ERP tekshiruvi** [`transfer_paddon_items_with_scope`:43](../../../src/core/production_map/paddon/service.rs#L43)
- **Tranzaksiya belgilari** [`BEGIN`:22](../../../src/db/postgres_production_map/paddon/transfer.rs#L22) · [`FOR SHARE`:27](../../../src/db/postgres_production_map/paddon/transfer.rs#L27) · [`FOR UPDATE`:37](../../../src/db/postgres_production_map/paddon/transfer.rs#L37) · [`COMMIT`:120](../../../src/db/postgres_production_map/paddon/transfer.rs#L120)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_paddon_items`](../db/part-05.md#db-060) | [`SELECT`:95](../../../src/db/postgres_production_map/paddon/transfer.rs#L95) · [`UPDATE`:107](../../../src/db/postgres_production_map/paddon/transfer.rs#L107) · [`INSERT`:110](../../../src/db/postgres_production_map/paddon/transfer.rs#L110) |
| [`mini_paddon_management_settings`](../db/part-05.md#db-061) | [`SELECT`:27](../../../src/db/postgres_production_map/paddon/transfer.rs#L27) |
| [`mini_paddons`](../db/part-05.md#db-065) | [`SELECT`:37](../../../src/db/postgres_production_map/paddon/transfer.rs#L37) · [`UPDATE`:115](../../../src/db/postgres_production_map/paddon/transfer.rs#L115) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:88](../../../src/db/postgres_production_map/paddon/transfer.rs#L88) |

## BR-PADDON-006

[BR-PADDON-006](../rules/paddon.md#br-paddon-006) Paddon QR chop etish va muhrlash · ERP + V2 · [Test](../coverage/paddon.md#br-paddon-006)

- **Ijrochi va qaytarish** Chop qiluvchi, muhrni tasdiqlovchi va uni ochuvchi huquqlari turlicha. Ikkinchi xodim tasdiqlasa birinchi muhr egasi qayta yozilmaydi. Ochish [BR-PADDON-008](../rules/paddon.md#br-paddon-008).
- **Takror va parallel amal** PG paddon satrini qulflaydi. Birinchi marta newly_locked rost. Takror qulf egasini saqlaydi va kodga mos faol tanlovlarni tozalashni yana bajaradi. Ikki fizik nusxa chiqishi alohida.
- **V2 konteksti** [`AppRoutes.apparatusPaddonDetail`](../navigation.md#route-apparatuspaddondetail)
- **So‘rov va qabul** [API-128](../http/part-06.md#api-128) `POST /v1/mobile/admin/production-maps/paddons/qr/print` · [API-127](../http/part-06.md#api-127) `POST /v1/mobile/admin/production-maps/paddons/qr/confirm`
- **ERP tekshiruvi** [`production_map_paddon_qr_print`:252](../../../src/http/handlers/admin/production_maps/paddons.rs#L252) · [`ensure_paddon_access`:365](../../../src/http/handlers/admin/production_maps/paddons.rs#L365) · [`production_map_paddon_print_confirm`:105](../../../src/http/handlers/admin/production_maps/paddon_print_lock.rs#L105)
- **Tranzaksiya belgilari** [`BEGIN`:83](../../../src/db/postgres_production_map/paddon/print_lock.rs#L83) · [`FOR UPDATE`:88](../../../src/db/postgres_production_map/paddon/print_lock.rs#L88) · [`COMMIT`:107](../../../src/db/postgres_production_map/paddon/print_lock.rs#L107)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_active_rezka_paddons`](../db/part-01.md#db-001) | [`SELECT`:96](../../../src/db/postgres_production_map/paddon/print_lock.rs#L96) · [`UPDATE`:105](../../../src/db/postgres_production_map/paddon/print_lock.rs#L105) |
| [`mini_paddons`](../db/part-05.md#db-065) | [`SELECT`:88](../../../src/db/postgres_production_map/paddon/print_lock.rs#L88) · [`UPDATE`:100](../../../src/db/postgres_production_map/paddon/print_lock.rs#L100) |

**Boshqa murojaatlar** [BR-PADDON-003](../rules/paddon.md#br-paddon-003)

## BR-PADDON-007

[BR-PADDON-007](../rules/paddon.md#br-paddon-007) Muhrdan so‘ng navbatdagi paddon · ERP asosiy · [Test](../coverage/paddon.md#br-paddon-007)

- **Ijrochi va qaytarish** Davomchi aynan manba, rol, ref va apparatga tegishli. Xuddi shu manbadan boshqa ishchi boshqa davomchi olishi mumkin. Tanlovni rad qilish muhrni bekor qilmaydi.
- **Takror va parallel amal** Qulf ostida eski bog‘lanish o‘qiladi. Yaroqli bo‘lsa o‘sha kod tanlanadi. Yaroqsiz bo‘lsa PaddonLocked. Manba ochilib yana muhrlansa yangi tasdiq davri boshlanadi.
- **V2 konteksti** [`AppRoutes.apparatusPaddonDetail`](../navigation.md#route-apparatuspaddondetail)
- **So‘rov va qabul** [API-116](../http/part-05.md#api-116) `POST /v1/mobile/admin/production-maps/paddons/active/next`
- **ERP tekshiruvi** [`production_map_paddon_next`:149](../../../src/http/handlers/admin/production_maps/paddon_print_lock.rs#L149)
- **Tranzaksiya belgilari** [`BEGIN`:127](../../../src/db/postgres_production_map/paddon/print_lock.rs#L127) · [`FOR UPDATE`:132](../../../src/db/postgres_production_map/paddon/print_lock.rs#L132) · [`ON CONFLICT`:171](../../../src/db/postgres_production_map/paddon/print_lock.rs#L171) · [`COMMIT`:174](../../../src/db/postgres_production_map/paddon/print_lock.rs#L174)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_active_rezka_paddons`](../db/part-01.md#db-001) | [`INSERT`:171](../../../src/db/postgres_production_map/paddon/print_lock.rs#L171) |
| [`mini_paddon_print_successors`](../db/part-05.md#db-062) | [`SELECT`:143](../../../src/db/postgres_production_map/paddon/print_lock.rs#L143) · [`INSERT`:166](../../../src/db/postgres_production_map/paddon/print_lock.rs#L166) |
| [`mini_paddons`](../db/part-05.md#db-065) | [`SELECT`:132](../../../src/db/postgres_production_map/paddon/print_lock.rs#L132) |

**Boshqa murojaatlar** [BR-PADDON-006](../rules/paddon.md#br-paddon-006)

## BR-PADDON-008

[BR-PADDON-008](../rules/paddon.md#br-paddon-008) Paddon muhrini ochish · ERP + V2 · [Test](../coverage/paddon.md#br-paddon-008)

- **Ijrochi va qaytarish** O‘z muhrini ochayotgan aparatchi bo‘yicha locked_by_ref solishtiriladi. Admin, brigader, rezka_master hamda erkin rejim tarmog‘i alohida. Qabul qilingan paket uchun bu istisno ishlamaydi.
- **Takror va parallel amal** Qulf olingach receipt qayta ko‘riladi. Ochiq holatda muhr egasini solishtirish va davomchini o‘chirish bloki ishlamaydi. Confirm bilan bir vaqtdagi ikki so‘rov tartibi amalda sinalmagan.
- **V2 konteksti** [`AppRoutes.apparatusPaddonDetail`](../navigation.md#route-apparatuspaddondetail)
- **So‘rov va qabul** [API-130](../http/part-06.md#api-130) `POST /v1/mobile/admin/production-maps/paddons/unlock`
- **ERP tekshiruvi** [`paddon_unlock_actor_allowed`:94](../../../src/core/production_map/paddon/types.rs#L94)
- **Tranzaksiya belgilari** [`BEGIN`:43](../../../src/db/postgres_production_map/paddon/print_lock.rs#L43) · [`FOR UPDATE`:49](../../../src/db/postgres_production_map/paddon/print_lock.rs#L49) · [`COMMIT`:69](../../../src/db/postgres_production_map/paddon/print_lock.rs#L69)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_paddon_print_successors`](../db/part-05.md#db-062) | [`DELETE`:63](../../../src/db/postgres_production_map/paddon/print_lock.rs#L63) |
| [`mini_paddons`](../db/part-05.md#db-065) | [`SELECT`:49](../../../src/db/postgres_production_map/paddon/print_lock.rs#L49) · [`UPDATE`:59](../../../src/db/postgres_production_map/paddon/print_lock.rs#L59) |

**Boshqa murojaatlar** [BR-PADDON-007](../rules/paddon.md#br-paddon-007) · [BR-PADDON-010](../rules/paddon.md#br-paddon-010)

## BR-PADDON-009

[BR-PADDON-009](../rules/paddon.md#br-paddon-009) Paddon vaznini hisoblash · ERP + V2 · [Test](../coverage/paddon.md#br-paddon-009)

- **Ijrochi va qaytarish** Miqdor batch va tuzatishga tegishli. Boshqa xodim paketni ko‘chirishi tara siyosatini o‘zgartirmaydi. Tuzatish [BR-QR-003](../rules/qr.md#br-qr-003), ombor qabulidagi nusxa [BR-PADDON-010](../rules/paddon.md#br-paddon-010) orqali tekshiriladi.
- **Takror va parallel amal** Bir xil batch ikki marta uchrasa jamiga takror kirmaydi. Yangi a’zolik yoki correction natijani o‘zgartiradi. Noma’lum net to‘liq netto sifatida yig‘ilmaydi.
- **V2 konteksti** [`AppRoutes.apparatusPaddonDetail`](../navigation.md#route-apparatuspaddondetail)
- **So‘rov va qabul** [API-119](../http/part-05.md#api-119) `GET /v1/mobile/admin/production-maps/paddons/detail` · [API-129](../http/part-06.md#api-129) `GET /v1/mobile/admin/production-maps/paddons/qr/report` · [API-442](../http/part-19.md#api-442) `GET /v1/mobile/werka/paddons/preview`
- **ERP tekshiruvi** [`product_weights`:40](../../../src/core/production_map/paddon/weights.rs#L40) · [`set_totals`:70](../../../src/core/production_map/paddon/weights.rs#L70)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:39](../../../src/db/postgres_production_map/paddon/weights.rs#L39) |

**Boshqa murojaatlar** [BR-PADDON-004](../rules/paddon.md#br-paddon-004)

## BR-PADDON-010

[BR-PADDON-010](../rules/paddon.md#br-paddon-010) Paddonni omborga qabul qilish · ERP + V2 · [Test](../coverage/paddon.md#br-paddon-010)

- **Ijrochi va qaytarish** Paketni yaratgan yoki muhrlagan operator uni avtomatik qabul qilmaydi. Omborchining huquqi va ombori qayta tekshiriladi. Mavjud receiptni unlock orqali bekor qilib bo‘lmaydi.
- **Takror va parallel amal** Yangi qabulda tarkib va token, mavjud qabulda ombor va tartiblangan a’zolar solishtiriladi. Ikkinchi omborga yangi receipt hosil qilinmaydi. A’zolik bilan olish o‘rtasida poyga uchun alohida sinov kerak.
- **V2 konteksti** [`AppRoutes.werkaQrPreview`](../navigation.md#route-werkaqrpreview) · [`AppRoutes.werkaPaddonReceive`](../navigation.md#route-werkapaddonreceive)
- **So‘rov va qabul** [API-442](../http/part-19.md#api-442) `GET /v1/mobile/werka/paddons/preview` · [API-444](../http/part-19.md#api-444) `GET /v1/mobile/werka/qr/preview` · [API-443](../http/part-19.md#api-443) `POST /v1/mobile/werka/paddons/receive`
- **ERP tekshiruvi** [`receive_paddon`:50](../../../src/core/production_map/paddon/receive.rs#L50) · [`validate_receipt_retry`:163](../../../src/core/production_map/paddon/receive.rs#L163) · [`mark_finished_goods_batch_received`:410](../../../src/core/production_map/queue/support.rs#L410) · [`finished_goods_stock_payload`:395](../../../src/core/production_map/queue/support.rs#L395)
- **Tranzaksiya belgilari** [`BEGIN`:54](../../../src/db/postgres_production_map/paddon/receipts.rs#L54) · [`FOR UPDATE`:80](../../../src/db/postgres_production_map/paddon/receipts.rs#L80) · [`COMMIT`:127](../../../src/db/postgres_production_map/paddon/receipts.rs#L127) · [`ON CONFLICT`:249](../../../src/db/postgres_production_map/paddon/receipts.rs#L249)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_paddon_items`](../db/part-05.md#db-060) | [`SELECT`:92](../../../src/db/postgres_production_map/paddon/receipts.rs#L92) |
| [`mini_paddon_receipt_lines`](../db/part-05.md#db-063) | [`INSERT`:236](../../../src/db/postgres_production_map/paddon/receipts.rs#L236) |
| [`mini_paddons`](../db/part-05.md#db-065) | [`SELECT`:80](../../../src/db/postgres_production_map/paddon/receipts.rs#L80) · [`UPDATE`:124](../../../src/db/postgres_production_map/paddon/receipts.rs#L124) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:100](../../../src/db/postgres_production_map/paddon/receipts.rs#L100) |

**Boshqa murojaatlar** [BR-PADDON-005](../rules/paddon.md#br-paddon-005) · [BR-PADDON-009](../rules/paddon.md#br-paddon-009)

## BR-PADDON-011

[BR-PADDON-011](../rules/paddon.md#br-paddon-011) Bitta tayyor WIPni qabul qilish · ERP + V2 · [Test](../coverage/paddon.md#br-paddon-011)

- **Ijrochi va qaytarish** Olish huquqi omborga bog‘liq. Rulonda saqlangan operator omborchi o‘rniga qabul qilmaydi. Universal yo‘lda paddon a’zosi uchun [BR-PADDON-010](../rules/paddon.md#br-paddon-010) ni tekshiring. Qaytarish bu amalda yo‘q.
- **Takror va parallel amal** Universal yo‘lda takror token va ombor bilan taniladi. Eskirgan preview bilan yangi qabul qilish rad. Eski HTTP yo‘li uchun ayni kafolatni qo‘llashga dalil yetarli emas.
- **V2 konteksti** [`AppRoutes.werkaQrPreview`](../navigation.md#route-werkaqrpreview)
- **So‘rov va qabul** [API-444](../http/part-19.md#api-444) `GET /v1/mobile/werka/qr/preview` · [API-445](../http/part-19.md#api-445) `POST /v1/mobile/werka/wip/receive` · [API-085](../http/part-04.md#api-085) `POST /v1/mobile/admin/production-maps/finished-goods/receive`
- **V2 yo‘li tasdiqlanmagan** [API-085](../http/part-04.md#api-085)
- **ERP tekshiruvi** [`receive_blocked_reason`:74](../../../src/core/production_map/wip/warehouse.rs#L74) · [`receive_warehouse_wip`:135](../../../src/core/production_map/wip/warehouse.rs#L135) · [`receive_finished_goods`:187](../../../src/core/production_map/wip/service.rs#L187) · [`mark_finished_goods_batch_received`:410](../../../src/core/production_map/queue/support.rs#L410)
- **Tranzaksiya belgilari** [`BEGIN`:92](../../../src/db/postgres_production_map/warehouse_wip.rs#L92) · [`FOR UPDATE`:110](../../../src/db/postgres_production_map/warehouse_wip.rs#L110) · [`FOR SHARE`:116](../../../src/db/postgres_production_map/warehouse_wip.rs#L116) · [`COMMIT`:128](../../../src/db/postgres_production_map/warehouse_wip.rs#L128) · [`ON CONFLICT`:27](../../../src/db/postgres_production_map/progress/helpers_parts/store_finished_goods_batch_tx.rs#L27)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:116](../../../src/db/postgres_production_map/warehouse_wip.rs#L116) |
| [`mini_finished_goods_stock`](../db/part-03.md#db-027) | [`INSERT`:22](../../../src/db/postgres_production_map/progress/helpers_parts/store_finished_goods_batch_tx.rs#L22) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:362](../../../src/db/postgres_production_map/lifecycle.rs#L362) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:335](../../../src/db/postgres_production_map/lifecycle.rs#L335) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:251](../../../src/db/postgres_production_map/lifecycle.rs#L251) · [`UPDATE`:429](../../../src/db/postgres_production_map/lifecycle.rs#L429) |
| [`mini_production_order_lifecycle_events`](../db/part-08.md#db-095) | [`INSERT`:477](../../../src/db/postgres_production_map/lifecycle.rs#L477) |
| [`mini_progress_batch_lifecycle_totals`](../db/part-08.md#db-097) | [`SELECT`:348](../../../src/db/postgres_production_map/lifecycle.rs#L348) |
| [`mini_progress_batches`](../db/part-08.md#db-099) | [`SELECT`:110](../../../src/db/postgres_production_map/warehouse_wip.rs#L110) |
| [`mini_queue_action_events`](../db/part-10.md#db-123) | [`SELECT`:286](../../../src/db/postgres_production_map/lifecycle.rs#L286) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:270](../../../src/db/postgres_production_map/lifecycle.rs#L270) |
| [`mini_stage_order_controls`](../db/part-12.md#db-150) | [`SELECT`:369](../../../src/db/postgres_production_map/lifecycle.rs#L369) |

**Boshqa murojaatlar** [BR-CLOSE-003](../rules/close.md#br-close-003) · [BR-MAP-012](../rules/map.md#br-map-012)

## BR-PADDON-012

[BR-PADDON-012](../rules/paddon.md#br-paddon-012) Xomashyo paddoni kirimi · ERP asosiy · [Test](../coverage/paddon.md#br-paddon-012)

- **Ijrochi va qaytarish** Bir ombordagi master va ta’minotchi bitta egaga birlashtirilmaydi. Faqat master bo‘sh paket ochadi. Birlik chiqarish [BR-PADDON-014](../rules/paddon.md#br-paddon-014) orqali tarix qoldiradi.
- **Takror va parallel amal** Rol, ref va kalitga qulf olinadi. Amaldagi ombor tayinlovi oldingi so‘rovni topishdan oldin tekshiriladi. O‘zgargan tarkib ayni kalitda yangi stock yaratmaydi.
- **V2 konteksti** [`AppRoutes.materialPaddons`](../navigation.md#route-materialpaddons)
- **So‘rov va qabul** [API-389](../http/part-17.md#api-389) `GET /v1/mobile/raw-material-paddons` · [API-390](../http/part-17.md#api-390) `POST /v1/mobile/raw-material-paddons`
- **ERP tekshiruvi** [`paddon_actor`:9](../../../src/http/handlers/preparation/paddons.rs#L9) · [`receive_raw_material_paddon`:133](../../../src/http/handlers/preparation/paddons.rs#L133)
- **Tranzaksiya belgilari** [`BEGIN`:226](../../../src/db/postgres_preparation/paddons.rs#L226) · [`PG_ADVISORY_XACT_LOCK`:228](../../../src/db/postgres_preparation/paddons.rs#L228) · [`FOR SHARE`:251](../../../src/db/postgres_preparation/paddons.rs#L251) · [`COMMIT`:344](../../../src/db/postgres_preparation/paddons.rs#L344)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:400](../../../src/db/postgres_preparation/paddons.rs#L400) |
| [`mini_preparation_receipts`](../db/part-07.md#db-085) | [`INSERT`:503](../../../src/db/postgres_preparation/paddons.rs#L503) |
| [`mini_raw_material_paddon_units`](../db/part-11.md#db-136) | [`INSERT`:323](../../../src/db/postgres_preparation/paddons.rs#L323) |
| [`mini_raw_material_paddons`](../db/part-11.md#db-137) | [`SELECT`:261](../../../src/db/postgres_preparation/paddons.rs#L261) · [`INSERT`:280](../../../src/db/postgres_preparation/paddons.rs#L280) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`INSERT`:467](../../../src/db/postgres_preparation/paddons.rs#L467) |
| [`mini_warehouse_assignments`](../db/part-13.md#db-162) | [`SELECT`:243](../../../src/db/postgres_preparation/paddons.rs#L243) |
| [`mini_warehouses`](../db/part-13.md#db-163) | [`SELECT`:247](../../../src/db/postgres_preparation/paddons.rs#L247) |

## BR-PADDON-013

[BR-PADDON-013](../rules/paddon.md#br-paddon-013) Rulonlarni xomashyo paddoniga biriktirish · ERP asosiy · [Test](../coverage/paddon.md#br-paddon-013)

- **Ijrochi va qaytarish** Jurnal va inventar uchun shaxs, huquq va tanlov turlicha. Manba QR saqlanadi. Qayta chiqarishdagi taqiq va ombor shartlari [BR-PADDON-014](../rules/paddon.md#br-paddon-014) da.
- **Takror va parallel amal** Inventarda avval paddon doirasi olinadi. Mos kalitda oldingi paddon ID va stock ID lar taqqoslanadi. Masterdagi inventory: prefiksi ikki yo‘lni ajratadi. Turli kalitda stock holati muhim.
- **V2 konteksti** [`AppRoutes.materialPaddons`](../navigation.md#route-materialpaddons)
- **So‘rov va qabul** [API-312](../http/part-13.md#api-312) `POST /v1/mobile/preparation/production/paddon-options` · [API-311](../http/part-13.md#api-311) `POST /v1/mobile/preparation/production/paddon-attach` · [API-396](../http/part-17.md#api-396) `POST /v1/mobile/raw-material-paddons/roll-options` · [API-394](../http/part-17.md#api-394) `POST /v1/mobile/raw-material-paddons/roll-attach`
- **ERP tekshiruvi** [`inventory_paddon_actor`:60](../../../src/http/handlers/preparation/paddons.rs#L60) · [`attach_prepared_rolls`:179](../../../src/http/handlers/preparation/paddons.rs#L179)
- **Tranzaksiya belgilari** [`BEGIN`:225](../../../src/db/postgres_preparation/paddons/attachments.rs#L225) · [`PG_ADVISORY_XACT_LOCK`:226](../../../src/db/postgres_preparation/paddons/attachments.rs#L226) · [`FOR UPDATE`:267](../../../src/db/postgres_preparation/paddons/attachments.rs#L267) · [`COMMIT`:335](../../../src/db/postgres_preparation/paddons/attachments.rs#L335)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_inventory_transfers`](../db/part-03.md#db-036) | [`SELECT`:250](../../../src/db/postgres_preparation/paddons/attachments.rs#L250) |
| [`mini_raw_material_paddon_attachments`](../db/part-11.md#db-132) | [`SELECT`:236](../../../src/db/postgres_preparation/paddons/attachments.rs#L236) · [`INSERT`:374](../../../src/db/postgres_preparation/paddons/attachments.rs#L374) |
| [`mini_raw_material_paddon_units`](../db/part-11.md#db-136) | [`INSERT`:349](../../../src/db/postgres_preparation/paddons/attachments.rs#L349) · [`SELECT`:358](../../../src/db/postgres_preparation/paddons/attachments.rs#L358) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:355](../../../src/db/postgres_preparation/paddons/attachments.rs#L355) · [`UPDATE`:367](../../../src/db/postgres_preparation/paddons/attachments.rs#L367) |

**Boshqa murojaatlar** [BR-PADDON-012](../rules/paddon.md#br-paddon-012)

## BR-PADDON-014

[BR-PADDON-014](../rules/paddon.md#br-paddon-014) Paddondan to‘liq va qisman chiqim · ERP asosiy · [Test](../coverage/paddon.md#br-paddon-014)

- **Ijrochi va qaytarish** Faqat egasi o‘z doirasida. Ta’minotchining boshqa manzilga chiqarishi qo‘shimcha huquq talab qiladi. Qoldiqning o‘zi keyingi chiqarish uchun yangi holat. Qayta chop boshqa chiqim yaratmaydi.
- **Takror va parallel amal** Paddon qulflanadi va doira tekshiriladi. Keyin tarixdan kalit hamda so‘rov ko‘riladi. Stock qulfi olingach joylashuv, transfer va bandlik qayta tekshiriladi. Eski expected_open_kg conflict.
- **V2 konteksti** [`AppRoutes.materialPaddons`](../navigation.md#route-materialpaddons)
- **So‘rov va qabul** [API-391](../http/part-17.md#api-391) `GET /v1/mobile/raw-material-paddons/issues` · [API-392](../http/part-17.md#api-392) `POST /v1/mobile/raw-material-paddons/issues`
- **ERP tekshiruvi** [`issue_raw_material_paddon`:217](../../../src/http/handlers/preparation/paddons.rs#L217)
- **Tranzaksiya belgilari** [`BEGIN`:120](../../../src/db/postgres_preparation/paddons/issues.rs#L120) · [`FOR UPDATE`:155](../../../src/db/postgres_preparation/paddons/issues.rs#L155) · [`COMMIT`:350](../../../src/db/postgres_preparation/paddons/issues.rs#L350)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_inventory_locations`](../db/part-03.md#db-030) | [`SELECT`:154](../../../src/db/postgres_preparation/paddons/issues.rs#L154) |
| [`mini_raw_material_paddon_issue_history`](../db/part-11.md#db-133) | [`SELECT`:124](../../../src/db/postgres_preparation/paddons/issues.rs#L124) |
| [`mini_raw_material_paddon_issues`](../db/part-11.md#db-134) | [`INSERT`:324](../../../src/db/postgres_preparation/paddons/issues.rs#L324) |
| [`mini_raw_material_paddon_units`](../db/part-11.md#db-136) | [`SELECT`:168](../../../src/db/postgres_preparation/paddons/issues.rs#L168) · [`UPDATE`:232](../../../src/db/postgres_preparation/paddons/issues.rs#L232) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:169](../../../src/db/postgres_preparation/paddons/issues.rs#L169) · [`UPDATE`:471](../../../src/db/postgres_preparation/paddons/issues.rs#L471) |
| [`mini_warehouses`](../db/part-13.md#db-163) | [`SELECT`:143](../../../src/db/postgres_preparation/paddons/issues.rs#L143) |

**Boshqa murojaatlar** [BR-PADDON-013](../rules/paddon.md#br-paddon-013)

## BR-PADDON-015

[BR-PADDON-015](../rules/paddon.md#br-paddon-015) Paddon chiqimi yorlig‘ini belgilash · ERP asosiy · [Test](../coverage/paddon.md#br-paddon-015)

- **Ijrochi va qaytarish** Faqat mos issue egasi va barkod. Oldingi chop holati yangi ruxsatli Start bilan yangilanadi. Printed ni o‘zgartirish tarozidagi vazn yoki chiqimni qaytarmaydi.
- **Takror va parallel amal** Qulf issue_id va barcode uchun. Ayni attempt bilan Start avvalgi printed ni beradi. Mos previous_attempt bilan yangi urinish uni false qiladi. Shu urinishdagi takror Confirm true ni saqlaydi, eski urinish rad.
- **V2 konteksti** [`AppRoutes.materialPaddons`](../navigation.md#route-materialpaddons)
- **So‘rov va qabul** [API-393](../http/part-17.md#api-393) `POST /v1/mobile/raw-material-paddons/issues/print`
- **ERP tekshiruvi** [`track_paddon_print`:258](../../../src/http/handlers/preparation/paddons.rs#L258)
- **Tranzaksiya belgilari** [`BEGIN`:33](../../../src/db/postgres_preparation/paddons/printing.rs#L33) · [`PG_ADVISORY_XACT_LOCK`:45](../../../src/db/postgres_preparation/paddons/printing.rs#L45) · [`ON CONFLICT`:68](../../../src/db/postgres_preparation/paddons/printing.rs#L68) · [`COMMIT`:81](../../../src/db/postgres_preparation/paddons/printing.rs#L81)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_raw_material_paddon_issues`](../db/part-11.md#db-134) | [`SELECT`:34](../../../src/db/postgres_preparation/paddons/printing.rs#L34) |
| [`mini_raw_material_paddon_label_prints`](../db/part-11.md#db-135) | [`SELECT`:50](../../../src/db/postgres_preparation/paddons/printing.rs#L50) · [`INSERT`:67](../../../src/db/postgres_preparation/paddons/printing.rs#L67) · [`UPDATE`:76](../../../src/db/postgres_preparation/paddons/printing.rs#L76) |
| [`mini_raw_material_paddons`](../db/part-11.md#db-137) | [`SELECT`:35](../../../src/db/postgres_preparation/paddons/printing.rs#L35) |
| [`mini_warehouse_assignments`](../db/part-13.md#db-162) | [`SELECT`:36](../../../src/db/postgres_preparation/paddons/printing.rs#L36) |
| [`mini_warehouses`](../db/part-13.md#db-163) | [`SELECT`:35](../../../src/db/postgres_preparation/paddons/printing.rs#L35) |
