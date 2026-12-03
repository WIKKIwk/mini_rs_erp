# Parallel buyurtmalar, QR auditi va ombor tahriri

Sinov Samsung SSD’da, PostgreSQL 18.4 va ERP’ning Rust debug profilida bajariladi. Boshlang‘ich ERP commiti `d48c91f3`. Taqqoslash uchun ikkala lib-test binari hamda ishlab chiqarish ma’lumotlaridan tiklangan, bir martalik `erp_opt_clone` bazasi kerak. Klonda 0220–0223 migratsiyalarini odatiy `mini_rs_migrate` orqali qo‘llang. Har takrorlashni toza klondan boshlang. `two_nodes.py` test ombori va material yaratadi, `stripes.py` esa klondagi trigger va hisoblagichlarni vaqtincha almashtiradi.

`ERP_ORDER_BENCH_URL` klonning ulanish manzilini, `PG_BIN` PostgreSQL 18 binarlarini ko‘rsatadi. `BEFORE` va `AFTER` qiymatlari tegishli checkoutda `cargo test --locked --lib --no-run` chiqargan bajariluvchi faylning mutlaq yo‘lidir. SQL chaqiruvlarini sanash uchun klonda `pg_stat_statements` yuklangan bo‘lishi kerak.

```sh
python3 compare.py --before "$BEFORE" --after "$AFTER" --psql "$PG_BIN/psql" --blocks 3
"$AFTER" queue_page_parity_on_clone --ignored --nocapture
python3 two_nodes.py --binary "$AFTER" --psql "$PG_BIN/psql"
python3 stripes.py --binary "$AFTER" --pg-bin "$PG_BIN"
"$AFTER" parallel_queue_pages_retry_after_invalidation_on_clone --ignored --nocapture
"$AFTER" duplicate_qr_audit_on_clone --ignored --nocapture
"$AFTER" qr_audit_group_cost_on_clone --ignored --nocapture
```

`compare.py` har blokda eski → yangi → yangi → eski tartibini ishlatadi. Har yurishda uch martadan bitta va o‘nta parallel admin sahifa ochadi. O‘nta adminning sahifa hajmlari 20 dan 29 tagacha. Har guruh sovuq reviziyadan boshlanadi. Natijalar roli, foydalanuvchisi va sahifa hajmi bo‘yicha mazmun xeshi bilan tekshiriladi.

`two_nodes.py` haqiqiy Axum routerini alohida ERP jarayonlarida xususiy Unix soketlari orqali chaqiradi. Bitta jarayonda PostgreSQL xabarnomalari ataylab o‘chirilgan. Buyurtmaning davom kursori bazadagi reviziyaga, GET javobining shartli versiyasi esa kursor tarkibi va jarayonning odatiy `epoch/rev` qiymatlariga bog‘langan. Shuning uchun shu foydalanuvchining kursori boshqa jarayonda ham ishlaydi. Yangi jarayon avvalgi jarayonning shartli versiyasiga o‘z metama’lumotlari bilan to‘liq javob beradi. V2 buyurtma, tafsilot va amal javoblarining ommaviy reviziyalarini avvalgidek solishtira oladi.

Ombor uchun mavjud GET javobida `warehouse_version` bor. PATCH so‘rovi ixtiyoriy `expected_version` va `request_id` qabul qiladi. Bu maydonlarni yuboradigan mijoz eski tahrir uchun 409 oladi. Bir xil kalit va tana takror yuborilganda saqlangan javob qaytadi. Maydonlarsiz mavjud mijozlar avvalgi yozish tartibidan foydalanadi.

`stripes.py` 24 ta PostgreSQL ulanishi bilan soniyasiga 400 tranzaksiyali yuk beradi. Tranzaksiyalarning taxminan to‘rtdan biri buyurtmani yangilab, commitdan oldin 40 ms kutadi. Qolganlari versiyani o‘qiydi. Shu vaqtda bitta haqiqiy HTTP mijoz ketma-ket sahifa so‘raydi. 200 va 409 alohida hisoblanadi. Har variant ikki marta 10 soniyadan ishlaydi. Bu sun’iy yozish yuki kelishilgan smena profili o‘rnini bosmaydi.

