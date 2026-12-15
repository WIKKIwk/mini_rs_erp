# Chiqindi, xodim, apparat va ruxsat

[Izoh va batafsil ketma-ketlik](README.md) · [SQL](../operations/operation-sql.csv) · [Bosqichlar](../failure-matrix.csv)

## BIN-REGISTER

**Chiqindi idishini ro‘yxatga olish** · `OP-BIN-REGISTER-001` · `TX-BIN-REGISTER-001` · ONE_TX

```text
POST /v1/mobile/waste/bins/register → register
  ↓ Idish kodi, apparatlar va sozlash vakolati
  ↓ Kodlar band qilinadi. Yangi idish yoki mavjud tara va tolerantlik saqlanadi
  ↓ 1
  1 [UNIT-ABD58AF97] BEGIN → register → COMMIT | Err → rollback
  ↓ Idishni qayta o‘qish
  ↳ IDni saqlab ro‘yxatdagi code bilan solishtir
```

`E:src/db/postgres_waste_bins.rs:268-330`

## BIN-CONFIG

**Idish turi, tara va apparat doirasi** · `OP-BIN-CONFIG-001` · `TX-BIN-CONFIG-001` · ONE_TX

```text
POST /v1/mobile/waste/bins/configure → configure
  ↓ Idish kodi, apparatlar va sozlash vakolati
  ↓ Kodlar band qilinadi. Yangi idish yoki mavjud tara va tolerantlik saqlanadi
  ↓ 1
  1 [UNIT-FAD31E702] BEGIN → configure → COMMIT | Err → rollback
  ↓ Idishni qayta o‘qish
  ↳ Code va ochiq siklni o‘qi
```

`E:src/db/postgres_waste_bins.rs:332-373`

## BIN-ASSIGN

**Idish siklini apparatga olish** · `OP-BIN-ASSIGN-001` · `TX-BIN-ASSIGN-001` · ONE_TX

```text
POST /v1/mobile/waste/bins/assign → assign
  ↓ Apparat doirasi va mavjud sikl
  ↓ Apparat hamda idish qulfi. Ochiq siklni ajratish, topshirish yoki yozuvlarni yarashtirish
  ↓ 1
  1 [UNIT-929DECDAA] BEGIN → assign → COMMIT | Err → rollback
  ↓ Sikl ID va muhrlangan jami bilan solishtirish
  ↳ Cycle IDni qayta yukla
```

`E:src/db/postgres_waste_bins.rs:418-444`

## BIN-SUBMIT

**Siklni tortishga topshirish** · `OP-BIN-SUBMIT-001` · `TX-BIN-SUBMIT-001` · ONE_TX

```text
POST /v1/mobile/waste/bins/submit → submit
  ↓ Apparat doirasi va mavjud sikl
  ↓ Apparat hamda idish qulfi. Ochiq siklni ajratish, topshirish yoki yozuvlarni yarashtirish
  ↓ 1
  1 [UNIT-463BD3BF0] BEGIN → submit → COMMIT | Err → rollback
  ↓ Sikl ID va muhrlangan jami bilan solishtirish
  ↳ Oldingi va keyingi cycle ni solishtir
```

`E:src/db/postgres_waste_bins.rs:446-517`

## BIN-RECONCILE

**Sikl yozuvlarini solishtirish** · `OP-BIN-RECONCILE-001` · `TX-BIN-RECONCILE-001` · ONE_TX

```text
POST /v1/mobile/waste/bins/reconcile → reconcile
  ↓ Apparat doirasi va mavjud sikl
  ↓ Apparat hamda idish qulfi. Ochiq siklni ajratish, topshirish yoki yozuvlarni yarashtirish
  ↓ 1
  1 [UNIT-A613F6BFA] BEGIN → reconcile → COMMIT | Err → rollback
  ↓ Sikl ID va muhrlangan jami bilan solishtirish
  ↳ Entrylar cycle_id bo‘yicha tekshirilsin
```

