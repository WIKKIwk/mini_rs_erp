# Start paytida rulon barkodini qidirish

2026-12-02 · Mini RS ERP · Apple M4 · PostgreSQL 18.4 · Rust 1.98.1, release build. Boshlang‘ich versiya `f32cceb8`, yangi versiya `03fa2361`.

Operator muqobil xomashyosi bor buyurtmada rulonni skanerlaganda ERP ombordan material va mikronni oladi. 100 002 rulonli sinovda eski `lower(btrim(barcode))` sharti bilan PostgreSQL bir rulonni izlash uchun ombor jadvalini to‘liq o‘qidi. Yangi so‘rov oddiy barkodni mavjud `lower(barcode)` indeksidan, boshida yoki oxirida oddiy bo‘sh joy saqlangan barkodni esa 0219 migratsiyasidagi qisman indeksdan topadi. Bitta kalit ikkala yozuvga ham mos tushsa, ikkalasi ham natijaga kiradi. Buyurtma bo‘yicha biriktirish va material nomini olish qoidalari saqlangan.

## Zavod bazasining nusxasi

Ombordagi 907 rulon va 399 biriktirish ichida chetida bo‘sh joy bor yoki tozalanganda bir xil kalitga aylanadigan barkod topilmadi. Biriktirish bor 179 buyurtmada rulonlar soni medianada 1, p95 da 8 va eng ko‘pi 15 ta edi. Eski va yangi SQL har bir ombor barkodi hamda har bir biriktirishning o‘z buyurtmasi bilan solishtirildi. 1 306 ta holatning har birida material kodi, nomi, mikron va takrorlar soni bir xil chiqdi. Buning uchun ikki yo‘nalishda `EXCEPT ALL` ishlatildi.

| Holat | p50 oldin → keyin, ms | p95 oldin → keyin, ms |
|---|---:|---:|
| Biriktirilgan rulon | 0,178 → 0,061 | 0,270 → 0,074 |
| Noma’lum barkod | 0,176 → 0,059 | 0,277 → 0,071 |
| Bitta buyurtma, sakkizta rulon | 0,191 → 0,080 | 0,272 → 0,090 |

Bu bitta ochiq PostgreSQL ulanishida so‘rovni yuborishdan natijani olishgacha o‘tgan vaqt. Har holatda 30 ta qizdirishdan keyin 600 ta eski va 600 ta yangi so‘rov o‘lchandi. So‘rovlarga bir xil kirishlar berildi, qaysi versiyadan boshlash navbatma-navbat almashtirildi. O‘qishlar bir xil zavod nusxasidan olingan eski sxema (0216) va yangilangan sxemada (0219) bajarildi.

## Ombor 100 002 rulonga yetganda

Sun’iy bazada 30 000 biriktirish bor. Jadvaldagi vaqt skanli Start tasdiqlangach, ERP buyurtma rejasini tekshirishga kirganidan tranzaksiya yakunlanishigacha o‘lchandi. Reja o‘zgargan holatda hisoblash, xaritani saqlash va audit ham shu vaqtga kiradi.

| Holat | p50 oldin → keyin, ms | p95 oldin → keyin, ms |
|---|---:|---:|
| Noma’lum barkod | 15,325 → 0,171 | 15,784 → 0,193 |
| Rulon joriy rejaga mos | 15,348 → 0,201 | 16,012 → 0,231 |
| Reja qayta hisoblanib saqlandi | 17,950 → 2,462 | 19,273 → 3,340 |
| Bosqichda natija yozilgan | 0,088 → 0,089 | 0,102 → 0,117 |
| Qatlamda muqobil yo‘q | 0,098 → 0,098 | 0,111 → 0,118 |

