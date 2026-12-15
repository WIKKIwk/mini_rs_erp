# Qarorlar va kombinatsiyalar

Kod nusxalari · ERP `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` · Mobile V2 `ed74dd5c68f6323dffef7c03e2caa32de1453fa9`.

[Standart](standard.csv) · [Custom sonlari](counts.csv) · [Barcha maskalar](combinations.csv) · [Namunalar](examples.csv) · [Takrorsiz](unique-effective.csv) · [Katalog nazorati](global-controls.csv) · [Formula kaliti](../permissions/aliases.md)

## Natija

| Kontekst | Baholangan | M · mos | N · nomuvofiq | I · ataylab | U · noma’lum |
| --- | --- | --- | --- | --- | --- |
| Standart | 7 651 | 6 667 | 7 | 46 | 931 |
| Custom · har bir berilgan to‘plam | 1 244 883 | 925 499 | 3 179 | 87 645 | 228 560 |
| Custom · takrorsiz samarali to‘plam | 745 332 | 480 590 | 2 975 | 69 071 | 192 696 |
| Nazorat · alohida 52 kod | 139 384 | 125 955 | 181 | 260 | 12 988 |
| Nazorat · barcha 52 kod | 7 651 | 6 832 | 6 | 52 | 761 |

Qatorlar bir-birini qisman takrorlaydi. Ularni qo‘shmang. Standart qaror tizim paketiga tegishli. Masalan, A da navbat read, manage va bo‘yoq so‘rovi bor. I uchun paket yo‘q. Alohida [paketsiz A](aparatchi.csv) bo‘yicha 571 mos, 48 noma’lum. Paketsiz holatda default qo‘llanadi. Bo‘sh custom paketni yaratish rad etiladi.

**Asosiy custom hisob** 1 990 551 ta rol–amal–berilgan kodlar to‘plamidan boshlanadi. 7 651 ta bo‘sh paket va 738 017 ta yangi login uchun zarur kod yetishmaydigan holat alohida. Qolgan **1 244 883** ta qaror ichida bir nechta turli paket bir xil samarali grantni beradi. `(rol, amal, samarali kodlar)` bo‘yicha birlashtirganda **745 332** ta qoladi. Ular 224 617 ta `(rol, samarali kodlar)` profiliga tegishli. Bitta rolga bir xil kodlarni ko‘p marta berish turli natija hisoblanmaydi.

## Qaysi shartlar ishlatildi

1. [ERP](../backend/README.md) dan `principal_capability_codes` va `principal_has_capability` tanalari ajratib olindi. Vaqtinchalik Rust hisobida assignment, active va xato qiymati sintetik. Serde, tracing, tarmoq va store o‘rnida mustaqil kirishlar ishlatildi. 538 022 ta kirishning har birida 52 kod bo‘yicha ikkala hisob tengligi tekshirildi. B, S, R, Z, W da custom grant katalog chegarasi bilan kesishadi. I da natija bo‘sh. Boshqalarda explicit paket defaultni almashtiradi. `src/core/admin/service/roles.rs:113–190`.
2. [Mobil zanjir](../mobile/README.md) uchun 318 676 ta takrorlanmagan samarali profilda Dart `SessionProfile.fromJson`, `AppSession.homeRoute` va `RouteAccess.canOpen` ning manbadan olingan tanalari hisoblandi. Profilga sintetik ref va sessionga sintetik token qo‘yildi. Kodlar to‘plami parsingdan keyin saqlangan. Har profilda 139 ta nomlangan manzil tekshirildi. Bu oraliq sonlarga login shartidan o‘tmagan va nazorat uchun kiritilgan profillar ham kiradi. [912 ta nazorat profili](route-profiles.csv) esa 16 rol uchun katalog defaulti, tizim paketi, bo‘sh, noma’lum, barcha kodlar va 52 alohida kodni bevosita Dart ga beradi. Bu oxirgi jadval ERP ning login yoki kesishma filtridan mustaqil.
3. HTTP yo‘l va usul uchun Rustdagi `brigader::allows`, `allows_preparation_cutting`, `rezka_master::allows` va `sales::allows` funksiyalari ajratildi. GET, POST, PUT, PATCH, DELETE uchun kichik Method turi va parametrli ID o‘rnida musbat namuna ishlatildi. Public login, workerning alohida yo‘llari va oldindan yaroqli live ticket sharti [middleware](../backend/README.md) bilan solishtirildi.
4. Har bir X qarorida **nomlangan yo‘l → mahalliy shart → amal sharti** va alohida **middleware → handler** baholandi. [Amallar](../end-to-end/actions.csv) jadvalidagi `Routes` muqobil kirish yo‘llari. Kamida biri ochilsa route biti yoqiladi. `UI condition` va `Next condition` shartlari ketma-ket. Oldingi GET yoki kontekst ham kirishi mumkin. `ERP condition` handler uchun. Har bir branch kodi va UI sharti manbadan qo‘lda formulaga ko‘chirildi. Flutter widget daraxti, Axum handleri, SQL va tashqi servislar ishga tushirilmadi.
5. Obyekt ID, owner, smena, mos stage, formaning to‘liqligi, ulangan skaner va joriy revision talablarini barcha maskalarga ko‘paytirmadik. Ular modul satrida va [obyekt chegaralarida](objects.md) alohida. `1` ishlash uchun boshqa shartlar ham mos deb hisoblangandagi filtr natijasi. Bu 200 javob yoki DB ga yozilgan amal kafolati bermaydi.

