# ERP buyurtmalar sahifasi parallel yukda

2026-12-02 kuni Samsung SSD’da PostgreSQL 18.4 bazasining alohida nusxasida o‘lchandi. Nusxada 520 ta ishlab chiqarish xaritasi va 7 414 ta WIP partiyasi bor edi. Uchta build bir xil ma’lumot va bir xil HTTP benchmark bilan solishtirildi.

| Build | O‘zgarish |
| --- | --- |
| `809cc469` | `a4cca6db` dagi ERP va yangi benchmark |
| `4b932da0` | Sahifadagi buyurtmalarning to‘liq WIP tarixi va qat’iy navbatga ta’sir qiluvchi boshqa buyurtmalarning marshrutlari |
| `ebba6c8a` | WIP o‘zgarishi va tanlangan buyurtmalar bilan raqobat qiluvchi xaritalarni bir so‘rovda olish |

## HTTP javob vaqti

Axum router Cargo debug test profilida, tarmoqsiz ishladi. 10 ta alohida admin sessiyasi bir vaqtda 20–29 ta buyurtma so‘radi. Har guruh oldidan ERP reviziyasi yangilandi. Vaqt so‘rov yuborishdan javob tanasi to‘liq o‘qilguncha o‘lchandi. Nazorat yig‘indisini hisoblash o‘lchovdan tashqarida bajarildi.

Har bir build alohida jarayonda ikki marta sinovdan o‘tdi. Tartib avval baza → WIP → yakuniy, keyin teskari bo‘ldi. Har bir variantda bitta foydalanuvchi uchun 6 ta va parallel guruhlarda 60 ta javob olindi. Ulanishlar soni 16, ulanishni kutish chegarasi 5 soniya edi. Barcha javoblar HTTP 200 qaytardi. p95 tartiblangan namunalarning 95-foiz o‘rnidagi qiymati, RSS ikki ishga tushirishdagi jarayon maksimumlaridir.

| Ko‘rsatkich | Baza | Faqat WIP | Yakuniy |
| --- | ---: | ---: | ---: |
| 1 admin, mediana | 1 172 ms | 516 ms | 480 ms |
| 10 admin, mediana | 2 277 ms | 1 007 ms | 979 ms |
| 10 admin, p95 | 2 966 ms | 1 346 ms | 1 241 ms |
| ERP test jarayoni RSS, MiB | 828 / 830 | 236 / 245 | 259 / 266 |

ERPning odatiy 500 ms ulanish kutish chegarasida har birida 10 tadan so‘rov bo‘lgan yana uchta guruh tekshirildi. Baza 25 ta HTTP 200 va 5 ta HTTP 500 berdi. Yakuniy build 30 ta HTTP 200 berdi. Bu raqamlar ushbu lokal yuk va ma’lumot hajmiga tegishli.

## PostgreSQL bajargan ish

Birinchi 20 ta buyurtmali sahifada WIP so‘rovi bazada 7 414 ta, yakuniy buildda 639 ta qator qaytardi. Quyidagi yig‘indilar bitta benchmark jarayonidagi 33 ta HTTP so‘rovi uchun `pg_stat_statements` hisoblagichlaridan olingan. Ikkinchi yurishda ham qatorlar soni aynan takrorlandi.

| So‘rov | Baza | Faqat WIP | Yakuniy |
| --- | ---: | ---: | ---: |
| WIP qatorlari | 244 662 | 21 135 | 21 135 |
| Ish seansi qatorlari | 14 058 | 567 | 567 |
| Sahifa holati uchun xarita SQL chaqiruvlari | 66 | 66 | 33 |
| Shu SQL qaytargan xaritalar | 17 922 | 17 922 | 17 127 |

Asosiy yutuq WIP hajmini kamaytirishdan keldi. Xaritalarni birga olish ham HTTP p95 vaqtini tushirdi. Bunda faqat WIP variantiga nisbatan xotira maksimumi 245 dan 266 MiB ga chiqdi. Xarita so‘rovlarining bazadagi jami bajarilish vaqti ikki yurishda mos ravishda 3,21 / 3,32 soniyadan 3,47 / 3,39 soniyaga chiqdi.

