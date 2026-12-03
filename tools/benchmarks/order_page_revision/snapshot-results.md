# Parallel tahrir paytida buyurtmalar katalogi

2026-12-03 · Samsung SSD, PostgreSQL 18.4, Rust debug build. Boshlang‘ich ERP `e7c01b56`, katalog o‘zgarishi `ad64fd71`. Eski va yangi aralash yuk yurishlari bir xil dumpdan alohida tiklangan, 0223 gacha ko‘tarilgan klonlarda bajarildi. Ularda 520 ta xarita va 7 414 ta WIP partiyasi bor. Ishlab turgan ERP bazasidan faqat dump olindi.

## Yozuv davomida birinchi HTTP sahifasi

Bir yozuvchi soniyasiga 100 ta tranzaksiya yuboradi. Har birida bitta buyurtmani yopish yoki qayta ochish, kutilayotgan buyurtmani qo‘shish yoki o‘chirish va bir navbatdagi ikki o‘rinni almashtirish atomar bajariladi. Bir va o‘nta admin 20 qatorli birinchi sahifani haqiqiy Axum routeridan Unix soket orqali oladi. Har ssenariyda har versiya uchun 1 000 ta ochilish. Asosiy solishtirishda pool kutish chegarasi ikkala binarda ham 5 s.

| Parallel admin | 200, eski → yangi | 409, eski → yangi | Yangi muvaffaqiyatli o‘qish p95 | Yozish p99, eski → yangi |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 0 → 1000 | 1000 → 0 | 544,50 ms | 1,50 → 1,33 ms |
| 10 | 0 → 1000 | 1000 → 0 | 1 170,51 ms | 2,64 → 1,99 ms |

Yangi binarda ikkala yurish bo‘yicha boshqa HTTP xatolari 0, aralash biznes javoblari 0. Har bir 200 javobning to‘liq biznes maydonlari, jumladan satrlar, buyurtmalar va kutilayotgan buyurtmalar ro‘yxati, ikkita oldindan qayd etilgan holatdan biri bilan tekshirildi. So‘rov egasi alohida tekshirildi. Eski binarda muvaffaqiyatli o‘qish p95 hisoblash uchun namuna chiqmadi. Eski 409 javoblari p95 bir adminda 528,88 ms va o‘nta adminda 1 303,81 ms bo‘ldi.

Yangi binarda odatiy 500 ms ulanish chegarasida o‘nta parallel admin bilan yana 1 000 ta ochilish qilindi. 200 javob 1000, 409 javob 0, boshqa javoblar 0, aralash javoblar 0. Muvaffaqiyatli o‘qish p95 1 171,69 ms va yozish p99 1,90 ms.

## Yozuvsiz va sovuq katalog o‘qishlari

Barqaror reviziyada har guruhda 1 000 ta ochilish. O‘sha reviziyaning birinchi ochilishi ham namunaga kiradi.

| Parallel admin | Mediana, eski → yangi | p95, eski → yangi |
| ---: | ---: | ---: |
| 1 | 6,87 → 6,73 ms | 7,78 → 7,48 ms |
| 10 | 46,78 → 46,56 ms | 52,02 → 51,50 ms |

Sovuq o‘qishda reviziya har safar taymerdan oldin yangilandi. Eski → yangi → yangi → eski tartibida, har yurishda bitta admindan 50 ta ochilish o‘lchandi. Quyida mustaqil yurishlarning p95 qiymatlari keltirilgan.

| Variant | 1-yurish p95 | 2-yurish p95 |
| --- | ---: | ---: |
| Eski | 526,14 ms | 672,98 ms |
| Yangi | 555,35 ms | 504,95 ms |

Ikkala variantda ham sovuq o‘qish p95’i taxminan yarim soniya yoki undan yuqori. Ikki yurishning diapazonlari kesishadi.

## Yozuvchi uchun bir xil sharoitdagi qayta o‘lchov

Asosiy sinovdan keyin ikkala binar ketma-ket bir klonda eski → yangi → yangi → eski tartibida ishlatildi. Har yurishda bitta admin 50 ta sahifa ochdi, so‘ng o‘nta admin jami yana 50 ta sahifa ochdi. Har bir variant uchun ikkita yurishning yozish p99 qiymatlari quyida ko‘rsatilgan. Yozish vaqti mijozning SQL yuborishidan tranzaksiya javobini olishigacha o‘lchandi.

