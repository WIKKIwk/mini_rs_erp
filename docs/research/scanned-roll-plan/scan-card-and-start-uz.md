# Rulon skaneri va Start

2026-12-02 kuni Samsung SSD’dagi ERP uchun `ae232908` va `01d7133c` ishlab chiqarish kodlari bir xil HTTP benchmark bilan solishtirildi. Karta ustuni V2 buyurtma kartasida ishlatiladigan materiallar tekshiruvini o‘lchaydi. Start ustuni operator bosganidan keyin `queue-action` javobi tayyor bo‘lishini o‘lchaydi.

| Rulon | Amal | Mediana, ms · oldin → keyin | p95, ms · oldin → keyin | PostgreSQL chaqiruvlari · oldin → keyin |
|---:|---|---:|---:|---:|
| 1 | Karta | 7.61 → 2.47 | 8.14 → 2.60 | 22 → 6 |
| 1 | Start | 34.29 → 34.11 | 35.78 → 35.31 | 110 → 108 |
| 8 | Karta | 17.74 → 3.32 | 19.27 → 3.53 | 141 → 6 |
| 8 | Start | 38.14 → 37.14 | 40.09 → 37.98 | 152 → 115 |
| 15 | Karta | 26.69 → 4.05 | 27.90 → 4.43 | 260 → 6 |
| 15 | Start | 42.50 → 39.38 | 44.04 → 42.43 | 194 → 122 |

Har bir amal va rulon soni uchun har bir versiyada 40 ta javob vaqti o‘lchandi. p95 kattalik bo‘yicha tartiblangan 40 qiymatning 38-chisi. [480 ta o‘lchov, CSV](scan-card-and-start.csv)

## Sinov sharoiti

- Apple M4, Rust `test` profili, mahalliy PostgreSQL 18.4, alohida Unix socket. Har bir bazada 399 ta rulon va 399 ta biriktirish bor. Tanlangan buyurtmaga 1, 8 yoki 15 tasi biriktirilgan. Qolganlari boshqa buyurtmada.
- Har bir namunada tayyor bazaning yangi nusxasi va yangi router ishlatiladi. Operator bir marta materiallar kartasini ochib ma’lumotni isitadi. Keyingi GET va undan keyingi muvaffaqiyatli POST alohida o‘lchanadi. Taymer Axum so‘rovni olganidan javob tanasi to‘liq o‘qilgunigacha ishlaydi. SQL chaqiruvlari `pg_stat_statements` hisoblagichining shu baza bo‘yicha farqidir. Tayyorlash, natijani tekshirish va hisoblagichni o‘qish o‘lchovga kirmaydi.
- A raundida avval eski, keyin yangi kod, B raundida teskari tartib ishlatildi. Har bir raundda har bir rulon soniga 20 tadan mustaqil namuna olindi.
- Buyurtma kartasining butun materiallar JSON javobi har bir rulon sonida ikki versiyada ham bir xil SHA-256 berdi. Har bir Start uchun HTTP 200, buyurtmaning `in_progress` holati va bazada aynan tanlangan miqdordagi rulon shu buyurtmaga `in_use` bo‘lib band qilingani tekshirildi.
- Start so‘rovi `include_control=true` bilan bajarildi. Ombor, katalog, joylashuv va buyurtma xaritasi PostgreSQL’da ishladi. Sessiya va rollar test muhitida saqlandi. Start’dan keyingi buyurtma rejasini hisoblovchi xizmat sinov o‘rinbosari edi. Jadvaldagi vaqtga planshet kamerasi, Wi-Fi, to‘liq bootstrap va Flutter ekranni chizish vaqti kirmaydi.

## Mantiq tekshiruvlari

- ERP’da 636 ta alohida test o‘tdi. Ishlab chiqarish xaritasining 478 ta testi eski va yangi versiyalarda bir xil natija berdi. Shulardan 35 tasi mobil bootstrap’ni tekshiradi. Yangi regressiyalar boshqa buyurtmaning ruloni kartaga chiqmasligini, shu buyurtmaning boshqa apparatidagi rulon faqat ko‘rsatilishini va karta ochilgandan keyin band qilingan rulonni Start rad etishini tekshiradi.
- Tekshiruvga Start tranzaksiyasi xatosida rulon band qilinmasligi, muzlatilgan buyurtma, ruxsatlar, rulon eni, qolip, ombor ko‘chirishlari va aralash rulonlar jurnali kirdi. Bootstrap testidagi qolip o‘rinbosari amaldagi kod bo‘yicha qidiruvni va har validatsiyadagi mavjudlik tekshiruvini bajaradi. Javob kutish sinovida ERP’dagi bir soniyalik muddat tugashiga vaqt berildi.
- Accord Mobile V2’da skan API va rulon jurnalining 121 ta testi, skan kartasining yana 12 ta widget testi o‘tdi.

## Takrorlash

PostgreSQL sinov klasterida `shared_preload_libraries=pg_stat_statements` sozlanadi. Klasterda migratsiyalar ishlatadigan `mini_rs_erp` roli bo‘lishi kerak. `MINI_ERP_TEST_ADMIN_DATABASE_URL`ga bir martalik bazalarni yaratish, klonlash, kengaytma o‘rnatish va olib tashlash huquqiga ega sinov foydalanuvchisining URL manzili beriladi.

```sh
MATERIAL_SCAN_SAMPLES=20 cargo test --locked --lib benchmark_material_scan_and_start -- --ignored --nocapture --test-threads=1
```

Eski kodda takrorlash uchun `ae232908` manbalariga `c40ec9b3`dagi benchmark moduli, uning test modullari ro‘yxatidagi deklaratsiyasi va `tools/benchmarks/material_scan_fixture.sql` ko‘chiriladi. Har bir versiya o‘zining Cargo target katalogida yig‘iladi. [Benchmark kodi](../../../src/http/admin_route_tests/material_scan_benchmark.rs)
