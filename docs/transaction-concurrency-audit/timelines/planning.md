# Xarita, navbat va qaror

[O‘qish tartibi](README.md) · [SQL va guardlar](../race-conditions/scenarios.csv)

## RACE-MAP-001 · Versiyasiz karta avvalgi tahrirni bosadi

**STATICALLY_PROVEN** · LOST_UPDATE · P1 · HIGH · PG · GAP-MAP-001

A `OP-MAP-REV-001` · B `OP-MAP-001`. Karta muharriri yoki Rezka masteri.

**Boshlanish.** Mavjud o‘zgartirish mumkin bo‘lgan Production Map, outstanding WIP yo‘q, locked stage yo‘q. Ikkita turli yaroqli tahrir F0dan
**Sinxronlash.** A tahriri saqlanishidan oldin B eski tanani olgan

1. A order lock, SELECT FOR UPDATE, fingerprint F0 teng
2. A graf va bog‘lanishlarni F1 qilib commit qiladi
3. B queryda expected_revision yo‘q
4. B order lock, F1ni oladi, fingerprintni solishtirmaydi va eski inputdan F2 saqlaydi

- A — OK. B — OK.
- **Kutiladi.** Tahrirlar ziddiyatini ko‘rsatish
- **Kod yo‘lida.** F2 A ning yangi maydonini yo‘qotishi mumkin. Eski request ishlashi server yo‘li bilan isbotlanadi, amaldagi UI chastotasi noma’lum
- **Nazorat.** B bilan revision, yo‘q map, mavjud WIP, bir xil body

`E:src/http/handlers/admin/production_maps_parts/part_01.rs:289-324` · `E:src/db/postgres_production_map/catalog/maps.rs:13-58,115-153`

INV-MAP-001 · PAIR-CF69789F1

## RACE-MAP-CAS-001 · Ikki tahrir bir xil fingerprint bilan

**PROTECTED** · STALE_WRITE · P1 · HIGH · PG2 · GAP-MAP-CAS-001

A `OP-MAP-REV-001` · B `OP-MAP-REV-001`. Karta muharriri yoki Rezka masteri.

**Boshlanish.** Ikki foydalanuvchida F0, A haqiqatan fingerprint o‘zgaradigan tahrir qiladi
**Sinxronlash.** Bni order lock oldida ushlash

1. A xarita va edge yozib commit qiladi
2. B orderdan keyin xaritani FOR UPDATE oladi
3. F1 va F0 boshqa, hech narsa yozmaydi

- A — OK. B — MapEditConflict.
- **Kutiladi.** Faqat F1 saqlanadi
- **Kod yo‘lida.** Faqat fingerprintga kiruvchi maydonlar. Bir xil qiymatli tahrir boshqacha
- **Nazorat.** O‘chirilgan row, A rollback, bir xil map

`E:src/db/postgres_production_map/catalog/maps.rs:13-58,115-146`

INV-MAP-001 · PAIR-98C0A5490

## RACE-SEQUENCE-001 · To‘liq navbat PUT oldingi ko‘chirishni bosadi

**POTENTIAL_RISK** · STALE_WRITE · P1 · HIGH · PG · GAP-SEQUENCE-001

A `OP-SEQ-MOVE-001` · B `OP-SEQUENCE-001`. Rejalashtiruvchi.

**Boshlanish.** Uch bo‘sh pending order, tartibni o‘zgartirish mumkin. Hech birida hold yoki freeze yo‘q. B moved_order_id bermagan
**Sinxronlash.** B da eski to‘liq ro‘yxat. A positionni saqlaydi

1. A version va qo‘shnilarni tekshirib sequence va queue_eventni birga commit qiladi
2. B ro‘yxatdagi IDlar hamon maqbulligini tekshiradi
3. B apparatni qulflaydi va oddiy UPSERT bilan yangi revision chiqaradi
4. B yangi invalidationga eski reja tushishi mumkin

- A — OK. B — Yaroqli tartib bo‘lsa OK.
- **Kutiladi.** Dispecher birinchi ko‘chirishni bilsin
- **Kod yo‘lida.** Revision oshgan holda A ning joylashuvi yo‘qolishi ehtimoli bor. Move buyruqlarining himoyasi bu kirishga umumiy emas
- **Nazorat.** Held, frozen, moved_order_id bor, ikki move

