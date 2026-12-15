# MES bo‘yicha kerakli qoida va testni topish

Yo‘llar ERP ildizidan berilgan. V2 papkasida qidiruv uchun `D=../mini_rs_erp/docs` ishlat. Bitta amal, rol va holatni tanla. Katta CSV yoki JSON faylidan faqat mos satr yoki obyektni ol.

## Misol

Rezka master boshlagan ishni aparatchi davom ettirib, qayta pauza qilmoqda. ERP papkasida quyidagi buyruqlar qoidani, rollar tartibini va testlarni ko‘rsatadi.

```sh
D=docs
rg -i -m 6 '^\| \[BR-.*Re-pause' "$D/business-rules/INDEX.md"
rg -m 6 '^CR-REPAUSE-[0-9]+,REPAUSE,[^,]*,rezka_master,[^,]*,aparatchi,' "$D/cross-role-matrix/matrix.csv" | cut -c1-200
python3 -B "$D/cross-role-regression/scripts/selection.py" CR-REPAUSE-004
```

[BR-PAUSE-005](business-rules/rules/pause.md#br-pause-005) nazorat nuqtasini, [BR-PAUSE-006](business-rules/rules/pause.md#br-pause-006) amalni tekshiradi. Teskari yo‘nalish va eskirgan `resume_id`ni ham solishtir. Boshqa vazifada izlanayotgan amal va rollarni almashtir.

## Qaysi manba kerak

| Savol | Faqat tegishli bo‘limni och |
|---|---|
| Amalning sharti, saqlanadigan natija va istisnosi | [BR indeksi](business-rules/INDEX.md) orqali qoida kartasi va undagi kod, test, [ziddiyat](business-rules/inconsistencies.md) yoki [ochiq savol](business-rules/open-questions.md) |
| Ishni kim davom ettirishi yoki bekor qilishi mumkin | [CR indeksi](cross-role-matrix/INDEX.md) → [ssenariy](cross-role-matrix/matrix.csv) → [test va assertion](cross-role-regression/scenario-test-map.csv). Rol bilan birga xodimning aynan kimligini tekshir. |
| V2 amali va ERP ruxsati mosmi | [Rol, HTTP usuli va yo‘l](permission-matrix/permission-matrix.csv), [PM topilmalari](permission-matrix/inconsistencies/findings.csv). Sessiya yoki tayinlov o‘zgarsa [kesh va ruxsat yangilanishi](permission-lifecycle-audit/INDEX.md). |
| Qaysi holatdan o‘tish mumkin | [Holat modeli](production-state-machine/models/production.checkpoint.json) ichida amal yoki obyekt bo‘yicha `rows`, so‘ng tegishli `guards`, `invs` va `issues` |
| Qayta so‘rov yoki parallel yozuv nima qiladi | [Tranzaksiya chegarasi](transaction-concurrency-audit/transaction-boundaries.csv) va [takroriy so‘rov](transaction-concurrency-audit/idempotency-matrix.csv) uchun bir xil amal ID’si |
| WIP qayerdan kelgan, sarflangan yoki qaytarilganmi | [WIP amallari](cross-role-matrix/operations/04-wip.md), [material auditi chegarasi](material-flow-audit/PROGRESS.md) va tanlangan BR kartasidagi saqlash kodi |

[selection.py](cross-role-regression/scripts/selection.py) buyruqlarni faqat chiqaradi. Kerakli testni o‘z reposida bajar. Natija bo‘lmasa yoki faqat bir qatlam sinalgan bo‘lsa, joriy kod va testlardan qidir. PostgreSQL uchun ERP yo‘riqnomasidagi ajratilgan sinov muhiti shart.

Auditlar vaqt bo‘yicha cheklangan, ayrimlari tugallanmagan. `VERIFIED` faqat sinalgan holatga tegishli. `UNKNOWN` yoki `CONFLICT`ni avtomatik talabga aylantirma. Joriy talab, kod va testdagi aniq tekshiruvni solishtir. Qoidani o‘zgartirsang, ta’sirlangan test va eskirgan amaldagi ko‘rsatmani mosla. Tarixiy audit natijalarini saqla.
