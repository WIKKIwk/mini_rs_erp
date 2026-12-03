# Accord ERP sinov natijalari

Samsung SSD, PostgreSQL 18.4, Rust debug test build. Har katalog varianti uchun to‘rtta guruhda o‘ntadan parallel admin, har guruhda 12 ta shablon yozuvi. Har admin mos keladigan to‘liq sahifa olguncha vaqt o‘lchandi.

| Katalog sinovi | Ochilish | HTTP urinish | Mediana, ms | p95, ms |
|---|---:|---:|---:|---:|
| Bitta hisoblagich, amaldagi handler | 40 | 80 | 2537.0 | 2805.1 |
| Bitta hisoblagich, prototip | 40 | 40 | 870.3 | 931.7 |
| 32 hisoblagich, amaldagi handler | 40 | 80 | 2541.0 | 2697.7 |
| 32 hisoblagich, prototip | 40 | 40 | 841.4 | 925.6 |

Katalogning ikkala variantida rollback, ko‘rinadigan buyurtma yopilishi, pending buyurtmani qo‘shish va o‘chirish, navbat holatini almashtirish, LISTEN uzilishi, qayta ulanish va ERP jarayoni qayta ishga tushishi tekshirildi. Bitta foydalanuvchining kursori boshqa jarayonda davom etdi. Uni boshqa foydalanuvchi yoki ma’lumot yangilangandan so‘ng ishlatishga urinish 409 qaytardi. 32 hisoblagichli variantda sahifadan tashqaridagi ikkita buyurtma o‘rni almashganda ham avvalgi kursor bekor qilindi.

QR tekshiruvida 7 414 ta partiya bor. Boshlang‘ich holat, registri yoki atrofi bo‘shliqli QR, rollback, eski va yangi guruh orasida ko‘chish, parallel yozuvlar va o‘chirishda takroriy QR topilmalari Rust auditining to‘liq natijasidan ajratilgan shu qoida bilan aynan mos keldi. Faqat shu qoida uchun medianalar 30,08 ms va 1,05 ms (8 tadan o‘lchov). Bitta yozuvchida 40 tadan commitda QR indikatorining mediana xarajati shovqin darajasida: asos 0,926 ms, prototip 0,904 ms.

Ombor tranzaksiyalarida asosiy egalik, bandlik va scope tekshiruvlari bajarildi. Bitta dastlabki ro‘yxat va ikki yangi maqsad 1 muvaffaqiyat va 1 konflikt berdi. Bir kalitdagi parallel nusxalar ikkita bir xil javob va bitta effekt berdi. Tarmoq javobi yo‘qolgandagi takror, o‘zgartirilgan so‘rovni bir kalit bilan qayta yuborish, begona egadan so‘rash va band omborni olib tashlash ham tekshirildi.

Amaldagi PostgreSQL triggerlari sinov davomida ishladi. Bitta yangi umumiy hisoblagich boshqa buyurtma yozuvini ham kutishga majbur qildi (400 ms ushlashda 8,45 ms va 391,19 ms). 32 qismda 650 ms ushlab turilgan sinovda boshqa qismga tushgan yozuvning medianasi 7,59 ms, ataylab aynan bir qismga tushirilgan yozuvniki 511,02 ms. Eski tranzaksiya keyinroq commit bo‘lganda, rollbackda va bir tranzaksiyada ikki yozuv bo‘lganda versiya tekshirildi.

2 ta audit, 13 ta admin sahifa testi va ko‘rinmaydigan Rezka buyurtmasi navbatni bloklaydigan regressiya testi o‘tdi.