Har bir versiya uchun to‘rtta mustaqil yugurish o‘tkazildi. Har safar bir xil ma’lumotdan yangi baza ochildi. Eski baza 0218, yangisi 0219 sxemasida. Har holat uchun 16 ta qizdirish va 200 ta o‘lchov, jami 8 000 ta o‘lchangan chaqiruv. Jadvalda to‘rtta p50 va to‘rtta p95 qiymatining medianasi keltirilgan. Bitta operator, mahalliy Unix socket va qizigan kesh ishlatildi. So‘nggi ikki nazorat holati barkod so‘roviga yetmasdan tugaydi. Planshet, tarmoq va parallel operatorlar ta’siri bu vaqtga kirmaydi. [Har bir yugurishning p50 va p95 qiymatlari](barcode-index-comparison.csv)

`EXPLAIN (ANALYZE, BUFFERS)` bitta barkodda butun so‘rov uchun 1 567 → 34 ta bufer murojaatini ko‘rsatdi. 8 ta barkodda 1 567 → 76, 128 tada 1 567 → 796 bo‘ldi. Eski rejada ombor to‘liq o‘qildi. Yangisida PostgreSQL ikkala indeksdan ham foydalandi. Tayyorlangan so‘rov uchun umumiy rejada ham, parametrga mos tuzilgan rejada ham shu natija chiqdi.

100 002 ta toza barkod bilan yangi indeks hajmi 8 KiB bo‘ldi. Omborga 1 000 ta oddiy rulon yozishning sakkizta o‘lchovida mediana 8,08 → 8,29 ms, oraliqlar 7,73–8,40 va 7,86–11,10 ms bo‘ldi. Bu bir ulanishdagi server vaqti, diskka COMMIT vaqti alohida. Har bir yangi barkod uchun indeks sharti tekshiriladi. Eski importdagidek bo‘sh joyli barkod yaratish, mavjud barkodni shunday formatga o‘zgartirish va keyin tuzatish ham haqiqiy indeks bilan tekshirildi.

## Hisob va omborga yozadigan modullar

- Bitta rulon muqobil rejani tanlaganda ikkala versiya PET uchun 15 500 m, OPP uchun 16 000 m saqladi. Hisob tahriri va audit manbasi mos keldi. Aralash skanda PET 12 bilan PET 18 yoki OPP 12 ishlatilganda ikkala kiritish tartibida ham PET 12 rejasi, 15 500 m, tahrir 0 va bo‘sh audit saqlandi. Quyida har holat uchun 8 qizdirishdan keyingi 80 ta o‘lchov keltirilgan.

| Holat | p50 oldin → keyin, ms | p95 oldin → keyin, ms |
|---|---:|---:|
| PET 12 + PET 18 | 15,267 → 0,232 | 15,584 → 0,270 |
| PET 18 + PET 12 | 15,166 → 0,233 | 15,568 → 0,266 |
| PET 12 + OPP 12 | 15,071 → 0,241 | 15,459 → 0,282 |
| OPP 12 + PET 12 | 15,313 → 0,237 | 15,756 → 0,263 |

- Aralash xomashyoning ish jarayonidagi hisobi alohida PostgreSQL va HTTP testidan o‘tdi. Sinovdagi 6 000 m PET va 4 000 m OPP uchun 100,8 kg va 43,44 kg qaytdi. Bog‘langan 9 800 m yarimtayyor rulon bo‘yicha laminatsiyada qatlamlarga 197,568 va 177,38 kg, kleyga 24,5 kg, jami 399,448 kg hisoblandi.
- Jami 58 ta maqsadli test o‘tdi. Qamrovga Start orqali material qabul qilish, noto‘g‘ri buyurtma yoki operatorni rad etish, GScale kirimi va tuzatishi, tayyorlov, rulon bo‘lish, qoldiq, buyurtmani parallel tahrirlash, kg/metr hisobi hamda migratsiya reyestri kirdi. Alohida regressiya testi bo‘sh joy, registr, takror skan, noma’lum barkod va buyurtma bo‘yicha biriktirishni tekshiradi.
- Kod o‘zgarishi ERPdagi ombordan o‘qish so‘rovi va indeksga tegishli. GScale, tayyorlov, rulon bo‘lish, hisob formulasi, mobil API hamda admin va buyurtma ochish ekranlarida kod tahriri talab qilinmadi. Mobil qurilmaning o‘zida sinov o‘tkazilmadi.

