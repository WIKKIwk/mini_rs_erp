# Tranzaksiya va parallel ishlash auditi

2026-12-15 UTC. Manba bazasi ERP `a4c946315f2d6e396b963132516a84e81c87dc68`, V2 `23d3404308e5d666e50a5a6733ccb436229fb366`, audit boshidagi ikkala `main`. Boshqa tadqiqotlar mustaqil. Natijalar faqat shu katalogda. Haqiqiy server, foydalanuvchi, ilova yoki biznes bazasiga murojaat qilinmaydi. Sinov spetsifikatsiyasi, statik isbot, alohida model va real muhitdagi sinov ajratiladi.

## To‘xtash nuqtasi · 2026-12-15 12:52 UTC

Foydalanuvchi so‘rovi bilan 12-bosqich o‘rtasida to‘xtatildi. Quyidagi hisob oxirgi saqlangan kesimga tegishli. Pastdagi jurnalning oldingi sonlari oraliq natijalar.

| Bosqich | Holat va dalil |
| --- | --- |
| 1–2 | Statik inventar tayyor. [232 amal](operations/paths.csv), 179 route yozuvi, [1 211 SQL manzili](operations/sql.csv), 5 758 amal–SQL aloqasi, 169 SQL obyekti. Yordamchi funksiyalardagi shartli yo‘llar ham kiradi. |
| 3–4 | [232 chegara](transaction-boundaries.csv), 196 saqlash funksiyasi, [232 diagramma](diagrams/index.csv), DDL va lock tahlili tayyor. Markaziy yozuvi atomar 214, alohida bosqichli 14, fayl holati 3, kafolatsiz qayd 1. |
| 5–6 | 828 resurs aloqasi, 5 013 matritsa satri. Yozishli 2 595 juftdan 2 363 tasi har xil amal va 232 tasi bir xil amal, qo‘shimcha 155 faqat o‘qish. [80 tartib](race-conditions/scenarios.csv) ichida 52 himoya, 14 statik isbot, 11 ehtimol, 3 biznes qarori. MAP, WAREHOUSE, WAREHOUSE-ROLE aloqalari va ikki himoya holati testlarni o‘qishda yangilandi. |
| 7–9 | [Replay](idempotency-matrix.csv) bo‘yicha 62 idempotent, 80 shartli, 73 takrorni rad etadi, 17 idempotent emas. 73 V2 yo‘li × 9 tarmoq sharti, [18 mobil tartib](mobile-concurrency/scenarios.csv). |
| 10–11 | [4 136 xato nuqtasi](failure-matrix.csv), 29 batafsil ssenariy va [102 invariant](invariant-matrix.csv) saqlandi. Mavjud testlar ustunlari hali yakunlanmagan. |
| 12 | **Qisman.** [5 693 deklaratsiya](test-coverage/declarations.csv) ERP 2 446, V2 3 247. [Qo‘lda tanlangan bog‘lanishlar](models/test-links.psv) ERP 264 va V2 162. 426 noyob ref, amal, invariant, juftlik va yordamchi satr diapazonlari uchun ichki moslik tekshirildi. Bu testlar sonining yakuniy toifalari yoki test ishga tushirilgani degani emas. |
| 13–15 | **Qolgan.** Yetishmayotgan Given/When/Then kartalari va ajratilgan PG tajribalari, takror topilmalarni birlashtirish, ishonch va severity, eng muhim 10 ta, 19 savolga yakuniy javob va ustuvor vazifalar. |

### Davom ettirish

1. Aynan 12-bosqichdan davom eting. Yuqoridagi SHA va saqlangan CSVlar boshlang‘ich nuqta. `scripts/test_index.py` dagi `load_cases()` qaytargan `ref` ni `models/test-links.psv` dagi bo‘shliq bilan ajratilgan `refs` bilan bog‘lang. Guruhli qatorlar kontekstini saqlang. `extra` shu test faylidagi qo‘shimcha satrlar. Qayta ko‘rib chiqish uchun oxirgi nomzodlar E491, E499, E557, E884, E1220, E1877, E2438 va E2439, ular 426 ga kiritilmagan.
2. `cats` kodlari Q rollback, C parallel ish, D takror, I idempotency, K constraint, L deadlockning oldini olish, S serialization retry, M ko‘p operator, A yo‘qolgan javob, T timeout, B qayta bosish, O kech javob, F qisman xato, Y recovery, R regression. SEQ, JOIN, GATE, BARRIER, LOCK_OBS, LOCK_TIME va TIME_WINDOWni farqlang. Timeout kuzatuvi 40P01 yoki 40001 retry isboti bo‘lmaydi. PG, ignore, shartli fixture, xotira, fake va SQLite alohida sanalsin.
3. `test-coverage/evidence.csv` uchun `test_id,operations,invariants`, `test-coverage/pair-evidence.csv` uchun `pair_id,invariants,test_id` bog‘lanishlarini yarating. Keyin `scripts/matrix.py` va `scripts/invariants.py` orqali test havolalarini yangilang. Hozirgi UNKNOWN test yo‘qligini isbotlamaydi. `operation-inventory.csv` va `test-coverage.csv` hali birlashtirilmagan. Asosiy manbalar `operations/paths.csv`, `operations/read-write.csv`, `transaction-boundaries.csv` va test bog‘lanishlari.
4. 13–15 da saqlangan `gap_id` larni mavjud testlarga solishtiring. Har bir variantni avtomatik yetishmayotgan test deb hisoblamang. `missing-tests/`, `findings/`, `findings.csv`, bosh `README.md`, `INDEX.md`, `METHODOLOGY.md`, `PRIORITY.md` va to‘liq yakuniy tekshiruv qolgan. Hozircha [ochiq savollar](open-questions/README.md) va [tartiblar](timelines/README.md) dan foydalaning.
5. Oraliq `scripts/.work/` Gitga kiritilmaydi. Kerak bo‘lsa ERP ildizidan `python3 -B docs/transaction-concurrency-audit/scripts/source.py` va undan keyin `python3 -B docs/transaction-concurrency-audit/scripts/trace.py` bilan qayta hosil qilinadi. Joriy CSVlarni o‘qish uchun bu shart emas.