`E:src/http/handlers/admin/production_maps_parts/part_02.rs:317-346` · `E:src/core/production_map/queue/service_parts/apparatus_sequences.rs:92-161,166-235` · `E:src/db/postgres_production_map/catalog/catalog.rs:416-463` · `E:src/db/postgres_production_map/sequence_move.rs:72-105,137-197`

INV-SEQUENCE-001 · PAIR-685CEB4BD

## RACE-SEQUENCE-READ-001 · Ikki snapshot orasida route a’zoligi o‘zgaradi

**PROTECTED** · NON_REPEATABLE_READ · P2 · HIGH · PG2 · GAP-SEQUENCE-READ-001

A `OP-MAP-REV-001` · B `OP-SEQ-MOVE-001`. Karta muharriri yoki Rezka masteri | Rejalashtiruvchi.

**Boshlanish.** O3 oldin Mga kirmaydi, B O1ni O2 yoniga ko‘chiradi. A amalda O3 ni Mga qo‘shadigan yaroqli tahrir
**Sinxronlash.** B load_maps_tx dan so‘ng, lock olishdan oldin A commit

1. B RC birinchi xaritalardan lock ro‘yxatini belgilaydi
2. A O3 ni o‘zgartirib commit qiladi
3. B order va Mlarni qulflab load_maps_tx ni takrorlaydi
4. Yangi selected ichida qulflanmagan O3 topilsa rad

- A — OK. B — QueueReorderConflict yoki qayta rejalash.
- **Kutiladi.** Eski nomzodlar bilan jim yozmaslik
- **Kod yo‘lida.** Bu yerda snapshot o‘zgarishi ataylab ko‘riladi. Tekshiruv aynan yangi a’zoni to‘sadi
- **Nazorat.** O3 a’zo bo‘lmagan, hold, boshqa apparat

`E:src/db/postgres_production_map/sequence_move.rs:35-109,124-146` · `E:src/db/postgres_production_map/catalog/maps.rs:13-58`

INV-MAP-001 · PAIR-EB3F5D4A7

## RACE-DECISION-001 · Bir muammoli yakunga ikki qaror

**PROTECTED** · STALE_WRITE · P1 · HIGH · PG2 · GAP-DECISION-001

A `OP-APPROVE-001` · B `OP-REJECT-001`. Aparatchi, tasdiqlovchi.

**Boshlanish.** Pending request Q, approval bilan haqiqiy state_resolution tayyor. Ikkala ruxsat ham mos
**Sinxronlash.** A ichki yozuvlardan keyin, request UPDATE oldida Bni yurgizish. B rad javobi state_resolutionsiz bo‘lsa

1. A order va apparatusni oladi, material va sessionni TX ichida o‘zgartiradi
2. B Q pendingdan rejected qilib commit qiladi
3. A UPDATE pending yoki bir xil decision_event_id shartiga mos kelmaydi
4. A affected=0, barcha ichki DML rollback

- A — Rad yoki qayta o‘qilgan qaror. B — OK.
- **Kutiladi.** Bir qaror, B yutsa Aning stock va queue natijasi yo‘q
- **Kod yo‘lida.** Umumiy lock oldin kutishga majbur qilsa birinchi qaror tugagach ikkinchisi rad. Pending predikati oxirgi himoya
- **Nazorat.** A birinchi, ikki tasdiq, ayni decision_event_id

`E:src/db/postgres_production_map/completion/requests.rs:213-246,290-332` · `E:migrations/postgres/0072_canonical_identity_indexes.sql:16`

INV-ISSUE-001 · PAIR-BD45AA019

## RACE-FREEZE-001 · Global muzlatish oralig‘ida yangi Start

**PROTECTED** · PARTIAL_COMPLETION · P1 · HIGH · PG2 · GAP-FREEZE-001

A `OP-ORDER-FREEZE-001` · B `OP-START-001`. Master va Brigader | Aparatchi, Rezka masteri, Brigader doirasida.

**Boshlanish.** Bir nechta targetli wildcard stop. B oldin tayyorlangan, yangi slot va qonuniy navbatli pending ish
**Sinxronlash.** A global talab commit qilgan, hamma queue hali muzlamagan

1. A control freeze_requested commit qiladi
2. B order lockdan so‘ng shu state FOR UPDATE oladi
3. B Freeze emas, rad etiladi
4. A qolgan targetlarni alohida yakunlaydi yoki shu orada xatoga uchraydi

