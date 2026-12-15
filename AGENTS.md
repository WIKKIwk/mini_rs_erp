# Wikki’ning Mac’ida Mini RS ERP bilan ishlash

Faol repo `/Volumes/Samsung990P/Accord_project/mini_rs_erp`. Tahrir, test va commitni shu yerda bajar. SSD’dagi Rust muhiti bilan ishlash uchun `accord-ssd erp` buyrug‘idan foydalan.

Ish boshida [Accord umumiy yo‘riqnomasini](/Volumes/Samsung990P/Accord_project/AGENTS.md) hali o‘qimagan bo‘lsang, o‘qi. Undagi MES, CodeGraph (`refresh`), Git va ishlayotgan xizmatlar qoidalariga amal qil. `pwd -P` va `git status --short --branch` bilan repo va mavjud o‘zgarishlarni tekshir.

Rust chaqiruvlarini tekshirganda `use … as` (alias), `pub use` (re-export) va makro ichidagi murojaatlarni ham qidir.

## Biznes mantiqi o‘zgarganda

- [MES qidiruv yo‘riqnomasi](docs/mes-lookup.md) orqali [BR indeksidan](docs/business-rules/INDEX.md) amalni top. Xodim yoki rol almashsa, mos CR ssenariysi bo‘yicha regressiya testini tanla. Masalan, `python3 -B docs/cross-role-regression/scripts/selection.py CR-REPAUSE-004 --repo ERP` test buyrug‘ini chiqaradi. Joriy natija uchun buyruqni bajar.
- Avval bitta amal uchun ijrochi, obyekt egasi, boshlang‘ich holat va kutilgan natijani aniqlab ol. Kodni o‘zgartirishdan avval ruxsat berilgan va rad etilgan misollarni qabul testlarida ifodala. Rad etilganda yozuv yoki holat o‘zgarmasligini ham tekshir.
- API chaqiruvini `src/http` dagi marshrut va so‘rovni bajaruvchi funksiyadan `src/core` orqali `src/db` yoki `src/store` gacha kuzat. Umumiy funksiyaga boshqa yo‘ldan kiradigan chaqiruvchilarni ham tekshir.
- Mobil shartnoma o‘zgarsa, [V2 yo‘riqnomasi](../accord_mobile_v2/AGENTS.md) bo‘yicha tegishli so‘rov va javob testlarini tekshir. Menyu yashirilgani server uchun ruxsat tekshiruvi bo‘la olmaydi.

### Vazifaga tegishli holatlarni tanla

| Amal | Tekshiriladigan farq | Asosiy sinov |
|---|---|---|
| Rezka ishini qayta pauza qilish | `aparatchi` va `rezka_master` uchun ikkala yo‘nalish, bir xil roldagi ikki xodim, begona xodim, boshqa uskuna va eskirgan `resume_id`. | [Operator va WIP](src/core/production_map/tests/cross_role/resume.rs) · [PostgreSQL](tests/resume_re_pause.rs) |
| Tugallangan ishni qayta ochish yoki yopish | Birinchi Resume, boshqa xodimga o‘tish va avvalgi egasining Reclose huquqi. | [Domen](src/core/production_map/tests/cross_role/finish.rs) · [PostgreSQL](tests/work_reactivation.rs) |
| Start yoki bitta rulonni qaytarish | Bekor qilish, skan tarixi, yorliq va marshrut o‘zgarishi, manbasi noaniq eski sarf va keyin qo‘shilgan ishlatilmagan rulon. | [Ijrochi almashuvi](src/core/production_map/tests/cross_role/cancel.rs) · [PostgreSQL](tests/cancel_start.rs) · [skanerlangan rulonlar](tests/cancel_start/scanned_wip.rs) |
| Vaqtinchalik pauza | Oddiy pauzadan farqi, navbat, sessiya va davom ettirish | [Domen](tests/temporary_pause.rs) · [Resume huquqi](src/core/production_map/tests/cross_role/temporary.rs) · [PostgreSQL](tests/temporary_pause_postgres.rs) |
| Savdo va tezkor buyurtma | HTTP usuli va yo‘li, xizmat ruxsati, o‘z yozuvi, ulashilgan shablon, bog‘langan rasm va begona yozuv. O‘qish va o‘zgartirishni alohida tekshir. | [Marshrut](src/http/router/mobile/sales.rs), [API](src/http/admin_route_tests/sales_permissions.rs), [shablonlar](src/store/calculate_order_store/tests.rs) |
| Tayyorlov jurnali | [Netto manbalari](src/db/postgres_preparation/production_journal.sql) ustuvorligi, nol, qiymat yo‘qligi, keyin o‘zgargan kirim va boshqa master ma’lumoti | [Jurnal](tests/preparation_production_journal.rs) |