`E:src/db/postgres_waste_bins/entries.rs:181-251`

## BIN-RECEIVE

**Chiqindini tortib qabul qilish** · `OP-BIN-RECEIVE-001` · `TX-BIN-RECEIVE-001` · ONE_TX

```text
POST /v1/mobile/waste/bins/receive → receive
  ↓ Qabul vakolati, manzil yoki eski sikl
  ↓ Idish va sikl, qabul bo‘lsa tara, kutilgan miqdor va omborga kredit, reset bo‘lsa sikl belgisi
  ↓ 1
  1 [UNIT-78812EF84] BEGIN → receive_with_expected → COMMIT | Err → rollback
  ↓ Sikl va kreditni birga tekshirish
  ↳ Sikl net, tara va omborni qayta o‘qi
```

`E:src/db/postgres_waste_bins.rs:542-616`

`FAULT-BIN-END-001`

## BIN-DEST

**Eski qabulga manzil berish** · `OP-BIN-DEST-001` · `TX-BIN-DEST-001` · ONE_TX

```text
POST /v1/mobile/waste/bins/destination → record_destination
  ↓ Qabul vakolati, manzil yoki eski sikl
  ↓ Idish va sikl, qabul bo‘lsa tara, kutilgan miqdor va omborga kredit, reset bo‘lsa sikl belgisi
  ↓ 1
  1 [UNIT-32ECD615A] BEGIN → record_legacy_destination → COMMIT | Err → rollback
  ↓ Sikl va kreditni birga tekshirish
  ↳ Receipt destinationni tekshir
```

`E:src/db/postgres_waste_bins/warehouse.rs:84-113`

## BIN-RESET

**Siklni qaytarish** · `OP-BIN-RESET-001` · `TX-BIN-RESET-001` · ONE_TX

```text
POST /v1/mobile/waste/bins/reset → reset
  ↓ Qabul vakolati, manzil yoki eski sikl
  ↓ Idish va sikl, qabul bo‘lsa tara, kutilgan miqdor va omborga kredit, reset bo‘lsa sikl belgisi
  ↓ 1
  1 [UNIT-E8FB5F3CE] BEGIN → reset → COMMIT | Err → rollback
  ↓ Sikl va kreditni birga tekshirish
  ↳ Ayni cycle reset_at va receiptni o‘qi
```

`E:src/db/postgres_waste_bins.rs:618-649`

## ASSIGN

**Operatorga rol va apparat doirasini yozish** · `OP-ASSIGN-001` · `TX-ASSIGN-001` · FILE_STATE

```text
PUT /v1/mobile/admin/role-assignments → role_assignments
  ↓ Vakolat va joriy rol. R467 oldingi to‘plam va chiqarilayotgan apparatdagi active ishlarni solishtiradi
  ↓ Bir jarayon mutexi ostida xotiradagi map o‘zgaradi. Vaqtinchalik fayl yozilib rename qilinadi
  ↓ 1
  1 [UNIT-2EBC445DE] put_role_assignment → RAM → temp → rename
  ↓ Saqlash xatosi xotira o‘zgarishini qaytarmaydi. Invalidation faqat muvaffaqiyatdan so‘ng
  ↳ Role va assignmentni qayta tekshir, xatoda disk bilan solishtir
```

`E:src/store/role_store.rs:66-75`

`FAULT-ROLES-FILE-001`

## MACHINE-CREATE

**Apparat yaratish** · `OP-MACHINE-CREATE-001` · `TX-MACHINE-CREATE-001` · ONE_TX

```text
POST /v1/mobile/admin/apparatus → apparatus
  ↓ Kanonik apparat, buyruq va tahrir
  ↓ Identifikator, reviziya, joriy bosh yozuv CAS, runtime proyeksiya va outbox
  ↓ 1
  1 [UNIT-5A8295B04] BEGIN → commit → COMMIT | Err → rollback
  ↓ Outboxni yetkazish alohida. Joriy revisionni qayta o‘qish
  ↳ Yangi keydan oldin ro‘yxat va canonical revisionni solishtir
```

