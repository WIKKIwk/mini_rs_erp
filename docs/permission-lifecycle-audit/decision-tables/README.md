# Bir o‘zgarish, ikki xil soat

ERP `3419a1200b57a00a8890892e59042d25c9753c58` · V2 `23d3404308e5d666e50a5a6733ccb436229fb366`. [Manbalar](../decision-tables/evidence.md) · [Indeks](../INDEX.md)

[Asosiy matritsa](../permission-lifecycle-matrix.csv) · [Ssenariylar indeksi](scenario-index.csv) · [T0–T10](timeline.csv) · [52 kod](by-permission.csv) · [Har ikki yo‘nalish](directions.csv) · [Dalillar](evidence.md)

## Bir kod almashsa

[Oldingi 7 651 ta X va rol konteksti](../../permission-matrix/decision-tables/README.md) qayta ishlatildi. [Hisob](../scripts/grant_edges.py) 1 990 551 maskani o‘qidi. Rust handler formulalari va middleware ning Python ifodasi oldingi login mumkin bo‘lgan 1 244 883 maskaning **har birida** ERP bitlari bilan teng chiqdi. Qolgan storable maskalarda bu formula muddati o‘tmagan, faol, **oldin berilgan** principal bilan filtr qanday bo‘lishini modellashtiradi. Bu qo‘shimcha holatlar uchun saqlangan V2 grantini mavjud deb yasamadik. [E04](../decision-tables/evidence.md#e04) [E16](../decision-tables/evidence.md#e16) [E18](../decision-tables/evidence.md#e18) [E19](../decision-tables/evidence.md#e19) [E32](../decision-tables/evidence.md#e32) [E41](../decision-tables/evidence.md#e41) [E42](../decision-tables/evidence.md#e42) [E60](../decision-tables/evidence.md#e60) [M05](../decision-tables/evidence.md#m05)

| Bir bit farqli ikki bo‘sh bo‘lmagan paket | Juft |
| --- | ---: |
| Jami | 10 883 510 |
| Ikkalasida yangi login filtri o‘tadi | 6 429 907 |
| Faqat bit borida yangi login o‘tadi | 738 017 |
| Ikkalasida yangi login yopiq. Oldin olingan bearer kerak | 3 715 586 |
| ERP 0 → 1, kirish imkonidan qat’i nazar | 460 420 |
| ERP 1 → 0 **kod qo‘shishda** | 0 |
| Ikkala ERP filtri yopiq | 6 517 465 |
| Ikkala ERP filtri ochiq | 3 905 625 |
| Ikki login ham mumkin va ERP o‘zgaradi | 269 068 |
| Kodni olish yangi loginni yopadi, shu X ERP filtri ikkala tomonda ochiq | 219 343 |
| Kodni olish yangi loginni ham, X filtrini ham yopadi | 72 709 |

So‘nggi uch satr kichik to‘plamlar. Masalan, hammasi ochiq qolgan 219 343 juftda rol uchun muayyan login kodi kerak, ammo boshqa HTTP amali shu kodga tayanmaydi. Bu 219 343 ta haqiqiy xodim yoki xavfsizlik nuqsoni degani emas. X573 da ERP biti yangi loginning o‘zi. X106 va X378 ticket. Live GET bitiga tayyor credential sharti bor. X573 dagi 2 295 juftni olib tashlasak, 458 125 ta boshqa filtr almashadi. R da `rezka.master.access` yo‘qolsa odatiy middleware va protected live guard ham yopiladi.

[35 649 satrli natija](grant-edges.csv) har mahalliy kod × X × rol uchun sanaydi. Effektiv bit 0 bo‘lsa kesishma yoki I sababli huquq berilmaydi. Juftlar low → high yo‘nalishida sanalgan. High → low o‘sha juftning teskari tajribasi. Nol paket yozilmaydi, lokal to‘plamdan tashqari bit bu hisobga qo‘shilmaydi. Shu sabab bittagina lokal kod bo‘lgan qator nol juft berishi mumkin.

- `Stale positive on removal` 135 658 juftda high login o‘tadi, V2 high filtri ochiq va ERP 1 → 0 bo‘ladi. X573 yangi loginining 2 295 jufti ham shu yerda. X573 dan tashqari 133 363. `Stale negative on addition` 209 985 juftda low V2 filtri yopiq, ERP 0 → 1 va ikkala login ham mumkin. Yangi profil yozilganda ham alohida UI qoidasi farq qilishi mumkin.
- V2 filtri 225 820 juftda 0 → 1, 74 512 juftda UI noma’lum. Faqat login ikkala tomonda mumkin bo‘lganda solishtirildi. `L` yangi login yopiq. `?` trigger topilmagan. V2 biti route va formula natijasi. Real ekranda bosish yoki server yozuvi isbotlanmaydi.
- [44 aniq maska jufti](witnesses.csv) va [104 yo‘nalish](directions.csv) ichida 72 tasi ikki login va o‘zgaruvchi ERP filtri, 12 tasi login sharti, 4 tasi V2 biti o‘zgarib ERP sharti qoladigan namunalar. Yana 16 yo‘nalish faqat 8 ta katalog yoki integratsiya nazorati. CAP-18/19/23/24/32/33/36/38 uchun PM da bevosita MES X yo‘li yo‘q. Ularning `Filter` ustunida effective bit, mustaqil MES amali emas. [E61](../decision-tables/evidence.md#e61) [E62](../decision-tables/evidence.md#e62) [E63](../decision-tables/evidence.md#e63) [E64](../decision-tables/evidence.md#e64) [E65](../decision-tables/evidence.md#e65) [E66](../decision-tables/evidence.md#e66)
- `PL-CHANGE-001/002` oldingi PM-008 ni vaqtga bog‘laydi. `X126-A` da 96 → 32 bitlari qm ni oladi. `Start` ruxsat filtri 1 → 0. V2 statik filtri 1 → 1. Shu bilan birga worker control, material va transition rad qilishi mumkin. 255 juftdan 63 tasida qm yagona hal qiluvchi ERP omili. [E43](../decision-tables/evidence.md#e43) [M18](../decision-tables/evidence.md#m18) [M19](../decision-tables/evidence.md#m19) [M100](../decision-tables/evidence.md#m100)

## A–N ni o‘qish

[728 qator](role-code-transitions.csv) bir kodga 14 kontekstni qo‘llaydi. S va L faqat umumiy chegarada, mahalliy X soni 0 bo‘lsa katalog nazorati. Bo‘sh paket chiqmasligi uchun alohida nazoratda CAP-36 yoki CAP-32 to‘ldiruvchi sifatida ishlatilgan. Yo‘qolayotgan kod login talabi bo‘lmasa kerakli login kodi ham qo‘shiladi. Natija bitta tekshirilayotgan bitga tegishli. Bu paketlarni production uchun tavsiya qilmaymiz.

| O‘tish | Ssenariy va cheklov |
| --- | --- |
| A, B | `PL-GRANT-001…104`, toq olish, juft berish. Kod o‘zgarishi amal filtri o‘zgarishini talab qilmaydi. |
| C, D | `PL-CHANGE-003/004`, [assignment](../assignments/README.md), [obyekt dalillari](../../permission-matrix/decision-tables/objects.csv). OBJ yaqin kontekst, har bit mustaqil obyekt vakolati bermaydi. |
| E, F, G, H | [Paket almashuvi va tahriri](../custom-roles/README.md). I da system paket yo‘q. A da aniq system assignment bilan assignment yo‘qligi farq qiladi. |
| I | Role definition DELETE topilmadi. Missing ID va ichki assignment delete alohida. [E17](../decision-tables/evidence.md#e17) [E19](../decision-tables/evidence.md#e19) [E26](../decision-tables/evidence.md#e26) |
| J | `PL-CHANGE-005/013/014/015`. Blok, worker credential va yangi kod turli triggerlar. [E25](../decision-tables/evidence.md#e25) [E30](../decision-tables/evidence.md#e30) [E31](../decision-tables/evidence.md#e31) |
| K | `PL-CHANGE-006` va [72 yo‘nalish](directory-roles.csv). Qo‘llanadigan 9 system role, bir xil ID, boshqa revoke va kod o‘zgarishi yo‘q sharti. Barcha o‘tishlar Flutter shaklida taklif qilinishi tasdiqlanmagan. [E21](../decision-tables/evidence.md#e21) [E22](../decision-tables/evidence.md#e22) [E23](../decision-tables/evidence.md#e23) [E07](../decision-tables/evidence.md#e07) |
| L | `PL-CHANGE-007` va [apparatlar](../assignment-lifecycle-matrix.csv). |
| M | `PL-CHANGE-008/009`. System access removed bayrog‘i `014`. Worker DELETE 409 bilan muvaffaqiyatli deactivate ajratildi. [E26](../decision-tables/evidence.md#e26) [E27](../decision-tables/evidence.md#e27) [E31](../decision-tables/evidence.md#e31) |
| N | `PL-CHANGE-003/010`. Paketdagi grant guruhi tahriri H bilan, item-group va avlod daraxti N bilan. Universal permission-group versiyasi aniqlanmadi. [E67](../decision-tables/evidence.md#e67) [E68](../decision-tables/evidence.md#e68) |

## T0–T10 ni talqin qilish

`P0/S0` oldingi huquq va assignment. `P1/S1` yangi manba. Raqamli vaqtlar millisekund emas. T1 saqlashga urinish natijasi, har doim PostgreSQL commit emas. T2 keyingi HTTP, T3 rebuild, T4 named route, T5 background, T6 resume, T7 tarmoq, T8 live handshake, T9 disk restore, T10 chiqish va kirish. T3–T9 bir manbadan **mustaqil kuzatuv nuqtalari**. Oldin full GET yozilgan bo‘lsa keyingi nuqtalarda P1 amal qiladi. Maxsus GET yoki tarmoq xatosi P0 qoldirishi mumkin. T10 muvaffaqiyatli login hamma rolga kafolatlanmagan.

[PM satrlari](pm-actions.csv) asosiy matritsadagi `PM:X…` belgisini ochadi. [E/M kalitlari](evidence.csv) funksiyalar va commitlarga olib boradi. `PL-SESSION-001…012` kabi aniq hodisalar uchun matritsa va alohida bo‘limlar boshlanish, javob va keyingi yo‘lni beradi. Mavjud bo‘lmagan permission o‘zgarishi ularga majburan qo‘shilmadi.
