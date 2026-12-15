# 3. Tranzaksiya chegaralari

[Amal bo‘yicha](../transaction-boundaries.csv) 232 ta yo‘l. [Takrorlanmas saqlash funksiyasi bo‘yicha](units.csv) 196 ta nuqta. 170 ta ochiq PostgreSQL tranzaksiyasi ishlatadigan entry, 22 ta yagona DML funksiyasi, 3 ta JSON o‘zgarishi va sessiya saqlagichiga 1 ta chaqiruv. Bu runtime tranzaksiyalar soni emas. Masalan, R192 da bir xil funksiya 8 xil niyatga xizmat qiladi. R117 ro‘yxati 50 martagacha chaqirishi mumkin. Ikki xil share metodi `E:src/db/postgres_preparation/formula_shares.rs:28-33` dagi bir amalga olib keladi. Shu funksiya bir marta sanaldi.

| Natija | Amal | Chegarasi |
|---|---:|---|
| ONE_TX | 187 | Asosiy yozuvlar bitta commitga tegishli |
| STMT | 22 | Bitta mustaqil o‘zgartiruvchi SQL, oldindan o‘qishlar bo‘lishi mumkin |
| ALTERNATIVE_TX | 5 | Tanlangan tarmoq o‘z tranzaksiyasida, muqobilni ketma-ket commit deb sanamang |
| SPLIT_POSSIBLE | 14 | Bir qadam allaqachon saqlanib, boshqasi amalga oshmasligi mumkin |
| FILE_STATE | 3 | Xotira va fayl muvofiqligi SQLdan tashqarida |
| BEST_EFFORT | 1 | Chop tasdiqlansa ham yozuv bo‘lmasligi mumkin |

**214** amal uchun tanlangan markaziy DB yozuvi chegarasi yetarli. Bu tekshiruvning predmeti yozuvlar atomarligi. Validatsiya eskirishi, tizimlararo amal, barcha tarixiy invariantlar, o‘qish izolyatsiyasi, qayta yuborish va chop alohida o‘lchandi. **14** amalda ajraladigan bosqichlar mavjud. Fayl va kafolatlanmagan audit bilan birga ehtiyotkor hisob **18**. Xato darajasi bunda hisoblanmadi.

## Qaytish va xato yo‘li

`sqlx-core 0.8.6/src/transaction.rs:116-130,260-275` da commit yoki rollback muvaffaqiyatidan keyin tranzaksiya yopiladi. Ochiq qiymat Drop bo‘lsa manager `start_rollback` chaqiradi. `sqlx-postgres 0.8.6/src/transaction.rs:45-85` qaytarishni connectionga joylaydi. `E:Cargo.lock` dagi versiyalar va mahalliy Cargo manbasi tekshirildi. `?`, Err yoki erta Ok ochiq tranzaksiyani o‘zi commit qilmaydi. `tx.commit().await?` dan keyin handlerdagi xato saqlangan yozuvni qaytarmaydi. COMMIT javobi kelmasa ikkala natijani ajratish zarur. SQLx cleanup mexanizmi commit bo‘lmaganining tashqi isboti emas.

- `E:src/db/postgres_production_map/opening_wip_helpers.rs:217-280`. Kalit takrorlansa INSERT natijasi 0, aniq rollback, keyin pooldan mavjud fingerprint tekshiriladi. `E:src/db/postgres_inventory_movements_impl_parts/part_01.rs:189-202,300-302` va `part_03.rs:201-202` da qayta o‘qish commitdan so‘ng.
- `E:src/db/postgres_production_map/paddon/helpers.rs:350-447` add va `helpers_parts/remove_paddon_items.rs:52-55` remove saqlagach snapshotni alohida yuklaydi. `print_lock.rs:69-72,107-110,174-177` unlock, confirm va successor ham shunday. Snapshot keyingi mutatsiyani ko‘rishi yoki xato berishi mumkin.
- `E:src/db/postgres_production_map/order_query/helpers_parts/load_active_order_run_sessions_for_apparatus.rs:18` dagi `pool: E` generic Executor. `catalog/maps.rs:162`, `stage_execution.rs:326-385`, `reactivation_parts/preview.rs:412` atrofidagi callerlar `&mut **tx` uzatadi. Parametr nomi boshqa ulanish isboti emas.
- `E:src/db/postgres_preparation_parts/list_responsibilities.rs:286-308` dagi `self.begin` request formatini va egani qulflaydi. `E:src/db/postgres_preparation/formula_shares.rs:4-18` boshqa ochuvchi helper. Ikkalasidan qaytgan TX callerda commit bo‘ladi. `E:src/db/postgres_preparation_parts/consume.rs:291-294` da mas’uliyat o‘qilishi formulani o‘chirish TXidan oldin. `list_responsibilities.rs:15-50` da master va katalog alohida tekshirilib UPSERT qilinadi.
- `E:src/db/postgres_production_map/re_pause.rs:72-138`, `temporary_pause.rs:46-84` va `lamination_astatka.rs:42` ochgan tranzaksiyaning o‘zini `apply_queue_progress_tx` qabul qiladi. Ichkarida boshqa mustaqil queue commit yo‘q. SQL generator aniq executorni anglatmaydi. Tranzaksiya tanlash uchun manba va [asosiy yo‘llar](critical.md) ustun.

## Ajraladigan qadamlar

| OP qisqa nomi | Birinchi saqlanish | Keyingi to‘siq yoki oqibat |
|---|---|---|
| START | Queue, session va band qilish | Skan rejasini tanlash ayrim ishlarda boshqa TX |
| RAW-UNLINK | Bog‘lamni o‘chirish | Jurnal xatolari asosiy natijaga qaytmaydi |
| ALERT | DM va har bir odamga xabar | Boshqa qabul qiluvchi yoki Telegram navbati muvaffaqiyatsiz |
| MAP-ORDER | Mavjud kartani saqlash tarmog‘i | Shablon va avvalgi nusxani tiklash alohida |
| EARLY, ORDER-FREEZE, ORDER-THAW | Control yoki bitta apparat | Keyingi apparat va oxirgi boshqaruv holati |
| WORKER-OFF | Sessiyalarni bekor qilish | Guruh, JSON roli va xodim mustaqil |
| PREP-LOGIN | Ishchi kirishini o‘zgartirish | Avvalgi sessiya bekori xato berishi mumkin |
| SCALE-PRINT, BATCH-PRINT, BATCH-CONFIRM | Drayver yoki mobil bosma, draft | Submit, tozalash va RPS tarixi mustaqil |
| CALC-MATERIAL | Guruh yoki tovar kiritish | Hisob modeli keyin saqlanadi |
| LINK-CHECK | Bitta ariza holati | Keyingi arizadagi xato. Har ariza o‘zi atomar, butun ro‘yxat uchun invariant ko‘rsatilmagan |

Har bir shartli qadamga alternativani birga bajariladi deb qo‘shmang. Ularni [diagrammalar](../diagrams/README.md) va [failure matrix](../failure-matrix.csv) bo‘yicha ajrating.