## Reliz va migratsiya

Zavod nusxasida haqiqiy release migrator bilan 0216 → 0219 va alohida nusxada 0218 → 0219 yo‘llari sinovdan o‘tdi. To‘g‘ridan-to‘g‘ri yangilashdan oldin va keyin 907 ta ombor yozuvi, 399 ta biriktirish va 264 ta buyurtma barcha ustunlari bo‘yicha hisoblangan nazorat yig‘indilari mos keldi. Bo‘sh bazadan o‘rnatish va 0219 ustida migratorni qayta ishga tushirish ham o‘tdi. Release ERP alohida sinov bazasida ishchi rol bilan ishga tushdi, `/healthz` va `/readyz` HTTP 200 qaytardi.

Faol omborda uzluksiz yozuv bo‘lsa, relizdan oldin migratsiya egasi quyidagi buyruqni tranzaksiyadan tashqarida bajarishi mumkin. Buni sinov bazasida tekshirdik.

```sql
CREATE INDEX CONCURRENTLY idx_mini_raw_material_stock_padded_barcode
    ON public.mini_raw_material_stock (lower(btrim(barcode)))
    WHERE barcode <> btrim(barcode);
```

Oldindan tayyorlangan indeks bilan yozuvchi tranzaksiya ochiq turganda migrator 0,08 s da tugadi. Bir xil nomdagi noto‘g‘ri indeksda migrator xato berdi va tarix 0218 da qoldi. Indeks hali yaratilmaganida oddiy migratsiya qulf olish uchun 2 s kutadi. Band ombor sinovida jarayon 2,28 s da ortga qaytdi, qulf bo‘shagach qayta urinish muvaffaqiyatli o‘tdi. **2 s faqat qulf kutishga tegishli.** Oddiy indeks qurilayotganida yozuvlar qurilish va migratsiya tranzaksiyasi tugaguncha kutishi mumkin.

Eski relizning migratori 0219 yozilgan bazani ishga tushirishda rad etishi alohida sinab ko‘rildi. Agar faqat qidiruvni ortga qaytarish zarur bo‘lsa, eski SELECT bilan 0219 migratsiyasini taniydigan ERP build kerak. Sinovlar izolyatsiyalangan nusxalarda bajarildi. Ishlab turgan xizmatga reliz joylashtirilmadi.

## Takrorlash

1. Boshlang‘ich `f32cceb8` va yangi versiyadan `cargo build --release --locked --bin mini_rs_migrate --example scanned_roll_plan_bench` bilan binarlarni yig‘ing. [Skan benchmarki](../../../examples/scanned_roll_plan_bench.rs)
2. Xususiy PostgreSQL 18 klasterida `mini_rs_erp` rolini yarating. `shared_preload_libraries`da `pg_stat_statements`ni yoqing va `roll_bench_seed` bazasida `CREATE EXTENSION pg_stat_statements`ni bajaring. Migrator uchun `MINI_ERP_DATABASE_URL` va `MINI_ERP_MIGRATION_DATABASE_URL`ni, benchmark uchun `SCAN_PLAN_BENCH_URL`ni tegishli sinov bazasiga sozlang. 0218 migratorini, keyin benchmarkning `prepare` amalini ishlating. Shu bazada `psql -X -d roll_bench_seed -f tools/benchmarks/scanned_roll_plan_stock_load.sql` buyrug‘ini bajaring. [Sinov ma’lumotlari](../../../tools/benchmarks/scanned_roll_plan_stock_load.sql)
3. `createdb -T roll_bench_seed roll_bench_after` bilan nusxa oling va unda yangi migratorni ishlating. Har yugurish uchun tegishli bazadan yangi nusxa oling. `SCAN_PLAN_BENCH_URL`ni shu nusxaga yo‘naltiring, tegishli binarni `run` bilan chaqiring. To‘rtta juftlikda boshlash tartibini almashtiring. `mixed`ni har bir versiya uchun yangi nusxada bir marta bajaring.
