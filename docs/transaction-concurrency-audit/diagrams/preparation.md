# Tayyorlov va bichim

[Izoh va batafsil ketma-ketlik](README.md) · [SQL](../operations/operation-sql.csv) · [Bosqichlar](../failure-matrix.csv)

## PREP-SET

**Tayyorlov apparatlarini sozlash** · `OP-PREP-SET-001` · `TX-PREP-SET-001` · STMT

```text
PUT /v1/mobile/preparation/apparatus-settings → save_apparatus_settings
  ↓ Sozlamani tekshirish
  ↓ Apparatlar yoki qisman sozlama bitta DML
  ↓ 1
  1 [UNIT-60A4F6621] save_apparatus_settings → bitta SQL [implicit commit | abort]
  ↓ Jamoa va sozlamalarni qayta yuklash
  ↳ Owner va joriy apparatlar sozlamasini ol
```

`E:src/db/postgres_preparation/apparatus_settings.rs:22-48`

## PREP-PATCH

**Tayyorlov apparati yoki ishchi talabini tahrirlash** · `OP-PREP-PATCH-001` · `TX-PREP-PATCH-001` · STMT

```text
PATCH /v1/mobile/preparation/apparatus-settings → patch_apparatus_settings
  ↓ Sozlamani tekshirish
  ↓ Apparatlar yoki qisman sozlama bitta DML
  ↓ 1
  1 [UNIT-C79A98A49] patch_apparatus_settings → bitta SQL [implicit commit | abort]
  ↓ Jamoa va sozlamalarni qayta yuklash
  ↳ Owner va joriy apparatlar sozlamasini ol
```

`E:src/db/postgres_preparation/apparatus_settings.rs:50-66`

## LAYOUT

**Eski rulon bichim tartibini tasdiqlash** · `OP-LAYOUT-001` · `TX-LAYOUT-001` · ONE_TX

```text
PUT /v1/mobile/preparation/rezka-layout → confirm_legacy_rezka_layout
  ↓ Tasdiqlashga tanlangan eski shtrix
  ↓ Qoldiq satri va updated_at revision, bichim va sxema sharti
  ↓ 1
  1 [UNIT-1221F732A] BEGIN → legacy_rezka_layout → COMMIT | Err → rollback
  ↓ Qayta skan
  ↳ QRni qayta skan qilib guided_roll ni o‘qi
```

`E:src/db/postgres_preparation/guided_rezka.rs:10-88`

## PREP-WORKER

**Tayyorlov ishchisini yaratish** · `OP-PREP-WORKER-001` · `TX-PREP-WORKER-001` · ONE_TX

```text
POST /v1/mobile/preparation/workers → create_worker
  ↓ Jamoa, ishchi, sozlamalar
  ↓ Jamoa va ishchi shartlari tekshiriladi. Yaratish, tahrir yoki apparat tanlovi
  ↓ 1
  1 [UNIT-F9F98AF5F] BEGIN → create_worker → COMMIT | Err → rollback
  ↓ Yangilangan a’zolik va mavjud ishni tekshirish
  ↳ Ayni requestni saqla, worker va teamni tekshir
```

`E:src/db/postgres_preparation/workers.rs:156-206`

## PREP-WORKER-EDIT

**Tayyorlov ishchisini tahrirlash** · `OP-PREP-WORKER-EDIT-001` · `TX-PREP-WORKER-EDIT-001` · ONE_TX

```text
PATCH /v1/mobile/preparation/workers/{worker_id} → update_worker
  ↓ Jamoa, ishchi, sozlamalar
  ↓ Jamoa va ishchi shartlari tekshiriladi. Yaratish, tahrir yoki apparat tanlovi
  ↓ 1
  1 [UNIT-470D1CB89] BEGIN → update_worker → COMMIT | Err → rollback
  ↓ Yangilangan a’zolik va mavjud ishni tekshirish
  ↳ Worker level, name va active apparatusni tekshir
```

`E:src/db/postgres_preparation/workers.rs:208-264`

## PREP-LOGIN

**Tayyorlov ishchisi kirishini o‘zgartirish** · `OP-PREP-LOGIN-001` · `TX-PREP-LOGIN-001` · SPLIT_POSSIBLE

```text
PATCH /v1/mobile/preparation/workers/{worker_id}/login → change_worker_login
  ↓ Ishchi profili va o‘zgarish turi
  ↓ Tayyorlov credential yozuvi. O‘zgarsa sessiya bekori alohida
  ↓ [1 o‘qish?] → 1 yozish → [changed bo‘lsa 2]
  1 [UNIT-EDE16717C] BEGIN → worker_login_profile → COMMIT | Err → rollback
  2 [UNIT-7C6E0C94E] delete_for_principal → store → cache
  ↓ Bekor qilish xatosida profil o‘zgarishi qoladi
  ↳ Vakolatli profil va seans holatini tekshir, kodni loglama
```

