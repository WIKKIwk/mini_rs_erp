# Muhitga bog‘liq tekshiruvlar

2026-12-15. `accord-ssd erp` orqali beriladigan besh test manzili bo‘sh. Mahalliy PostgreSQL tinglovchisi ishchi 5432 da. Alohida tasdiqlangan server topilmadi. Ishchi serverga ulanish, qo‘shimcha server, ilova, brauzer yoki fon sessiyasi ishlatilmadi.

| O‘zgaruvchi | Cargo to‘plami | Boshlang‘ich ro‘yxat |
|---|---|---:|
| RE_PAUSE_TEST_DATABASE_URL | resume_re_pause | 7 |
| REACTIVATION_TEST_DATABASE_URL | work_reactivation | 25 |
| CANCEL_START_TEST_DATABASE_URL | cancel_start | 12 |
| TEMPORARY_PAUSE_TEST_DATABASE_URL | temporary_pause_postgres | 14 |
| MINI_ERP_TEST_ADMIN_DATABASE_URL | preparation_production_journal | 1 |

Ro‘yxat `--list` bilan olindi. Bu PostgreSQLda bajarilgan testlar soniga qo‘shilmadi. Mustaqil test serveri alohida tekshirilgach, tegishli o‘zgaruvchini faqat o‘sha server uchun berib quyidagi andozani tegishli to‘plam bilan ishlatish kerak.

```sh
accord-ssd erp cargo test --offline --locked --features verification --test resume_re_pause -- --ignored --test-threads=1
```

[Yangi fixture](../../../tests/support/cross_role_db.rs) yangi nomli bo‘sh sinov bazasi yaratadi, migratsiya qiladi va test yakunida, jumladan assertion panic bo‘lganda, o‘zi yaratgan bazani o‘chiradi. Ishchi ma’lumotlarni ko‘chirmaydi. Majburiy uzilgan jarayon tozalashni yakunlay olmasligi mumkin. Eski to‘plamlardagi umumiy fixturelar o‘zining avvalgi hayot siklini saqlaydi.

## Qo‘shimcha tarixiy havolalar

Asosiy beshta tanlovdagi 59 ta testdan tashqari mappingdagi 36 ta PG testi `PG-SRC` sifatida ajratildi. Ularning ba’zilarida manzil bo‘sh bo‘lsa darhol `return` qilish yoki mahalliy PostgreSQLga o‘tish mavjud. Shu sababli ularga umumiy `cargo test` berilmadi. Yangi SQL testlari boshqa nomlarda `NEW` sifatida hisoblanadi. [Ijro ro‘yxati](../test-execution.csv) dagi har bir `NOT_EXECUTED` satrida sabab ko‘rsatilgan.
