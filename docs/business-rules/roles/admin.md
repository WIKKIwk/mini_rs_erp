# admin

[Rollar](../roles.md) · [Indeks](../INDEX.md) · [Qarorlar](../decisions.md) · [Ish almashinuvi](../cross-role.md)

Boshqaruv, katalog, uskuna, texnologik xarita, ruxsat va hisobot. AdminAccess shartini, admin workspace yordamchisini hamda aniq admin rolini alohida tekshirish kerak. Ishchi, omborchi va mahsulot ko‘chiruvchi qolipchi o‘rnini avtomatik bosa olmaydi.

**Doira** Asosiy · [`Admin`:122](../../../src/core/authz/normalize.rs#L122) · [`admin`:14](../../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L14)

**Tayinlovsiz default to‘plam** [`production.map.read`:72](../../../src/core/authz_catalog.rs#L72) · [`production.order.create`:78](../../../src/core/authz_catalog.rs#L78) · [`production.order.edit`:84](../../../src/core/authz_catalog.rs#L84) · [`production.map.edit`:90](../../../src/core/authz_catalog.rs#L90) · [`admin.access`:108](../../../src/core/authz_catalog.rs#L108) · [`role.capability.read`:114](../../../src/core/authz_catalog.rs#L114) · [`role.capability.manage`:120](../../../src/core/authz_catalog.rs#L120) · [`admin.settings.read`:126](../../../src/core/authz_catalog.rs#L126) · [`admin.settings.manage`:132](../../../src/core/authz_catalog.rs#L132) · [`returned_paint.request.create`:162](../../../src/core/authz_catalog.rs#L162) · [`catalog.item.read`:191](../../../src/core/authz_catalog.rs#L191) · [`catalog.item.create`:197](../../../src/core/authz_catalog.rs#L197) · [`catalog.item_group.read`:208](../../../src/core/authz_catalog.rs#L208) · [`catalog.item_group.manage`:214](../../../src/core/authz_catalog.rs#L214) · [`catalog.item.bulk_move`:220](../../../src/core/authz_catalog.rs#L220) · [`party.supplier.read`:226](../../../src/core/authz_catalog.rs#L226) · [`party.supplier.manage`:232](../../../src/core/authz_catalog.rs#L232) · [`party.supplier.item.assign`:238](../../../src/core/authz_catalog.rs#L238) · [`party.supplier.code.manage`:244](../../../src/core/authz_catalog.rs#L244) · [`party.customer.read`:250](../../../src/core/authz_catalog.rs#L250) · [`party.customer.manage`:256](../../../src/core/authz_catalog.rs#L256) · [`party.customer.item.assign`:262](../../../src/core/authz_catalog.rs#L262) · [`party.customer.code.manage`:268](../../../src/core/authz_catalog.rs#L268) · [`admin.activity.read`:274](../../../src/core/authz_catalog.rs#L274) · [`werka.code.manage`:280](../../../src/core/authz_catalog.rs#L280) · [`production.map.manage`:286](../../../src/core/authz_catalog.rs#L286) · [`factory.location.manage`:292](../../../src/core/authz_catalog.rs#L292) · [`inventory.movement.manage`:298](../../../src/core/authz_catalog.rs#L298) · [`gscale.catalog.read`:322](../../../src/core/authz_catalog.rs#L322) · [`gscale.print`:328](../../../src/core/authz_catalog.rs#L328) · [`rps.batch.manage`:334](../../../src/core/authz_catalog.rs#L334) · [`rezka.split.manage`:340](../../../src/core/authz_catalog.rs#L340) · [`raw_material.rule.manage`:352](../../../src/core/authz_catalog.rs#L352) · [`raw_material.assign`:358](../../../src/core/authz_catalog.rs#L358).

## Tegishli amallar

Bu jadvalda foydalanuvchi, obyekt egasi, qabul qiluvchi yoki rad etiladigan rol ham qatnashadi. Har bir amal uchun kartadagi aniq shartni o‘qing. Maxsus rol va grant tekshiruvlari [kirish qoidalarida](../rules/access.md).

| Modul | Karta | Amal |
|---|---|---|
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-001](../rules/access.md#br-access-001) | Rol huquqini aniqlash |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-002](../rules/access.md#br-access-002) | Navbatni ochish |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-003](../rules/access.md#br-access-003) | Brigader ish maydoni |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-007](../rules/access.md#br-access-007) | Rol va huquq to‘plamini saqlash |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-008](../rules/access.md#br-access-008) | Rol, guruh va apparatni tayinlash |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-009](../rules/access.md#br-access-009) | Tizim xodimini ro‘yxatga olish |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-010](../rules/access.md#br-access-010) | Aparatchi profilini saqlash |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-011](../rules/access.md#br-access-011) | Aparatchini faol ro‘yxatdan chiqarish |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-012](../rules/access.md#br-access-012) | Ta’minotchi va material guruhini boshqarish |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-013](../rules/access.md#br-access-013) | Ishlab chiqarish hisobiga kirish |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-014](../rules/access.md#br-access-014) | Profil va tayinlovni yangilash |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-015](../rules/access.md#br-access-015) | Sessiya muddatini va bekor qilinishini tekshirish |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-016](../rules/access.md#br-access-016) | Hisobdan chiqish |
| [Uskuna va xodim](../rules/machine.md) | [BR-MACHINE-005](../rules/machine.md#br-machine-005) | Laminatsiya yorliqlarini sozlash |
| [Uskuna va xodim](../rules/machine.md) | [BR-MACHINE-006](../rules/machine.md#br-machine-006) | Ishchi guruhini tuzish yoki qayta nomlash |
| [Uskuna va xodim](../rules/machine.md) | [BR-MACHINE-007](../rules/machine.md#br-machine-007) | Uskuna yaratish, tahrirlash va faoliyatini tugatish |
| [Uskuna va xodim](../rules/machine.md) | [BR-MACHINE-008](../rules/machine.md#br-machine-008) | Uskuna AASX faylini olish va almashtirish |
| [Uskuna va xodim](../rules/machine.md) | [BR-MACHINE-009](../rules/machine.md#br-machine-009) | Apparatlar to‘plamini boshqarish |
| [Uskuna va xodim](../rules/machine.md) | [BR-MACHINE-010](../rules/machine.md#br-machine-010) | Ishlab chiqarish joyini apparatga bog‘lash |
| [Uskuna va xodim](../rules/machine.md) | [BR-MACHINE-011](../rules/machine.md#br-machine-011) | Zavod xaritasi obyektini bog‘lash |
| [Uskuna va xodim](../rules/machine.md) | [BR-MACHINE-012](../rules/machine.md#br-machine-012) | Zavod xaritasida rulonni sanash |
| [Uskuna va xodim](../rules/machine.md) | [BR-MACHINE-013](../rules/machine.md#br-machine-013) | Xaritada apparat tayyorligini ko‘rsatish |
| [Navbat va reja](../rules/queue.md) | [BR-QUEUE-001](../rules/queue.md#br-queue-001) | Navbatni yig‘ish |
| [Navbat va reja](../rules/queue.md) | [BR-QUEUE-002](../rules/queue.md#br-queue-002) | Navbat ustuvorligi |
| [Navbat va reja](../rules/queue.md) | [BR-QUEUE-003](../rules/queue.md#br-queue-003) | Siyosatni almashtirish |
| [Navbat va reja](../rules/queue.md) | [BR-QUEUE-004](../rules/queue.md#br-queue-004) | Bitta o‘rinni siljitish |
| [Navbat va reja](../rules/queue.md) | [BR-QUEUE-005](../rules/queue.md#br-queue-005) | Butun navbatni yozish |
| [Navbat va reja](../rules/queue.md) | [BR-QUEUE-006](../rules/queue.md#br-queue-006) | Quvvat va tanaffus |
| [Navbat va reja](../rules/queue.md) | [BR-QUEUE-007](../rules/queue.md#br-queue-007) | Vaqt band qilish |
| [Navbat va reja](../rules/queue.md) | [BR-QUEUE-008](../rules/queue.md#br-queue-008) | Rezervatsiyani bekor qilish |
| [Ish sikli](../rules/run.md) | [BR-RUN-001](../rules/run.md#br-run-001) | Start |
| [Ish sikli](../rules/run.md) | [BR-RUN-002](../rules/run.md#br-run-002) | Rang sinovini band qilish |
| [Ish sikli](../rules/run.md) | [BR-RUN-003](../rules/run.md#br-run-003) | Rang sinovini yakunlash |
| [Ish sikli](../rules/run.md) | [BR-RUN-007](../rules/run.md#br-run-007) | Finish / Complete |
| [Ish sikli](../rules/run.md) | [BR-RUN-008](../rules/run.md#br-run-008) | Hodisani takrorlash |
| [Pauza va ijrochi almashuvi](../rules/pause.md) | [BR-PAUSE-001](../rules/pause.md#br-pause-001) | Oddiy Pause |
| [Pauza va ijrochi almashuvi](../rules/pause.md) | [BR-PAUSE-002](../rules/pause.md#br-pause-002) | Resume |
| [Yopish va qayta ochish](../rules/close.md) | [BR-CLOSE-006](../rules/close.md#br-close-006) | Yopish qarori |
| [Yopish va qayta ochish](../rules/close.md) | [BR-CLOSE-007](../rules/close.md#br-close-007) | Bosmada yechilgan rulon hisobini yopish |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-001](../rules/map.md#br-map-001) | Xarita saqlash |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-002](../rules/map.md#br-map-002) | Buyurtmani tahrirlash |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-003](../rules/map.md#br-map-003) | Freeze so‘rovi |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-004](../rules/map.md#br-map-004) | Freeze ni bekor qilish va Unfreeze |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-005](../rules/map.md#br-map-005) | Muddatidan avval yopish |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-006](../rules/map.md#br-map-006) | Buyurtma ochish |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-007](../rules/map.md#br-map-007) | Kutilayotgan buyurtmani ochish |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-008](../rules/map.md#br-map-008) | Hujjat raqami |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-009](../rules/map.md#br-map-009) | Xaritani hisoblab ko‘rish |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-010](../rules/map.md#br-map-010) | Pending Move |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-011](../rules/map.md#br-map-011) | Apparatus Transfer |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-012](../rules/map.md#br-map-012) | Stage yakuni |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-013](../rules/map.md#br-map-013) | Barcha buyurtmalarni favqulodda tozalash |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-015](../rules/map.md#br-map-015) | Pendingdan avtomatik xarita ochish |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-016](../rules/map.md#br-map-016) | Buyurtmani tashqi jadvalga chiqarish |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-017](../rules/map.md#br-map-017) | Buyurtmani o‘chirish |
| [WIP va kelib chiqish](../rules/wip.md) | [BR-WIP-001](../rules/wip.md#br-wip-001) | WIP yo‘lini aniqlash |
| [WIP va kelib chiqish](../rules/wip.md) | [BR-WIP-002](../rules/wip.md#br-wip-002) | Opening WIP kiritish |
| [WIP va kelib chiqish](../rules/wip.md) | [BR-WIP-003](../rules/wip.md#br-wip-003) | Opening kirimini topish |
| [WIP va kelib chiqish](../rules/wip.md) | [BR-WIP-004](../rules/wip.md#br-wip-004) | Opening WIP bekor qilish |
| [WIP va kelib chiqish](../rules/wip.md) | [BR-WIP-005](../rules/wip.md#br-wip-005) | WIP ro‘yxati |
| [WIP va kelib chiqish](../rules/wip.md) | [BR-WIP-006](../rules/wip.md#br-wip-006) | Qatlam qoldig‘ini qaytarish |
| [QR va chop etish](../rules/qr.md) | [BR-QR-001](../rules/qr.md#br-qr-001) | QR lookup |
| [QR va chop etish](../rules/qr.md) | [BR-QR-002](../rules/qr.md#br-qr-002) | QR pasporti |
| [QR va chop etish](../rules/qr.md) | [BR-QR-003](../rules/qr.md#br-qr-003) | Rulon qiymatini tuzatish |
| [QR va chop etish](../rules/qr.md) | [BR-QR-004](../rules/qr.md#br-qr-004) | QR qayta chop etish |
| [QR va chop etish](../rules/qr.md) | [BR-QR-005](../rules/qr.md#br-qr-005) | Skan uchun boshlang‘ich ma’lumot |
| [Rezka natijalari](../rules/rezka.md) | [BR-REZKA-001](../rules/rezka.md#br-rezka-001) | Rezka kartasini tiklash |
| [Rezka natijalari](../rules/rezka.md) | [BR-REZKA-005](../rules/rezka.md#br-rezka-005) | Rezka astatka |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-001](../rules/material.md#br-material-001) | Start materialini tekshirish |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-002](../rules/material.md#br-material-002) | Material bog‘lash |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-003](../rules/material.md#br-material-003) | Rulon eni |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-006](../rules/material.md#br-material-006) | Bog‘lash so‘rovi |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-008](../rules/material.md#br-material-008) | Qatlam hisoblagichi |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-009](../rules/material.md#br-material-009) | Apparatning material talabini o‘zgartirish |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-010](../rules/material.md#br-material-010) | Material balansi |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-011](../rules/material.md#br-material-011) | Materialni orderdan uzish |
| [Miqdor va hisob](../rules/calc.md) | [BR-CALC-001](../rules/calc.md#br-calc-001) | Rulon netto va qoldiq |
| [Miqdor va hisob](../rules/calc.md) | [BR-CALC-002](../rules/calc.md#br-calc-002) | Buyurtma metrajini hisoblash |
| [Miqdor va hisob](../rules/calc.md) | [BR-CALC-003](../rules/calc.md#br-calc-003) | Qatlam variantini tanlash |
| [Miqdor va hisob](../rules/calc.md) | [BR-CALC-004](../rules/calc.md#br-calc-004) | V2 andozani topish |
| [Miqdor va hisob](../rules/calc.md) | [BR-CALC-006](../rules/calc.md#br-calc-006) | Hisob materiali va variantini saqlash |
| [Miqdor va hisob](../rules/calc.md) | [BR-CALC-007](../rules/calc.md#br-calc-007) | Hisob materiallarini tartiblash |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-002](../rules/history.md#br-history-002) | Output statistikasi |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-003](../rules/history.md#br-history-003) | Bosqich ishtirokchilari |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-004](../rules/history.md#br-history-004) | Jarayon auditi |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-009](../rules/history.md#br-history-009) | Bosma astatka |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-010](../rules/history.md#br-history-010) | Laminatsiya bo‘yicha oddiy astatka |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-011](../rules/history.md#br-history-011) | Laminatsiya smenasini topshirish |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-012](../rules/history.md#br-history-012) | Bajarilgan ishlar va yopilgan orderlarni o‘qish |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-013](../rules/history.md#br-history-013) | Buyurtma fotosini olish |
| [Tayyorlov ishlab chiqarishi](../rules/prep.md) | [BR-PREP-001](../rules/prep.md#br-prep-001) | Material mas’ulini tayinlash va yechish |
| [Tayyorlov ishlab chiqarishi](../rules/prep.md) | [BR-PREP-007](../rules/prep.md#br-prep-007) | Jamoa ishchisi va masterini almashtirish |
| [Xomashyoni bo‘lish](../rules/split.md) | [BR-SPLIT-007](../rules/split.md#br-split-007) | Eski Rezka Repack |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-001](../rules/paddon.md#br-paddon-001) | Ishlab chiqarish paddoni va ko‘rinish |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-002](../rules/paddon.md#br-paddon-002) | Paddon boshqaruv sozlamasi |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-003](../rules/paddon.md#br-paddon-003) | Faol paddonni tanlash va natijaga qo‘llash |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-004](../rules/paddon.md#br-paddon-004) | WIP qo‘shish va yechish |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-005](../rules/paddon.md#br-paddon-005) | Paddonlar o‘rtasida ko‘chirish |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-006](../rules/paddon.md#br-paddon-006) | Paddon QR chop etish va muhrlash |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-008](../rules/paddon.md#br-paddon-008) | Paddon muhrini ochish |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-009](../rules/paddon.md#br-paddon-009) | Paddon vaznini hisoblash |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) | Bosma uchun qolipni tekshirish |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-002](../rules/qolip.md#br-qolip-002) | Avtomatik qolipni tasdiqlash |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-003](../rules/qolip.md#br-qolip-003) | Resume da qolipni qayta olish |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-004](../rules/qolip.md#br-qolip-004) | Qolipni ishchiga berish |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-005](../rules/qolip.md#br-qolip-005) | Qolipni joyga qaytarish |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-006](../rules/qolip.md#br-qolip-006) | Blok va katakni boshqarish |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-007](../rules/qolip.md#br-qolip-007) | Katak va qolip QR |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-008](../rules/qolip.md#br-qolip-008) | Mahsulot va qolip katalogi |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-009](../rules/qolip.md#br-qolip-009) | To‘plamni tuzish, nomlash va ulashish |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-011](../rules/qolip.md#br-qolip-011) | Qayta ishlashga yuborish va qaytarish |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-012](../rules/qolip.md#br-qolip-012) | Qolip paddoni va arxiv |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-013](../rules/qolip.md#br-qolip-013) | Qolipga tegishli ma’lumot va fayl |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-014](../rules/qolip.md#br-qolip-014) | Qolip metrajini yuritish |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-002](../rules/waste.md#br-waste-002) | Quti va sikllarni ko‘rish |
| [Bo‘yoq qaytarish](../rules/paint.md) | [BR-PAINT-001](../rules/paint.md#br-paint-001) | Qaytarilgan bo‘yoq so‘rovini berish |
| [Bo‘yoq qaytarish](../rules/paint.md) | [BR-PAINT-002](../rules/paint.md#br-paint-002) | Bo‘yoq va spirt sarfini hisoblash |
| [Bo‘yoq qaytarish](../rules/paint.md) | [BR-PAINT-003](../rules/paint.md#br-paint-003) | Rasm yuklash, olish va o‘chirish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-002](../rules/sync.md#br-sync-002) | Ishchi uchun bitta orderni ochish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-003](../rules/sync.md#br-sync-003) | Jonli kanalga kirish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-004](../rules/sync.md#br-sync-004) | Jonli o‘zgarishlarni tiklash |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-005](../rules/sync.md#br-sync-005) | Navbat hodisalarini qayta olish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-006](../rules/sync.md#br-sync-006) | Commitdan so‘ng navbatni yangilash |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-010](../rules/sync.md#br-sync-010) | Buyurtma sahifasini o‘qish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-011](../rules/sync.md#br-sync-011) | Navbat kartasi holatini tanlash |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-012](../rules/sync.md#br-sync-012) | Bitta buyurtma tafsilotini olish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-013](../rules/sync.md#br-sync-013) | Sahifani saqlash va tiklash |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-001](../rules/batch.md#br-batch-001) | GScale material vazifalari va katalogi |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-002](../rules/batch.md#br-batch-002) | RPS partiya ochish |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-003](../rules/batch.md#br-batch-003) | Partiya parametrlarini yangilash |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-004](../rules/batch.md#br-batch-004) | Partiyadan drayver orqali chop etish |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-005](../rules/batch.md#br-batch-005) | Mijoz printerini tasdiqlash |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-006](../rules/batch.md#br-batch-006) | Partiyani yopish va tarixni ko‘rish |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-007](../rules/batch.md#br-batch-007) | Partiyasiz QR kirimi |
| [Tarozi, kirim va partiya](../rules/batch.md) | [BR-BATCH-008](../rules/batch.md#br-batch-008) | Avtomatik tarozi chopi |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-001](../rules/stock.md#br-stock-001) | Inventar va joylarni o‘qish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-002](../rules/stock.md#br-stock-002) | Aktivni joylashtirish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-003](../rules/stock.md#br-stock-003) | Aktivlarni omborga qaytarish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-004](../rules/stock.md#br-stock-004) | Omborlararo transfer so‘rash |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-005](../rules/stock.md#br-stock-005) | Ichki transfer |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-006](../rules/stock.md#br-stock-006) | Transferni tasdiqlash, jo‘natish va olish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-007](../rules/stock.md#br-stock-007) | Transferni rad etish yoki bekor qilish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-008](../rules/stock.md#br-stock-008) | Inventar va ombor o‘zgarishlarini kuzatish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-009](../rules/stock.md#br-stock-009) | Ombor va rulon ro‘yxati |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-010](../rules/stock.md#br-stock-010) | Omborni ochish va o‘chirish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-011](../rules/stock.md#br-stock-011) | Ombor mas’ulini biriktirish va olish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-012](../rules/stock.md#br-stock-012) | Xomashyo qoldig‘i va hodisalarini ko‘rish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-015](../rules/stock.md#br-stock-015) | Xomashyo yorlig‘ini qayta chop etish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-016](../rules/stock.md#br-stock-016) | Materialga mos orderni topish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-017](../rules/stock.md#br-stock-017) | Kirim QR dan hujjatni topish |
| [O‘quv buyurtmalari](../rules/train.md) | [BR-TRAIN-001](../rules/train.md#br-train-001) | O‘quv rejimini apparatga ulash |
| [O‘quv buyurtmalari](../rules/train.md) | [BR-TRAIN-002](../rules/train.md#br-train-002) | O‘quv xaritasi va buyurtmasini saqlash |
| [O‘quv buyurtmalari](../rules/train.md) | [BR-TRAIN-003](../rules/train.md#br-train-003) | O‘quv WIP to‘plamini yaratish va olish |
| [O‘quv buyurtmalari](../rules/train.md) | [BR-TRAIN-004](../rules/train.md#br-train-004) | O‘quv materialini ulash va Start |
| [O‘quv buyurtmalari](../rules/train.md) | [BR-TRAIN-006](../rules/train.md#br-train-006) | O‘quv holati va tarixini ko‘rish |
| [O‘quv buyurtmalari](../rules/train.md) | [BR-TRAIN-007](../rules/train.md#br-train-007) | O‘quv navbatini qayta boshlash |
| [O‘quv buyurtmalari](../rules/train.md) | [BR-TRAIN-008](../rules/train.md#br-train-008) | O‘quv rasmini yuklash va olib tashlash |
| [Hisob andozasi va birgalikdagi bosma](../rules/plan.md) | [BR-PLAN-001](../rules/plan.md#br-plan-001) | Hisob andozasini o‘qish va qayta ishlatish |
| [Hisob andozasi va birgalikdagi bosma](../rules/plan.md) | [BR-PLAN-002](../rules/plan.md#br-plan-002) | Tezkor andozani saqlash |
| [Hisob andozasi va birgalikdagi bosma](../rules/plan.md) | [BR-PLAN-003](../rules/plan.md#br-plan-003) | Tezkor andozani o‘chirish |
| [Hisob andozasi va birgalikdagi bosma](../rules/plan.md) | [BR-PLAN-004](../rules/plan.md#br-plan-004) | Hisob rasmini saqlash va ko‘rish |
| [Hisob andozasi va birgalikdagi bosma](../rules/plan.md) | [BR-PLAN-005](../rules/plan.md#br-plan-005) | Ko‘p mahsulotli kadrni hisoblash |
| [Hisob andozasi va birgalikdagi bosma](../rules/plan.md) | [BR-PLAN-006](../rules/plan.md#br-plan-006) | Combo yaratish yoki yangi revision ochish |
| [Hisob andozasi va birgalikdagi bosma](../rules/plan.md) | [BR-PLAN-007](../rules/plan.md#br-plan-007) | Combo tafsilotini olish |
| [Hisob andozasi va birgalikdagi bosma](../rules/plan.md) | [BR-PLAN-008](../rules/plan.md#br-plan-008) | Combo bilan orderni tekshirish |
| [Hisob andozasi va birgalikdagi bosma](../rules/plan.md) | [BR-PLAN-009](../rules/plan.md#br-plan-009) | Bosma tomonini andozadan eslash |
| [Mahsulot va guruh chegarasi](../rules/catalog.md) | [BR-CATALOG-001](../rules/catalog.md#br-catalog-001) | Mahsulotni ishlab chiqarish uchun qidirish |
| [Mahsulot va guruh chegarasi](../rules/catalog.md) | [BR-CATALOG-002](../rules/catalog.md#br-catalog-002) | Mahsulot yaratish |
| [Mahsulot va guruh chegarasi](../rules/catalog.md) | [BR-CATALOG-003](../rules/catalog.md#br-catalog-003) | Mijozni mahsulotga bog‘lash yoki yechish |
| [Mahsulot va guruh chegarasi](../rules/catalog.md) | [BR-CATALOG-004](../rules/catalog.md#br-catalog-004) | Mahsulot kodini yoki nomini tuzatish |
| [Mahsulot va guruh chegarasi](../rules/catalog.md) | [BR-CATALOG-005](../rules/catalog.md#br-catalog-005) | Katalog mahsulotini o‘chirish |
| [Mahsulot va guruh chegarasi](../rules/catalog.md) | [BR-CATALOG-006](../rules/catalog.md#br-catalog-006) | Mahsulot guruhi daraxtini o‘zgartirish |
| [Mahsulot va guruh chegarasi](../rules/catalog.md) | [BR-CATALOG-007](../rules/catalog.md#br-catalog-007) | Mahsulotlarni guruhga ko‘chirish |
| [Mahsulot va guruh chegarasi](../rules/catalog.md) | [BR-CATALOG-008](../rules/catalog.md#br-catalog-008) | Mahsulot muqovasini almashtirish |
| [Mahsulot va guruh chegarasi](../rules/catalog.md) | [BR-CATALOG-009](../rules/catalog.md#br-catalog-009) | Buyurtmaga mijoz ochish |