`E:src/db/postgres_preparation/worker_credentials.rs:52-148` · `E:src/core/session/manager.rs:160-168`

`FAULT-REVOCATION-001`

## PREP-ASSIGN

**Tayyorlov ishchisiga apparat berish** · `OP-PREP-ASSIGN-001` · `TX-PREP-ASSIGN-001` · ONE_TX

```text
PATCH /v1/mobile/preparation/workers/{worker_id}/apparatus → set_worker_apparatus
  ↓ Jamoa, ishchi, sozlamalar
  ↓ Jamoa va ishchi shartlari tekshiriladi. Yaratish, tahrir yoki apparat tanlovi
  ↓ 1
  1 [UNIT-A2484F50D] BEGIN → set_worker_apparatus → COMMIT | Err → rollback
  ↓ Yangilangan a’zolik va mavjud ishni tekshirish
  ↳ Worker level, name va active apparatusni tekshir
```

`E:src/db/postgres_preparation/workers.rs:104-147`

## ORDER-NOTE

**Jurnaldagi buyurtma izohini tahrirlash** · `OP-ORDER-NOTE-001` · `TX-ORDER-NOTE-001` · ONE_TX

```text
PATCH /v1/mobile/preparation/production/order/note → update_production_note
  ↓ Buyurtma, partiya yoki rulon, actor va izoh
  ↓ Izoh egasi va maqsadiga qarab yozuv. Output va inventory umumiy notes store ishlatadi
  ↓ 1
  1 [UNIT-ED317F1CC] BEGIN → update_production_order_note → COMMIT | Err → rollback
  ↓ Inventory invalidation. Jurnal nusxasini yangilash
  ↳ Har target bo‘yicha revision, matn va auditoriyani o‘qi
```

`E:src/db/postgres_preparation/production_notes.rs:13-59`

## PREP-ATTACH

**Tayyorlangan rulonlarni paddonga qo‘shish** · `OP-PREP-ATTACH-001` · `TX-PREP-ATTACH-001` · ONE_TX

```text
POST /v1/mobile/preparation/production/paddon-attach → attach_prepared_rolls
  ↓ Rulon, material, ombor va paddon tanlovi
  ↓ So‘rov va tarkib. Biriktirishda paddon, jismoniy joy, qoldiq va zarur harakatlar
  ↓ 1
  1 [UNIT-8BD67BF6B] BEGIN → attach_prepared_rolls → COMMIT | Err → rollback
  ↓ Paddon, yorliq va omborni qayta o‘qish
  ↳ Paddon, barcode va receipt_name ni solishtir
```

`E:src/db/postgres_preparation/paddons/attachments.rs:214-337`

## OUTPUT-NOTE

**Jurnal partiyasi yoki ruloni izohini almashtirish** · `OP-OUTPUT-NOTE-001` · `TX-OUTPUT-NOTE-001` · ONE_TX

```text
PATCH /v1/mobile/preparation/production/notes → update_output_notes
  ↓ Buyurtma, partiya yoki rulon, actor va izoh
  ↓ Izoh egasi va maqsadiga qarab yozuv. Output va inventory umumiy notes store ishlatadi
  ↓ 1
  1 [UNIT-5379ABF3F] BEGIN → update_output_notes → COMMIT | Err → rollback
  ↓ Inventory invalidation. Jurnal nusxasini yangilash
  ↳ Har target bo‘yicha revision, matn va auditoriyani o‘qi
```

`E:src/db/postgres_preparation/output_notes.rs:33-117`

## CUT

**Bichim topshirig‘ini navbatga kiritish** · `OP-CUT-001` · `TX-CUT-001` · ONE_TX

```text
POST /v1/mobile/preparation/cutting/submit → submit_cutting_job
  ↓ Bichim, jamoa, buyruq va oldingi versiya
  ↓ Team queue qulfi. Reja, navbat yoki boshqaruv shartlari hamda tegishli edit yoki event
  ↓ 1
  1 [UNIT-84253D73C] BEGIN → submit_cutting_job → COMMIT | Err → rollback
  ↓ Ish xaritasi, sequence_version va joriy revisionni olish
  ↳ Job ID, revision va formulani o‘qi
```

`E:src/db/postgres_preparation/cutting_work.rs:441-509`

## CUT-START

**Bichimni boshlash** · `OP-CUT-START-001` · `TX-CUT-START-001` · ONE_TX