## To‘plamni tanlash

Har bir rol–amal uchun k ga V2 filtridagi kodlar, keyingi shartlar, ERP formulasi, routeCapabilities dagi barcha OR tarmoqlari hamda rolning yangi login kodi kiritildi. `workerDailyWaste` uchun qr, `materialPaddons` uchun scale, `inventoryMovements` da M uchun scale va T uchun prep ham qo‘shildi. Ayrim kodlarni rol sharti keyin chetlab o‘tadi. Bu ataylab olingan kengroq to‘plam. Qolgan kodlar shu hisobda yo‘q deb olindi. Faqat home qaysi menyuni ochishini o‘zgartiruvchi barcha kodlar bu lokal qarorga kiritilmagan.

Har bir to‘plam uchun `2^k` maskaning hammasi hisoblandi. k oralig‘i 0–15. Nol kodli 49 ta qatorda lokal custom variant faqat bo‘sh paket, shuning uchun alohida yakka kod va to‘liq paket nazorati ham bor. 52 kodning barcha `2^52` kombinatsiyasi, real assignment yaratish mumkinligi va baza holatlari bilan to‘liq ko‘paytma bajarilmadi.

| Rol | X | Max k | Jami | Bo‘sh | Login rad | Baholandi | M | N | I | U |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A | 619 | 14 | 113 194 | 619 | 0 | 112 575 | 80 483 | 1 282 | 328 | 30 482 |
| R | 619 | 14 | 209 372 | 619 | 104 067 | 104 686 | 85 031 | 128 | 0 | 19 527 |
| T | 619 | 14 | 124 710 | 619 | 61 736 | 62 355 | 36 319 | 6 | 8 882 | 17 148 |
| I | 619 | 14 | 113 194 | 619 | 0 | 112 575 | 110 834 | 2 | 4 | 1 735 |
| B | 619 | 14 | 116 988 | 619 | 57 875 | 58 494 | 41 226 | 104 | 10 263 | 6 901 |
| D | 619 | 14 | 113 194 | 619 | 0 | 112 575 | 66 738 | 833 | 14 536 | 30 468 |
| M | 619 | 15 | 130 132 | 619 | 0 | 129 513 | 73 450 | 808 | 24 700 | 30 555 |
| H | 619 | 14 | 208 958 | 619 | 103 860 | 104 479 | 73 100 | 0 | 68 | 31 311 |
| Z | 619 | 14 | 208 974 | 619 | 103 868 | 104 487 | 94 051 | 0 | 8 256 | 2 180 |
| W | 619 | 15 | 225 470 | 619 | 112 116 | 112 735 | 110 427 | 0 | 64 | 2 244 |
| Q | 619 | 15 | 138 792 | 619 | 68 777 | 69 396 | 44 553 | 0 | 8 192 | 16 651 |
| Y | 619 | 15 | 225 352 | 619 | 112 057 | 112 676 | 81 622 | 3 | 0 | 31 051 |
| S | 116 | 12 | 27 554 | 116 | 13 661 | 13 777 | 9 033 | 8 | 60 | 4 676 |
| L | 107 | 14 | 34 667 | 107 | 0 | 34 560 | 18 632 | 5 | 12 292 | 3 631 |
| Jami | 7651 | 15 | 1 990 551 | 7 651 | 738 017 | 1 244 883 | 925 499 | 3 179 | 87 645 | 228 560 |

