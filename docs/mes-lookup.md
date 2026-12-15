# MES bo‘yicha kerakli qoida va testni topish

Buyruqlarni ERP yoki V2 ildizida bajar. Bitta amal, rol va holatni tanla. Katta CSV yoki JSON faylidan faqat mos satr yoki obyektni ol.

## Misol

Rezka master boshlagan ishni aparatchi davom ettirib, qayta pauza qilmoqda. Quyidagi buyruqlar qoidani, rollar tartibini va testlarni ko‘rsatadi.

```sh
D=docs
[ -f "$D/mes-lookup.md" ] || D=../mini_rs_erp/docs
rg -i -m 6 '^\| \[BR-.*Re-pause' "$D/business-rules/INDEX.md"
rg -m 6 '^CR-REPAUSE-[0-9]+,REPAUSE,[^,]*,rezka_master,[^,]*,aparatchi,' "$D/cross-role-matrix/matrix.csv" | cut -c1-200
rg '^CR-REPAUSE-(004|001|009),' "$D/cross-role-regression/coverage-after.csv"
python3 -B "$D/cross-role-regression/scripts/selection.py" CR-REPAUSE-004 CR-REPAUSE-001 CR-REPAUSE-009
```

[BR-PAUSE-005](business-rules/rules/pause.md#br-pause-005) nazorat nuqtasini, [BR-PAUSE-006](business-rules/rules/pause.md#br-pause-006) amalni tekshiradi. `004` so‘ralgan yo‘nalishni, `001` teskari yo‘nalishni, `009` esa ishni ikkinchi aparatchi davom ettirgach, birinchisi qayta pauza qilishga urinishini qamraydi. Boshqa vazifada amal va rollarga mos ID’larni tanla.

[Matritsa](cross-role-matrix/matrix.csv) dastlabki auditni aks ettiradi. Test qo‘shishdan oldin shu ID’ni [keyingi qamrov jadvali](cross-role-regression/coverage-after.csv) va joriy testlardan qidir. Masalan, `CR-REPAUSE-004` uchun dastlab `NOT_COVERED`, keyin `COVERED` qayd etilgan. `erp_runtime`, `v2_runtime` va `pg_runtime`ni alohida o‘qi. `LAYER_ONLY` faqat shu qatlamni bildiradi. `NOT_EXECUTED` sinov bajarilmaganini bildiradi.

## Qaysi manba kerak

| Savol | Faqat tegishli bo‘limni och |
|---|---|
| Amalning sharti, saqlanadigan natija va istisnosi | [BR indeksi](business-rules/INDEX.md) orqali qoida kartasi va undagi kod, test, [ziddiyat](business-rules/inconsistencies.md) yoki [ochiq savol](business-rules/open-questions.md) |
| Ishni kim davom ettirishi yoki bekor qilishi mumkin | [CR indeksi](cross-role-matrix/INDEX.md) → [ssenariy](cross-role-matrix/matrix.csv) → [test va assertion](cross-role-regression/scenario-test-map.csv). Rol bilan birga xodimning aynan kimligini tekshir. |
| V2 amali va ERP ruxsati mosmi | [Rol, HTTP usuli va yo‘l](permission-matrix/permission-matrix.csv), [PM topilmalari](permission-matrix/inconsistencies/findings.csv). Sessiya yoki tayinlov o‘zgarsa [kesh va ruxsat yangilanishi](permission-lifecycle-audit/INDEX.md). |
| Qaysi holatdan o‘tish mumkin | [Holat modeli](production-state-machine/models/production.checkpoint.json) ichida amal yoki obyekt bo‘yicha `rows`, so‘ng tegishli `guards`, `invs` va `issues` |
| Qayta so‘rov yoki parallel yozuv nima qiladi | [Tranzaksiya chegarasi](transaction-concurrency-audit/transaction-boundaries.csv) va [takroriy so‘rov](transaction-concurrency-audit/idempotency-matrix.csv) uchun bir xil amal ID’si |
| WIP qayerdan kelgan, sarflangan yoki qaytarilganmi | [WIP amallari](cross-role-matrix/operations/04-wip.md), [material auditi chegarasi](material-flow-audit/PROGRESS.md) va tanlangan BR kartasidagi saqlash kodi |

[selection.py](cross-role-regression/scripts/selection.py) faqat auditda o‘tgan yangi mustaqil testlarning buyruqlarini chiqaradi. Bitta repo uchun `--repo ERP` yoki `--repo V2` qo‘sh. Kerakli buyruqni o‘z reposida bajar va tanlangan test haqiqatan ishlaganini tekshir. Natija bo‘lmasa, mavjud testlarni ham koddan qidir. PostgreSQL uchun ERP yo‘riqnomasidagi ajratilgan sinov muhiti shart.

Auditlar vaqt bo‘yicha cheklangan, ayrimlari tugallanmagan. `VERIFIED` faqat sinalgan holatga tegishli. `UNKNOWN` yoki `CONFLICT`ni avtomatik talabga aylantirma. Joriy talab, kod va testdagi aniq tekshiruvni solishtir. Qoidani o‘zgartirsang, ta’sirlangan test va eskirgan amaldagi ko‘rsatmani mosla. Tarixiy audit natijalarini saqla.
