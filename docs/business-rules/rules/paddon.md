# Paddon va ombor chegarasi

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-paddon) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/paddon.md) · [Kirish va SQL](../trace/paddon.md) · [Sinovlar](../coverage/paddon.md)

**Har bir karta uchun oxirgi tekshiruv** — ERP `7f4bea35`, V2 `ed74dd5c`. [To‘liq SHA va talqin](../README.md). Ishtirokchi roli har bir so‘rovni bajarish huquqini anglatmaydi. [Rol doirasi](../roles.md).

## BR-PADDON-001

**Ishlab chiqarish paddoni va ko‘rinish** — kesish uskunasiga tegishli paketlarni ajratish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md), [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`GET /v1/mobile/admin/production-maps/paddons`](../http/part-05.md#api-113) · [`GET /v1/mobile/admin/production-maps/paddons/detail`](../http/part-05.md#api-119) · [`GET /v1/mobile/admin/production-maps/paddons/qr/report`](../http/part-06.md#api-129) · [`POST /v1/mobile/admin/production-maps/paddons/create`](../http/part-05.md#api-117) · [`POST /v1/mobile/admin/production-maps/paddons/delete`](../http/part-05.md#api-118)
- **Shart va natija** Operatorga Cut apparati, assignment va ko‘rinish. Aparatchi odatda faqat o‘zi yaratganini ko‘radi. Nomzodlar va QR hisobot o‘qish huquqi bilan. Yaratish uchun yozish huquqi, location ≤160 va note ≤500 bayt.
- **Rad va istisno** Qulflangan, receipt bor, updated_at o‘zgargan yoki membership, receipt line yoki movement tarixi bo‘lgan paddon bo‘sh tursa ham o‘chirilmaydi.
- **Ta’sir va saqlanadigan holat** Yaratish yangi kod beradi. Delete FOR UPDATE ostida. UI da tasdiqdan keyin o‘chirish. Xato javobida kartani saqlash.
- **ERP** [`src/http/handlers/admin/production_maps/paddons.rs:127`](../../../src/http/handlers/admin/production_maps/paddons.rs#L127) `production_map_paddons` · [`src/http/handlers/admin/production_maps/paddons.rs:338`](../../../src/http/handlers/admin/production_maps/paddons.rs#L338) `resolve_paddon_apparatus` · [`src/http/handlers/admin/production_maps/paddons_parts/production_map_paddon_create.rs:1`](../../../src/http/handlers/admin/production_maps/paddons_parts/production_map_paddon_create.rs#L1) `production_map_paddon_create` · [`src/core/production_map/paddon/service.rs:90`](../../../src/core/production_map/paddon/service.rs#L90) `visible_paddons` · [`src/core/production_map/paddon/service.rs:172`](../../../src/core/production_map/paddon/service.rs#L172) `create_paddon_for_apparatus`
- **V2** [`lib/src/core/api/admin/mobile_api_paddons.dart:342`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L342) `adminPaddons` · [`lib/src/core/api/admin/mobile_api_paddons.dart:502`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L502) `adminPaddonDelete`
- **Saqlash** [`src/db/postgres_production_map/paddon/delete.rs:5`](../../../src/db/postgres_production_map/paddon/delete.rs#L5) `delete_paddon` · [`src/db/postgres_production_map/paddon/helpers.rs:253`](../../../src/db/postgres_production_map/paddon/helpers.rs#L253) `create_paddon_tx`
- **Tekshiruv** **ERP** [`paddon_visibility_defaults_to_owner_and_admin_can_enable_and_revoke_sharing`:7](../../../src/http/admin_route_tests/paddon_visibility.rs#L7) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/paddon.md#br-paddon-001) · [Iz](../trace/paddon.md#br-paddon-001)
- **O‘zgarish ta’siri** [BR-PADDON-002](../rules/paddon.md#br-paddon-002) Paddon boshqaruv sozlamasi · [BR-PADDON-004](../rules/paddon.md#br-paddon-004) WIP qo‘shish va yechish

## BR-PADDON-002

**Paddon boshqaruv sozlamasi** — ko‘rish va erkin ko‘chirishni alohida boshqarish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`rezka_master`](../roles/rezka_master.md), [`aparatchi`](../roles/aparatchi.md)
- **Kirish** [`GET /v1/mobile/admin/production-maps/paddons/management-settings`](../http/part-06.md#api-125) · [`PUT /v1/mobile/admin/production-maps/paddons/management-settings`](../http/part-06.md#api-126)
- **Shart va natija** PUT uchun AdminAccess yoki RezkaMasterAccess, qo‘shimcha admin workspace manager yoki rezka_master. Kamida bitta flag. GET operatorga ham capability bilan ochiq.
- **Rad va istisno** Aparatchi flagni o‘zgartirmaydi. Boshqaning paketini ko‘rish uni ko‘chirishga o‘zi yetarli emas. Erkinlik muhrni chetlab o‘tmaydi.
- **Ta’sir va saqlanadigan holat** Singleton bo‘yicha COALESCE berilmagan flagni saqlaydi. updated_by va vaqt yoziladi. Bir xil maydonda oldingi qiymat uchun CAS yo‘q.
- **ERP** [`src/http/handlers/admin/production_maps/paddon_management.rs:10`](../../../src/http/handlers/admin/production_maps/paddon_management.rs#L10) `production_map_paddon_management_settings` · [`src/http/router/mobile/rezka_master.rs:109`](../../../src/http/router/mobile/rezka_master.rs#L109) `allows` · [`src/core/production_map/paddon/service.rs:80`](../../../src/core/production_map/paddon/service.rs#L80) `update_paddon_settings`
- **V2** [`lib/src/core/api/admin/mobile_api_paddons.dart:204`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L204) `updatePaddonManagementSettings`
- **Saqlash** [`src/db/postgres_production_map/paddon/management.rs:26`](../../../src/db/postgres_production_map/paddon/management.rs#L26) `update`
- **Tekshiruv** **ERP** [`paddon_free_movement_is_off_by_default_and_only_admin_can_toggle_it`:6](../../../src/http/admin_route_tests/paddon_management.rs#L6) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/paddon.md#br-paddon-002) · [Iz](../trace/paddon.md#br-paddon-002)
- **O‘zgarish ta’siri** [BR-PADDON-001](../rules/paddon.md#br-paddon-001) Ishlab chiqarish paddoni va ko‘rinish · [BR-PADDON-005](../rules/paddon.md#br-paddon-005) Paddonlar o‘rtasida ko‘chirish · [BR-PADDON-008](../rules/paddon.md#br-paddon-008) Paddon muhrini ochish

## BR-PADDON-003

**Faol paddonni tanlash va natijaga qo‘llash** — yangi rulonni joriy tanlovga joylash. **VERIFIED** · ERP + V2

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md), [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`GET /v1/mobile/admin/production-maps/paddons/active`](../http/part-05.md#api-114) · [`PUT /v1/mobile/admin/production-maps/paddons/active`](../http/part-05.md#api-115) · [`POST /v1/mobile/admin/production-maps/queue-action`](../http/part-06.md#api-140)
- **Shart va natija** Cut, tegishli uskuna, role va ref. Trimdan keyin bo‘sh kod tanlovni olib tashlaydi. use_active_paddon belgilansa server yozish transactionida tanlovni qayta o‘qiydi.
- **Rad va istisno** Ko‘rinmaydigan, boshqa apparat, muhrlangan, qabul qilingan yoki Peremotka turidagi paddon rad. Peremotka output avtomatik qo‘shilmaydi.
- **Ta’sir va saqlanadigan holat** actor_role, actor_ref, apparatus_id bo‘yicha upsert. Bir xodimning ikki sessiyasi umumiy tanlovga ega. Umumiy queue snapshot o‘zgarmaydi. Eski output_paddon_code faol tanlovni bosmaydi.
- **ERP** [`src/http/handlers/admin/production_maps/paddons.rs:17`](../../../src/http/handlers/admin/production_maps/paddons.rs#L17) `production_map_active_paddon` · [`src/core/production_map/paddon/service.rs:128`](../../../src/core/production_map/paddon/service.rs#L128) `set_active_rezka_paddon` · [`src/core/production_map/prepared_queue_action.rs:116`](../../../src/core/production_map/prepared_queue_action.rs#L116) `attach_active_paddon`
- **V2** [`lib/src/core/api/admin/mobile_api_paddons.dart:318`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L318) `setActiveRezkaPaddon` · [`lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart:86`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L86) `_adminApparatusQueueActionResultBackend`
- **Saqlash** [`src/db/postgres_production_map/paddon/active.rs:61`](../../../src/db/postgres_production_map/paddon/active.rs#L61) `save` · [`src/db/postgres_production_map/paddon/output_assignment.rs:52`](../../../src/db/postgres_production_map/paddon/output_assignment.rs#L52) `selection_for_output`
- **Tekshiruv** **ERP** [`active_paddon_is_shared_by_sessions_but_isolated_by_authenticated_user`:43](../../../src/http/admin_route_tests/active_paddon.rs#L43) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/paddon.md#br-paddon-003) · [Iz](../trace/paddon.md#br-paddon-003)
- **O‘zgarish ta’siri** [BR-REZKA-002](../rules/rezka.md#br-rezka-002) Kadr yozish · [BR-PADDON-006](../rules/paddon.md#br-paddon-006) Paddon QR chop etish va muhrlash

## BR-PADDON-004

**WIP qo‘shish va yechish** — bir rulonning yagona faol paddonini yuritish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md), [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`POST /v1/mobile/admin/production-maps/paddons/items/add`](../http/part-05.md#api-120) · [`POST /v1/mobile/admin/production-maps/paddons/items/add-batch`](../http/part-06.md#api-121) · [`POST /v1/mobile/admin/production-maps/paddons/items/remove`](../http/part-06.md#api-122) · [`POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`](../http/part-06.md#api-123)
- **Shart va natija** Yozish vakolati, ko‘rinadigan, qabul qilinmagan va qulfsiz paddon. ID yoki yakka qo‘shishda QR. Batch trim va takrorsiz 1–500. Waiting yoki mos Peremotka.
- **Rad va istisno** Turlar aralashmaydi. Rulon bir xil paddonda bo‘lsa qayta qo‘shish no-op. Boshqa paddondan erkin rejimsiz olish rad. Erkin rejimda ham boshqa paketdagi Peremotka ko‘chmaydi. Yo‘q a’zoni yechish xato.
- **Ta’sir va saqlanadigan holat** FOR UPDATE va idx_mini_paddon_items_active_batch. Yechishda removed_at va xodim yoziladi. Gruppada bitta xato qolganini ham commit qildirmaydi. V2 tasdiqlashgacha skanlarni vaqtincha saqlaydi.
- **ERP** [`src/http/handlers/admin/production_maps/paddons_parts/production_map_paddon_create.rs:84`](../../../src/http/handlers/admin/production_maps/paddons_parts/production_map_paddon_create.rs#L84) `production_map_paddon_item_add` · [`src/http/handlers/admin/production_maps/paddons_parts/production_map_paddon_create.rs:203`](../../../src/http/handlers/admin/production_maps/paddons_parts/production_map_paddon_create.rs#L203) `production_map_paddon_items_remove` · [`src/core/production_map/paddon/service.rs:7`](../../../src/core/production_map/paddon/service.rs#L7) `normalize_paddon_batch_ids`
- **V2** [`lib/src/core/api/admin/mobile_api_paddons.dart:518`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L518) `adminPaddonAddWip` · [`lib/src/core/api/admin/mobile_api_paddons.dart:576`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L576) `adminPaddonRemoveWips`
- **Saqlash** [`src/db/postgres_production_map/paddon/helpers.rs:350`](../../../src/db/postgres_production_map/paddon/helpers.rs#L350) `add_paddon_items_with_scope` · [`src/db/postgres_production_map/paddon/helpers_parts/remove_paddon_items.rs:1`](../../../src/db/postgres_production_map/paddon/helpers_parts/remove_paddon_items.rs#L1) `remove_paddon_items` · [`src/db/postgres_production_map/paddon/movement.rs:142`](../../../src/db/postgres_production_map/paddon/movement.rs#L142) `move_items`
- **Tekshiruv** **V2** [`manually adds a Peremotka WIP to an empty paddon`:1494](../../../../accord_mobile_v2/test/aparatchi_paddons_test.dart#L1494) · o‘tdi [V03](../test-runs.md#v03). [Testlar va yetishmagan ssenariy](../coverage/paddon.md#br-paddon-004) · [Iz](../trace/paddon.md#br-paddon-004)
- **O‘zgarish ta’siri** [BR-PADDON-005](../rules/paddon.md#br-paddon-005) Paddonlar o‘rtasida ko‘chirish · [BR-PADDON-009](../rules/paddon.md#br-paddon-009) Paddon vaznini hisoblash

## BR-PADDON-005

**Paddonlar o‘rtasida ko‘chirish** — rulonning ishlab chiqaruvchisini yo‘qotmay paketini o‘zgartirish. **IMPLEMENTED** · ERP + V2

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md), [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`POST /v1/mobile/admin/production-maps/paddons/items/transfer`](../http/part-06.md#api-124)
- **Shart va natija** Turli manba va nishon. Admin workspace yoki tegishli Cut operatori. Ikki paddon va rulonning asl uskunasi scope da. Aparatchiga o‘zga paket uchun ko‘rinish ham erkin harakat ham kerak.
- **Rad va istisno** Muhr, receipt, Peremotka, boshqa manbaga tegishli yoki yaroqsiz a’zo rad. Har ikki apparat ruxsatda bo‘lsa ular farqli bo‘lishi mumkin.
- **Ta’sir va saqlanadigan holat** Tartiblangan ID lar lock qilinadi. Avvalgi membership yopiladi, yangisi yoziladi. Ishlab chiqaruvchi va WIP ID saqlanadi. V2 javob noaniq bo‘lsa ikkala ro‘yxatni qayta o‘qiydi.
- **ERP** [`src/http/handlers/admin/production_maps/paddon_transfer.rs:4`](../../../src/http/handlers/admin/production_maps/paddon_transfer.rs#L4) `production_map_paddon_items_transfer` · [`src/core/production_map/paddon/service.rs:43`](../../../src/core/production_map/paddon/service.rs#L43) `transfer_paddon_items_with_scope`
- **V2** [`lib/src/core/api/admin/mobile_api_paddon_transfer.dart:4`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddon_transfer.dart#L4) `transferPaddonItems`
- **Saqlash** [`src/db/postgres_production_map/paddon/transfer.rs:15`](../../../src/db/postgres_production_map/paddon/transfer.rs#L15) `transfer` · [`src/db/postgres_production_map/paddon/transfer.rs:80`](../../../src/db/postgres_production_map/paddon/transfer.rs#L80) `transfer` · [`src/db/postgres_production_map/paddon/movement.rs:6`](../../../src/db/postgres_production_map/paddon/movement.rs#L6) `ensure_apparatus_access`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/paddon.md#br-paddon-005) · [Iz](../trace/paddon.md#br-paddon-005)
- **O‘zgarish ta’siri** [BR-PADDON-002](../rules/paddon.md#br-paddon-002) Paddon boshqaruv sozlamasi · [BR-PADDON-004](../rules/paddon.md#br-paddon-004) WIP qo‘shish va yechish · [BR-PADDON-010](../rules/paddon.md#br-paddon-010) Paddonni omborga qabul qilish

## BR-PADDON-006

**Paddon QR chop etish va muhrlash** — chop javobidan keyin paket tarkibini yopish. **VERIFIED** · ERP + V2

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md), [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`werka`](../roles/werka.md), [`qolipchi`](../roles/qolipchi.md), [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md), [`boyoqchi`](../roles/boyoqchi.md), [`material_taminotchi`](../roles/material_taminotchi.md), [`homashyo_rezkachi`](../roles/homashyo_rezkachi.md), [`supplier`](../roles/supplier.md), [`customer`](../roles/customer.md)
- **Kirish** [`POST /v1/mobile/admin/production-maps/paddons/qr/print`](../http/part-06.md#api-128) · [`POST /v1/mobile/admin/production-maps/paddons/qr/confirm`](../http/part-06.md#api-127)
- **Shart va natija** Print handler token, paddon va operator doirasini tekshiradi. Testdagi o‘nta rolga qayta chop ochiq. Umumiy router cheklovlari, jumladan tayyorlov ishchisida taqiq, saqlanadi. Muhrlash uchun ApparatusQueueManage, kamida bitta tegishli Cut va ko‘rinadigan paddon.
- **Rad va istisno** Qayta chopning o‘zi tahrir vakolati bermaydi. V2 chop xatosida confirm yubormaydi. Confirm endpointi mustaqil, drayver kvitansiyasi mavjudligi handlerda tekshirilmaydi.
- **Ta’sir va saqlanadigan holat** Birinchi confirm locked_at va locked_by yozadi. Hamma foydalanuvchining shu kodga faol tanlovlari tozalanadi. Takror prompt qaytarmaydi. Jismoniy nusxalar soni alohida. Confirm javobidagi apparatuses o‘sha ijrochining avvalgi faol tanlovlariga asoslanadi. Tozalash esa shu paddon kodiga ega barcha tanlovlarda bajariladi.
- **ERP** [`src/http/handlers/admin/production_maps/paddons.rs:252`](../../../src/http/handlers/admin/production_maps/paddons.rs#L252) `production_map_paddon_qr_print` · [`src/http/handlers/admin/production_maps/paddons.rs:365`](../../../src/http/handlers/admin/production_maps/paddons.rs#L365) `ensure_paddon_access` · [`src/http/handlers/admin/production_maps/paddon_print_lock.rs:105`](../../../src/http/handlers/admin/production_maps/paddon_print_lock.rs#L105) `production_map_paddon_print_confirm`
- **V2** [`lib/src/core/api/admin/mobile_api_paddons.dart:398`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L398) `adminPaddonPrintQr` · [`lib/src/core/api/admin/mobile_api_paddons.dart:247`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L247) `confirmPaddonPrint`
- **Saqlash** [`src/db/postgres_production_map/paddon/print_lock.rs:77`](../../../src/db/postgres_production_map/paddon/print_lock.rs#L77) `confirm` · [`src/db/postgres_production_map/paddon/print_lock.rs:96`](../../../src/db/postgres_production_map/paddon/print_lock.rs#L96) `confirm` · [`src/db/postgres_production_map/paddon/print_lock.rs:100`](../../../src/db/postgres_production_map/paddon/print_lock.rs#L100) `confirm` · [`src/db/postgres_production_map/paddon/print_lock.rs:105`](../../../src/db/postgres_production_map/paddon/print_lock.rs#L105) `confirm` · [`src/db/postgres_production_map/paddon/print_lock.rs:115`](../../../src/db/postgres_production_map/paddon/print_lock.rs#L115) `confirm`
- **Tekshiruv** **ERP** [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon`:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/paddon.md#br-paddon-006) · [Iz](../trace/paddon.md#br-paddon-006)
- **O‘zgarish ta’siri** [BR-QR-004](../rules/qr.md#br-qr-004) QR qayta chop etish · [BR-PADDON-007](../rules/paddon.md#br-paddon-007) Muhrdan so‘ng navbatdagi paddon · [BR-PADDON-008](../rules/paddon.md#br-paddon-008) Paddon muhrini ochish

## BR-PADDON-007

**Muhrdan so‘ng navbatdagi paddon** — yangi natijalar uchun bitta davomchi tanlash. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md)
- **Kirish** [`POST /v1/mobile/admin/production-maps/paddons/active/next`](../http/part-05.md#api-116)
- **Shart va natija** ApparatusQueueManage, mos biriktirilgan Cut, ko‘rinadigan va qulflangan manba. V2 tasdiqda keyingi paketni so‘raydi.
- **Rad va istisno** Mos bo‘lmagan uskuna yoki ochiq manba rad. Avvalgi davomchi muhrlangan yoxud receiptli bo‘lsa yangi paket o‘z-o‘zidan ochilmaydi.
- **Ta’sir va saqlanadigan holat** source_code, rol, ref va apparat bo‘yicha davomchi qayta ishlatiladi. Yangi yoki mavjud kod faol tanlov bo‘ladi. Rad etilgan prompt eski muhrni ochmaydi.
- **ERP** [`src/http/handlers/admin/production_maps/paddon_print_lock.rs:149`](../../../src/http/handlers/admin/production_maps/paddon_print_lock.rs#L149) `production_map_paddon_next`
- **V2** [`lib/src/core/api/admin/mobile_api_paddons.dart:282`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L282) `createActivePaddonSuccessor`
- **Saqlash** [`src/db/postgres_production_map/paddon/print_lock.rs:120`](../../../src/db/postgres_production_map/paddon/print_lock.rs#L120) `successor` · [`src/db/postgres_production_map/paddon/print_lock.rs:143`](../../../src/db/postgres_production_map/paddon/print_lock.rs#L143) `successor` · [`src/db/postgres_production_map/paddon/print_lock.rs:148`](../../../src/db/postgres_production_map/paddon/print_lock.rs#L148) `successor` · [`src/db/postgres_production_map/paddon/print_lock.rs:171`](../../../src/db/postgres_production_map/paddon/print_lock.rs#L171) `successor`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/paddon.md#br-paddon-007) · [Iz](../trace/paddon.md#br-paddon-007)
- **O‘zgarish ta’siri** [BR-PADDON-003](../rules/paddon.md#br-paddon-003) Faol paddonni tanlash va natijaga qo‘llash · [BR-PADDON-008](../rules/paddon.md#br-paddon-008) Paddon muhrini ochish

## BR-PADDON-008

**Paddon muhrini ochish** — qabul qilinmagan paketga tahrirni qaytarish. **VERIFIED** · ERP + V2

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md), [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md)
- **Kirish** [`POST /v1/mobile/admin/production-maps/paddons/unlock`](../http/part-06.md#api-130)
- **Shart va natija** Yozish huquqi, ko‘rinish, bo‘sh bo‘lmagan ref. Admin, brigader, Rezka master, erkin rejim yoki shu ref bilan qulflagan aparatchi.
- **Rad va istisno** Receipt bo‘lsa unlock rad. Boshqa aparatchi erkin rejimsiz rad. V2 can_unlock bayrog‘ini kutadi.
- **Ta’sir va saqlanadigan holat** Muhr maydonlari tozalanadi va davomchi bog‘lanishlari o‘chadi. Oldingi faol tanlov qayta yaratilmaydi. Qulfsiz holatda yangi seal tarixi yozilmaydi. Davomchi paddonning o‘zi va undagi amaldagi tanlov saqlanadi.
- **ERP** [`src/http/handlers/admin/production_maps/paddon_print_lock.rs:44`](../../../src/http/handlers/admin/production_maps/paddon_print_lock.rs#L44) `production_map_paddon_unlock` · [`src/core/production_map/paddon/types.rs:94`](../../../src/core/production_map/paddon/types.rs#L94) `paddon_unlock_actor_allowed` · [`src/core/production_map/paddon/types.rs:102`](../../../src/core/production_map/paddon/types.rs#L102) `paddon_unlock_actor_allowed`
- **V2** [`lib/src/core/api/admin/mobile_api_paddons.dart:168`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L168) `unlockPaddon`
- **Saqlash** [`src/db/postgres_production_map/paddon/print_lock.rs:37`](../../../src/db/postgres_production_map/paddon/print_lock.rs#L37) `unlock` · [`src/db/postgres_production_map/paddon/print_lock.rs:52`](../../../src/db/postgres_production_map/paddon/print_lock.rs#L52) `unlock` · [`src/db/postgres_production_map/paddon/print_lock.rs:63`](../../../src/db/postgres_production_map/paddon/print_lock.rs#L63) `unlock`
- **Tekshiruv** **ERP** [`brigader_can_unlock_another_workers_paddon_without_free_movement`:56](../../../src/core/production_map/tests/brigader.rs#L56) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/paddon.md#br-paddon-008) · [Iz](../trace/paddon.md#br-paddon-008)
- **O‘zgarish ta’siri** [BR-PADDON-002](../rules/paddon.md#br-paddon-002) Paddon boshqaruv sozlamasi · [BR-PADDON-006](../rules/paddon.md#br-paddon-006) Paddon QR chop etish va muhrlash

## BR-PADDON-009

**Paddon vaznini hisoblash** — noma’lum massa va nolni farqlash. **VERIFIED** · ERP + V2

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md), [`admin`](../roles/admin.md), [`brigader`](../roles/brigader.md), [`werka`](../roles/werka.md)
- **Kirish** [`GET /v1/mobile/admin/production-maps/paddons/detail`](../http/part-05.md#api-119) · [`GET /v1/mobile/admin/production-maps/paddons/qr/report`](../http/part-06.md#api-129) · [`GET /v1/mobile/werka/paddons/preview`](../http/part-19.md#api-442)
- **Shart va natija** Har batch ID bir marta. Avval tuzatilgan gross, tuzatish yo‘q bo‘lsa gross_qty, u yo‘q yoki null bo‘lsa finished_goods_kg. include_bobina_in_net bo‘lsa net = gross, aks holda bobina ayiriladi.
- **Rad va istisno** Gross aniq olib tashlangan, musbat emas yoki yaroqsiz bo‘lsa unknown. Tara noma’lum yoki grossdan katta bo‘lsa net noma’lum. Yetishmagan qiymat qisman summa bilan almashtirilmaydi.
- **Ta’sir va saqlanadigan holat** Gross va net alohida aniq birliklarda yig‘iladi. Bo‘shda 0. Receipt tarixini va joriy qiymatni ajratish kerak.
- **ERP** [`src/core/production_map/paddon/weights.rs:40`](../../../src/core/production_map/paddon/weights.rs#L40) `product_weights` · [`src/core/production_map/paddon/weights.rs:70`](../../../src/core/production_map/paddon/weights.rs#L70) `set_totals`
- **V2** [`lib/src/core/api/admin/mobile_api_paddons.dart:371`](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L371) `adminPaddonDetail` · [`lib/src/core/api/werka/mobile_api_werka_paddons.dart:44`](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_paddons.dart#L44) `werkaPaddonPreview`
- **Saqlash** [`src/db/postgres_production_map/paddon/weights.rs:7`](../../../src/db/postgres_production_map/paddon/weights.rs#L7) `load_batches`
- **Tekshiruv** **ERP** [`missing_gross_or_core_is_unknown_independently`:157](../../../src/core/production_map/paddon/weights.rs#L157) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/paddon.md#br-paddon-009) · [Iz](../trace/paddon.md#br-paddon-009)
- **O‘zgarish ta’siri** [BR-CALC-001](../rules/calc.md#br-calc-001) Rulon netto va qoldiq · [BR-QR-003](../rules/qr.md#br-qr-003) Rulon qiymatini tuzatish · [BR-PADDON-010](../rules/paddon.md#br-paddon-010) Paddonni omborga qabul qilish

## BR-PADDON-010

**Paddonni omborga qabul qilish** — oxirgi bosqich mahsulotlarini birga qabul qilish. **VERIFIED** · ERP + V2

- **Ishtirokchilar** [`werka`](../roles/werka.md)
- **Kirish** [`GET /v1/mobile/werka/paddons/preview`](../http/part-19.md#api-442) · [`GET /v1/mobile/werka/qr/preview`](../http/part-19.md#api-444) · [`POST /v1/mobile/werka/paddons/receive`](../http/part-19.md#api-443)
- **Shart va natija** Aniq werka, WerkaAccess, biriktirilgan ombor. Preview o‘qish. Yangi receipt uchun snapshot token, aniq batchlar, har biri final work stage, finished goods, Waiting va mahsulot kodi bor.
- **Rad va istisno** Boshqa ombordagi receipt yopiq. A’zolik yoki snapshot o‘zgarsa conflict. Takroriy receipt ombor va tartiblangan batch ID lar teng bo‘lsa mavjud natijani qaytaradi. Yangi token bilan qayta yaratmaydi.
- **Ta’sir va saqlanadigan holat** Bir transactionda batchlar, stocklar, har bir receipt line, inventory movement, location va receipt_json. Asl ishlab chiqaruvchi saqlanadi. Noaniq HTTP natijasida V2 preview yangilaydi. Rulon va stockda haqiqiy qabulchi ref, umumiy lifecycle yangilash funksiyasiga esa werka va warehouse-worker uzatiladi.
- **ERP** [`src/http/handlers/admin/production_maps/wip.rs:249`](../../../src/http/handlers/admin/production_maps/wip.rs#L249) `werka_paddon_preview` · [`src/http/handlers/admin/production_maps/wip.rs:329`](../../../src/http/handlers/admin/production_maps/wip.rs#L329) `werka_paddon_receive` · [`src/core/production_map/paddon/receive.rs:50`](../../../src/core/production_map/paddon/receive.rs#L50) `receive_paddon` · [`src/core/production_map/paddon/receive.rs:163`](../../../src/core/production_map/paddon/receive.rs#L163) `validate_receipt_retry` · [`src/core/production_map/queue/support.rs:410`](../../../src/core/production_map/queue/support.rs#L410) `mark_finished_goods_batch_received` · [`src/core/production_map/queue/support.rs:395`](../../../src/core/production_map/queue/support.rs#L395) `finished_goods_stock_payload`
- **V2** [`lib/src/core/api/werka/mobile_api_werka_paddons.dart:57`](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_paddons.dart#L57) `werkaReceivePaddon`
- **Saqlash** [`src/db/postgres_production_map/paddon/receipts.rs:49`](../../../src/db/postgres_production_map/paddon/receipts.rs#L49) `commit` · [`src/db/postgres_production_map/paddon/receipts.rs:215`](../../../src/db/postgres_production_map/paddon/receipts.rs#L215) `insert_paddon_receipt_lines` · [`src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs:431`](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L431) `receive_finished_goods_batches_tx` · [`src/db/postgres_production_map/paddon/receipts.rs:117`](../../../src/db/postgres_production_map/paddon/receipts.rs#L117) `commit` · [`src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs:447`](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L447) `receive_finished_goods_batches_tx`
- **Tekshiruv** **ERP** [`werka_paddon_receipt_requires_auth_and_exact_role`:8](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L8) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/paddon.md#br-paddon-010) · [Iz](../trace/paddon.md#br-paddon-010)
- **O‘zgarish ta’siri** [BR-PADDON-011](../rules/paddon.md#br-paddon-011) Bitta tayyor WIPni qabul qilish · [BR-PADDON-008](../rules/paddon.md#br-paddon-008) Paddon muhrini ochish · [BR-MAP-012](../rules/map.md#br-map-012) Stage yakuni · [BR-CLOSE-003](../rules/close.md#br-close-003) Reopen manbalarini ajratish

## BR-PADDON-011

**Bitta tayyor WIPni qabul qilish** — paketdan tashqari rulonni omborga topshirish. **CONFLICT** · [C-08](../inconsistencies.md#c-08) · ERP + V2

- **Ishtirokchilar** [`werka`](../roles/werka.md)
- **Kirish** [`GET /v1/mobile/werka/qr/preview`](../http/part-19.md#api-444) · [`POST /v1/mobile/werka/wip/receive`](../http/part-19.md#api-445) · [`POST /v1/mobile/admin/production-maps/finished-goods/receive`](../http/part-04.md#api-085)
- **Shart va natija** WerkaAccess va aniq werka, biriktirilgan ombor. Universal QR bitta turga mos, yakuniy Waiting, mahsulot, faol uskuna, order nazorati, joy va snapshot_token tekshiriladi.
- **Rad va istisno** Universal yo‘lda paketdagi, ishlatilgan, ko‘chgan, aralash QR yoki eskirgan snapshot rad. Shu ombor va avvalgi receipt tokenida qayta olish mumkin. Eski admin URL final, Waiting va QR ni tekshiradi, teng kuchli snapshot, membership hamda retry tekshiruvi ko‘rinmaydi.
- **Ta’sir va saqlanadigan holat** Universal yo‘lda DB qayta solishtiradi. Ikkala yo‘lda stock, batch va lifecycle yozuvi hamda ombor xabari. Admin yo‘lini V2 da bevosita chaqiruvchi topilmadi. Rulon va stockda haqiqiy qabulchi ref, umumiy lifecycle yangilash funksiyasiga esa werka va warehouse-worker uzatiladi.
- **ERP** [`src/http/handlers/admin/production_maps/warehouse_qr.rs:70`](../../../src/http/handlers/admin/production_maps/warehouse_qr.rs#L70) `werka_qr_preview` · [`src/http/handlers/admin/production_maps/warehouse_qr.rs:153`](../../../src/http/handlers/admin/production_maps/warehouse_qr.rs#L153) `werka_wip_receive` · [`src/core/production_map/wip/warehouse.rs:74`](../../../src/core/production_map/wip/warehouse.rs#L74) `receive_blocked_reason` · [`src/core/production_map/wip/warehouse.rs:135`](../../../src/core/production_map/wip/warehouse.rs#L135) `receive_warehouse_wip` · [`src/http/handlers/admin/production_maps/wip.rs:358`](../../../src/http/handlers/admin/production_maps/wip.rs#L358) `production_map_finished_goods_receive` · [`src/core/production_map/wip/service.rs:187`](../../../src/core/production_map/wip/service.rs#L187) `receive_finished_goods` · [`src/core/production_map/queue/support.rs:410`](../../../src/core/production_map/queue/support.rs#L410) `mark_finished_goods_batch_received` · [`src/core/production_map/queue/support.rs:395`](../../../src/core/production_map/queue/support.rs#L395) `finished_goods_stock_payload`
- **V2** [`lib/src/core/api/werka/mobile_api_werka_paddons.dart:159`](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_paddons.dart#L159) `werkaReceiveWip`
- **Saqlash** [`src/db/postgres_production_map/warehouse_wip.rs:87`](../../../src/db/postgres_production_map/warehouse_wip.rs#L87) `commit` · [`src/db/postgres_production_map/progress/helpers_parts/store_finished_goods_batch_tx.rs:1`](../../../src/db/postgres_production_map/progress/helpers_parts/store_finished_goods_batch_tx.rs#L1) `store_finished_goods_batch_tx` · [`src/db/postgres_production_map/lifecycle.rs:348`](../../../src/db/postgres_production_map/lifecycle.rs#L348) `refresh_production_order_lifecycle_tx` · [`src/db/postgres_production_map/warehouse_wip.rs:124`](../../../src/db/postgres_production_map/warehouse_wip.rs#L124) `commit` · [`src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs:447`](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L447) `receive_finished_goods_batches_tx`
- **Tekshiruv** [Tafovut](../inconsistencies.md#c-08). [Testlar va yetishmagan ssenariy](../coverage/paddon.md#br-paddon-011) · [Iz](../trace/paddon.md#br-paddon-011)
- **O‘zgarish ta’siri** [BR-PADDON-010](../rules/paddon.md#br-paddon-010) Paddonni omborga qabul qilish · [BR-WIP-005](../rules/wip.md#br-wip-005) WIP ro‘yxati

## BR-PADDON-012

**Xomashyo paddoni kirimi** — donalar va hali tortilmagan birliklarni hisobga olish. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md), [`material_taminotchi`](../roles/material_taminotchi.md)
- **Kirish** [`GET /v1/mobile/raw-material-paddons`](../http/part-17.md#api-389) · [`POST /v1/mobile/raw-material-paddons`](../http/part-17.md#api-390)
- **Shart va natija** Master PreparationAccess, ta’minotchi o‘qishda GscaleCatalogRead, yozishda GscalePrint. O‘z ombori va material doirasi. Jami ≤200, har count musbat. Faqat master bo‘sh paddon yarata oladi.
- **Rad va istisno** Nom 80 belgidan uzun, guruh ombor, noto‘g‘ri lot yoki rulondan boshqa turda en va mikron rad. Bitta request_id bilan boshqa tarkib conflict.
- **Ta’sir va saqlanadigan holat** Role va ref doirasi. O‘lchangan birlikka stock, o‘lchanmaganiga unweighed. Master uchun tegishli receipt ham yaratiladi. Bu kodlar ishlab chiqarish paddoni kodidan mustaqil.
- **ERP** [`src/http/handlers/preparation/paddons.rs:9`](../../../src/http/handlers/preparation/paddons.rs#L9) `paddon_actor` · [`src/http/handlers/preparation/paddons.rs:133`](../../../src/http/handlers/preparation/paddons.rs#L133) `receive_raw_material_paddon`
- **V2** [`lib/src/core/api/preparation/mobile_api_material_paddons.dart:82`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L82) `receiveMaterialPaddon`
- **Saqlash** [`src/db/postgres_preparation/paddons.rs:61`](../../../src/db/postgres_preparation/paddons.rs#L61) `validate` · [`src/db/postgres_preparation/paddons.rs:214`](../../../src/db/postgres_preparation/paddons.rs#L214) `receive_raw_material_paddon` · [`src/db/postgres_preparation/paddons.rs:379`](../../../src/db/postgres_preparation/paddons.rs#L379) `paddon_material` · [`src/db/postgres_preparation/paddons.rs:447`](../../../src/db/postgres_preparation/paddons.rs#L447) `receive_paddon_unit` · [`src/db/postgres_preparation/paddons.rs:230`](../../../src/db/postgres_preparation/paddons.rs#L230) `receive_raw_material_paddon` · [`src/db/postgres_preparation/paddons.rs:251`](../../../src/db/postgres_preparation/paddons.rs#L251) `receive_raw_material_paddon` · [`src/db/postgres_preparation/paddons.rs:262`](../../../src/db/postgres_preparation/paddons.rs#L262) `receive_raw_material_paddon` · [`src/db/postgres_preparation/paddons.rs:270`](../../../src/db/postgres_preparation/paddons.rs#L270) `receive_raw_material_paddon`
- **Tekshiruv** Asosiy tarmoq uchun o‘tgan test yo‘q. [Testlar va yetishmagan ssenariy](../coverage/paddon.md#br-paddon-012) · [Iz](../trace/paddon.md#br-paddon-012)
- **O‘zgarish ta’siri** [BR-PADDON-013](../rules/paddon.md#br-paddon-013) Rulonlarni xomashyo paddoniga biriktirish · [BR-PREP-011](../rules/prep.md#br-prep-011) Kirim va GScale oddiy kirimi

## BR-PADDON-013

**Rulonlarni xomashyo paddoniga biriktirish** — jurnal yoki inventardan yaroqli stockni paketlash. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md), [`material_taminotchi`](../roles/material_taminotchi.md)
- **Kirish** [`POST /v1/mobile/preparation/production/paddon-options`](../http/part-13.md#api-312) · [`POST /v1/mobile/preparation/production/paddon-attach`](../http/part-13.md#api-311) · [`POST /v1/mobile/raw-material-paddons/roll-options`](../http/part-17.md#api-396) · [`POST /v1/mobile/raw-material-paddons/roll-attach`](../http/part-17.md#api-394)
- **Shart va natija** Jurnalda master, aniq receipt yoki batch tanlovi. Inventory yo‘lida master yoki ta’minotchi uchun katalog, InventoryMovementManage va MaterialPaddonPack hamda item guruhlar. Bitta tanlovda bir rulon bir marta. Master inventar yo‘lida request_id ga inventory: prefiksi qo‘shiladi. Shu sababli jurnal va inventardagi bir xil mijoz kalitlari bir amal sifatida tanilmaydi.
- **Rad va istisno** Kutilgan to‘plam o‘zgarsa rad. Oddiy jurnal tanlovida bitta ombor. transfer_between_warehouses bilan faqat yaroqli omborlar orasida. Ayni kalit boshqa paddon yoki ro‘yxat bilan conflict.
- **Ta’sir va saqlanadigan holat** Yangi birliklar, packed stock va transfer bo‘lsa manba hamda nishon xabari. Replay avval saqlangan ID larni solishtiradi. Tayyor QR kelib chiqishi saqlanadi.
- **ERP** [`src/http/handlers/preparation/paddons.rs:60`](../../../src/http/handlers/preparation/paddons.rs#L60) `inventory_paddon_actor` · [`src/http/handlers/preparation/paddons.rs:179`](../../../src/http/handlers/preparation/paddons.rs#L179) `attach_prepared_rolls`
- **V2** [`lib/src/core/api/preparation/mobile_api_material_paddons.dart:165`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L165) `attachInventoryRollsToPaddon` · [`lib/src/core/api/preparation/mobile_api_material_paddons.dart:256`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L256) `attachPreparationRollsToPaddon`
- **Saqlash** [`src/db/postgres_preparation/paddons/attachments.rs:214`](../../../src/db/postgres_preparation/paddons/attachments.rs#L214) `attach_prepared_rolls` · [`src/db/postgres_preparation/paddons/attachments.rs:340`](../../../src/db/postgres_preparation/paddons/attachments.rs#L340) `save_paddon_attachment` · [`src/db/postgres_preparation/paddons/inventory_attachments.rs:88`](../../../src/db/postgres_preparation/paddons/inventory_attachments.rs#L88) `attach_inventory_rolls` · [`src/db/postgres_preparation/paddons/inventory_attachments.rs:169`](../../../src/db/postgres_preparation/paddons/inventory_attachments.rs#L169) `inventory_rolls` · [`src/db/postgres_preparation/paddons/inventory_attachments.rs:99`](../../../src/db/postgres_preparation/paddons/inventory_attachments.rs#L99) `attach_inventory_rolls` · [`src/db/postgres_preparation/paddons/inventory_attachments.rs:107`](../../../src/db/postgres_preparation/paddons/inventory_attachments.rs#L107) `attach_inventory_rolls` · [`src/db/postgres_preparation/paddons/inventory_attachments.rs:124`](../../../src/db/postgres_preparation/paddons/inventory_attachments.rs#L124) `attach_inventory_rolls`
- **Tekshiruv** Asosiy tarmoq uchun o‘tgan test yo‘q. [Testlar va yetishmagan ssenariy](../coverage/paddon.md#br-paddon-013) · [Iz](../trace/paddon.md#br-paddon-013)
- **O‘zgarish ta’siri** [BR-PADDON-014](../rules/paddon.md#br-paddon-014) Paddondan to‘liq va qisman chiqim · [BR-HISTORY-005](../rules/history.md#br-history-005) Tayyorlov jurnalini guruhlash · [BR-STOCK-002](../rules/stock.md#br-stock-002) Aktivni joylashtirish

## BR-PADDON-014

**Paddondan to‘liq va qisman chiqim** — aniq o‘lchovni chiqarib qoldiqni kuzatish. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md), [`material_taminotchi`](../roles/material_taminotchi.md)
- **Kirish** [`GET /v1/mobile/raw-material-paddons/issues`](../http/part-17.md#api-391) · [`POST /v1/mobile/raw-material-paddons/issues`](../http/part-17.md#api-392)
- **Shart va natija** Paddon egasi va yozish ruxsati. Musbat line_no, 1–200 vazn. Qisman chiqimda bir dona, open_unit_no va expected_open_kg birga. Ta’minotchida harakat uchun qo‘shimcha InventoryMovementManage.
- **Rad va istisno** Tayyor QR faqat o‘zi, to‘liq va shu omborga. State manzili faqat ta’minotchi va faol state. Kutilgan vazn berilganida kg + qoldiq unga teng bo‘lsin. Yetarli dona bo‘lmasa rad.
- **Ta’sir va saqlanadigan holat** Qismlanganda qoldiq on_paddon, to‘liq yechilganda available yoki ko‘chirish holati. Issue tarixi, label va transfer status saqlanadi. Bir xil paddon va kalit uchun body qayta tekshiriladi.
- **ERP** [`src/http/handlers/preparation/paddons.rs:217`](../../../src/http/handlers/preparation/paddons.rs#L217) `issue_raw_material_paddon`
- **V2** [`lib/src/core/api/preparation/mobile_api_material_paddons.dart:299`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L299) `issueMaterialPaddon`
- **Saqlash** [`src/db/postgres_preparation/paddons/issues.rs:42`](../../../src/db/postgres_preparation/paddons/issues.rs#L42) `quantities` · [`src/db/postgres_preparation/paddons/issues.rs:109`](../../../src/db/postgres_preparation/paddons/issues.rs#L109) `issue_raw_material_paddon` · [`src/db/postgres_preparation/paddons/issues.rs:185`](../../../src/db/postgres_preparation/paddons/issues.rs#L185) `issue_raw_material_paddon` · [`src/db/postgres_preparation/paddons/issues.rs:434`](../../../src/db/postgres_preparation/paddons/issues.rs#L434) `weigh_paddon_unit` · [`src/db/postgres_preparation/paddons/issues.rs:122`](../../../src/db/postgres_preparation/paddons/issues.rs#L122) `issue_raw_material_paddon` · [`src/db/postgres_preparation/paddons/issues.rs:125`](../../../src/db/postgres_preparation/paddons/issues.rs#L125) `issue_raw_material_paddon` · [`src/db/postgres_preparation/paddons/issues.rs:132`](../../../src/db/postgres_preparation/paddons/issues.rs#L132) `issue_raw_material_paddon` · [`src/db/postgres_preparation/paddons/issues.rs:453`](../../../src/db/postgres_preparation/paddons/issues.rs#L453) `weigh_paddon_unit` · [`src/db/postgres_preparation/paddons/issues.rs:465`](../../../src/db/postgres_preparation/paddons/issues.rs#L465) `weigh_paddon_unit`
- **Tekshiruv** Asosiy tarmoq uchun o‘tgan test yo‘q. [Testlar va yetishmagan ssenariy](../coverage/paddon.md#br-paddon-014) · [Iz](../trace/paddon.md#br-paddon-014)
- **O‘zgarish ta’siri** [BR-PADDON-015](../rules/paddon.md#br-paddon-015) Paddon chiqimi yorlig‘ini belgilash · [BR-SPLIT-005](../rules/split.md#br-split-005) Bo‘lishni saqlash va qayta yuborish · [BR-STOCK-002](../rules/stock.md#br-stock-002) Aktivni joylashtirish

## BR-PADDON-015

**Paddon chiqimi yorlig‘ini belgilash** — qaysi urinish tasdiqlanganini saqlash. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md), [`material_taminotchi`](../roles/material_taminotchi.md)
- **Kirish** [`POST /v1/mobile/raw-material-paddons/issues/print`](../http/part-17.md#api-393)
- **Shart va natija** Egasi, biriktirilgan ombor va issue javobidagi aniq barcode. Start uchun 8–128 belgili attempt va mos previous_attempt. Tasdiq ayni attemptga.
- **Rad va istisno** Split orqali chiqqan raw_material_split_id, boshqa barcode yoki eski urinish rad. Bir xil start oldingi holatga qaytishi mumkin.
- **Ta’sir va saqlanadigan holat** Label print satri va printed belgisi yangilanadi. Stock qayta chiqarilmaydi. Qurilmaning fizik natijasi mustaqil.
- **ERP** [`src/http/handlers/preparation/paddons.rs:258`](../../../src/http/handlers/preparation/paddons.rs#L258) `track_paddon_print`
- **V2** [`lib/src/core/api/preparation/mobile_api_material_paddons.dart:334`](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L334) `trackPaddonLabel`
- **Saqlash** [`src/db/postgres_preparation/paddons/printing.rs:22`](../../../src/db/postgres_preparation/paddons/printing.rs#L22) `track_paddon_print` · [`src/db/postgres_preparation/paddons/printing.rs:60`](../../../src/db/postgres_preparation/paddons/printing.rs#L60) `track_paddon_print` · [`src/db/postgres_preparation/paddons/printing.rs:45`](../../../src/db/postgres_preparation/paddons/printing.rs#L45) `track_paddon_print` · [`src/db/postgres_preparation/paddons/printing.rs:64`](../../../src/db/postgres_preparation/paddons/printing.rs#L64) `track_paddon_print` · [`src/db/postgres_preparation/paddons/printing.rs:68`](../../../src/db/postgres_preparation/paddons/printing.rs#L68) `track_paddon_print` · [`src/db/postgres_preparation/paddons/printing.rs:73`](../../../src/db/postgres_preparation/paddons/printing.rs#L73) `track_paddon_print`
- **Tekshiruv** Asosiy tarmoq uchun o‘tgan test yo‘q. [Testlar va yetishmagan ssenariy](../coverage/paddon.md#br-paddon-015) · [Iz](../trace/paddon.md#br-paddon-015)
- **O‘zgarish ta’siri** [BR-PADDON-014](../rules/paddon.md#br-paddon-014) Paddondan to‘liq va qisman chiqim · [BR-SPLIT-006](../rules/split.md#br-split-006) Bola rulon yorlig‘ini qayta olish
