# aparatchi

[Rollar](../roles.md) · [Indeks](../INDEX.md) · [Qarorlar](../decisions.md) · [Ish almashinuvi](../cross-role.md)

Aparat navbati, skan, Start, Pause, Resume, vaqtincha to‘xtatish, natija, QR, paddon va sarf. Eski customer tayinloviga qaytish faqat o‘z kaliti bo‘lmaganda. Boshqa apparat yoki begona Resume avtomatik ochilmaydi.

**Doira** Asosiy · [`Aparatchi`:110](../../../src/core/authz/normalize.rs#L110) · [`aparatchi`:8](../../../../accord_mobile_v2/lib/src/features/shared/models/app_models_declarations_part_01.dart#L8)

**Tayinlovsiz default to‘plam** [`returned_paint.request.create`:162](../../../src/core/authz_catalog.rs#L162) · [`inventory.movement.manage`:298](../../../src/core/authz_catalog.rs#L298).

**Alohida paket** [`system_role_definitions`:70](../../../src/core/authz/queries.rs#L70) queue read, queue manage va bo‘yoq so‘rovini beradi. Biriktirilgan to‘plam default huquqlarni almashtiradi.

## Tegishli amallar

Bu jadvalda foydalanuvchi, obyekt egasi, qabul qiluvchi yoki rad etiladigan rol ham qatnashadi. Har bir amal uchun kartadagi aniq shartni o‘qing. Maxsus rol va grant tekshiruvlari [kirish qoidalarida](../rules/access.md).

| Modul | Karta | Amal |
|---|---|---|
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-001](../rules/access.md#br-access-001) | Rol huquqini aniqlash |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-002](../rules/access.md#br-access-002) | Navbatni ochish |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-008](../rules/access.md#br-access-008) | Rol, guruh va apparatni tayinlash |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-013](../rules/access.md#br-access-013) | Ishlab chiqarish hisobiga kirish |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-014](../rules/access.md#br-access-014) | Profil va tayinlovni yangilash |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-015](../rules/access.md#br-access-015) | Sessiya muddatini va bekor qilinishini tekshirish |
| [Rollar va ruxsatlar](../rules/access.md) | [BR-ACCESS-016](../rules/access.md#br-access-016) | Hisobdan chiqish |
| [Uskuna va xodim](../rules/machine.md) | [BR-MACHINE-001](../rules/machine.md#br-machine-001) | Uskuna doirasini olish |
| [Uskuna va xodim](../rules/machine.md) | [BR-MACHINE-002](../rules/machine.md#br-machine-002) | Kesuvchini biriktirish |
| [Uskuna va xodim](../rules/machine.md) | [BR-MACHINE-005](../rules/machine.md#br-machine-005) | Laminatsiya yorliqlarini sozlash |
| [Uskuna va xodim](../rules/machine.md) | [BR-MACHINE-007](../rules/machine.md#br-machine-007) | Uskuna yaratish, tahrirlash va faoliyatini tugatish |
| [Navbat va reja](../rules/queue.md) | [BR-QUEUE-001](../rules/queue.md#br-queue-001) | Navbatni yig‘ish |
| [Navbat va reja](../rules/queue.md) | [BR-QUEUE-002](../rules/queue.md#br-queue-002) | Navbat ustuvorligi |
| [Ish sikli](../rules/run.md) | [BR-RUN-001](../rules/run.md#br-run-001) | Start |
| [Ish sikli](../rules/run.md) | [BR-RUN-002](../rules/run.md#br-run-002) | Rang sinovini band qilish |
| [Ish sikli](../rules/run.md) | [BR-RUN-003](../rules/run.md#br-run-003) | Rang sinovini yakunlash |
| [Ish sikli](../rules/run.md) | [BR-RUN-004](../rules/run.md#br-run-004) | Muammo bilan muzlatish |
| [Ish sikli](../rules/run.md) | [BR-RUN-005](../rules/run.md#br-run-005) | Merge |
| [Ish sikli](../rules/run.md) | [BR-RUN-006](../rules/run.md#br-run-006) | Roll Complete |
| [Ish sikli](../rules/run.md) | [BR-RUN-007](../rules/run.md#br-run-007) | Finish / Complete |
| [Ish sikli](../rules/run.md) | [BR-RUN-008](../rules/run.md#br-run-008) | Hodisani takrorlash |
| [Pauza va ijrochi almashuvi](../rules/pause.md) | [BR-PAUSE-001](../rules/pause.md#br-pause-001) | Oddiy Pause |
| [Pauza va ijrochi almashuvi](../rules/pause.md) | [BR-PAUSE-002](../rules/pause.md#br-pause-002) | Resume |
| [Pauza va ijrochi almashuvi](../rules/pause.md) | [BR-PAUSE-003](../rules/pause.md#br-pause-003) | Temporary Pause |
| [Pauza va ijrochi almashuvi](../rules/pause.md) | [BR-PAUSE-004](../rules/pause.md#br-pause-004) | Temporary Resume |
| [Pauza va ijrochi almashuvi](../rules/pause.md) | [BR-PAUSE-005](../rules/pause.md#br-pause-005) | Re-pause imkonini berish |
| [Pauza va ijrochi almashuvi](../rules/pause.md) | [BR-PAUSE-006](../rules/pause.md#br-pause-006) | Re-pause bajarish |
| [Pauza va ijrochi almashuvi](../rules/pause.md) | [BR-PAUSE-007](../rules/pause.md#br-pause-007) | Vaqtinchalik pauza javobini qabul qilish |
| [Pauza va ijrochi almashuvi](../rules/pause.md) | [BR-PAUSE-008](../rules/pause.md#br-pause-008) | Rulonni yechish va smena |
| [Start va skanni qaytarish](../rules/cancel.md) | [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) | Cancel Start |
| [Start va skanni qaytarish](../rules/cancel.md) | [BR-CANCEL-002](../rules/cancel.md#br-cancel-002) | Checkpoint solishtirish |
| [Start va skanni qaytarish](../rules/cancel.md) | [BR-CANCEL-003](../rules/cancel.md#br-cancel-003) | Resursni tiklash |
| [Start va skanni qaytarish](../rules/cancel.md) | [BR-CANCEL-004](../rules/cancel.md#br-cancel-004) | Skan tarixini o‘qish |
| [Start va skanni qaytarish](../rules/cancel.md) | [BR-CANCEL-005](../rules/cancel.md#br-cancel-005) | Bitta rulonni qaytarish |
| [Start va skanni qaytarish](../rules/cancel.md) | [BR-CANCEL-006](../rules/cancel.md#br-cancel-006) | Oxirgi skanni qaytarish |
| [Yopish va qayta ochish](../rules/close.md) | [BR-CLOSE-001](../rules/close.md#br-close-001) | Reopen preview |
| [Yopish va qayta ochish](../rules/close.md) | [BR-CLOSE-002](../rules/close.md#br-close-002) | Reopen |
| [Yopish va qayta ochish](../rules/close.md) | [BR-CLOSE-003](../rules/close.md#br-close-003) | Reopen manbalarini ajratish |
| [Yopish va qayta ochish](../rules/close.md) | [BR-CLOSE-004](../rules/close.md#br-close-004) | Reclose |
| [Yopish va qayta ochish](../rules/close.md) | [BR-CLOSE-005](../rules/close.md#br-close-005) | Natijasiz yopish so‘rovi |
| [Yopish va qayta ochish](../rules/close.md) | [BR-CLOSE-006](../rules/close.md#br-close-006) | Yopish qarori |
| [Yopish va qayta ochish](../rules/close.md) | [BR-CLOSE-007](../rules/close.md#br-close-007) | Bosmada yechilgan rulon hisobini yopish |
| [Xarita va buyurtma](../rules/map.md) | [BR-MAP-012](../rules/map.md#br-map-012) | Stage yakuni |
| [WIP va kelib chiqish](../rules/wip.md) | [BR-WIP-001](../rules/wip.md#br-wip-001) | WIP yo‘lini aniqlash |
| [WIP va kelib chiqish](../rules/wip.md) | [BR-WIP-003](../rules/wip.md#br-wip-003) | Opening kirimini topish |
| [WIP va kelib chiqish](../rules/wip.md) | [BR-WIP-005](../rules/wip.md#br-wip-005) | WIP ro‘yxati |
| [WIP va kelib chiqish](../rules/wip.md) | [BR-WIP-006](../rules/wip.md#br-wip-006) | Qatlam qoldig‘ini qaytarish |
| [QR va chop etish](../rules/qr.md) | [BR-QR-001](../rules/qr.md#br-qr-001) | QR lookup |
| [QR va chop etish](../rules/qr.md) | [BR-QR-002](../rules/qr.md#br-qr-002) | QR pasporti |
| [QR va chop etish](../rules/qr.md) | [BR-QR-003](../rules/qr.md#br-qr-003) | Rulon qiymatini tuzatish |
| [QR va chop etish](../rules/qr.md) | [BR-QR-004](../rules/qr.md#br-qr-004) | QR qayta chop etish |
| [QR va chop etish](../rules/qr.md) | [BR-QR-005](../rules/qr.md#br-qr-005) | Skan uchun boshlang‘ich ma’lumot |
| [Rezka natijalari](../rules/rezka.md) | [BR-REZKA-001](../rules/rezka.md#br-rezka-001) | Rezka kartasini tiklash |
| [Rezka natijalari](../rules/rezka.md) | [BR-REZKA-002](../rules/rezka.md#br-rezka-002) | Kadr yozish |
| [Rezka natijalari](../rules/rezka.md) | [BR-REZKA-003](../rules/rezka.md#br-rezka-003) | Og‘ish ogohlantirishi |
| [Rezka natijalari](../rules/rezka.md) | [BR-REZKA-004](../rules/rezka.md#br-rezka-004) | Rezka chiqindisini yakunlash |
| [Rezka natijalari](../rules/rezka.md) | [BR-REZKA-005](../rules/rezka.md#br-rezka-005) | Rezka astatka |
| [Rezka natijalari](../rules/rezka.md) | [BR-REZKA-006](../rules/rezka.md#br-rezka-006) | Astatka takrorini solishtirish |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-001](../rules/material.md#br-material-001) | Start materialini tekshirish |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-003](../rules/material.md#br-material-003) | Rulon eni |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-004](../rules/material.md#br-material-004) | Yetkazishni qabul qilish |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-005](../rules/material.md#br-material-005) | Ish vaqtida kirim |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-006](../rules/material.md#br-material-006) | Bog‘lash so‘rovi |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-007](../rules/material.md#br-material-007) | Ishchi materialni o‘zi tanlashi |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-008](../rules/material.md#br-material-008) | Qatlam hisoblagichi |
| [Material va sarf](../rules/material.md) | [BR-MATERIAL-010](../rules/material.md#br-material-010) | Material balansi |
| [Miqdor va hisob](../rules/calc.md) | [BR-CALC-001](../rules/calc.md#br-calc-001) | Rulon netto va qoldiq |
| [Miqdor va hisob](../rules/calc.md) | [BR-CALC-003](../rules/calc.md#br-calc-003) | Qatlam variantini tanlash |
| [Miqdor va hisob](../rules/calc.md) | [BR-CALC-005](../rules/calc.md#br-calc-005) | Yakun metrikalarini tekshirish |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-001](../rules/history.md#br-history-001) | Kunlik ish tarixi |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-002](../rules/history.md#br-history-002) | Output statistikasi |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-008](../rules/history.md#br-history-008) | Skan izohini ko‘rsatish |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-009](../rules/history.md#br-history-009) | Bosma astatka |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-010](../rules/history.md#br-history-010) | Laminatsiya bo‘yicha oddiy astatka |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-011](../rules/history.md#br-history-011) | Laminatsiya smenasini topshirish |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-012](../rules/history.md#br-history-012) | Bajarilgan ishlar va yopilgan orderlarni o‘qish |
| [Tarix va jurnallar](../rules/history.md) | [BR-HISTORY-013](../rules/history.md#br-history-013) | Buyurtma fotosini olish |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-001](../rules/paddon.md#br-paddon-001) | Ishlab chiqarish paddoni va ko‘rinish |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-002](../rules/paddon.md#br-paddon-002) | Paddon boshqaruv sozlamasi |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-003](../rules/paddon.md#br-paddon-003) | Faol paddonni tanlash va natijaga qo‘llash |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-004](../rules/paddon.md#br-paddon-004) | WIP qo‘shish va yechish |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-005](../rules/paddon.md#br-paddon-005) | Paddonlar o‘rtasida ko‘chirish |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-006](../rules/paddon.md#br-paddon-006) | Paddon QR chop etish va muhrlash |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-007](../rules/paddon.md#br-paddon-007) | Muhrdan so‘ng navbatdagi paddon |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-008](../rules/paddon.md#br-paddon-008) | Paddon muhrini ochish |
| [Paddon va ombor chegarasi](../rules/paddon.md) | [BR-PADDON-009](../rules/paddon.md#br-paddon-009) | Paddon vaznini hisoblash |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-001](../rules/qolip.md#br-qolip-001) | Bosma uchun qolipni tekshirish |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-002](../rules/qolip.md#br-qolip-002) | Avtomatik qolipni tasdiqlash |
| [Qolip aylanishi](../rules/qolip.md) | [BR-QOLIP-003](../rules/qolip.md#br-qolip-003) | Resume da qolipni qayta olish |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-001](../rules/waste.md#br-waste-001) | Kunlik chiqindini o‘qish |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-002](../rules/waste.md#br-waste-002) | Quti va sikllarni ko‘rish |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-004](../rules/waste.md#br-waste-004) | Qutini uskunaga bog‘lash |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-005](../rules/waste.md#br-waste-005) | Hisobotdan chiqindi yozish |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-006](../rules/waste.md#br-waste-006) | Chiqindini siklga qo‘shish |
| [Chiqindi](../rules/waste.md) | [BR-WASTE-007](../rules/waste.md#br-waste-007) | Qutini topshirish va almashtirish |
| [Bo‘yoq qaytarish](../rules/paint.md) | [BR-PAINT-001](../rules/paint.md#br-paint-001) | Qaytarilgan bo‘yoq so‘rovini berish |
| [Bo‘yoq qaytarish](../rules/paint.md) | [BR-PAINT-002](../rules/paint.md#br-paint-002) | Bo‘yoq va spirt sarfini hisoblash |
| [Bo‘yoq qaytarish](../rules/paint.md) | [BR-PAINT-003](../rules/paint.md#br-paint-003) | Rasm yuklash, olish va o‘chirish |
| [Bo‘yoq qaytarish](../rules/paint.md) | [BR-PAINT-005](../rules/paint.md#br-paint-005) | Bo‘yoq qoralamasini tiklash |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-001](../rules/sync.md#br-sync-001) | Ishchi navbatidan sahifa olish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-002](../rules/sync.md#br-sync-002) | Ishchi uchun bitta orderni ochish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-003](../rules/sync.md#br-sync-003) | Jonli kanalga kirish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-004](../rules/sync.md#br-sync-004) | Jonli o‘zgarishlarni tiklash |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-005](../rules/sync.md#br-sync-005) | Navbat hodisalarini qayta olish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-006](../rules/sync.md#br-sync-006) | Commitdan so‘ng navbatni yangilash |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-008](../rules/sync.md#br-sync-008) | Material yoki qolip uchun signal berish |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-011](../rules/sync.md#br-sync-011) | Navbat kartasi holatini tanlash |
| [Aloqa va sinxronlash](../rules/sync.md) | [BR-SYNC-013](../rules/sync.md#br-sync-013) | Sahifani saqlash va tiklash |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-001](../rules/stock.md#br-stock-001) | Inventar va joylarni o‘qish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-002](../rules/stock.md#br-stock-002) | Aktivni joylashtirish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-003](../rules/stock.md#br-stock-003) | Aktivlarni omborga qaytarish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-004](../rules/stock.md#br-stock-004) | Omborlararo transfer so‘rash |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-005](../rules/stock.md#br-stock-005) | Ichki transfer |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-006](../rules/stock.md#br-stock-006) | Transferni tasdiqlash, jo‘natish va olish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-007](../rules/stock.md#br-stock-007) | Transferni rad etish yoki bekor qilish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-008](../rules/stock.md#br-stock-008) | Inventar va ombor o‘zgarishlarini kuzatish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-009](../rules/stock.md#br-stock-009) | Ombor va rulon ro‘yxati |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-011](../rules/stock.md#br-stock-011) | Ombor mas’ulini biriktirish va olish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-016](../rules/stock.md#br-stock-016) | Materialga mos orderni topish |
| [Xomashyo va inventar harakati](../rules/stock.md) | [BR-STOCK-017](../rules/stock.md#br-stock-017) | Kirim QR dan hujjatni topish |
| [O‘quv buyurtmalari](../rules/train.md) | [BR-TRAIN-001](../rules/train.md#br-train-001) | O‘quv rejimini apparatga ulash |
| [O‘quv buyurtmalari](../rules/train.md) | [BR-TRAIN-004](../rules/train.md#br-train-004) | O‘quv materialini ulash va Start |
| [O‘quv buyurtmalari](../rules/train.md) | [BR-TRAIN-005](../rules/train.md#br-train-005) | O‘quv ishini topshirish |
| [O‘quv buyurtmalari](../rules/train.md) | [BR-TRAIN-006](../rules/train.md#br-train-006) | O‘quv holati va tarixini ko‘rish |
| [O‘quv buyurtmalari](../rules/train.md) | [BR-TRAIN-008](../rules/train.md#br-train-008) | O‘quv rasmini yuklash va olib tashlash |