- A — Tugasa OK, alohida qadamda xato mumkin. B — OrderFreezeRequested yoki OrderFrozen.
- **Kutiladi.** Oraliqda ham yangi Start yo‘q
- **Kod yo‘lida.** Qisman tugagan muzlatishdan tiklanish alohida xato holati. Lokal stage control faqat mos stagega ta’sir qiladi
- **Nazorat.** A oldidan B, unfreeze, stage boshqa, safe freeze

`E:src/core/production_map/order_control/service.rs:215-258` · `E:src/db/postgres_production_map_parts/apply_queue_progress_tx.rs:64-111` · `E:src/db/postgres_production_map/order_control/helpers.rs:75-100`

INV-GLOBAL-001, INV-QUEUE-001 · PAIR-E16E1B78A

## RACE-DOWNTIME-001 · Ikki apparatdagi to‘xtashga bitta soniya IDsi

**STATICALLY_PROVEN** · LOST_UPDATE · P1 · HIGH · PG · GAP-DOWNTIME-001

A `OP-DOWNTIME-001` · B `OP-DOWNTIME-001`. Rejalashtiruvchi.

**Boshlanish.** M1 va M2 haqiqiy apparat, interval va sabablar boshqa, ID bo‘sh, ikkala normallashtirish bir Unix soniyasida
**Sinxronlash.** Test clock t da ikkala input tayyorlanadi, A UPSERTdan keyin B ni boshlash

1. V2 ikkala tanaga id bo‘sh joylaydi. Server hozirgi sekunddan bir xil apparatus-downtime:t tayyorlaydi
2. A M1 guard bilan id=t yozadi
3. B M2 guard, xuddi shu PKda A yakunini kutadi
4. A commit
5. B ON CONFLICT(id) DO UPDATE orqali apparat ID, sabab va intervalni M2niki bilan almashtiradi, commit

- A — OK M1. B — OK M2.
- **Kutiladi.** Ikki mustaqil sabab va ikki apparat oralig‘i saqlanadi
- **Kod yo‘lida.** Faqat M2 qoladi. M1 keyingi sig‘im hisobida bu interval tufayli yopilmaydi. Bir xil payload boshqa soniyada esa yangi row bo‘ladi
- **Nazorat.** Bir apparat ikki oralig‘i, boshqa sekundda replay, har ikkala commit tartibi, faol Start va rezerv

`V:lib/src/features/admin/presentation/admin_apparatus_capacity_panel__AdminApparatusCapacityPanelState_methods_01.dart:312-343` · `V:lib/src/core/api/admin/mobile_api_admin_capacity_schedule_helpers_part_01.dart:223-234` · `V:lib/src/core/api/admin/mobile_api_admin_capacity_schedule_declarations_part_02.dart:104-145` · `E:src/http/handlers/admin/production_maps_parts/part_01.rs:108-134` · `E:src/core/production_map/capacity/service.rs:100-111,360-379,433-438` · `E:src/db/postgres_production_map/capacity/helpers.rs:41-80` · `E:migrations/postgres/0034_apparatus_capacity_scheduling.sql:23-37`

INV-DOWNTIME-001 · PAIR-89F6B6AE5

## RACE-AUTO-001 · Avtomatik order tugmasidan ikki marta bir xil hisob

**STATICALLY_PROVEN** · DUPLICATE_CREATION · P1 · HIGH · PG · GAP-AUTO-001

A `OP-AUTO-ORDER-001` · B `OP-AUTO-ORDER-001`. Karta muharriri.

**Boshlanish.** Yaroqli Calculate, yetarli sequence, production_orders faol, avtomatik template yo‘li va yangi order raqamlari bo‘sh. Bitta niyat ikki HTTPga aylangan
**Sinxronlash.** A committed javobi yutiladi, Bga o‘sha tanani berish

1. A template identityni bo‘shatadi va N raqamini oladi
2. A map.id=zakaz-N, draft receipt yo‘q, order va karta commit qilinadi
3. B joriy maydonlardan N+1 oladi, boshqa map yaratadi
4. B uchun ham zakaz-draft- yo‘q, order saqlanadi va sheet ishini alohida so‘raydi