```text
POST /v1/mobile/preparation/cutting/queue/{id}/action → apply_cutting_action
  ↓ Vazifa, revision, request_id va rollar
  ↓ Ishchi va jamoa navbati, job, eski event, revision va o‘tish. Rulonlar bo‘lsa kirim, job va event bir TX
  ↓ 1
  1 [UNIT-6FD6EDC77] BEGIN → apply_cutting_command → COMMIT | Err → rollback
  ↓ Jurnal invalidation va Bluetooth yorlig‘i keyin. Eventni tekshirib qayta chop
  ↳ Eski request ID, event, rolls va label barcode ni solishtir
```

`E:src/db/postgres_preparation/cutting_work.rs:988-1098`

## CUT-PAUSE

**Bichimni to‘xtatish** · `OP-CUT-PAUSE-001` · `TX-CUT-PAUSE-001` · ONE_TX

```text
POST /v1/mobile/preparation/cutting/queue/{id}/action → apply_cutting_action
  ↓ Vazifa, revision, request_id va rollar
  ↓ Ishchi va jamoa navbati, job, eski event, revision va o‘tish. Rulonlar bo‘lsa kirim, job va event bir TX
  ↓ 1
  1 [UNIT-6FD6EDC77] BEGIN → apply_cutting_command → COMMIT | Err → rollback
  ↓ Jurnal invalidation va Bluetooth yorlig‘i keyin. Eventni tekshirib qayta chop
  ↳ Eski request ID, event, rolls va label barcode ni solishtir
```

`E:src/db/postgres_preparation/cutting_work.rs:988-1098`

## CUT-RESUME

**Bichimni davom ettirish** · `OP-CUT-RESUME-001` · `TX-CUT-RESUME-001` · ONE_TX

```text
POST /v1/mobile/preparation/cutting/queue/{id}/action → apply_cutting_action
  ↓ Vazifa, revision, request_id va rollar
  ↓ Ishchi va jamoa navbati, job, eski event, revision va o‘tish. Rulonlar bo‘lsa kirim, job va event bir TX
  ↓ 1
  1 [UNIT-6FD6EDC77] BEGIN → apply_cutting_command → COMMIT | Err → rollback
  ↓ Jurnal invalidation va Bluetooth yorlig‘i keyin. Eventni tekshirib qayta chop
  ↳ Eski request ID, event, rolls va label barcode ni solishtir
```

`E:src/db/postgres_preparation/cutting_work.rs:988-1098`

## CUT-REMAINDER

**Bichim qoldig‘ini yozish** · `OP-CUT-REMAINDER-001` · `TX-CUT-REMAINDER-001` · ONE_TX

```text
POST /v1/mobile/preparation/cutting/queue/{id}/action → apply_cutting_action
  ↓ Vazifa, revision, request_id va rollar
  ↓ Ishchi va jamoa navbati, job, eski event, revision va o‘tish. Rulonlar bo‘lsa kirim, job va event bir TX
  ↓ 1
  1 [UNIT-6FD6EDC77] BEGIN → apply_cutting_command → COMMIT | Err → rollback
  ↓ Jurnal invalidation va Bluetooth yorlig‘i keyin. Eventni tekshirib qayta chop
  ↳ Eski request ID, event, rolls va label barcode ni solishtir
```

`E:src/db/postgres_preparation/cutting_work.rs:988-1098`

`FAULT-CUT-END-001`

## CUT-DETACH

**Bichim rulonini ajratish** · `OP-CUT-DETACH-001` · `TX-CUT-DETACH-001` · ONE_TX

```text
POST /v1/mobile/preparation/cutting/queue/{id}/action → apply_cutting_action
  ↓ Vazifa, revision, request_id va rollar
  ↓ Ishchi va jamoa navbati, job, eski event, revision va o‘tish. Rulonlar bo‘lsa kirim, job va event bir TX
  ↓ 1
  1 [UNIT-6FD6EDC77] BEGIN → apply_cutting_command → COMMIT | Err → rollback
  ↓ Jurnal invalidation va Bluetooth yorlig‘i keyin. Eventni tekshirib qayta chop
  ↳ Eski request ID, event, rolls va label barcode ni solishtir
```

`E:src/db/postgres_preparation/cutting_work.rs:988-1098`

## CUT-FINISH

**Bichimni yakunlash** · `OP-CUT-FINISH-001` · `TX-CUT-FINISH-001` · ONE_TX