`E:src/db/postgres_canonical_apparatus/mutations.rs:30-127`

## COLLECTION

**Apparatlar to‘plami yaratish** · `OP-COLLECTION-001` · `TX-COLLECTION-001` · ONE_TX

```text
POST /v1/mobile/admin/apparatus-collections → apparatus_collections
  ↓ To‘plam, ID va a’zolar
  ↓ To‘plam hamda a’zolar yaratish, almashtirish yoki o‘chirish
  ↓ 1
  1 [UNIT-083E4BA2F] BEGIN → create → COMMIT | Err → rollback
  ↓ A’zolarni qayta so‘rash
  ↳ Nom va ID bo‘yicha ro‘yxatni tekshir
```

`E:src/db/postgres_apparatus_collection.rs:69-99`

## COLLECTION-EDIT

**To‘plam tarkibini almashtirish** · `OP-COLLECTION-EDIT-001` · `TX-COLLECTION-EDIT-001` · ONE_TX

```text
PUT /v1/mobile/admin/apparatus-collections/{id} → apparatus_collection
  ↓ To‘plam, ID va a’zolar
  ↓ To‘plam hamda a’zolar yaratish, almashtirish yoki o‘chirish
  ↓ 1
  1 [UNIT-11046F1F3] BEGIN → update → COMMIT | Err → rollback
  ↓ A’zolarni qayta so‘rash
  ↳ Revision va a’zolarni o‘qi
```

`E:src/db/postgres_apparatus_collection.rs:101-153`

## COLLECTION-DELETE

**To‘plamni o‘chirish** · `OP-COLLECTION-DELETE-001` · `TX-COLLECTION-DELETE-001` · ONE_TX

```text
DELETE /v1/mobile/admin/apparatus-collections/{id} → apparatus_collection
  ↓ To‘plam, ID va a’zolar
  ↓ To‘plam hamda a’zolar yaratish, almashtirish yoki o‘chirish
  ↓ 1
  1 [UNIT-2DD2730AC] BEGIN → delete → COMMIT | Err → rollback
  ↓ A’zolarni qayta so‘rash
  ↳ Revision va a’zolarni o‘qi
```

`E:src/db/postgres_apparatus_collection.rs:155-183`

## MACHINE-REPLACE

**Apparatni to‘liq yangilash** · `OP-MACHINE-REPLACE-001` · `TX-MACHINE-REPLACE-001` · ONE_TX

```text
PUT /v1/mobile/admin/apparatus/{id} → apparatus_detail
  ↓ Kanonik apparat, buyruq va tahrir
  ↓ Identifikator, reviziya, joriy bosh yozuv CAS, runtime proyeksiya va outbox
  ↓ 1
  1 [UNIT-5A8295B04] BEGIN → commit → COMMIT | Err → rollback
  ↓ Outboxni yetkazish alohida. Joriy revisionni qayta o‘qish
  ↳ Head revision va yangi policy/projectionni o‘qi
```

`E:src/db/postgres_canonical_apparatus/mutations.rs:30-127`

## MACHINE-PATCH

**Apparat konfiguratsiyasini tahrirlash** · `OP-MACHINE-PATCH-001` · `TX-MACHINE-PATCH-001` · ONE_TX

```text
PATCH /v1/mobile/admin/apparatus/{id} → apparatus_detail
  ↓ Kanonik apparat, buyruq va tahrir
  ↓ Identifikator, reviziya, joriy bosh yozuv CAS, runtime proyeksiya va outbox
  ↓ 1
  1 [UNIT-5A8295B04] BEGIN → commit → COMMIT | Err → rollback
  ↓ Outboxni yetkazish alohida. Joriy revisionni qayta o‘qish
  ↳ Head revision va yangi policy/projectionni o‘qi
```

