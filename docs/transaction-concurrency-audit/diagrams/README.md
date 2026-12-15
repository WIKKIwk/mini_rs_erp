# Saqlash chegaralari

[232 yo‘l indeksi](index.csv) · [Xodim va apparat](settings.md) · [Harakat](movement.md) · [Karta va order](orders.md) · [Sessiya va stop](queue.md) · [Paddon](package.md) · [Bichim](preparation.md) · [Kirim va tarozi](receipt.md) · [Qolip va katalog](equipment.md)

Raqamlar bitta diagramma ichidagi saqlash funksiyalari. `?` shartli qadam. `× N` turli elementlar, `||` mustaqil bajarilish. `UNIT` ning [aniq begin va commit satri](../transactions/units.csv), [operatsiya chegarasi](../transaction-boundaries.csv), [satrma-satr dalil](../transactions/critical.md) va [fault nuqtalari](../failure-matrix.csv) shu ID orqali topiladi. Bir oiladagi shartlar har bir variantda ishga tushmaydi. Pastdagi qo‘shimcha o‘qlar faqat tegishli tarmoq uchun.

## Oddiy Finish, Start va oraliq progress

```text
V2 queue action → R192 → assignment qayta o‘qish → prepared write
                                    │
                                    ▼
BEGIN  create_opening_wip.rs:140 → apply_queue_progress_tx
│ order va apparat lock → replay? ────────── mos javob → COMMIT
│ stale, freeze, state, vaqtincha pauza, claim tekshiruvi
│   → raw transition? + hodisa → karta? → qolip?
│   → queue → sequence? → event → reservation?
│   → session + report? → progress + chiqindi?
│   → batchlar va paddon? → opening WIP? → control?
│   → checkout? → paint? → checkpoint? → claim? → stop → lifecycle
│   har bir tarqalgan Err ───────────────────────────────→ ROLLBACK
COMMIT
  → notify_live → status GET? ────── Err bo‘lsa ham asosiy yozuv qoladi
  → tegishli Start va skan? → [BEGIN reja va order → COMMIT | warn]
  → tegishli chop / javob ──────── ACK yo‘qolsa qayta o‘qish
```

`FAULT-FINISH-LATE-001`, `FAULT-QUEUE-ACK-001` va `FAULT-PLAN-001` uch xil sinov. Har bir Finish barcha obyektlarga yozadi deb olinmadi. «Mashina» holati ko‘pincha aynan shu queue satri va sessiondan chiqadi. Har safar apparat katalogini UPDATE kutmang.

## Qaror, revert va tiklash

```text
ISSUE → [queue request event COMMIT] → boshqa HTTP so‘rovi
APPROVE → [lock → replay? → stock? + queue + session? + paint?
           → request event UPDATE] ─ 0 → rollback
                                  └ 1 → commit → joriy status
REJECT → [faqat mos qaror UPDATE] → commit
CANCEL → [lock → checkpoint/dalil → input restore? → session DELETE
          → queue va progress tarixi → lifecycle] → commit
SCAN-RETURN → [token va owner → qaytarish → promote yoki tugatish
               → eventlar → scanned input tarixi] → commit
REOPEN preview → [o‘qish → rollback] → alohida execute
  → [lock → target va dalil → reversal? → WIP? → session
     → progress → lifecycle → reserve] → commit
RECLOSE → [yangi ish yo‘q → input/raw settle → report
           → queue event → reservation → lifecycle] → commit
```

Kvadrat qavs bitta chegarani bildiradi. Keyingi biznes qaytarishi oldingi commitni SQL bilan bekor qilmaydi. U yangi tranzaksiya va dalilga ega.

## Material va yorliq

```text
CONSUME → [owner va kalit → formula → lot lock va eligibility
           → stock + event × N → operation → allocations] → commit
                             └ yetishmasa → rollback
SPLIT → [parent → childlar va assignment → split + outputs → events] → commit
BIN-RECEIVE → [cycle → gross/tare → seal? → receipt → warehouse] → commit
BATCH-PRINT → [qurilma] → EPC bilan kirim → [batch update] → qaytarilsa N marta
BATCH-CONFIRM → V2 chop → HTTP → shu EPCni izla
                        └ yangi → [draft] → [submit va stock] → [batch]
SCALE-PRINT → EPC → driver → OK qaytishi mumkin
                └→ [draft] → channel → [submit] yoki [delete]
```

Kirim va batch orasida xato alohida. Mavjud EPC va mos qiymat topilsa qayta kirim bo‘lmasligi mumkin. Bir nechta tasdiqning birinchi SELECTlari bilan bog‘liq holat [EPC tartibida](../timelines/scale.md).
