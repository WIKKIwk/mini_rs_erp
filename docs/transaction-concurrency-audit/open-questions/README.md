# Qarorlar va noma’lum holatlar

Quyida manbadan majburan chiqarib bo‘lmaydigan biznes kutilmalari berilgan. `UNKNOWN` ustuni javob olinmaguncha taxmin bilan to‘ldirilmaydi. IDlarda qisqa nom bilan to‘liq [invariant](../invariant-matrix.csv), [parallel holat](../race-conditions/scenarios.csv) yoki [mobil holat](../mobile-concurrency/scenarios.csv) topiladi.

| ID | Aniqlashtiriladigan qoida | Hozirgi dalil |
|---|---|---|
| Q01 | Bir mashinaga bir nechta xodim tayinlanishi, smena o‘zgargandagi paused, detached va frozen ishni kim olishi mumkin? | RACE-ASSIGN-MACHINE va ASSIGN-PAUSED. Active uchun torroq guard bor. |
| Q02 | Sig‘im profili amaldagi ishlardan pastga tushsa, yangi Startgacha eski sessiyalar davom etadimi? Yangi master qaysi ochiq ishlarni tugatadi? | INV-CAPACITY, TEAM, OCCUPANCY. Universal limit UNKNOWN. |
| Q03 | Bitta order uchun reja bo‘yicha sarf master, qatlam yoki butun orderga bir martami? | RACE-MULTI-OWNER, INV-PREP-REQUEST. UNIQUE owner doirasida. |
| Q04 | Oldin 4 kg sarflangan 10 kg lotdagi 11 kg tuzatish yangi boshlang‘ich grossmi yoki hozirgi fizik qoldiqmi? Ikkinchi tahrir avtomatik yutadimi? | RACE-PARTIAL-KG va STOCK-CAS. Avvalgi sarfni saqlash zarur. |
| Q05 | Auto order, reprint, qisman qolip ko‘chirish va Lam hisoboti bir xil qiymat bilan yana topshirilsa, yangi niyatni qanday ajratamiz? | AUTO, HISTORY, MOLD-DELTA, LAM. Oldingi ACK yo‘q va ongli takror alohida. |
| Q06 | Hujjat raqami boshqa orderlarda takrorlanishi yoki ajratilgan order raqamlarida uzilish joizmi? | INV-DOCUMENT, 0042 NO CYCLE va nextval. |
| Q07 | Ruxsat bekori o‘sha paytda boshlangan amalni ham to‘xtatadimi? Sessiya revoke tugamaguncha qanday holat ko‘rsatiladi? | INV-WAREHOUSE-ROLE, CREDENTIAL, ASSIGN-CANCEL. |
| Q08 | Unlink va qayta chopning qaysi izlari majburiy? Fizik chiqish va kirim tasdig‘ini kim yarashtiradi? | FAULT-UNLINK-HISTORY, REPRINT-TRACE, RPS-BOOK va MOB-RPS-PRINT. |
| Q09 | Sozlama yoki to‘plam nomi uchun ikki parallel eski forma saqlansa conflict talab qilinadimi? | INV-LAM-SETTING, FORMULA-SET va eski full PUT tarmoqlari. |
| Q10 | Arizani ko‘rishdagi qisman avtomatik yopish, yuborilmagan tahrirni birlashtirish va noaniq Finish xabarining UX talabi qanday? | FAULT-RECONCILE-LIST, MOB-SWITCH-BODY, MOB-FINISH-NOTICE. |

## Muhandislik orqali aniqlanadigan savollar

Topologiya va amaldagi transaction isolation, migration holati, bir xil ombor va role setiga ega fixture, fallback branchga V2dan yetib borish, lock kutish va abort tartibi, drayver natijasi, 401 vaqtida actor almashishi va platforma pending storage ishlashi tasdiqlanmagan. [Keyingi sinovlar](../missing-tests/README.md). Malaka yoki permission haqidagi boshqa hujjatlar bu audit o‘rniga dalil sifatida ishlatilmadi.