Oldingi bir hisoblagichli va 32 hisoblagichli tajribalar [prototip hisobotida](prototype-results.md) qayd etilgan. O‘sha commit uchun SQL, patch va takrorlash dasturlari [prototip arxivida](prototype-d48c91f3.tar.gz) saqlangan. Ishlaydigan ERP yo‘llarining natijalari [integratsiya hisobotida](results.md).

0222 versiyasidagi SQL variantini takrorlash uchun alohida ma’lumotli klonda migratorni `--through 0222` bilan ishga tushiring. `qr_groups.sql` qo‘lda to‘liq hisoblangan guruhlarni saqlangan guruhlar bilan ikki yo‘nalishda solishtiradi va ikkala qidiruv rejasini chiqaradi. `qr_write.sql` bitta sinov tranzaksiyasida bitta QR’ni almashtirib, dastlabki qiymatiga qaytaradi. 0223 dan boshlab ERP ushbu hisobni audit o‘qilganda bajaradi.

## Avvalgi ishlar

- Rulon barkodini topish, skaner kartasi va Start uchun asosiy loyihadagi [o‘lchovlar va dastlabki tadqiqot fayllari](../../../docs/research/scanned-roll-plan/).
- Buyurtma o‘qish, WIP va audit sahifalash bo‘yicha [birinchi klon solishtiruvi](../erp_order_reads_2026-12-02.md).
- Navbat sahifalari, parallel so‘rovlar va mazmun tengligi bo‘yicha [keyingi klon solishtiruvi](../erp_parallel_queue_pages_2026-12-02.md).

## Katalog snapshotini sinash

Bir xil dumpdan ikkita xususiy PostgreSQL 18 klonini tiklang. Har bir yurishda dastur faqat `erp_opt_clone` bazasini qabul qiladi. Eski va yangi ERP lib-test binarlarini alohida ishga tushiring. `BINARY` o‘sha yurishda tekshiriladigan binar, `PG_BIN` PostgreSQL binarlari joylashgan papka.

```sh
python3 snapshot_load.py --binary "$BINARY" --psql "$PG_BIN/psql" --count 1000 --clients 1 10 --rate 100
python3 snapshot_load.py --binary "$BINARY" --psql "$PG_BIN/psql" --count 1000 --clients 1 10 --steady
python3 snapshot_load.py --binary "$BINARY" --psql "$PG_BIN/psql" --count 50 --clients 1 --cold
ERP_BENCH_ACQUIRE_MS=500 python3 snapshot_load.py --binary "$BINARY" --psql "$PG_BIN/psql" --count 1000 --clients 10 --rate 100
python3 snapshot_load.py --binary "$BINARY" --psql "$PG_BIN/psql" --live-only
"$BINARY" order_page_snapshot_survives_commits_and_nested_store_reads_on_clone --ignored --nocapture
"$BINARY" whole_order_window_uses_one_snapshot_during_intake_commit_on_clone --ignored --nocapture
```

Yozuvchi bitta tranzaksiyada ochiq buyurtmani yopadi, kutilayotgan buyurtma qo‘shadi va navbatdagi ikkita o‘rinni almashtiradi. Keyingi tranzaksiyada ishlab chiqarish ma’lumotlarini dastlabki holatiga qaytaradi. Shu ikki holat avval alohida HTTP o‘qishlari bilan qayd etiladi. Har bir 200 javobning biznes maydonlari ulardan biri bilan, foydalanuvchi esa so‘rov egasi bilan tekshiriladi. Sinov klonda navbat reviziyasini oldinga siljitadi. `--steady` vaqtni o‘lchash paytida yozuv yubormaydi. `--cold` har ochilishdan oldin reviziyani yangilaydi. `--live-only` birinchi oynani kutayotgan ikkita haqiqiy WebSocket mijozini alohida ERP jarayonlariga ulaydi.

`--reference-binary "$BEFORE"` bilan bir xil klonda eski va yangi serverlar ikkala proyeksiyaning oddiy va `bosma` qidiruvidagi barcha HTTP sahifalarini solishtiradi. Har server keyingi sahifaga o‘z kursori bilan o‘tadi. Keyin har bir server boshqa versiyada olingan kursorni ham tekshiradi.

[Parallel yozuv paytidagi ochilishlar, yozish p99 va nazorat o‘lchovlari](snapshot-results.md).