Statik misollar `RACE-EPC-001` bo‘yicha turlicha vaznda stock va hodisa ajralishi, `RACE-DOWNTIME-001` bo‘yicha bir soniyadagi ikki apparat yozuvi to‘qnashishi, `FAULT-PLAN-001` bo‘yicha Start saqlangach reja eski qolishi, `MOB-CAP-READ-001` bo‘yicha kech snapshot. Oflayn modellar faqat berilgan shartlarni tekshirgan. PostgreSQL, real API, ilova yoki mavjud biznes testlari ishga tushirilmadi. Runtime tasdiqlangan nuqsonlar hisoblanmadi.

## Ish jurnali

- 09:36. Samsung va ikkala repo yo‘riqnomasi, Git holati tekshirildi. `freshness.py refresh` V2 2131/2131, ERP 1499/1499, ikkisi `OK` va `pending=0`. ERP dagi 9 yangi yo‘l mustaqil hujjatlardagi skriptlar edi. Asosiy Rust va Dart fayllari to‘liq. Kod va migratsiya dalili grafiga nisbatan ustun.
- 09:37. 1-bosqich boshlandi. Router, real HTTP method, mijoz kirish nuqtasi va yozuvchi funksiyalar bo‘yicha chegaralar ajratilmoqda.

## Nazorat tartibi

1. Amal inventari
2. DB o‘qish va yozish inventari
3. Tranzaksiya chegaralari
4. PostgreSQL himoyalari
5. Resurs ziddiyatlari
6. Parallel ketma-ketliklar
7. Takroriy so‘rov
8. Tarmoq uzilishi va javob yo‘qolishi
9. Flutter parallel ishlashi
10. Bosqichli xato holatlari
11. Invariantlar
12. Mavjud testlar
13. Yetishmayotgan testlar
14. Topilmalarni tekshirish
15. Yakuniy hisob va ustuvorliklar