- A — Commit, javob yo‘q. B — Ikkinchi order OK bo‘lishi mumkin.
- **Kutiladi.** Agar bu qayta uzatish bo‘lsa bitta order
- **Kod yo‘lida.** Ikkita mustaqil to‘g‘ri order paydo bo‘lishiga kod yo‘l beradi. Ataylab yana bitta order ochish qonuniy. Ikki xil niyatni server ajratmaydi
- **Nazorat.** Ikkinchi ongli buyurtma boshqa keyda, ikki parallel POST, chegara raqami, sheet yuborish soni

`E:src/http/handlers/admin/production_maps_parts/part_01.rs:389-465` · `E:src/core/production_map/automatic.rs:349-350` · `E:src/http/handlers/admin/production_maps_template_intent.rs:110-146` · `E:src/db/postgres_mini_order.rs:352-425` · `E:src/db/postgres_production_map_parts/maps.rs:26-37` · `E:migrations/postgres/0042_production_order_number_sequence.sql:1-6`

INV-ORDER-001, INV-TEMPLATE-001 · PAIR-58A962A8A

## RACE-ORDER-DRAFT-001 · Ayni draft kalitli order ikki marta

**PROTECTED** · DUPLICATE_CREATION · P1 · HIGH · PG2 · GAP-ORDER-DRAFT-001

A `OP-ORDER-001` · B `OP-ORDER-001`. Karta muharriri.

**Boshlanish.** Owner teng, aynan kichik harfli zakaz-draft-K, bir xil normallashgan tana, yangi sheet
**Sinxronlash.** B ham oldindan receipt topmaydi, A yaratish advisoryni oladi

1. A va B avvalgi javobni qidiradi, raqamlar ajralishi mumkin
2. A owner+key guard ostida mapa, order va receiptni bitta commitda yozadi
3. B guard olgach receipt mavjud, duplicate yo‘liga tushadi
4. Handler fingerprint mos bo‘lsa oldingi JSONni qaytaradi

- A — OK. B — Mos bo‘lsa replay yoki ertaroq validatsiya rad.
- **Kutiladi.** Bitta order va receipt
- **Kod yo‘lida.** Raqamlar orasida teshik mumkin. Prefix order_creation_identity da aniq, assign_order_number_if_missing da lower bilan tekshiriladi
- **Nazorat.** saved_at boshqa, boshqa fingerprint, ZAKAZ-DRAFT-K, boshqa owner, rollback

`E:src/http/handlers/admin/production_maps_template_intent.rs:110-146` · `E:src/http/handlers/admin/production_maps_save_helpers.rs:30-44` · `E:src/http/handlers/admin/production_maps_parts/save_production_map_with_order.rs:62-65,223-238` · `E:src/db/postgres_mini_order.rs:352-425` · `E:migrations/postgres/0145_order_creation_receipts.sql:2`

INV-CREATE-001, INV-ORDER-001 · PAIR-5236BFF51

## RACE-MAP-START-001 · Karta tahriridan keyin eski WIP preview bilan Start

**PROTECTED** · STALE_READ · P1 · HIGH · PG2 · GAP-MAP-START-001

A `OP-MAP-001` · B `OP-START-001`. Karta muharriri yoki Rezka masteri | Aparatchi, Rezka masteri, Brigader doirasida.

**Boshlanish.** Bitta order va available WIP, Bning Start eventi eski map fingerprint bilan tayyor. Aning tahriri ruxsatli va fingerprintni o‘zgartiradi
**Sinxronlash.** A order lockni olib mapni yangilasin. Bning order lockda kutishini tasdiqlab A ni commit qildir

1. A write_map_tx order guardini oladi
2. B queue TX shu orderni so‘raydi va kutadi
3. A karta bilan commit qiladi
4. B RCda keyingi SELECT bilan yangi map_json oladi, fingerprint teng emas, qaytadi

- A — OK. B — WipRouteChanged.
- **Kutiladi.** Eski karta bilan sessiya yaratilmaydi
- **Kod yo‘lida.** Yangi karta saqlangan, WIP o‘zgarmagan, B uchun queue event va session yo‘q
- **Nazorat.** Birinchi rollback, yangi preview, ayni guard Resume va Complete

`E:src/db/postgres_production_map/catalog/maps.rs:13-55` · `E:src/core/production_map/queue/execution.rs:283-299` · `E:src/db/postgres_production_map_parts/apply_queue_progress_tx.rs:3-48,79-92` · `E:src/db/postgres_production_map/wip_route_tests.rs:1041-1091`

INV-MAP-001 · PAIR-E1FE9EBD5
