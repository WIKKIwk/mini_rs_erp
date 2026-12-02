# Rulon skanidan keyingi reja hisobi

2026-12-02 kuni Apple M4, Rust 1.98.1 release build va PostgreSQL 18.4 bilan o‘lchandi. Boshlang‘ich benchmark kodi `b69dedc2`, optimallashtirish `60a47167`, natijalarni tekshiradigan build `b53b031c`. Bazada loyihaning 216 ta migratsiyasi qo‘llangan. PostgreSQL alohida Unix socket orqali ishladi.

## Natija

Quyidagi vaqt ERP muvaffaqiyatli skanli Start’dan so‘ng buyurtma rejasini tekshirishga kirganidan javobni HTTP handlerga qaytargunigacha o‘lchangan. Ushbu oraliqqa PostgreSQL so‘rovlari, Rust kodi va reja o‘zgarganda uni saqlash kiradi. Planshet, Wi-Fi, Start’ning dastlabki tranzaksiyasi va HTTP javobini qurish o‘lchovdan tashqarida.

| PostgreSQL katalog qatori | Skan holati | Oldin p50 → keyin (µs) | Oldin p95 → keyin (µs) | p95 farqi | O‘rtacha qulf vaqti, oldin → keyin (µs) |
|---:|---|---:|---:|---:|---:|
| 4 | Bosqichda natija yozilgan | 106 → 67 | 136 → 83 | -39.0% | 45 → 50 |
| 4 | Muqobil qatlam yo‘q | 127.5 → 83.5 | 142.5 → 106 | -25.6% | 70 → 60 |
| 4 | Rulon aniqlanmadi | 155 → 117.5 | 176.5 → 135 | -23.5% | 95 → 105 |
| 4 | Joriy reja mos | 162 → 154.5 | 179.5 → 176 | -1.9% | 115 → 150 |
| 4 | Reja o‘zgardi | 1435 → 1464.5 | 2070 → 2064.5 | -0.3% | 1590 → 1650 |
| 64 | Bosqichda natija yozilgan | 344 → 67 | 386 → 92 | -76.2% | 60 → 55 |
| 64 | Muqobil qatlam yo‘q | 350 → 91 | 392.5 → 109.5 | -72.1% | 80 → 70 |
| 64 | Rulon aniqlanmadi | 384.5 → 119.5 | 429 → 135 | -68.5% | 120 → 110 |
| 64 | Joriy reja mos | 378.5 → 382.5 | 416.5 → 427.5 | +2.6% | 115 → 375 |
| 64 | Reja o‘zgardi | 1682.5 → 1762.5 | 2364 → 2332.5 | -1.3% | 1635 → 1855 |

Har ustun alohida yugurishlar natijalarining medianasini beradi. Manfiy foiz kutish vaqti qisqarganini bildiradi. Dastlabki uch holatda 200 operatsiyaga katalog SELECT’lari 200 → 0, oxirgi ikki holatda 200 → 200 bo‘ldi. Qator soni PostgreSQL’dagi saqlangan katalog yozuvlarini bildiradi. ERP ikkala buildda ham bu yozuvlarni standart materiallar bilan birlashtiradi.

Katalog kerak bo‘lganda yangi kod uni buyurtma qulfi ostida o‘qiydi. 64 qatorli katalogda reja o‘zgarmagan holatda qulf o‘rtacha 115 → 375 µs, reja saqlanganda 1 635 → 1 855 µs band bo‘ldi. Bu bitta ulanayotgan operator bilan o‘lchangan tranzaksiya davomiyligi. Bir buyurtma ustida bir necha operatorning qulf kutish vaqti va sexdagi holatlar ulushi alohida o‘lchovni talab qiladi.

## Usul va tekshiruv