| Parallel admin | Eski yozish p99 | Yangi yozish p99 |
| ---: | ---: | ---: |
| 1 | 1,74 ms / 1,64 ms | 1,19 ms / 1,65 ms |
| 10 | 5,76 ms / 2,68 ms | 3,86 ms / 3,21 ms |

O‘nta admin bilan yozish p99’i yangi binarda eski binarning ikki nazorat o‘lchovi oralig‘ida chiqdi. Bu sinovlarda ikkala binar ham soniyasiga 100 ta yozuvni bajardi.

## Mantiq va ish sharoiti

- PostgreSQL klonida oddiy va `bosma` qidiruvi uchun, ixcham va to‘liq proyeksiyalarda barcha 48 ta HTTP sahifasining biznes maydonlari bir xil chiqdi. Qo‘shimcha tekshiruvda 24 ta ro‘yxat sahifasi va 26 ta to‘liq ishlab chiqarish snapshotining xeshlari ham mos keldi.
- Maxsus regressiya sinovida yozuvchi kutilayotgan buyurtmalar jadvalini ushlab turdi. O‘quvchi reviziyani olgach yozuvchi yangi buyurtmani commit qildi. Ochiq turgan 40 qatorli oynaning ikkala sahifasi eski to‘liq javobga teng qoldi. Yangi oyna esa qo‘shilgan buyurtmani ko‘rdi.
- Ikki haqiqiy ERP jarayonida V2 protokoli bilan 40 qatorli WebSocket oynalari ochildi. Shu vaqt ichida 80 ta tahrir tasdiqlandi. Oldingi tashqi kursor, boshqa admin kursori, ikki jarayon orasida davom etish, restart, shartli GET, omborning parallel PATCH va takrorlash himoyalari ham tekshirildi.
- Bir xil foydalanuvchi eski serverdan olgan kursor bilan yangi serverda davom etdi va teskari yo‘nalish ham ishladi. Boshqa foydalanuvchiga ikkala yo‘nalishda 409 qaytdi. Oddiy ERP bazaviy roli bilan ikkala proyeksiyaning birinchi va keyingi sahifalari ochildi.
- Eski buyurtmada mijoz nomi va hisoblash ma’lumotlari to‘ldirilmagan holat alohida sinovdan o‘tdi. Ikkala serverda shablondan mijozni topish, shu nom bilan qidirish va hisoblash shabloni ikki proyeksiyada mos chiqdi.
- 481 ta ishlab chiqarish moduli testi, 13 ta admin sahifa testi, 6 ta oddiy live-oyna testi va 13 ta V2 Flutter testi o‘tdi. PostgreSQL bilan maxsus sinovlar alohida ishga tushirildi. O‘qish sessiyasidan qayta foydalanish, ichki tranzaksiyaning savepoint bo‘lishi va bekor qilingan sessiyaning yopilishi tekshirildi.
- Katalog va live-oyna bir tranzaksiyaning izchil holatidan o‘qiydi. Ulanish muvaffaqiyatli o‘qish tugaganda bo‘sh holda qayta ishlatiladi. Katalog har ERP jarayonida asosiy pooldan tashqari, asosiy poolning maksimal ulanishlari sonigacha alohida PostgreSQL ulanishlari ochishi mumkin. Bo‘sh sessiyalar keyingi so‘rovlar uchun saqlanadi. O‘sha sessiya ichidagi ketma-ket SQL ishlari uchun kutish va tashqi ulanishni olish uchun kutish alohida boshqariladi. Turli ma’lumot manbalarida avvalgi o‘qish yo‘li saqlanadi.
- Yuk bir buyurtma va bir navbat atrofida sun’iy takrorlangan. Qurilma, tashqi tarmoq va ishlab chiqarish relizi tezligi ushbu o‘lchovlarga kirmaydi. Eski aralash yuk sinovining bir qismi lokal buildlar bilan ustma-ust tushgan. Yozish p99 va kichik kechikish farqlarini shu sharoitda talqin qilish kerak.

[Qayta bajarish buyruqlari](README.md#katalog-snapshotini-sinash)
