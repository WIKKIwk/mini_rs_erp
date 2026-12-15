# Tayyorlov ishlab chiqarishi

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-prep) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/prep.md) · [Kirish va SQL](../trace/prep.md) · [Sinovlar](../coverage/prep.md)

**Har bir karta uchun oxirgi tekshiruv** — ERP `7f4bea35`, V2 `ed74dd5c`. [To‘liq SHA va talqin](../README.md). Ishtirokchi roli har bir so‘rovni bajarish huquqini anglatmaydi. [Rol doirasi](../roles.md).

## BR-PREP-001

**Material mas’ulini tayinlash va yechish** — master ko‘radigan buyurtmalarni chegaralash. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`GET /v1/mobile/admin/preparation/responsibilities`](../http/part-03.md#api-066) · [`POST /v1/mobile/admin/preparation/responsibilities`](../http/part-03.md#api-067) · [`DELETE /v1/mobile/admin/preparation/responsibilities`](../http/part-03.md#api-065)
- **Shart va natija** AdminAccess va tanilgan tayyorlov masteri, katalogdagi material → rol, ref va material bo‘yicha bog‘lanish. Katalogdagi oilaning ID si olinadi. Mikron alohida tayinlov kaliti emas.
- **Rad va istisno** Kalit trim va uzunlikdan o‘tishi kerak. O‘chirishda yozuv topilmasa invalid. Faqat admin roli talabi jamoa yo‘lida alohida.
- **Ta’sir va saqlanadigan holat** Upsert nomni yangilaydi. Keyingi ro‘yxat va sarf yangi doirada tekshiriladi. Avvalgi operatsiyani qaytarish yo‘q.
- **ERP** [`src/http/handlers/preparation.rs:78`](../../../src/http/handlers/preparation.rs#L78) `authorize_admin` · [`src/http/handlers/preparation_parts/formula_variant_rename.rs:266`](../../../src/http/handlers/preparation_parts/formula_variant_rename.rs#L266) `responsibilities_assign`
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation.dart:925`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L925) `preparationAssignResponsibility`
- **Saqlash** [`src/db/postgres_preparation_parts/list_responsibilities.rs:15`](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L15) `assign_responsibility` · [`src/db/postgres_preparation_parts/list_responsibilities.rs:53`](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L53) `unassign_responsibility` · [`src/db/postgres_preparation_parts/list_responsibilities.rs:40`](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L40) `assign_responsibility` · [`src/db/postgres_preparation_parts/list_responsibilities.rs:61`](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L61) `unassign_responsibility`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/prep.md#br-prep-001) · [Iz](../trace/prep.md#br-prep-001)
- **O‘zgarish ta’siri** [BR-PREP-002](../rules/prep.md#br-prep-002) Tayyorlov buyurtmasini tanlash · [BR-PREP-014](../rules/prep.md#br-prep-014) Tayyorlov sarfini ajratish

## BR-PREP-002

**Tayyorlov buyurtmasini tanlash** — tegishli qatlam bo‘yicha reja olish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`GET /v1/mobile/preparation/orders`](../http/part-13.md#api-301) · [`GET /v1/mobile/preparation/orders/{order_id}`](../http/part-13.md#api-302) · [`GET /v1/mobile/preparation/order-materials`](../http/part-13.md#api-300) · [`GET /v1/mobile/preparation/orders/live`](../http/part-13.md#api-303)
- **Shart va natija** PreparationAccess va tayyorlov_masteri. Detail uchun released yoki in_progress, JSON sonli order_kg > 0 va mos mas’uliyat. Hisobda qatlamlar yig‘iladi, actual GSM zichlikdan ustun.
- **Rad va istisno** Ma’lumoti yetarli bo‘lmagan qatlamga butun order massasini qo‘yish yo‘q. Legacy nom katalogdan yechilishi mumkin. Eskirgan cursor doirasi qayta ishlatilmaydi.
- **Ta’sir va saqlanadigan holat** O‘qish va live. Ulanish tiklanganda yetishmagan bazani ro‘yxatdan tiklash. Buyurtma ochish bu yo‘lda bajarilmaydi.
- **ERP** [`src/http/handlers/preparation.rs:66`](../../../src/http/handlers/preparation.rs#L66) `require_preparation_access` · [`src/http/handlers/preparation/order_estimates.rs:5`](../../../src/http/handlers/preparation/order_estimates.rs#L5) `enrich`
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation_orders.dart:427`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_orders.dart#L427) `preparationOrders` · [`lib/src/core/api/preparation/mobile_api_preparation_orders.dart:499`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_orders.dart#L499) `preparationOrderDetail`
- **Saqlash** [`src/db/postgres_preparation/orders.rs:88`](../../../src/db/postgres_preparation/orders.rs#L88) `order_list_catalog_tx` · [`src/db/postgres_preparation/orders.rs:249`](../../../src/db/postgres_preparation/orders.rs#L249) `order_list_detail_allowed` · [`src/db/postgres_preparation/orders.rs:324`](../../../src/db/postgres_preparation/orders.rs#L324) `legacy_order_material_layers` · [`src/db/postgres_preparation_parts/consume.rs:336`](../../../src/db/postgres_preparation_parts/consume.rs#L336) `order_materials`
- **Tekshiruv** **ERP** [`preparation_order_cursor_rejects_scope_and_revision_reuse`:147](../../../src/http/handlers/preparation/orders_tests.rs#L147) · o‘tdi [E24](../test-runs.md#e24). [Testlar va yetishmagan ssenariy](../coverage/prep.md#br-prep-002) · [Iz](../trace/prep.md#br-prep-002)
- **O‘zgarish ta’siri** [BR-PREP-001](../rules/prep.md#br-prep-001) Material mas’ulini tayinlash va yechish · [BR-FORMULA-001](../rules/formula.md#br-formula-001) Retsept kutubxonasi va buyurtma doirasi · [BR-SYNC-001](../rules/sync.md#br-sync-001) Ishchi navbatidan sahifa olish

## BR-PREP-003

**Apparat sozlamasini saqlash** — tayyorlov rejasidagi en chegaralarini belgilash. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`GET /v1/mobile/preparation/apparatus-settings`](../http/part-11.md#api-253) · [`PUT /v1/mobile/preparation/apparatus-settings`](../http/part-11.md#api-255) · [`PATCH /v1/mobile/preparation/apparatus-settings`](../http/part-11.md#api-254)
- **Shart va natija** Master o‘z sozlamasini o‘qiydi. To‘liq yozishda musbat min, max ≥ min yoki eski musbat en. Mikron intervali va qo‘shimcha en tekshiriladi. Variant limiti 0 bo‘lishi mumkin.
- **Rad va istisno** Manfiy yoki cheksiz limit, ustma-ust interval rad. Eski format joriy diapazonni buzsa conflict. PATCH uchun alohida maydon tanlovi.
- **Ta’sir va saqlanadigan holat** owner_ref bo‘yicha JSON birlashtiriladi. Bir maydonga parallel yozish uchun umumiy versiya tasdiqlanmadi.
- **ERP** [`src/http/handlers/preparation/apparatus_settings.rs:52`](../../../src/http/handlers/preparation/apparatus_settings.rs#L52) `patch_apparatus_settings` · [`src/core/preparation_parts/apparatus_settings.rs:57`](../../../src/core/preparation_parts/apparatus_settings.rs#L57) `validate_and_normalize`
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation.dart:50`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L50) `savePreparationApparatusSettings`
- **Saqlash** [`src/db/postgres_preparation/apparatus_settings.rs:22`](../../../src/db/postgres_preparation/apparatus_settings.rs#L22) `save_apparatus_settings` · [`src/db/postgres_preparation/apparatus_settings.rs:50`](../../../src/db/postgres_preparation/apparatus_settings.rs#L50) `patch_apparatus_settings` · [`src/db/postgres_preparation/apparatus_settings.rs:33`](../../../src/db/postgres_preparation/apparatus_settings.rs#L33) `save_apparatus_settings` · [`src/db/postgres_preparation/apparatus_settings.rs:59`](../../../src/db/postgres_preparation/apparatus_settings.rs#L59) `patch_apparatus_settings`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/prep.md#br-prep-003) · [Iz](../trace/prep.md#br-prep-003)
- **O‘zgarish ta’siri** [BR-PREP-006](../rules/prep.md#br-prep-006) Ishchini kesimga o‘tkazish · [BR-CUT-001](../rules/cut.md#br-cut-001) Bichim topshirish

## BR-PREP-004

**Ishchi ochish va tahrirlash** — jamoa a’zosi hamda darajasini boshqarish. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`GET /v1/mobile/preparation/workers`](../http/part-14.md#api-326) · [`POST /v1/mobile/preparation/workers`](../http/part-14.md#api-327) · [`PATCH /v1/mobile/preparation/workers/{worker_id}`](../http/part-14.md#api-328)
- **Shart va natija** Master jamoasida nom va request_id bilan ishchi ochiladi. Bir xil ID, faol a’zo, mos nom va daraja → avvalgi yozuv o‘qiladi.
- **Rad va istisno** Bo‘sh nom yoki kalit, 128 dan uzun kalit rad. Begona a’zo rad. preparation_only bo‘lmagan xodim ismini o‘zgartirish taqiqlangan.
- **Ta’sir va saqlanadigan holat** mini_workers va ochiq membership ajratiladi. Daraja membershipda. Ismni tahrirlash login chiqarishni anglatmaydi.
- **ERP** [`src/http/handlers/preparation/apparatus_settings.rs:184`](../../../src/http/handlers/preparation/apparatus_settings.rs#L184) `create_worker`
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation.dart:157`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L157) `preparationCreateWorker`
- **Saqlash** [`src/db/postgres_preparation/workers.rs:156`](../../../src/db/postgres_preparation/workers.rs#L156) `create_worker` · [`src/db/postgres_preparation/workers.rs:208`](../../../src/db/postgres_preparation/workers.rs#L208) `update_worker` · [`src/db/postgres_preparation/workers.rs:170`](../../../src/db/postgres_preparation/workers.rs#L170) `create_worker` · [`src/db/postgres_preparation/workers.rs:192`](../../../src/db/postgres_preparation/workers.rs#L192) `create_worker` · [`src/db/postgres_preparation/workers.rs:222`](../../../src/db/postgres_preparation/workers.rs#L222) `update_worker`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/prep.md#br-prep-004) · [Iz](../trace/prep.md#br-prep-004)
- **O‘zgarish ta’siri** [BR-PREP-005](../rules/prep.md#br-prep-005) Ishchi loginini boshqarish · [BR-PREP-007](../rules/prep.md#br-prep-007) Jamoa ishchisi va masterini almashtirish

## BR-PREP-005

**Ishchi loginini boshqarish** — ishchi hisobiga kirishni boshqarish. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`GET /v1/mobile/preparation/workers/{worker_id}/login`](../http/part-14.md#api-330) · [`PATCH /v1/mobile/preparation/workers/{worker_id}/login`](../http/part-14.md#api-331)
- **Shart va natija** Faol preparation_only xodim, joriy jamoa va eng birinchi a’zolikdagi started_by masterga mos. Kod uchun telefon zarur.
- **Rad va istisno** Boshqa jamoa yoki yangi master birinchi yaratuvchi shartidan o‘tmasa profilni ham ololmaydi. Bir xil telefon no-op.
- **Ta’sir va saqlanadigan holat** Telefon almashsa yoki login o‘chsa credential_hash va encrypted_code tozalanadi. O‘zgarishdan keyin ishchi sessiyalari alohida o‘chiriladi. Oxirgi bosqich xatosida ikkala amal atomarligi tasdiqlanmadi.
- **ERP** [`src/http/handlers/preparation/worker_login.rs:26`](../../../src/http/handlers/preparation/worker_login.rs#L26) `worker_login_profile` · [`src/http/handlers/preparation/worker_login.rs:56`](../../../src/http/handlers/preparation/worker_login.rs#L56) `change_worker_login` · [`src/http/handlers/preparation/worker_login.rs:88`](../../../src/http/handlers/preparation/worker_login.rs#L88) `change_worker_login`
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation.dart:138`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L138) `preparationWorkerLogin`
- **Saqlash** [`src/db/postgres_preparation/worker_credentials.rs:52`](../../../src/db/postgres_preparation/worker_credentials.rs#L52) `worker_login_profile` · [`src/db/postgres_preparation/worker_credentials.rs:86`](../../../src/db/postgres_preparation/worker_credentials.rs#L86) `worker_login_profile` · [`src/db/postgres_preparation/worker_credentials.rs:60`](../../../src/db/postgres_preparation/worker_credentials.rs#L60) `worker_login_profile` · [`src/db/postgres_preparation/worker_credentials.rs:72`](../../../src/db/postgres_preparation/worker_credentials.rs#L72) `worker_login_profile` · [`src/db/postgres_preparation/worker_credentials.rs:129`](../../../src/db/postgres_preparation/worker_credentials.rs#L129) `worker_login_profile`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/prep.md#br-prep-005) · [Iz](../trace/prep.md#br-prep-005)
- **O‘zgarish ta’siri** [BR-PREP-007](../rules/prep.md#br-prep-007) Jamoa ishchisi va masterini almashtirish · [BR-ACCESS-005](../rules/access.md#br-access-005) Tayyorlov ishchisi yo‘llari

## BR-PREP-006

**Ishchini kesimga o‘tkazish** — tayyorlov bilan katta yoki kichik Rezka ishini ajratish. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md), [`tayyorlov_ishchisi`](../roles/tayyorlov_ishchisi.md)
- **Kirish** [`PATCH /v1/mobile/preparation/workers/{worker_id}/apparatus`](../http/part-14.md#api-329) · [`GET /v1/mobile/preparation/worker-apparatus`](../http/part-14.md#api-325)
- **Shart va natija** Master joriy faol preparation_only a’zoni sozlaydi. Ishchi o‘z apparatini oladi. Tayyorlovdan boshqa tur uchun Rezka sozlangan bo‘lishi shart.
- **Rad va istisno** Aynan joriy apparat → darhol muvaffaqiyat. O‘zgarish paytida active cutting → conflict.
- **Ta’sir va saqlanadigan holat** Jamoa va ishchi lock ostida. Ochiq membership.apparatus o‘zgaradi. O‘tish tugagan ishni yangi apparatga ko‘chirmaydi.
- **ERP** [`src/http/handlers/preparation/apparatus_settings.rs:164`](../../../src/http/handlers/preparation/apparatus_settings.rs#L164) `set_worker_apparatus` · [`src/http/handlers/preparation/cutting_work.rs:305`](../../../src/http/handlers/preparation/cutting_work.rs#L305) `worker_apparatus`
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation.dart:117`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L117) `preparationAssignWorkerApparatus`
- **Saqlash** [`src/db/postgres_preparation/workers.rs:104`](../../../src/db/postgres_preparation/workers.rs#L104) `set_worker_apparatus` · [`src/db/postgres_preparation/workers.rs:397`](../../../src/db/postgres_preparation/workers.rs#L397) `worker_has_active_cutting` · [`src/db/postgres_preparation/workers.rs:124`](../../../src/db/postgres_preparation/workers.rs#L124) `set_worker_apparatus` · [`src/db/postgres_preparation/workers.rs:133`](../../../src/db/postgres_preparation/workers.rs#L133) `set_worker_apparatus` · [`src/db/postgres_preparation/workers.rs:475`](../../../src/db/postgres_preparation/workers.rs#L475) `lock_master_team` · [`src/db/postgres_preparation/workers.rs:502`](../../../src/db/postgres_preparation/workers.rs#L502) `lock_active_worker`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/prep.md#br-prep-006) · [Iz](../trace/prep.md#br-prep-006)
- **O‘zgarish ta’siri** [BR-CUT-003](../rules/cut.md#br-cut-003) Bichim navbatini siljitish · [BR-PREP-003](../rules/prep.md#br-prep-003) Apparat sozlamasini saqlash

## BR-PREP-007

**Jamoa ishchisi va masterini almashtirish** — xodim o‘tishida oldingi jamoani saqlash. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md)
- **Kirish** [`GET /v1/mobile/admin/preparation-teams`](../http/part-03.md#api-062) · [`PUT /v1/mobile/admin/preparation-teams/workers/{worker_id}`](../http/part-03.md#api-064) · [`PUT /v1/mobile/admin/preparation-teams/{team_id}`](../http/part-03.md#api-063)
- **Shart va natija** Admin roli va AdminAccess. Joriy team yoki master kutilganga teng. Istalgan holat allaqachon bo‘lsa no-op.
- **Rad va istisno** Eskirgan expected yoki band master conflict. Boshlangan bichim boshqa teamga o‘tkazishni bloklaydi. Master almashishida ayni tekshiruv ko‘rinmaydi.
- **Ta’sir va saqlanadigan holat** Ishchi avvalgi membership uchun ended_at va ended_by, keyin yangi satr. Master uchun team.master_ref almashadi. Login egasini qayta tayinlash shu yo‘lda yo‘q. Shu jamoada faqat daraja o‘zgarsa apparat saqlanadi. Yangi jamoaga o‘tganda avvalgi apparat olib o‘tilmaydi.
- **ERP** [`src/http/handlers/preparation/apparatus_settings.rs:228`](../../../src/http/handlers/preparation/apparatus_settings.rs#L228) `authorize_team_admin` · [`src/http/handlers/preparation/apparatus_settings.rs:256`](../../../src/http/handlers/preparation/apparatus_settings.rs#L256) `admin_assign_team_worker`
- **V2** [`lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart:136`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart#L136) `_adminPreparationTeamRequest`
- **Saqlash** [`src/db/postgres_preparation/workers.rs:296`](../../../src/db/postgres_preparation/workers.rs#L296) `assign_team_worker` · [`src/db/postgres_preparation/workers.rs:353`](../../../src/db/postgres_preparation/workers.rs#L353) `replace_team_master` · [`src/db/postgres_preparation/workers.rs:318`](../../../src/db/postgres_preparation/workers.rs#L318) `assign_team_worker` · [`src/db/postgres_preparation/workers.rs:328`](../../../src/db/postgres_preparation/workers.rs#L328) `assign_team_worker` · [`src/db/postgres_preparation/workers.rs:340`](../../../src/db/postgres_preparation/workers.rs#L340) `assign_team_worker` · [`src/db/postgres_preparation/workers.rs:371`](../../../src/db/postgres_preparation/workers.rs#L371) `replace_team_master`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/prep.md#br-prep-007) · [Iz](../trace/prep.md#br-prep-007)
- **O‘zgarish ta’siri** [BR-PREP-005](../rules/prep.md#br-prep-005) Ishchi loginini boshqarish · [BR-PREP-006](../rules/prep.md#br-prep-006) Ishchini kesimga o‘tkazish

## BR-PREP-008

**Seriyo ochish, nomlash va o‘chirish** — master materiallarini katalogga bog‘lash. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`GET /v1/mobile/preparation/materials`](../http/part-13.md#api-295) · [`POST /v1/mobile/preparation/materials`](../http/part-13.md#api-297) · [`PATCH /v1/mobile/preparation/materials`](../http/part-13.md#api-296) · [`DELETE /v1/mobile/preparation/materials`](../http/part-13.md#api-294)
- **Shart va natija** O‘z doirasida trim qilingan 1–160 belgili noyob nom va biriktirilgan ombor → PREP kodi, kg, material va scope. Nomlashda egasi tekshiriladi.
- **Rad va istisno** Takror nom rad. Ishlatilgan yoki bog‘liq yozuvi qolgan materialni o‘chirish bloklanadi. Begona item_code tahrirlanmaydi.
- **Ta’sir va saqlanadigan holat** Nom o‘zgarganda mini_items va formuladagi nomlar transaction ichida yangilanadi. O‘chirish mini_preparation_materials va mini_items ga tegadi. Yaratishda replay bor.
- **ERP** [`src/http/handlers/preparation.rs:289`](../../../src/http/handlers/preparation.rs#L289) `material`
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation_materials.dart:12`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_materials.dart#L12) `preparationRenameMaterial`
- **Saqlash** [`src/db/postgres_preparation_parts/create_material.rs:2`](../../../src/db/postgres_preparation_parts/create_material.rs#L2) `create_material` · [`src/db/postgres_preparation/materials.rs:74`](../../../src/db/postgres_preparation/materials.rs#L74) `rename_owned_material` · [`src/db/postgres_preparation/materials.rs:309`](../../../src/db/postgres_preparation/materials.rs#L309) `delete_owned_material` · [`src/db/postgres_preparation/materials.rs:392`](../../../src/db/postgres_preparation/materials.rs#L392) `lock_material_catalog` · [`src/db/postgres_preparation_parts/create_material.rs:21`](../../../src/db/postgres_preparation_parts/create_material.rs#L21) `create_material`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/prep.md#br-prep-008) · [Iz](../trace/prep.md#br-prep-008)
- **O‘zgarish ta’siri** [BR-PREP-009](../rules/prep.md#br-prep-009) Material omborlarini tanlash · [BR-FORMULA-002](../rules/formula.md#br-formula-002) Shnek tarkibini yozish va o‘chirish

## BR-PREP-009

**Material omborlarini tanlash** — ombor doirasini versiya bilan saqlash. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`GET /v1/mobile/preparation/materials/warehouses`](../http/part-13.md#api-298) · [`PATCH /v1/mobile/preparation/materials/warehouses`](../http/part-13.md#api-299)
- **Shart va natija** O‘z materiali, ko‘pi bilan 100 ta bo‘sh bo‘lmagan nom. Yangi bog‘lanish uchun exclusive yoki Seriyo sharti. Mavjud tahrirlanmaydigan bog‘lanish ro‘yxatdan olib tashlansa rad. Kalit bo‘lsa bo‘sh bo‘lmasin va 256 baytdan oshmasin. Versiya berilsa uzunligi 36 bayt.
- **Rad va istisno** Band omborni ajratish rad. Berilgan expected_version mos bo‘lmasa yoki request_id boshqa tanlov bilan ishlatilsa conflict.
- **Ta’sir va saqlanadigan holat** Scope satrlari va asosiy ombor atomar yangilanadi. Bir xil kalit va body eski natijani versiya solishtirishdan oldin qaytaradi. Kalit va versiya ixtiyoriy. Bir ombor ID si takrorlansa tanlov bir marta saqlanadi. Nomlar saralanadi, birinchisi asosiy, tanlov bo‘sh bo‘lsa asosiy nom null.
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation_materials.dart:36`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_materials.dart#L36) `preparationSetMaterialWarehouses`
- **Saqlash** [`src/db/postgres_preparation/materials.rs:7`](../../../src/db/postgres_preparation/materials.rs#L7) `material_warehouse_options` · [`src/db/postgres_preparation/materials.rs:126`](../../../src/db/postgres_preparation/materials.rs#L126) `update_owned_material_warehouses` · [`src/db/postgres_preparation/materials.rs:157`](../../../src/db/postgres_preparation/materials.rs#L157) `update_owned_material_warehouses` · [`src/db/postgres_preparation/materials.rs:255`](../../../src/db/postgres_preparation/materials.rs#L255) `update_owned_material_warehouses` · [`src/db/postgres_preparation/materials.rs:131`](../../../src/db/postgres_preparation/materials.rs#L131) `update_owned_material_warehouses` · [`src/db/postgres_preparation/materials.rs:145`](../../../src/db/postgres_preparation/materials.rs#L145) `update_owned_material_warehouses` · [`src/db/postgres_preparation/materials.rs:151`](../../../src/db/postgres_preparation/materials.rs#L151) `update_owned_material_warehouses` · [`src/db/postgres_preparation/materials.rs:156`](../../../src/db/postgres_preparation/materials.rs#L156) `update_owned_material_warehouses` · [`src/db/postgres_preparation/materials.rs:230`](../../../src/db/postgres_preparation/materials.rs#L230) `update_owned_material_warehouses` · [`src/db/postgres_preparation/materials.rs:281`](../../../src/db/postgres_preparation/materials.rs#L281) `update_owned_material_warehouses` · [`src/db/postgres_preparation/materials.rs:297`](../../../src/db/postgres_preparation/materials.rs#L297) `update_owned_material_warehouses`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/prep.md#br-prep-009) · [Iz](../trace/prep.md#br-prep-009)
- **O‘zgarish ta’siri** [BR-PREP-008](../rules/prep.md#br-prep-008) Seriyo ochish, nomlash va o‘chirish · [BR-PREP-011](../rules/prep.md#br-prep-011) Kirim va GScale oddiy kirimi

## BR-PREP-010

**Ichki omborni boshqarish** — master ombori va bog‘liq nomlarni izchil yuritish. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`POST /v1/mobile/preparation/warehouses`](../http/part-14.md#api-324) · [`PATCH /v1/mobile/preparation/warehouses`](../http/part-14.md#api-323) · [`DELETE /v1/mobile/preparation/warehouses`](../http/part-14.md#api-322)
- **Shart va natija** Exclusive ota ombor va noyob nom → child hamda assignment. Faqat boshqariladigan ichki ombor nomlanadi yoki o‘chiriladi.
- **Rad va istisno** Qolip ma’lumoti nom almashtirishni bloklashi mumkin. Bola, stock, material yoki foydalanish izi bo‘lsa o‘chirish rad.
- **Ta’sir va saqlanadigan holat** Lock bilan nom, bola parent, biriktirish, tegishli stock, transfer va joy nomlari bir transactionda yangilanadi. O‘chirish assignmentni ham olib tashlaydi.
- **ERP** [`src/core/preparation.rs:420`](../../../src/core/preparation.rs#L420) `clean`
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation.dart:889`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L889) `preparationCreateWarehouse` · [`lib/src/core/api/preparation/mobile_api_preparation_warehouses.dart:4`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation_warehouses.dart#L4) `preparationRenameWarehouse`
- **Saqlash** [`src/db/postgres_preparation/warehouses.rs:4`](../../../src/db/postgres_preparation/warehouses.rs#L4) `create_child_warehouse` · [`src/db/postgres_preparation/warehouses.rs:36`](../../../src/db/postgres_preparation/warehouses.rs#L36) `rename_child_warehouse` · [`src/db/postgres_preparation/warehouses.rs:129`](../../../src/db/postgres_preparation/warehouses.rs#L129) `delete_child_warehouse` · [`src/db/postgres_preparation/warehouses.rs:198`](../../../src/db/postgres_preparation/warehouses.rs#L198) `lock_warehouses` · [`src/db/postgres_preparation/warehouses.rs:211`](../../../src/db/postgres_preparation/warehouses.rs#L211) `lock_warehouse_contents`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/prep.md#br-prep-010) · [Iz](../trace/prep.md#br-prep-010)
- **O‘zgarish ta’siri** [BR-PREP-009](../rules/prep.md#br-prep-009) Material omborlarini tanlash · [BR-PREP-013](../rules/prep.md#br-prep-013) Kirimni qaytarish

## BR-PREP-011

**Kirim va GScale oddiy kirimi** — o‘lchangan xomashyoning boshlang‘ich og‘irligini saqlash. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`POST /v1/mobile/preparation/receipts`](../http/part-14.md#api-316) · [`POST /v1/mobile/gscale/material-receipt/simple`](../http/part-11.md#api-243)
- **Shart va natija** Musbat, 6 tagacha kasrli kg. Oddiy kirimda biriktirilgan ombor va shu yerdagi material. GScale uchun qo‘shimcha GscalePrint, exclusive ombor va mos rulon kodi.
- **Rad va istisno** Umumiy omborda GScale oddiy yo‘li ReceiptRequiresQr. Bo‘sh item va nol rad. Oddiy kirimda assignment replaydan oldin, GScale da replaydan keyin tekshiriladi.
- **Ta’sir va saqlanadigan holat** Stock, receipt.initial_kg va operation yoziladi. Handler ombor yangilanishini bildiradi. Yangi kalit yangi kirim bo‘lishi mumkin. Qaytarish alohida.
- **ERP** [`src/http/handlers/preparation.rs:366`](../../../src/http/handlers/preparation.rs#L366) `receipt` · [`src/http/handlers/preparation.rs:417`](../../../src/http/handlers/preparation.rs#L417) `gscale_simple_receipt` · [`src/core/preparation.rs:281`](../../../src/core/preparation.rs#L281) `decimal`
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation.dart:269`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L269) `gscaleSimpleMaterialReceipt`
- **Saqlash** [`src/db/postgres_preparation_parts/create_material.rs:84`](../../../src/db/postgres_preparation_parts/create_material.rs#L84) `receive` · [`src/db/postgres_preparation_parts/create_material.rs:159`](../../../src/db/postgres_preparation_parts/create_material.rs#L159) `receive_gscale_simple` · [`src/db/postgres_preparation_parts/create_material.rs:227`](../../../src/db/postgres_preparation_parts/create_material.rs#L227) `receive_gscale_simple` · [`src/db/postgres_preparation_parts/material_name_in_warehouse.rs:258`](../../../src/db/postgres_preparation_parts/material_name_in_warehouse.rs#L258) `record` · [`src/db/postgres_preparation_parts/create_material.rs:95`](../../../src/db/postgres_preparation_parts/create_material.rs#L95) `receive` · [`src/db/postgres_preparation_parts/create_material.rs:171`](../../../src/db/postgres_preparation_parts/create_material.rs#L171) `receive_gscale_simple`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/prep.md#br-prep-011) · [Iz](../trace/prep.md#br-prep-011)
- **O‘zgarish ta’siri** [BR-PREP-013](../rules/prep.md#br-prep-013) Kirimni qaytarish · [BR-PREP-015](../rules/prep.md#br-prep-015) Tayyorlov so‘rovini tiklash · [BR-PADDON-001](../rules/paddon.md#br-paddon-001) Ishlab chiqarish paddoni va ko‘rinish

## BR-PREP-012

**Transferni tayyorlovga qabul qilish** — ko‘chirilgan Seriyoni kirimga bog‘lash. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`POST /v1/mobile/preparation/transfers/{transfer_id}/accept`](../http/part-14.md#api-321)
- **Shart va natija** received transfer va biriktirilgan destination. Qulfdan keyin ham pending bo‘lgan lot qabul qilinadi.
- **Rad va istisno** Begona ombor yoki boshqa status rad. Kutishda ro‘yxatdan chiqqan lot o‘tkaziladi. Qolgan mos lotni receiptga aylantirish muvaffaqiyatsiz bo‘lsa tranzaksiya to‘xtaydi.
- **Ta’sir va saqlanadigan holat** Transfer va stock lock, lotlar qayta o‘qiladi. Aynan egadagi oldingi transfer receipt takrorni qoplaydi. Commitdan so‘ng warehouse_events.
- **ERP** [`src/http/handlers/preparation.rs:380`](../../../src/http/handlers/preparation.rs#L380) `accept_received_transfer`
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation.dart:236`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L236) `preparationAcceptTransfer`
- **Saqlash** [`src/db/postgres_preparation/transfer_receipts.rs:26`](../../../src/db/postgres_preparation/transfer_receipts.rs#L26) `accept_received_transfer` · [`src/db/postgres_preparation/transfer_receipts.rs:61`](../../../src/db/postgres_preparation/transfer_receipts.rs#L61) `accept_received_transfer` · [`src/db/postgres_preparation/paddons_parts/received_preparation_lot.rs:51`](../../../src/db/postgres_preparation/paddons_parts/received_preparation_lot.rs#L51) `received_preparation_lot` · [`src/db/postgres_preparation_parts/material_name_in_warehouse.rs:258`](../../../src/db/postgres_preparation_parts/material_name_in_warehouse.rs#L258) `record` · [`src/db/postgres_preparation/transfer_receipts.rs:48`](../../../src/db/postgres_preparation/transfer_receipts.rs#L48) `accept_received_transfer` · [`src/db/postgres_preparation/transfer_receipts.rs:68`](../../../src/db/postgres_preparation/transfer_receipts.rs#L68) `accept_received_transfer` · [`src/db/postgres_preparation/transfer_receipts.rs:85`](../../../src/db/postgres_preparation/transfer_receipts.rs#L85) `accept_received_transfer`
- **Tekshiruv** Asosiy tarmoq uchun o‘tgan test yo‘q. [Testlar va yetishmagan ssenariy](../coverage/prep.md#br-prep-012) · [Iz](../trace/prep.md#br-prep-012)
- **O‘zgarish ta’siri** [BR-PREP-016](../rules/prep.md#br-prep-016) Tayyorlov zaxirasi va harakatlarini ko‘rish · [BR-PADDON-001](../rules/paddon.md#br-paddon-001) Ishlab chiqarish paddoni va ko‘rinish · [BR-STOCK-006](../rules/stock.md#br-stock-006) Transferni tasdiqlash, jo‘natish va olish

## BR-PREP-013

**Kirimni qaytarish** — ishlatilmagan stockni iz qoldirib chiqarish. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`POST /v1/mobile/preparation/receipt-reversals`](../http/part-14.md#api-315)
- **Shart va natija** O‘z receipt ID si, 1–500 belgili sabab. available, rezervsiz, current_kg = initial_kg. Receipt va stock FOR UPDATE.
- **Rad va istisno** Boshqa qaytarish, assignment, allocation, splitning ikki tomoni, ombordan tashqari placement yoki keyingi event bloklaydi. Aynan bir kalitli replay oldin tekshiriladi.
- **Ta’sir va saqlanadigan holat** Stock deleted. Asl receipt qoladi. Event, operation va reversal qo‘shiladi. Takroriy yangi kalit conflict. Qaytarishni bekor qilish yo‘li topilmadi.
- **ERP** [`src/http/handlers/preparation.rs:397`](../../../src/http/handlers/preparation.rs#L397) `receipt_reversal`
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation.dart:252`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L252) `preparationReverseReceipt`
- **Saqlash** [`src/db/postgres_preparation_parts/create_material.rs:252`](../../../src/db/postgres_preparation_parts/create_material.rs#L252) `reverse_receipt` · [`src/db/postgres_preparation_parts/create_material.rs:352`](../../../src/db/postgres_preparation_parts/create_material.rs#L352) `reverse_receipt` · [`src/db/postgres_preparation_parts/create_material.rs:393`](../../../src/db/postgres_preparation_parts/create_material.rs#L393) `reverse_receipt` · [`src/db/postgres_preparation_parts/create_material.rs:447`](../../../src/db/postgres_preparation_parts/create_material.rs#L447) `reverse_receipt` · [`src/db/postgres_preparation_parts/create_material.rs:270`](../../../src/db/postgres_preparation_parts/create_material.rs#L270) `reverse_receipt`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/prep.md#br-prep-013) · [Iz](../trace/prep.md#br-prep-013)
- **O‘zgarish ta’siri** [BR-PREP-011](../rules/prep.md#br-prep-011) Kirim va GScale oddiy kirimi · [BR-PREP-014](../rules/prep.md#br-prep-014) Tayyorlov sarfini ajratish · [BR-SPLIT-001](../rules/split.md#br-split-001) Bo‘linadigan rulonni skanerlash · [BR-STOCK-012](../rules/stock.md#br-stock-012) Xomashyo qoldig‘i va hodisalarini ko‘rish

## BR-PREP-014

**Tayyorlov sarfini ajratish** — buyurtmaga materialni FIFO bo‘yicha sarflash. **IMPLEMENTED** · ERP + V2

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`POST /v1/mobile/preparation/consumptions`](../http/part-11.md#api-256)
- **Shart va natija** released yoki in_progress, tegishli mas’uliyat, joriy kg 6 xonagacha yaxlitlanganda expected_order_kg ga teng. 1–100 noyob kod. Har foiz (0,100], half-up 0.000001 kg, natija musbat. Orderdagi kamida bir qatlam master mas’uliyatiga mos bo‘lishi tekshiriladi. Har sarf kodi uchun qo‘shimcha ombor tekshiruvi bor.
- **Rad va istisno** Bitta owner va order uchun avvalgi consumption, eskirgan kg yoki yetishmovchilik rad. Bu validatorda umumiy foiz 100 bo‘lishi sharti topilmadi.
- **Ta’sir va saqlanadigan holat** Order va lot lock. Kodlar bo‘yicha tartib, keyin sana va ID. Qisman ishlatilgan qty kamayadi. To‘liq sarfda qty musbat qoladi, consumed holati mavjud miqdorni nol qiladi. Operation va allocations bitta transactionda. Qulf kutgach AVAILABLE_STOCK qayta o‘qiladi. Orada band qilingan lot tashlab ketiladi. Receipt yo‘q tegishli lot uchun qabul yozilishi mumkin.
- **ERP** [`src/core/preparation.rs:308`](../../../src/core/preparation.rs#L308) `required_kg` · [`src/core/preparation.rs:390`](../../../src/core/preparation.rs#L390) `quantities` · [`src/http/handlers/preparation.rs:441`](../../../src/http/handlers/preparation.rs#L441) `consumption`
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation.dart:224`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L224) `preparationSubmit`
- **Saqlash** [`src/db/postgres_preparation_parts/consume.rs:2`](../../../src/db/postgres_preparation_parts/consume.rs#L2) `consume` · [`src/db/postgres_preparation_parts/consume.rs:65`](../../../src/db/postgres_preparation_parts/consume.rs#L65) `consume` · [`src/db/postgres_preparation_parts/consume.rs:96`](../../../src/db/postgres_preparation_parts/consume.rs#L96) `consume` · [`src/db/postgres_preparation_parts/consume.rs:143`](../../../src/db/postgres_preparation_parts/consume.rs#L143) `consume` · [`src/db/postgres_preparation_parts/material_name_in_warehouse.rs:258`](../../../src/db/postgres_preparation_parts/material_name_in_warehouse.rs#L258) `record` · [`src/db/postgres_preparation_parts/consume.rs:11`](../../../src/db/postgres_preparation_parts/consume.rs#L11) `consume` · [`src/db/postgres_preparation_parts/consume.rs:37`](../../../src/db/postgres_preparation_parts/consume.rs#L37) `consume` · [`src/db/postgres_preparation_parts/consume.rs:46`](../../../src/db/postgres_preparation_parts/consume.rs#L46) `consume` · [`src/db/postgres_preparation_parts/consume.rs:86`](../../../src/db/postgres_preparation_parts/consume.rs#L86) `consume` · [`src/db/postgres_preparation_parts/consume.rs:93`](../../../src/db/postgres_preparation_parts/consume.rs#L93) `consume` · [`src/db/postgres_preparation_parts/consume.rs:105`](../../../src/db/postgres_preparation_parts/consume.rs#L105) `consume`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/prep.md#br-prep-014) · [Iz](../trace/prep.md#br-prep-014)
- **O‘zgarish ta’siri** [BR-PREP-001](../rules/prep.md#br-prep-001) Material mas’ulini tayinlash va yechish · [BR-PREP-015](../rules/prep.md#br-prep-015) Tayyorlov so‘rovini tiklash · [BR-FORMULA-002](../rules/formula.md#br-formula-002) Shnek tarkibini yozish va o‘chirish · [BR-FORMULA-005](../rules/formula.md#br-formula-005) Shnek ulushi va qo‘shimchalarni taqsimlash

## BR-PREP-015

**Tayyorlov so‘rovini tiklash** — javobsiz qolgan saqlashni takrorlash. **VERIFIED** · ERP + V2

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`POST /v1/mobile/preparation/materials`](../http/part-13.md#api-297) · [`POST /v1/mobile/preparation/receipts`](../http/part-14.md#api-316) · [`POST /v1/mobile/gscale/material-receipt/simple`](../http/part-11.md#api-243) · [`POST /v1/mobile/preparation/receipt-reversals`](../http/part-14.md#api-315) · [`POST /v1/mobile/preparation/consumptions`](../http/part-11.md#api-256)
- **Shart va natija** V2 kalitni o‘zi boshqaradi va jo‘natishdan oldin pending saqlaydi. ERP request_id 8–128 ASCII harf, raqam yoki -_:. Egaga advisory lock, lock_timeout 5s.
- **Rad va istisno** O‘sha egadagi boshqa request_json conflict. V2 ayni paytda ikkinchi yuborish, boshqa payload, o‘zgargan hisob va TestMode yozuvini bloklaydi.
- **Ta’sir va saqlanadigan holat** Replay oldingi response_json. Tanlangan aniq rad kodlari va muvaffaqiyatda pending tozalanadi. Javob yo‘qolsa kalit qoladi. Takror handler xabari takrorlanishi mumkin.
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation.dart:278`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L278) `_submitPreparationCommand` · [`lib/src/core/api/preparation/mobile_api_preparation.dart:333`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L333) `_submitPreparationCommand`
- **Saqlash** [`src/db/postgres_preparation_parts/list_responsibilities.rs:286`](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L286) `begin` · [`src/db/postgres_preparation_parts/list_responsibilities.rs:314`](../../../src/db/postgres_preparation_parts/list_responsibilities.rs#L314) `replay` · [`src/db/postgres_preparation_parts/material_name_in_warehouse.rs:258`](../../../src/db/postgres_preparation_parts/material_name_in_warehouse.rs#L258) `record`
- **Tekshiruv** **V2** [`receipt retry survives lost response and keeps request id`:116](../../../../accord_mobile_v2/test/preparation_test.dart#L116) · o‘tdi [V03](../test-runs.md#v03). [Testlar va yetishmagan ssenariy](../coverage/prep.md#br-prep-015) · [Iz](../trace/prep.md#br-prep-015)
- **O‘zgarish ta’siri** [BR-PREP-011](../rules/prep.md#br-prep-011) Kirim va GScale oddiy kirimi · [BR-PREP-014](../rules/prep.md#br-prep-014) Tayyorlov sarfini ajratish · [BR-SYNC-001](../rules/sync.md#br-sync-001) Ishchi navbatidan sahifa olish

## BR-PREP-016

**Tayyorlov zaxirasi va harakatlarini ko‘rish** — ombor qoldig‘ini harakat tarixidan ajratish. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md)
- **Kirish** [`GET /v1/mobile/preparation/snapshot`](../http/part-14.md#api-320) · [`GET /v1/mobile/preparation/history`](../http/part-13.md#api-292) · [`GET /v1/mobile/preparation/material-stock`](../http/part-13.md#api-293)
- **Shart va natija** O‘z omborlari. Exclusive uchun OwnSeriyo, umumiy omborda assignment guruhlaridan scope. Stock tab available lotlar, harakatda qty_delta belgisi kirim yoki chiqimni tanlaydi.
- **Rad va istisno** Doiradan tashqari ombor va material bo‘yicha detail rad. Sahifa chegarasi umumiy summani kesmasligi uchun summary alohida olinadi.
- **Ta’sir va saqlanadigan holat** O‘qish. Limitdan bitta ko‘p satr has_more ni beradi. Transfer tarixi guruhlangan. V2 snapshot tasdiqlangan, material-stock uchun alohida chaqiruvchi aniqlanmadi.
- **ERP** [`src/http/handlers/preparation.rs:187`](../../../src/http/handlers/preparation.rs#L187) `warehouse_material_scopes` · [`src/http/handlers/preparation.rs:273`](../../../src/http/handlers/preparation.rs#L273) `history` · [`src/http/handlers/preparation/material_stock.rs:3`](../../../src/http/handlers/preparation/material_stock.rs#L3) `material_stock`
- **V2** [`lib/src/core/api/preparation/mobile_api_preparation.dart:27`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_preparation.dart#L27) `preparationSnapshot`
- **Saqlash** [`src/db/postgres_preparation_parts/stock_snapshot.rs:18`](../../../src/db/postgres_preparation_parts/stock_snapshot.rs#L18) `snapshot_inner` · [`src/db/postgres_preparation/material_stock.rs:6`](../../../src/db/postgres_preparation/material_stock.rs#L6) `material_stock` · [`src/db/postgres_preparation/material_stock.rs:109`](../../../src/db/postgres_preparation/material_stock.rs#L109) `finish_page`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/prep.md#br-prep-016) · [Iz](../trace/prep.md#br-prep-016)
- **O‘zgarish ta’siri** [BR-PREP-008](../rules/prep.md#br-prep-008) Seriyo ochish, nomlash va o‘chirish · [BR-PREP-012](../rules/prep.md#br-prep-012) Transferni tayyorlovga qabul qilish · [BR-HISTORY-005](../rules/history.md#br-history-005) Tayyorlov jurnalini guruhlash