Jadvaldan vazifaga tegishli misollarni tanla. Test nomi bilan cheklanmay, aynan qaysi natijani tekshirayotganini o‘qi. Bir amal [SQLite](src/store/calculate_order_store.rs) va [PostgreSQL](src/db/postgres_calculate_order.rs) orqali bajarilsa, bir xil misolni ikkala omborda tekshir. [Savdo migratsiyasi](tests/sales_manager_postgres.rs) shablon almashishni tekshirmaydi.

### Testni bajarish

Rezka uchun misol — `MOBILE_API_CALCULATE_ORDER_STORE_PATH=:memory: MOBILE_API_CALCULATE_MATERIAL_STORE_PATH=:memory: accord-ssd erp cargo test --offline --locked --features verification --lib '::cross_role::resume::'`. Boshqa vazifada tegishli filtrni tanla. HTTP shartnomasi o‘zgarsa, [README](README.md) va `make verify` qamrovini ham hisobga ol.

PostgreSQL integratsiya testlari uchun faqat alohida, sinov uchun ajratilgan serverga tegishli URL ishlat. Ishchi `mini_rs_erp` bazasini yoki uning serverini testga ulama. URL manzilini tasdiqlay olmasang, mustaqil testlarni bajar va qaysi tekshiruv qolganini ayt. Yangi xizmat ochish uchun quyidagi ruxsat qoidasi amal qiladi.

| Cargo test nomi | Kerakli muhit o‘zgaruvchisi |
|---|---|
| `resume_re_pause` | `RE_PAUSE_TEST_DATABASE_URL` |
| `work_reactivation` | `REACTIVATION_TEST_DATABASE_URL` |
| `cancel_start` | `CANCEL_START_TEST_DATABASE_URL` |
| `temporary_pause_postgres` | `TEMPORARY_PAUSE_TEST_DATABASE_URL` |
| `preparation_production_journal`, `sales_manager_postgres` | `MINI_ERP_TEST_ADMIN_DATABASE_URL` |

Masalan, ajratilgan server tekshirilgach, `accord-ssd erp cargo test --locked --features verification --test resume_re_pause -- --ignored --test-threads=1` bilan qayta pauza testlarini bajar. Natijada kerakli test nomlari haqiqatan ishlaganini tekshir. Nol test, `ignored` yoki faqat kompilyatsiyani muvaffaqiyatli sinov deb hisoblama. Bitta xatodan keyin uskuna band qolsa, keyingi xatolarni yangi sinov bazasida ajratib tekshir. Dastlabki xatoni saqla va tuzatgach tegishli to‘plamni qayta bajar.

## Mac’dagi sessiyalar uchun ruxsat

Mac’dagi sessiyani, jumladan fon sessiyasini, ochish, qayta ishga tushirish yoki to‘xtatishdan oldin foydalanuvchidan aynan shu amalga aniq ruxsat ol. Bu `make run`, `flutter run`, `screen` va lokal xizmatlarga ham tegishli. Kodni o‘zgartirish, test qilish yoki serverni tekshirish so‘rovi bunday ruxsat bermaydi. Brauzer tabini ochish yoki yangilash uchun ham aniq ruxsat ol.