- Har bir build va katalog uchun 6 martadan, boshlash tartibi navbatma-navbat oldin/keyin va keyin/oldin. Har safar aynan bitta boshlang‘ich bazadan yangi nusxa olindi. Har holatga 16 qizdirish va 200 o‘lchangan chaqiruv to‘g‘ri keldi. Asosiy taqqoslashda jami 24 000 chaqiruv o‘lchandi. p50 va p95 tartiblangan namunalar bo‘yicha nearest-rank usulida olindi. [Yugurish natijalari](latency.csv)
- `pg_stat_statements` bazaga yuborilgan haqiqiy katalog SELECT’larini sanadi. Qulf alohida 3 juft yugurishda PostgreSQL jurnalidagi birinchi buyurtma advisory lock’i olinganidan COMMIT yoki ROLLBACK tugagunigacha hisoblandi. Jurnal vaqti millisekundgacha aniqlikda, shuning uchun har bir yugurishning 200 ta namunasi bo‘yicha o‘rtacha qiymat ishlatildi. Jadvalda uchta o‘rtacha qiymatning medianasi keltirilgan. Jurnallash asosiy tezlik o‘lchovida o‘chirilgan. [Qulf o‘lchovlari](lock.csv)
- Rejasi o‘zgaradigan buyurtma uchun PET 12 µm va OPP 18 µm ketma-ket skanerlandi. Ikki build PET uchun 15 500 m, OPP uchun 16 000 m saqladi. Bazadagi barcha beshta buyurtmaning hisob ma’lumotlari, xaritasi, tahrir raqami va audit yozuvlari vaqt belgilarini chiqarib solishtirilganda bir xil chiqdi.
- Alohida nusxada katalog JSON qiymatlari ataylab buzildi. Uchta erta qaytish holatida PostgreSQL hisoblagichi nol bo‘ldi. Materialni solishtirish kerak bo‘lgan holat `StoreFailed` qaytardi. HTTP regressiya testi reja hisobida xato yuz berganda oldin tasdiqlangan Start 200 va `in_progress` qaytarishini tekshiradi.

## Takrorlash

1. `b69dedc2` hamda `b53b031c` manbasida `cargo build --release --locked --example scanned_roll_plan_bench` bilan ikkita bajariladigan fayl yig‘ib, har birini alohida nom bilan saqlang.
2. Alohida PostgreSQL 18 klasterida `shared_preload_libraries=pg_stat_statements` sozlang. `PGHOST` sifatida shaxsiy Unix socket katalogini, `PGPORT` sifatida uning portini belgilang. Benchmark roliga baza yaratish huquqi kerak. Klasterda migratsiyalar kutadigan `mini_rs_erp` rolini, bo‘sh `roll_bench` bazasini va unda `CREATE EXTENSION pg_stat_statements` yarating.
3. `MINI_ERP_DATABASE_URL` va `MINI_ERP_MIGRATION_DATABASE_URL` orqali aynan shu bo‘sh bazani ko‘rsatib, `mini_rs_migrate`ni ishga tushiring. `SCAN_PLAN_BENCH_URL`ni ham shu bazaga sozlab, yangi benchmark binarini `prepare` argumenti bilan bir marta ishga tushiring. U beshta sinov holatini tayyorlaydi.
4. `createdb -T roll_bench roll_bench_large` orqali ikkinchi nusxani yarating va faqat shu nusxada quyidagi SQL’ni bajaring.

```sql
INSERT INTO mini_calculate_materials(id, lower_name, payload_json)
SELECT 'bench-'||n, 'bench '||n, jsonb_build_object(
    'id','bench-'||n,'name','Bench '||n,'density_g_cm3',0.91,
    'variants','[{"micron":12},{"micron":18},{"micron":20},{"micron":25},{"micron":30}]'::jsonb)
FROM generate_series(1,60) n;
```

5. Repo ildizidan `python3 tools/benchmarks/scanned_roll_plan_compare.py /path/to/before /path/to/after latency.csv` buyrug‘ini bajaring. Skript har bir yugurish uchun alohida baza nusxasini ochadi va oxirida o‘sha nusxani yopib o‘chiradi.
6. Qulf o‘lchovi uchun PostgreSQL stderr jurnalida `log_line_prefix='%m [%p] '` ishlating. Buyruqni yangi chiqish nomi va `--pairs 3 --server-log /path/to/server.log` bilan takrorlang.
