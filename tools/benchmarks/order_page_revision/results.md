# ERP integratsiyasi va parallel foydalanuvchilar sinovi

Boshlang‘ich commit `d48c91f3`, katalog va ombor integratsiyasi `0b6b751e`, yakuniy QR auditi `0ef5ba7a`. Samsung SSD’dagi loyiha, PostgreSQL 18.4, Rust debug binarlari, 520 ta ishlab chiqarish xaritasi va 7 414 ta WIP partiyasi bor baza nusxasi. Ishlab turgan bazadan faqat nusxa olindi. Odatiy migrator 0219 turgan zavod nusxasini ham, 0222 SQL tajribasi qo‘llangan klonni ham 0223 gacha ko‘tardi. Takroriy ishga tushirishda 223 migratsiya qayd etildi. Yangilangan bazada 7 414 partiya, 520 xarita va avvalgi noyob QR indeksi saqlandi. 0222 dagi yordamchi indeks va hisoblagichlar olib tashlandi. 0219 dan yangilashda migrator 0222 va 0223 ni ketma-ket bir tranzaksiyada bajaradi.

## Katalogni parallel o‘qish

Eski va yangi binarlar bir xil klonda uch blokda eski → yangi → yangi → eski tartibida solishtirildi. Jadvaldagi vaqtlar HTTP javobi to‘liq kelguncha o‘tgan vaqtni bildiradi.

| Parallel admin | Har variantda ochilish | Mediana, eski → yangi | p95, eski → yangi |
| ---: | ---: | ---: | ---: |
| 1 | 18 | 505,8 → 505,9 ms | 619,4 → 839,8 ms |
| 10 | 180 | 989,1 → 939,1 ms | 1 317,7 → 1 247,2 ms |

Har 33 ta ochishda katalogni yig‘adigan og‘ir SQL so‘rovlari 33 tadan 6 taga tushdi. ERP ma’lumot so‘rov vaqtida o‘zgarganini bilish uchun qo‘shimcha 66 ta qisqa reviziya so‘rovi bajardi. O‘nta parallel adminda p95 taxminan 5,4% qisqardi. Bitta admin uchun mediana deyarli teng chiqdi, 18 ta ochilishda p95 esa 619,4 ms dan 839,8 ms ga ko‘tarildi.

O‘nta alohida admin 20–29 talik sahifalarni ochdi. Har jarayon umumiy katalogni sovuq reviziya uchun bir marta yig‘adi. Qidiruv, ruxsat, sahifa hajmi va davom kursori har chaqiruvda alohida ishlanadi. Oddiy va `bosma` qidiruvi bo‘yicha 24 ta sahifaning mazmun xeshi hamda katalogni ikki tartibda guruhlashdagi 26 ta ichki snapshot xeshi boshlang‘ich build bilan mos keldi.

Alohida ikki jarayonli sinovda har guruhda 10 ta admin va sahifaga ta’sir qilmaydigan 12 ta shablon yozuvi bor edi. 40 ta ochishning hammasi birinchi HTTP so‘rovida 200 qaytardi. 0223 bilan alohida takrorlashda mediana 926,1 ms, p95 1 025,8 ms bo‘ldi. Avvalgi prototipning 925,6 ms ko‘rsatkichi alohida yurishda o‘lchangan.

## 32 va 64 hisoblagich

24 ta SQL ulanishi bilan 400 tranzaksiya/s taklif qilindi. Yozuvchi buyurtmani o‘zgartirgach, 40 ms davomida tranzaksiyani ochiq ushladi. Bir vaqtda oddiy HTTP mijoz sahifa o‘qidi. Statistikalar ikki martadan 10 soniyalik yurishlardan birlashtirilgan. `pgbench` vaqtlari rejalashtirilgan boshlanishdan hisoblangan va navbatda kutishni ham o‘z ichiga oladi. Qulfda kutish `pg_stat_activity` orqali namunalandi.

| Hisoblagich | Yozuvlar | Yozish p99 | SQL versiya o‘qish p95 | HTTP 200 | HTTP 409 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 32 | 1 963 | 66,28 ms | 7,76 ms | 1 | 36 |
| 64 | 1 962 | 59,76 ms | 7,83 ms | 0 | 36 |

32 qismli alohida yurishlarda yozish p99 66,47 va 66,28 ms, 64 qismda 52,41 va 70,28 ms chiqdi. SQL tranzaksiyalarida xato kuzatilmadi. HTTP 200 namunalari muvaffaqiyatli sahifa uchun p95 chiqarishga yetmaydi. Yozuvlar to‘xtovsiz haqiqiy buyurtma holatini yangilaganda sahifa o‘qish tugaguncha reviziya yana o‘zgaradi va ERP 409 qaytaradi. Ushbu yukda 64 qism sahifani ochish muammosini hal qilmadi. Asosiy sozlama 32 qism.

## ERP mantiqi va V2