`E:src/db/postgres_canonical_apparatus/mutations.rs:30-127`

## MACHINE-RETIRE

**Apparatni muomaladan olish** · `OP-MACHINE-RETIRE-001` · `TX-MACHINE-RETIRE-001` · ONE_TX

```text
DELETE /v1/mobile/admin/apparatus/{id} → apparatus_detail
  ↓ Kanonik apparat, buyruq va tahrir
  ↓ Identifikator, reviziya, joriy bosh yozuv CAS, runtime proyeksiya va outbox
  ↓ 1
  1 [UNIT-5A8295B04] BEGIN → commit → COMMIT | Err → rollback
  ↓ Outboxni yetkazish alohida. Joriy revisionni qayta o‘qish
  ↳ Head revision va yangi policy/projectionni o‘qi
```

`E:src/db/postgres_canonical_apparatus/mutations.rs:30-127`

## MACHINE-IMPORT

**AASX orqali apparatni almashtirish** · `OP-MACHINE-IMPORT-001` · `TX-MACHINE-IMPORT-001` · ONE_TX

```text
POST /v1/mobile/admin/apparatus/{id}/aasx → apparatus_aasx
  ↓ Kanonik apparat, buyruq va tahrir
  ↓ Identifikator, reviziya, joriy bosh yozuv CAS, runtime proyeksiya va outbox
  ↓ 1
  1 [UNIT-5A8295B04] BEGIN → commit → COMMIT | Err → rollback
  ↓ Outboxni yetkazish alohida. Joriy revisionni qayta o‘qish
  ↳ Head revision va yangi policy/projectionni o‘qi
```

`E:src/db/postgres_canonical_apparatus/mutations.rs:30-127`

## LOCATION

**Apparatlar bilan ish joyi yaratish** · `OP-LOCATION-001` · `TX-LOCATION-001` · ONE_TX

```text
POST /v1/mobile/admin/factory-locations → factory_locations
  ↓ Zavod joyi va apparatlar ro‘yxati
  ↓ Joy yozuvi yoki bog‘lamlar almashtiriladi. Nom tahriri bitta UPDATE
  ↓ 1
  1 [UNIT-485F0B446] BEGIN → create → COMMIT | Err → rollback
  ↓ Joy va bog‘lamlarni qayta so‘rash
  ↳ Nom va ID bo‘yicha ro‘yxatni tekshir
```

`E:src/db/postgres_factory_location.rs:28-63`

## LOCATION-EDIT

**Ish joyi parametrlarini yangilash** · `OP-LOCATION-EDIT-001` · `TX-LOCATION-EDIT-001` · STMT

```text
PUT /v1/mobile/admin/factory-locations/{id} → factory_location
  ↓ Zavod joyi va apparatlar ro‘yxati
  ↓ Joy yozuvi yoki bog‘lamlar almashtiriladi. Nom tahriri bitta UPDATE
  ↓ 1
  1 [UNIT-9BB1884C6] update → bitta SQL [implicit commit | abort]
  ↓ Joy va bog‘lamlarni qayta so‘rash
  ↳ Joy va guruh tarkibini boshqatdan o‘qi
```

`E:src/db/postgres_factory_location.rs:65-88`

## LOCATION-LINK

**Ish joyiga apparatlarni taqsimlash** · `OP-LOCATION-LINK-001` · `TX-LOCATION-LINK-001` · ONE_TX

```text
PUT /v1/mobile/admin/factory-locations/{id}/apparatus → factory_location_apparatus
  ↓ Zavod joyi va apparatlar ro‘yxati
  ↓ Joy yozuvi yoki bog‘lamlar almashtiriladi. Nom tahriri bitta UPDATE
  ↓ 1
  1 [UNIT-F810CF50A] BEGIN → replace_apparatus → COMMIT | Err → rollback
  ↓ Joy va bog‘lamlarni qayta so‘rash
  ↳ Joy va guruh tarkibini boshqatdan o‘qi
```