**Qo‘shimcha nazorat.** [Global jadval](global-controls.csv) satridagi birinchi 52 belgi `CAP-01` dan `CAP-52` gacha yakka kodli paketlar, 53-belgi barcha kodli paket. 405 503 ta tekshiruvda 258 468 ta login rad bor. Qolgan hollarda rol va samarali kodlar hisoblanganidan so‘ng selektiv qarorlar lokal kesishma natijasiga teng chiqdi. Kesishma bo‘sh bo‘lsa saqlanadigan paket o‘rniga bo‘sh samarali profilning filtri qiyoslandi. Bu nazorat qo‘lda tuzilgan qoidalarda yetishmayotgan real UI shartini mustaqil ravishda aniqlay olmaydi.

## Farqlarni ajratish

| V2 | ERP | Custom | Talqin |
| --- | --- | --- | --- |
| 1 | 1 | 299 724 | Ikki filtr ham o‘tadi. |
| 0 | 0 | 625 775 | Ikkala filtr yopiq. Sabablar turlicha bo‘lishi mumkin. |
| 1 | 0 | 48 327 | N yoki avvalgi sharti isbotlanmagan U. |
| 0 | 1 | 252 160 | Maqsadli cheklov I, qolganlari U. |
| ? | 1 | 10 338 | V2 triggeri tasdiqlanmagan. |
| ? | 0 | 8 559 | V2 triggeri tasdiqlanmagan. |