- Bitta tranzaksiyada ikki buyurtma yangilanganda reviziya bir marta oshdi. Keyin boshlangan tranzaksiya oldin commit qilganda ikkala commit ham ko‘rindi. Rollback reviziyani oshirmadi.
- LISTEN ulanishi yo‘q serverda ham tasdiqlangan yopilish va pending buyurtma qo‘shilishi yoki o‘chirilishi darhol ko‘rindi. Yopilish rollback qilinganda eski shartli GET 304 qaytardi. Ekrandan tashqaridagi ikki navbat o‘rni almashtirilganda eski kursor ikkala jarayonda ham 409 qaytardi.
- Bir adminning davom kursori boshqa jarayonda va yangi ishga tushgan jarayonda ishladi. Begona adminning kursori rad etildi. GET javobining ommaviy `epoch/rev` qiymatlari shu jarayonning boshqa oynasi bilan mos keldi. Yangi jarayon eski shartli GET uchun o‘z metama’lumoti bilan 200 qaytardi.
- Ikki jarayon bitta materialni ikki omborga bir vaqtda yuborganda bitta 200 va bitta 409 qaytdi. Bir xil so‘rovning parallel nusxalari bir javob va bir o‘zgarish berdi. A → B → A dan keyin eski versiya rad etildi. Eski muvaffaqiyatli so‘rovning takrori saqlangan javobni qaytardi. Begona tayyorlovchi va mavjud zaxira himoyalari tekshirildi.
- 481 ta ishlab chiqarish moduli testi (yana 2 ta test odatdagidek o‘tkazib yuborildi), 13 ta ERP admin sahifa testi, 6 ta live oyna testi, migratsiya registri va PostgreSQL ombor integratsiya testi o‘tdi. Bundan tashqari V2’ning sahifa API, dekodlash va oyna bo‘yicha 13 ta Flutter testi o‘tdi. ERP `cargo build --locked --bin mini_rs_erp` bilan yig‘ildi.

## Takroriy QR auditi

0222 tajribasida PostgreSQL takroriy QR guruhlari sonini yozish vaqtida yuritdi. 7 414 partiyada barcha QR kalitlarini guruhlash medianasi 41,153 ms, takror guruhlarning tayyor indeksini o‘qish 0,003 ms edi (8 tadan o‘lchov, ushbu bazada takrorlar yo‘q). Biroq birinchi audit sahifasining medianasi 6 962 ms dan 6 947 ms ga o‘zgardi. Keyingi sahifa ikkala variantda taxminan 0,30 ms oldi. Har birida beshta sovuq audit o‘lchandi va sahifalarning xeshlari mos keldi.

Bir xil ma’lumotli ikki klonda bitta QR’ni almashtirib, asl qiymatiga qaytaradigan 200 tadan tranzaksiya bajarildi. SQL hisoblagichi va uning ifoda indeksi bilan yozish medianasi 0,530 ms (p95 0,679 ms), ularsiz 0,415 ms (p95 0,599 ms) bo‘ldi. 0223 ushbu yordamchi obyektlarni olib tashlaydi. Asl WIP, QR va ombor yozuvlari saqlanadi. Yakuniy sxema va hisoblagichsiz nazorat klonida yozish sinovi har birida yana 200 tranzaksiya bilan takrorlandi. Medianalar mos ravishda 0,460 va 0,499 ms, p95 esa 0,693 va 0,791 ms bo‘ldi. Ikkala sxemada ham QR auditini yurituvchi trigger yo‘q.

Yakuniy ERP oxirgi auditdagi partiya ID, buyurtma va QR qiymatlarini jarayon xotirasida saqlaydi. Audit o‘qilganda Rust haqiqiy partiyalarni taqqoslab, qo‘shilgan, olib tashlangan yoki tahrirlangan QR guruhlarining topilmalarini yangilaydi. Xotiradagi tartiblangan indeks har bir o‘zgargan kalitga tegishli partiyalarni topadi. Birinchi auditda har bir partiya uchun indeks quriladi. Eski snapshot keyinroq kelsa ham har bir chaqiruv aynan o‘z partiyalaridan hisoblanadi. Boshqa audit qoidalari barcha partiyalarni tekshirishda davom etadi.

| Faqat takroriy QR qoidasi | O‘lchov | To‘liq guruhlash, mediana | Yakuniy usul, mediana |
| --- | ---: | ---: | ---: |
| Sovuq indeks | 1 | 22,678 ms | 64,232 ms |
| Partiyalar o‘zgarmagan | 15 | 12,004 ms | 8,125 ms |
| Bitta partiya QR’i o‘zgargan | 14 | 11,726 ms | 8,345 ms |

Besh sovuq HTTP auditda birinchi sahifa medianasi eski ERP’da 7 091,8 ms va yangi ERP’da 7 142,8 ms bo‘ldi. Ikkinchi sahifa mos ravishda 0,305 va 0,358 ms oldi. Barcha sahifa xeshlari mos keldi. Yangi indeks takroriy QR qoidasi uchun foyda beradi. Butun auditdagi vaqtning asosiy qismi boshqa ishlarga ketadi.

Klonning boshlang‘ich holati, takroriy QR qo‘shish, rollback, ikki parallel o‘zgarish va o‘chirishdan keyin yangi va eski guruhlash bilan to‘liq ishlab chiqarish auditlari teng chiqdi. Alohida regressiya testi eski snapshot keyinroq kelganda, QR registri yoki egasi almashganda, qiymat bo‘shatilganda va partiya olib tashlanganda ham bir xil topilmalarni tekshirdi.