```text
POST /v1/mobile/preparation/cutting/queue/{id}/action → apply_cutting_action
  ↓ Vazifa, revision, request_id va rollar
  ↓ Ishchi va jamoa navbati, job, eski event, revision va o‘tish. Rulonlar bo‘lsa kirim, job va event bir TX
  ↓ 1
  1 [UNIT-6FD6EDC77] BEGIN → apply_cutting_command → COMMIT | Err → rollback
  ↓ Jurnal invalidation va Bluetooth yorlig‘i keyin. Eventni tekshirib qayta chop
  ↳ Eski request ID, event, rolls va label barcode ni solishtir
```

`E:src/db/postgres_preparation/cutting_work.rs:988-1098`

`FAULT-CUT-END-001`

## CUT-SERIYO

**Bichim seriyosini almashtirish** · `OP-CUT-SERIYO-001` · `TX-CUT-SERIYO-001` · ONE_TX

```text
POST /v1/mobile/preparation/cutting/work-map/{id}/seriyo → replace_cutting_seriyo
  ↓ Bichim, jamoa, buyruq va oldingi versiya
  ↓ Team queue qulfi. Reja, navbat yoki boshqaruv shartlari hamda tegishli edit yoki event
  ↓ 1
  1 [UNIT-8032169BF] BEGIN → replace_cutting_seriyo → COMMIT | Err → rollback
  ↓ Ish xaritasi, sequence_version va joriy revisionni olish
  ↳ Control state va revni o‘qi
```

`E:src/db/postgres_preparation/cutting_work.rs:732-778`

## CUT-CONTROL

**Bichimni muzlatish, so‘rovni qaytarish, ochish, erta yopish yoki bekor qilish** · `OP-CUT-CONTROL-001` · `TX-CUT-CONTROL-001` · ONE_TX

```text
POST /v1/mobile/preparation/cutting/work-map/{id}/control → control_cutting_job
  ↓ Bichim, jamoa, buyruq va oldingi versiya
  ↓ Team queue qulfi. Reja, navbat yoki boshqaruv shartlari hamda tegishli edit yoki event
  ↓ 1
  1 [UNIT-73ED0A5B9] BEGIN → control_cutting_job → COMMIT | Err → rollback
  ↓ Ish xaritasi, sequence_version va joriy revisionni olish
  ↳ Control state va revni o‘qi
```

`E:src/db/postgres_preparation/cutting_work.rs:780-839`

## CUT-MOVE

**Bichim navbatini ko‘chirish** · `OP-CUT-MOVE-001` · `TX-CUT-MOVE-001` · ONE_TX

```text
POST /v1/mobile/preparation/cutting/work-map/sequence → move_cutting_sequence
  ↓ Bichim, jamoa, buyruq va oldingi versiya
  ↓ Team queue qulfi. Reja, navbat yoki boshqaruv shartlari hamda tegishli edit yoki event
  ↓ 1
  1 [UNIT-8D77AF898] BEGIN → move_cutting_sequence → COMMIT | Err → rollback
  ↓ Ish xaritasi, sequence_version va joriy revisionni olish
  ↳ Team ro‘yxati va barcha pozitsiyalarni ol
```

`E:src/db/postgres_preparation/cutting_work.rs:677-730`

## CUT-EDIT

**Bichim rejasini tahrirlash** · `OP-CUT-EDIT-001` · `TX-CUT-EDIT-001` · ONE_TX

```text
PUT /v1/mobile/preparation/cutting/work-map/{id}/edit → edit_cutting_plan
  ↓ Bichim, jamoa, buyruq va oldingi versiya
  ↓ Team queue qulfi. Reja, navbat yoki boshqaruv shartlari hamda tegishli edit yoki event
  ↓ 1
  1 [UNIT-6C3855346] BEGIN → edit_cutting_plan → COMMIT | Err → rollback
  ↓ Ish xaritasi, sequence_version va joriy revisionni olish
  ↳ Yangi reja va edit eventni solishtir
```

`E:src/db/postgres_preparation/cutting_work.rs:524-585`

## CUT-LEGACY

**Eski bichim omborini belgilash** · `OP-CUT-LEGACY-001` · `TX-CUT-LEGACY-001` · ONE_TX

```text
PATCH /v1/mobile/preparation/cutting/work-map/{id}/edit → set_legacy_cutting_warehouse
  ↓ Bichim, jamoa, buyruq va oldingi versiya
  ↓ Team queue qulfi. Reja, navbat yoki boshqaruv shartlari hamda tegishli edit yoki event
  ↓ 1
  1 [UNIT-472C5E383] BEGIN → set_legacy_cutting_warehouse → COMMIT | Err → rollback
  ↓ Ish xaritasi, sequence_version va joriy revisionni olish
  ↳ Job warehouse va tarixni o‘qi
```

`E:src/db/postgres_preparation/cutting_work.rs:587-627`
