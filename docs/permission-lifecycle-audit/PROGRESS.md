# Audit jurnali

2026-12-15 · ERP `3419a1200b57a00a8890892e59042d25c9753c58` · V2 `23d3404308e5d666e50a5a6733ccb436229fb366`

**To‘xtatildi · 2026-12-15.** 01–10 bosqichlarning statik tahlili va jadvallari tayyor. 11-bosqich qisman saqlandi. Keyingi nuqta `PL-OFFLINE-012` dan so‘ng. [Hujjatlar indeksi](INDEX.md)

| № | Bosqich | Natija va tekshiruv chegarasi |
| --- | --- | --- |
| 01 | Authentication inventari | ERP login, profil, logout, mobil tiklash, saqlangan akkaunt, 401 va platforma kanallari. E01–E09 va M01–M15 dalillari yozildi. |
| 02 | Permission manbalari | PostgreSQL, Rust katalogi, lokal JSON assignment, session principal va Flutter profili ajratildi. 14 bosqich uchun fallback va yangilanish nuqtalari yozildi. |
| 03 | Session inventari | 9 mexanizm. 1 bearer, 2 ticket, 1 live, 4 mobil mexanizm va 1 mustaqil ish sessiyasi. TTL, qayta kirish va revoke qoidalari ajratildi. |
| 04 | Kesh inventari | Dastlab 86. 6–7 va 10-bosqichda 6 ta qo‘shildi. 92 mexanizm, 87 tasida invalidatsiya, 14 aniq bo‘shliq, 37 shartli. 85 ekran va 585 yo‘l. |
| 05 | Permission o‘zgarishi | 52 kod × 2 yo‘nalish, 728 role–kod nazorati, 72 directory o‘tishi, 10 883 510 juft hisoblandi. 119 ssenariyda T0–T10 va 12 ta session hodisasi. |
| 06 | Custom rol davri | 32 rol ssenariysi. PM-001, 002, 003, 008, 019, 037, 045 va yangi ID to‘qnashuvi, read va save xatolari tekshirildi. |
| 07 | Assignment davri | 25 assignment holati. F3, F4, PM-045, apparat tanlovi, 403 va live resync, tayyorlovning alohida membershipi tekshirildi. |
| 08 | Faol ishlab chiqarish ishi | 21 ta holat. Ish egasi, sig‘im, xomashyo, WIP, vaqtincha pause, Resume, boshqa xodim va yakunlanmay qolish shartlari alohida. |
| 09 | Logout va akkaunt almashishi | 13 o‘tish va 17 logout holati. PIN, saved ID, xato va rollback, server revoke, disk, eski response, route va qoluvchi qiymatlar ajratildi. |
| 10 | Ilova lifecycle | 11 so‘ralgan holat 22 kontekstda. Disk restore, kechikkan GET, PIN, worker va admin farqi, tayyorlov, Q va GScale yo‘llari ajratildi. |

| 11 | Offline va reconnect · qisman | [12 ta tayyor qator](offline/operations.csv) asosiy matritsaga kiritildi. Oxirgisi PL-OFFLINE-012, H va I uchun raw split kaliti. |

## Davom ettirish nuqtasi

- **11** · Keyingi ID `PL-OFFLINE-013`. Rezka va laminatsiya qoldiq hisobotida noaniq javob, 403 va qayta yuborish, bo‘yoq drafti, tarmoq ogohlantirishi, GET retry hamda reconnect oqimini yakunlash. M64–M66, M161–M162, M180–M192, E118–E124 manbalari [dalillar jadvalida](decision-tables/evidence.csv). Offline bo‘limining umumiy xulosasi yozilmagan.
- **12–14** · Live ticket, HTTP va live farqi, PM-025/044, kech javoblar va 401 dan keyin actor almashishi, xatolar jadvali hali yakunlanmagan.
- **15–16** · Mavjud testlarni bevosita o‘tish va yonma-yon tekshiruvlarga ajratish, qamrov va yetishmayotgan holatlar jadvali, izolyatsiyalangan Rust, Dart va widget sinovlari qolgan. Testga havola bajarilgan sinov degani emas.
- **17–18** · Topilmalarni takrorsiz guruhlash, PM/CR bilan solishtirish, biznes savollari, 12 diagramma, PRIORITY, metodika, yakuniy hisobot va to‘liq tekshiruv qolgan.

## Saqlangan holat

[273 ssenariy](permission-lifecycle-matrix.csv) ichida 167 STATIC_TRACE, 90 PM_EDGE_MODEL va 16 CATALOG_CONTROL. 176 ssenariy uchun T0–T10 bo‘yicha 1 936 qator. 316 manba yozuvi. 92 keshdagi 14 ta GAP dastlabki baho. Tasdiqlangan nuqsonlar yoki to‘liq qoplangan ssenariylar soni hali hisoblanmagan.

Asosiy commitlar yuqorida ko‘rsatilgan. Eski [Permission Matrix](../permission-matrix/README.md) ERP `3419a120` commitida. CodeGraph ERP freshness to‘liq o‘tmadi, V2 freshness muvaffaqiyatli bo‘lsa ham so‘rov transporti yopildi. Dalillar kod, rg va saqlangan testlarga tayandi. Qayta boshlashda joriy HEAD va uchala AGENTS.md ni tekshirish kerak. Boshqa agentlarning ishini qo‘shmaslik lozim.

Shu qurilmada `.work/` yordamchi fayllari commitdan tashqari qoldi. `step11.py` dagi oxirgi save oldidan davom ettirish mumkin. `lifegen.py` ssenariy, vaqt va manba jadvallarini qayta yozadi. ERP ildizida `D="$PWD/docs/permission-lifecycle-audit" python3 -B docs/permission-lifecycle-audit/.work/lifegen.py`. Commitdagi CSVlar tayyor natija, `scripts/` da avval ishlatilgan uch hisoblash skripti bor. Real server, PostgreSQL va mobil ilova ishga tushirilmadi.
