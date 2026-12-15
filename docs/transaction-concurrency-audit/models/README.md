# Lokal model va dalil chegarasi

`python3 -B scripts/local_models.py` faqat kod bo‘laklari va ajratilgan xotira bilan ishlaydi. [Jadval](epc-interleavings.csv) model natijasi. PostgreSQL, printer yoki Dart ishga tushirilmagan.

## RACE-EPC-001 va RACE-EPC-SAME-001

Ikkita R380 bir faol batchga, bitta rolga va bir xil yangi EPCga tegishli. Batch uzunligi, warehouse, item, revision va qurilma parametrlari mos. Oddiy xomashyo, tare 0, order_assignment bo‘sh. Ikkala so‘rov ham dastlab mavjud draft va stock yo‘qligini o‘qib bo‘lgan. Modelning har bir tomoni 3 tarzda saqlaydi.

- D — draftni commit qilish. Xuddi shu barcode bo‘lsa ham yana draftga o‘tkazadi.
- S — draft bo‘lsa submit uni o‘qiydi, stock va hodisani bitta commitda saqlaydi. Ikkinchi hodisa kaliti o‘sha bo‘lsa DO NOTHING. Draft yo‘q bo‘lsa submit xatosi.
- P — so‘rov taqdim qilgan netto bilan birinchi EPCni batchga qo‘shish. Ikkinchisida mavjudligini tekshirish. `record_print` local mutex ortida. D, S, P ichidagi raqobat emas, commitlar orasidagi mumkin bo‘lgan ketma-ketliklar olingan.

Birinchi modelda A 10, B 12 kg. 20 ta uch-bosqichli aralashuvdan 8 tasida ikkala submit ham muvaffaqiyatli. Shu 8 tasida saqlangan stock va birinchi kirim miqdori farq qiladi. Masalan, **AD AS AP BD BS BP** tartibida receipt va stock 12, material hodisasi va batch 10. Qolgan 12 tasida kamida bitta xato tarmog‘i bor. Bu tarmoqlarda `fail_batch` oqibati va kechikkan yozuvlar modelda hisoblanmagan. Ular uchun alohida sinov kerak. Ikkala netto 10 bo‘lsa 8 ta ikki tomonlama muvaffaqiyatda summa farqi yo‘q. Bu foiz yoki kuzatilgan chastota emas. Boshqa tartiblar, masalan B birinchi tekshiruvini A to‘liq tugagandan keyin bajarsa, mavjud qiymatni solishtirib farqli payloadni rad etadi.

## Kodga bog‘lash

1. `E:src/http/handlers/rps_batch.rs:233-299` → `E:src/core/rps_batch/service.rs:179-248`. Print uchun lifecycle read guard ikki tasdiqqa yo‘l beradi. Tare yoki Stop write guard shu jarayon ichida kutadi. `E:src/core/rps_batch/models.rs:227-294` brutto so‘rovdan, tara batchdan. `E:crates/mini_rs_gscale_domain/src/jobs.rs:147-175` netto hisobi. `E:src/http/handlers/admin/production_maps/raw_materials.rs:29` bo‘sh order uchun Ok(None).
2. `E:crates/mini_rs_gscale_domain/src/service/print.rs:61-88,424-435` EPC formati va javob. `service/recording.rs:35-91,94-116` avvalgi row bo‘lsa solishtiradi. `E:src/db/postgres_gscale_receipt_store.rs:151-203` ikki mustaqil SELECT. Yangi so‘rov uchun keyingi saqlashgacha bitta umumiy EPC lock aniqlanmadi.
3. `E:src/db/postgres_gscale_receipt_store.rs:28-103` deleted check, `ON CONFLICT (barcode) DO UPDATE` va status=draft. :104–149 submit `WHERE name=$1 AND status='draft'`. `E:src/db/postgres_gscale_receipt.rs:65-142,231-248,545-551` mavjud stock ham updated, faqat deleted taqiqlanadi. Hodisa kaliti `receipt_posted:GSR-<EPC>`. `E:src/db/postgres_raw_material_events.rs:192-199,235-276` DO NOTHING, fetch_optional, caller None ni xato qilmaydi. `E:migrations/postgres/0001_mini_erp_foundation.sql:637-655,658-686,711-748`. 0097 split, 0142 remainder va 0204 legacy paddon triggerlariga mos kelmaydigan oddiy yangi rulon tanlandi.
4. `E:src/core/rps_batch/service.rs:179-218` EPC topilsa faqat true, ikkinchi miqdor solishtirilmaydi. `E:src/http/handlers/rps_batch.rs:261-306` submit xatosi `fail_batch`, `E:src/core/rps_batch/service.rs:148-177` aktivlikni tugatadi. Xato tarmog‘ining o‘zi alohida sinov.

Qo‘shimcha xotira tekshiruvlari rol yozuvi, eski batchni to‘liq almashtirish, faqat from_state tekshiruvi va soddalashtirilgan slot predicate bo‘yicha zarur shartlarni solishtiradi. Faqat sig‘im qatlamida 2 slot ikki xil orderga yetadi. Qo‘shimcha queue_expected_states modelida birinchi yozuvchi state qo‘shgach ikkinchi eski snapshot rad bo‘ladi. Ular Rustdagi barcha guardlarni simulyatsiya qilmaydi. Manba bo‘laklariga 15 ta tekshiruv bor. Real DB sinovisiz `VERIFIED_DEFECT` berilmadi.


## RACE-DOWNTIME-001

[12 ta nazorat](downtime.csv) birinchi holatda ikkita mustaqil oraliqni, ikkinchisida bitta oraliqning qayta yuborilishini solishtiradi. Har ikkisida A→B va B→A. `t` bir sekundda chiqarilgan ID, `t+1` keyingi sekund, `key1/key2` ikki mustaqil identifikator. Kalit bir xil bo‘lsa ikkita niyat bir qatorga siqiladi. Turli kalit bo‘lsa bitta niyat ikki marta turadi. Fixtureda UPDATEning faqat apparatus maydoni modellashtirildi. Ayni vaqtni kuzatish yoki haqiqiy transaction testi o‘tkazilmadi.

`V:lib/src/features/admin/presentation/admin_apparatus_capacity_panel__AdminApparatusCapacityPanelState_methods_01.dart:323-335` bo‘sh id beradi. `V:lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart:108-131` da millisekund faqat test rejimida. Haqiqiy yo‘l toJson jo‘natadi. `E:src/core/production_map/capacity/service.rs:360-378,433-438` da sekund, `E:src/db/postgres_production_map/capacity/helpers.rs:41-80` va `E:migrations/postgres/0034_apparatus_capacity_scheduling.sql:23-37` da id PK bo‘yicha to‘liq qayta yozish. To‘rtta qo‘shimcha manba tekshiruvi shu modelga tegishli.