## ERP mantiqi

- Oddiy ro‘yxatning 13 sahifasi va `bosma` qidiruvining 11 sahifasi uch buildda ham bir xil mazmun qaytardi. Har safar keyingi sahifa uchun server qaytargan kursor ishlatildi. Taqqoslashda ishga tushirishga bog‘liq epoch, reviziya, versiya va kursor chiqarildi.
- Katalog ikki tartibda 20 talik guruhlarga bo‘lindi va barcha 26 ta to‘liq ichki snapshot SHA-256 bo‘yicha mos keldi. Tekshiruv apparat amallari, bosqich holati va navbat versiyalarini ham qamrab oldi.
- Rezka uchun qat’iy va erkin navbat, qaytgan partiyali buyurtmaning oldinda yoki orqada turishi va to‘rtta saqlangan holat tekshirildi. Sahifadagi ruxsatlar to‘liq navbatdagi ruxsatlarga teng chiqdi.
- PostgreSQL regressiyasi sahifadagi partiyalarning har bir maydoni va tartibini to‘liq o‘qish bilan solishtirdi. Ekrandan tashqaridagi bir xil marshrutlar guruhlandi. Boshqa manzil va noto‘g‘ri saqlangan marshrutning natijasi ham saqlandi. Alohida test apparat alternativalari va indeks yozuvi yetishmaydigan eski xaritada apparatlar to‘plami hamda xaritalar tartibini avvalgi ikkita so‘rov bilan solishtirdi.
- Boshlang‘ich WIP qoldig‘i bor, ekranda ko‘rinmaydigan tugallangan buyurtma qat’iy navbatdagi keyingi buyurtmani bloklashi alohida tekshirildi.
- Parallel o‘qish boshlanganidan 80 ms o‘tib servis reviziyasi yangilandi. Uch guruhdagi 30 ta so‘rovning hammasi HTTP 409 berdi. Yangi reviziyada 30 ta qayta so‘rov HTTP 200 bilan avvalgi to‘liq mazmunni qaytardi. Bu sinov xabarnomani servisga bevosita berdi, bazadagi yozuvlarni alohida testlar tekshirdi.
- Ishlab chiqarish xaritasi, order-page, kanonik snapshot, navbat amallari va WIP marshrutlariga oid 565 ta test o‘tdi. Shuningdek xususiy PostgreSQL bazalarida worker konflikti, bosma transfer va rollback, Rezka rejimi, Qolip almashtirish va 8 apparatli sinovlar o‘tdi. 8 apparat 4 tadan ishlab chiqarish kartasini qayd etganda 32 ta mahsulot partiyasi, 32 ta noyob QR va 32 ta faol paddon biriktirilishi olindi. Takroriy so‘rovlar sonlarni oshirmadi.

ERP binari uchun `cargo check --locked --bin mini_rs_erp` ham muvaffaqiyatli yakunlandi.

## Takrorlash

Bir xil to‘ldirilgan xususiy `erp_opt_clone` bazasini `ERP_ORDER_BENCH_URL` orqali ko‘rsating. HTTP benchmark ulanishlari faqat o‘qish rejimida ishlaydi. Eski va yangi versiyalarda bir xil pool parametrlari va bir xil benchmarkdan foydalaning.

```sh
accord-ssd erp cargo test --locked --lib parallel_queue_pages_on_clone -- --ignored --nocapture
ERP_QUEUE_POOL_WAIT_MS=500 accord-ssd erp cargo test --locked --lib parallel_queue_pages_on_clone -- --ignored --nocapture
accord-ssd erp cargo test --locked --lib queue_page_parity_on_clone -- --ignored --nocapture
accord-ssd erp cargo test --locked --lib parallel_queue_pages_retry_after_invalidation_on_clone -- --ignored --nocapture
```
