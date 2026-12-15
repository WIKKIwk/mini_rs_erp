# Sinovlar ustuvorligi

Tarixiy inventar 134 amalni o‘z ichiga oladi. Tanlovda 125 ta amalda 938 ta bo‘shliq bor. Har bir ID bitta modulga biriktirilgan. Qolgan amallardagi to‘liq qamrov, avvalgi ziddiyatlar va tasdiqlanmagan talablar ham [umumiy jadvalda](coverage-after.csv) saqlandi.

| № | Daraja | Modul | Jami | Test yo‘q | Qisman | Amallar |
|---|---|---|---:|---:|---:|---|
| 01 | P0 | Resume va Re-pause | 74 | 66 | 8 | RESUME REPAUSE |
| 02 | P0 | Boshlash, bekor qilish va pauza | 23 | 19 | 4 | START CANCEL PAUSE |
| 03 | P0 | Vaqtinchalik pauza va qaytish | 40 | 27 | 13 | TEMP TEMPRESUME |
| 04 | P0 | Tugatish, qayta ochish, qayta yopish va nol chiqish | 30 | 26 | 4 | REOPEN RECLOSE APPROVE |
| 05 | P0 | Kirim, qaytarish va WIP manbasi | 56 | 48 | 8 | SCANHISTORY RETURN WIP OPENING MERGE SPLICEBACK REMAINDER ROLL |
| 06 | P0 | Tayyorlov, xomashyo va sarf | 79 | 21 | 58 | PRECEIPT PCONSUME PREVERSE SPLIT GUIDED DIFF LINK UNLINK DELIVERY INTAKE REQUEST SELFUSE LAYER |
| 07 | P0 | Qolip va bo‘yoq harakati | 44 | 9 | 35 | TOOLSTART TOOLBACK REWORK PAINT PAINTDONE |
| 08 | P0 | Paddonlar va ishlab chiqarishdan omborga topshirish | 102 | 28 | 74 | ACTIVEPAL PALMOVE SEAL UNSEAL PALIN SINGLEIN PACK UNPACK PLACE TRANSREQ TRANSIT STOCKEDIT |
| 09 | P0 | Apparat, xodim, navbat va xarita | 86 | 29 | 57 | MACHINE DETAIL MAP TEAM SHIFT TRANSFER FREEZE UNFREEZE CUTSTART CUTPAUSE CUTCTRL CUTROLL EDITORDER EVENT LIVE |
| 10 | P0 | Og‘irlik, jurnal, chiqindi, smena va sozlamalar | 124 | 49 | 75 | CORRECT BATCH PRINT BIN WENTRY BINSWAP WEIGH REZSET REZFRAME BOSREPORT LAMSHIFT METRIC |
| 11 | P1 | P1. Ishga tayyorlash va navbat | 84 | 46 | 38 | PREFLIGHT EARLY ORDER MOVE QUEUE CAPACITY BOOT VOID PASSPORT WORKER CUTPLAN CUTQUEUE |
| 12 | P1 | P1. Materiallar, formula, ogohlantirish va chiqindi | 49 | 17 | 32 | RESP SERIYO FORMULA FPRINT NOTES SPLITQR REPACK TASKS ALERT QRIN METAL PAINTIMG DAILYWASTE BINRESET |
| 13 | P1 | P1. Qoliplar, paddon, yorliq va transfer | 103 | 13 | 90 | ISSUE TOOLSET TOOLSTORE PALLET PALPOLICY PALITEM PALNEXT PALKG RAWPAL RAWLABEL LABELSET ARCHIVE IMAGE WHASSIGN TRANSVOID STOCK STOCKPRINT |
| 14 | P1 | P1. Hisoblash, o‘qish, o‘quv rejimi va revision | 44 | 24 | 20 | ESTIMATE DOCNUM MIX WINDOW REPLAY TRAIN TRRUN |

Tanlovda P0 uchun 322 + 336 = 658, P1 uchun 100 + 180 = 280. [IDlar ro‘yxati](scenarios/priorities.csv).

Boshlang‘ich yo‘nalish ikkala teskari Cut rolini sinaydi. Keyingi ustuvorliklarda ish oqimi, egalik, ruxsat hamda hisobga ta’sirini tekshiramiz. Birinchi navbatda avvalgi egaga tegishli ma’lumot yoki miqdor qayta yozilishi mumkin bo‘lgan holatlar olinadi. Tayyor mahsulot va ombor chegarasi ishlab chiqarishga tegishli bo‘lgan joyda qoldiriladi. Savdo va ombor profili uchun mustaqil funksiyalar qo‘shilmaydi.