`E:src/db/postgres_factory_location.rs:90-133`

## ROLE

**Rol vakolatlarini o‘zgartirish** · `OP-ROLE-001` · `TX-ROLE-001` · FILE_STATE

```text
PUT /v1/mobile/admin/roles → roles
  ↓ Vakolat va joriy rol. R467 oldingi to‘plam va chiqarilayotgan apparatdagi active ishlarni solishtiradi
  ↓ Bir jarayon mutexi ostida xotiradagi map o‘zgaradi. Vaqtinchalik fayl yozilib rename qilinadi
  ↓ 1
  1 [UNIT-A7C9FB688] put_role_definition → RAM → temp → rename
  ↓ Saqlash xatosi xotira o‘zgarishini qaytarmaydi. Invalidation faqat muvaffaqiyatdan so‘ng
  ↳ Role va assignmentni qayta tekshir, xatoda disk bilan solishtir
```

`E:src/store/role_store.rs:53-58`

`FAULT-ROLES-FILE-001`

## WORKER

**Operatorni ro‘yxatga olish** · `OP-WORKER-001` · `TX-WORKER-001` · ONE_TX

```text
POST /v1/mobile/admin/workers → workers
  ↓ Ishchi va o‘zgargan maydonni ajratish
  ↓ Ism yoki daraja bitta UPDATE. Telefon va yaratishda alias ham shu TX da
  ↓ 1
  1 [UNIT-5249F451C] BEGIN → upsert_worker → COMMIT | Err → rollback
  ↓ Ishchi ma’lumotini yangidan olish
  ↳ Avval xodimlar, active phone va IDni solishtir
```

`E:src/db/postgres_worker.rs:80-121`

## WORKER-NAME

**Operator ismini almashtirish** · `OP-WORKER-NAME-001` · `TX-WORKER-NAME-001` · STMT

```text
PUT /v1/mobile/admin/workers → workers
  ↓ Ishchi va o‘zgargan maydonni ajratish
  ↓ Ism yoki daraja bitta UPDATE. Telefon va yaratishda alias ham shu TX da
  ↓ 1
  1 [UNIT-3D829919D] update_worker_name → bitta SQL [implicit commit | abort]
  ↓ Ishchi ma’lumotini yangidan olish
  ↳ Amaldagi worker va ochiq aliasni o‘qi
```

`E:src/db/postgres_worker.rs:123-147`

## WORKER-PHONE

**Operator telefonini almashtirish** · `OP-WORKER-PHONE-001` · `TX-WORKER-PHONE-001` · ONE_TX

```text
PUT /v1/mobile/admin/workers → workers
  ↓ Ishchi va o‘zgargan maydonni ajratish
  ↓ Ism yoki daraja bitta UPDATE. Telefon va yaratishda alias ham shu TX da
  ↓ 1
  1 [UNIT-BA2DE6CFB] BEGIN → update_worker_phone → COMMIT | Err → rollback
  ↓ Ishchi ma’lumotini yangidan olish
  ↳ Amaldagi worker va ochiq aliasni o‘qi
```

`E:src/db/postgres_worker.rs:175-208`

## WORKER-LEVEL

**Operator darajasini almashtirish** · `OP-WORKER-LEVEL-001` · `TX-WORKER-LEVEL-001` · STMT

```text
PUT /v1/mobile/admin/workers → workers
  ↓ Ishchi va o‘zgargan maydonni ajratish
  ↓ Ism yoki daraja bitta UPDATE. Telefon va yaratishda alias ham shu TX da
  ↓ 1
  1 [UNIT-88252DCB8] update_worker_level → bitta SQL [implicit commit | abort]
  ↓ Ishchi ma’lumotini yangidan olish
  ↳ Amaldagi worker va ochiq aliasni o‘qi
```