- **M** faqat ikkala filtr ham ochiq yoki ikkala filtr ham yopiq. Standartda 1 219 ta ikki tomonlama ochiq, 5 448 ta ikki tomonlama yopiq.
- **N** bir xil rol va mos kontekstda V2 ning so‘rovga yo‘l qo‘yishi va server ruxsat qatlamida rad etishiga aniq shart bor. Standartda yetti qator. Custom paketda 3 087 ta shartli N tasdiqlangan topilmaga ega amal guruhiga, yana 92 tasi ehtimoliy muammoga tegishli. Masalan, shart bo‘yicha tugma ruxsat so‘rashi mumkin, lekin aynan shu profil bilan real obyektga yetib borish sinab ko‘rilmagan. N soni mustaqil nuqsonlar sonidan alohida.
- **I** [rolga ataylab yopilgan yoki boshqa ish joyiga ajratilgan variant](intent.md). UI yoki API ichidagi aniq cheklovni qayd qiladi. Mahsulot egasi barcha cheklovlarni ma’qullagan degan xulosa yo‘q.
- **U** ni noma’lum qoldirish sabablari customda 164 514 ta teskari farq, 45 148 ta oldingi sharti noaniq to‘g‘ri farq, 18 897 ta V2 triggeri tasdiqlanmagan holat va 1 ta ticket. Standartda mos ravishda 440, 70, 420 va 1. [PM-025](../inconsistencies/README.md#pm-025) da ticket rad etilishi ma’lum, shu ticket bilan bajariladigan keyingi GET natijasi mustaqil.
- 665 007 ta custom holatda kamida bitta nomlangan route ochiq. 22 292 tasida tugma yoki uning birinchi sharti o‘tgan, ammo keyingi shart to‘xtatadi. Hammasida kulrang tugma render bo‘ladi degan ma’no yo‘q. Home `/` uchun 7 796, home tanlagan manzilga route guard qarshi chiqqanida 1 191 ta holat bor. Bular qatorlar soni, takrorlanmagan akkauntlar soni alohida.

## Maskani ochish

`combinations.csv` dagi kodlar bo‘shliq bilan ajratilgan. Birinchi kod bit 0, ikkinchisi bit 1. Hech biri bo‘lmasa maska 0. `Status by mask` va `Trace by mask` da indeks n aynan n-maskaga mos. `Z` bo‘sh paket, `L` login rad. Qolgan trace belgilari `0123456789abcdefghijklmnopqrstuv` satridagi indeksiga teng. Bit 0 route, bit 1 route va mahalliy filtr, bit 2 to‘liq V2 filtri, bit 3 middleware, bit 4 middleware va ERP guardi. UI tasdiqlanmagan satrda dastlabki uch bit 0 bo‘lishi V2 radini bildirmaydi. [Misollar](examples.csv) har bir tanlangan yo‘nalish uchun eng kam kodli namunani ko‘rsatadi. Keng satrlar 32 768 belgigacha boradi. To‘liq matn uchun oddiy CSV o‘quvchisidan foydalaning.

[Start](../end-to-end/07.md#x126) uchun `X126-A`, maska 32 faqat `apparatus.queue.read` beradi. Rol va mos apparatda GET ochiladi, yozish filtri rad etadi. 96 da `apparatus.queue.manage` ham qo‘shiladi. Keyingi stage shartlari saqlanadi. [PM-008](../inconsistencies/README.md#pm-008)

```python
import csv
from collections import Counter
from pathlib import Path

root = Path("docs/permission-matrix/decision-tables")
alphabet = "0123456789abcdefghijklmnopqrstuv"
totals = Counter()
with (root / "combinations.csv").open(encoding="utf-8", newline="") as f:
    for record in csv.DictReader(f):
        scenario, local, trace, status = record.values()
        codes = local.split()
        assert len(trace) == len(status) == 2 ** len(codes)
        totals.update(status)
        if scenario == "X126-A":
            for mask in [32, 96]:
                active = [c for i, c in enumerate(codes) if mask & (1 << i)]
                number = alphabet.index(trace[mask])
                bits = [(number >> i) & 1 for i in range(5)]
                print(active, bits, status[mask])
print(totals)
```

## Holat va assignment

- [Navbat](queue-state.csv) uchun `src/core/production_map/queue/policy.rs:30–97 allowed_actions_for_control` va `state.rs` dagi transitionlardan olti holat × uch control × oltita ikki qiymatli belgi bo‘yicha 1 152 ro‘yxat chiqarildi. Cut, merge, qayta navbat, pending actionable, queue actionable va start ready alohida o‘zgartirildi. `lib/src/core/api/admin/mobile_api_admin_queue_models_declarations_part_01.dart:274` dagi `allows` shu ro‘yxatni to‘plam sifatida olganda 1 152 holatda ham a’zolik mos. Bu Dart ning mustaqil transition hisobi emas. `contractValid` va `isConsistentWith` (:276–447), detal, revision va oldingi stage qo‘shimcha filtr. Masalan, live Pause dan detach_roll tanlovi [X128](../end-to-end/07.md#x128) da ajratilgan.
- [Biriktirish](assignment.csv) uchun `src/core/production_map/queue/support.rs:8–26 validate_queue_action_request` va `lib/src/features/production/logic/worker/apparatus_tabs.dart:71 isAssignedWatchApparatus` ga 6 × 6 sintetik qiymat berildi. 34 natija mos, 2 format farqi. `invalid` profilni qabul qilmaslik bo‘lib yopiq hisoblandi. [PM-010](../inconsistencies/README.md#pm-010) chegaralarini haqiqiy assignment sifatida ishlatish isbotlanmagan.
- [Mobile JSON](../mobile/README.md) null, yo‘q, bo‘sh, noma’lum kod, bo‘shliq, noto‘g‘ri tur va rolni ajratadi. [Obyektlar](objects.md) esa ruxsatdan keyingi tanlangan shartlar. Bu sinovlar maskalar soniga qo‘shilmadi.