- 09:56. 1-bosqich. `operations/` va `models/` da 470 bog‘lash, 179 yozuvchi marshrut yozuvi, 231 amal, 192 saqlash yo‘li oilasi. Bevosita mijoz chaqiruvi 218, faqat API 6, V2 UNKNOWN 7. ERP va V2 alohida ish kataloglaridan o‘qildi. Keyingi qadam SQL yordamchilari, ichki va tashqi commitlar.
- 10:00. 2-bosqichda R117 GET ham yozishi aniqlandi. `get → reconcile_tx → save_tx`, list uchun har satrga bitta TX. 232 mobil amal, 179 route, 219 CALL_SITE, 6 API_ONLY, 7 NO_V2_PATH. `apply_scanned_roll_plan` Startdan keyingi alohida TX. `queue_expected_map_fingerprint` shartli. `order_status_detail` commitdan keyin xato bera oladi.
- 10:10. 2-bosqich. `operations/{read-write,sql,helpers,operation-sql}.csv`, 1204 SQL manzili. Ko‘rish obyekti va CTE alohida tekshirildi. `stock_print` aslida mini_engine_events ga yozadi. 3-bosqich. 232 intent, 196 saqlash entry, `transaction-boundaries.csv` va `transactions/units.csv`. JSON va seanslar ham ajratildi. Hozircha 214 markaziy yozuvi atomar, 14 ko‘p qadamli, 3 fayl, 1 kafolatsiz. Faqat yozuv chegarasi. Keyin DDL, locking va real juftliklar.
- 10:32. 4-bosqich. 242 migratsiya, 1 578 DDL yozuvi, 168 SQL obyekti, 40 izolyatsiya va retry manzili, 232 amal bo‘yicha himoya dalillari. Splitda 0100 va 0242, bichimda 0241 yangilangan shartlar. Boshqa ishlar qo‘shilayotganligi sabab audit Gitdagi ikki boshlang‘ich SHAga mahkamlandi. Parallel ishchi fayllar hisobga kirmaydi. Keyingi bosqich bir xil kalitlarga mos konfliktlar.
- 10:43. 5-bosqich. 102 resurs, 815 bog‘lanish, 2 317 xil amal jufti va 232 o‘z jufti, 143 RR nazorati. SQL 1 209 manzil va 5 757 aloqa. `SEQUENCE` PUT muqobilni ham chaqiradi, 187 ONE_TX va 5 ALTERNATIVE_TX, jami 214 o‘zgarmadi. `REZKA-ASSIGN` uchun olib tashlanayotgan ro‘yxat bilan active filtri aniqlandi. RPS va lamination tashqi o‘qishlari qo‘shildi. Keyingi bosqichda real ikki so‘rov, ayniqsa bir EPCga ikki confirm, qayta ochish va keyingi ishlov.
- 10:46. Bir xil EPC va ikki xil vazn uchun 20 tartibning 8 tasida modelda ikkala submit o‘tib, stock va birinchi hodisa farqlanadi. Bir xil vaznda bu farq yo‘q. PostgreSQL sinovi o‘tkazilmadi. `temporary_pause::validate_write_tx` ordinary Start va Resume uchun ham queue, policy va statesni tekshiradi. Dastlabki multi-slot ehtimoli shu eski snapshot holatida rad etildi. Model 818 aloqa, 2 320 xil juft va 232 o‘z juftiga tuzatildi.
- 11:07. 6-bosqich. `race-conditions/scenarios.csv` va `timelines/` da 68 tartib, 48 PROTECTED, 7 STATICALLY_PROVEN, 10 POTENTIAL_RISK, 3 BUSINESS_DECISION_REQUIRED. 36 topshiriq misoli, shu jumladan kalitlari kesishmaydigan merge/split, va 32 qo‘shimcha. Dalil satrlari tekshirildi. `LINK-REVERSE` kutishdan so‘ng yangi SELECT yo‘qligi, `EPC-LOCK` teskari lock, `ASSIGN-PUT` umumiy PUT saqlashi, `OUTPUT-RETRY` siklsiz payload alohida. Haqiqiy PGga ulanish yo‘q. Navbatda 232 amal uchun replay, yo‘qolgan javob va V2.
- 11:25. 7-bosqich. 1 852 kalit va holatga oid kod mosligi, 160 amal uchun replay shartlari yozildi. 71 tartib ichida AUTO, ORDER-DRAFT va qo‘shimcha tekshiruvlar. CREATE aloqasi faqat draftga tegishli. 817 aloqa qoldi. Qaytgan bo‘yoqdagi nol qator va oddiy laminatsiya qoldig‘i takrori ham tekshirilyapti.
- 11:44. 7-bosqich yakuni. 232 amal bo‘yicha aynan bir xil so‘rov, boshqa kalit, boshqa payload, parallel, commit va rollback tahlili. 62 IDEMPOTENT, 73 DUPLICATE_REJECTED, 80 CONDITIONALLY_IDEMPOTENT, 17 NON_IDEMPOTENT. 77 tartib, 50 himoyalangan, 13 statik, 11 xavf va 3 qaror. Qolip qisman ko‘chishi, berilgach eski qabul, teskari batch va return qo‘shildi. V2 tarmoq va lost response navbatda.
- 12:04. 8-bosqich. 73 ta amaldagi V2 yo‘li bo‘yicha POST/PUT/DELETE va boshqa o‘zgarishlarda 9 ta shart, jami 657 parametrli variant. 232 server replay va recovery kartasi. Boshqa UIlar uchun isbotlanmagan maydonlar UNKNOWN. Finish, receipt, device va printer farqi alohida. 9-bosqichda Flutter ordering va transportni tekshirish.
- 12:11. 9-bosqich. 240 UI va 193 API manzili. 18 ta ko‘rib chiqilgan V2 tartibi, ulardan 3 ta statik, 5 xavf, 8 himoya, 2 ochiq qaror. Oflayn 6 response-order hisobida Capacity 2→1 eskirdi. Queue canonical va RPS GET shu modelda himoyalangan. 401, native fallback, dispose, optimistic queue va local pending ajratildi. V2 manba o‘zgarmadi, parallel agentlarning testlari pinned SHAga kirmaydi. Keyingi bosqich har bir tranzaksiyani uzish va post-commit xatosi.
- 12:24. 10-bosqich. 232 diagramma, 4 136 xato kiritish nuqtasi, 29 batafsil shart. Bir necha rootli helperlar bo‘yicha alohida yurib 1 695 amal va SQLni 1 749 unit holatiga ajratdik. 78-parallel tartib PLACE-ACK da ikkita qonuniy commit orasidan versiya va joy aralashadi. 14 statik, 11 xavf, 3 ochiq va 50 himoyalangan tartib. Hali hech qanday PG runtime tekshiruvi yo‘q. Endi invariantlarni tekshirish, testlar va topilmalar.
- 12:32. 11-bosqich. 102 invariant, qo‘llanish doirasi bilan 50 himoya, 19 statik cheklov, 7 ehtimol, 7 qoida qarori va 19 noma’lum. 10 guruh ochiq savol. Material va membershipdan tashqari role JSON va tasdiq yaxlitligi ham kirdi. Test maydonlari 12-bosqichda haqiqiy deklaratsiyalardan qayta bog‘lanadi.