`E:src/db/postgres_worker.rs:149-173`

## WORKER-OFF

**Operator seansi, guruhi, roli va akkauntini olib tashlash** · `OP-WORKER-OFF-001` · `TX-WORKER-OFF-001` · SPLIT_POSSIBLE

```text
DELETE /v1/mobile/admin/workers → workers
  ↓ O‘chirishga yaroqlilik tekshiruvi va guard
  ↓ Sessiya bekori, guruh, rol fayli, so‘ng xodim va a’zolikni o‘chirish alohida
  ↓ 1 → 2 → 3 → 4, birinchi Errda chiqish
  1 [UNIT-7C6E0C94E] delete_for_principal → store → cache
  2 [UNIT-071A22D06] BEGIN → remove_worker → COMMIT | Err → rollback
  3 [UNIT-71DE9FF6F] delete_role_assignment → RAM → temp → rename
  4 [UNIT-E774C8400] BEGIN → deactivate_worker → COMMIT | Err → rollback
  ↓ Birinchi xato keyingi qadamlarni to‘xtatadi. Oldingilar qoladi
  ↳ To‘rtta holatni mustaqil tekshir
```

`E:src/core/session/manager.rs:160-168` · `E:src/db/postgres_worker_group.rs:59-68` · `E:src/store/role_store.rs:77-86` · `E:src/db/postgres_worker.rs:210-256`

`FAULT-OFFBOARD-001`

## TEAM-MASTER

**Tayyorlov brigadasi masterini almashtirish** · `OP-TEAM-MASTER-001` · `TX-TEAM-MASTER-001` · ONE_TX

```text
PUT /v1/mobile/admin/preparation-teams/{team_id} → admin_replace_team_master
  ↓ A’zolar va vazifa vakolati
  ↓ Master yoki ishchi doirasini qulflash. Guruh uchun alohida mutatsiya qulfi. Tarkib saqlanadi
  ↓ 1
  1 [UNIT-5B5060269] BEGIN → replace_team_master → COMMIT | Err → rollback
  ↓ Ishchi, guruh va smenani qayta o‘qish
  ↳ Master, worker va active membershipni o‘qi
```

`E:src/db/postgres_preparation/workers.rs:353-394`

## TEAM-WORKER

**Ishchini brigadaga o‘tkazish** · `OP-TEAM-WORKER-001` · `TX-TEAM-WORKER-001` · ONE_TX

```text
PUT /v1/mobile/admin/preparation-teams/workers/{worker_id} → admin_assign_team_worker
  ↓ A’zolar va vazifa vakolati
  ↓ Master yoki ishchi doirasini qulflash. Guruh uchun alohida mutatsiya qulfi. Tarkib saqlanadi
  ↓ 1
  1 [UNIT-6C96772CF] BEGIN → assign_team_worker → COMMIT | Err → rollback
  ↓ Ishchi, guruh va smenani qayta o‘qish
  ↳ Master, worker va active membershipni o‘qi
```

`E:src/db/postgres_preparation/workers.rs:296-351`

## GROUP

**Apparat ishchi guruhini saqlash** · `OP-GROUP-001` · `TX-GROUP-001` · ONE_TX

```text
PUT /v1/mobile/admin/worker-groups → worker_groups
  ↓ A’zolar va vazifa vakolati
  ↓ Master yoki ishchi doirasini qulflash. Guruh uchun alohida mutatsiya qulfi. Tarkib saqlanadi
  ↓ 1
  1 [UNIT-D80FD1CED] BEGIN → upsert_group → COMMIT | Err → rollback
  ↓ Ishchi, guruh va smenani qayta o‘qish
  ↳ Joy va guruh tarkibini boshqatdan o‘qi
```

`E:src/db/postgres_worker_group.rs:36-57`
