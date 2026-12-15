# 9. Flutter, vaqt va bir nechta mijoz

[18 ta alohida jadval](scenarios.csv) · [qadamlar](cases.md) · [kirish nuqtalari](entrypoints.csv) · [73 amalning tarmoq tahlili](../recovery/paths.md). 8 ta ko‘rsatilgan shartda himoyalangan, 3 ta statik oqibat, 5 ta ehtimoliy xavf, 2 ta ochiq UX qarori. TestMode backend shartlarini isbotlamaydi. Misol uchun downtime test rejimi millisekund, ERP esa soniyadan foydalanadi.

## R1 eski, R2 yangi, R2 avval keldi

| Joy | Majburiy tartib | Nimaga olib keladi |
|---|---|---|
| Capacity panel | Birinchi POSTdan keyingi R1 o‘qilgan. Ikkinchi POSTdan keyingi R2 to‘liq tugaydi. R1ni endi bo‘shating | `Future.wait` ichidagi capacity va maps ikkisi tugasa `mounted` bo‘lgan State yoziladi. `_snapshot`, `_orders`, form value va error uchun oxirgi kelgan yutadi. Eski R1 ham qo‘llanadi. `MOB-CAP-READ-001` |
| Worker queue | E5 GETni ushlab, E6 live yangilang, E5 qaytsin | Generation, actor scope, retired epoch va bir epoch ichidagi revision himoyalaydi. Kichik revision tashlanadi. `applyLegacy`, yangi epoch va boshqa ekranlarga bu xulosani ko‘chirmang. `MOB-QUEUE-READ-001` |
| RPS | Eski batch GETdan keyin boshqa GET yoki mutation success qo‘llanadi | RequestId va generation tengligi shart. `_applyRsBatchSession` avlodni oshiradi. Biz GETni tekshirdik, barcha write callbacklar tartibini emas. `MOB-RPS-GET-001` |

[Oflayn model](../models/response-order.csv) shu uch predicate va ikki tartib bo‘yicha 6 ta hisob. Faqat CAP-READ, 2→1 oxirida eski qiymatni qoldirdi. `revision` modelda eski/yangi belgisi, Capacity real revision solishtirmaydi. Bu Dart kodi yoki widgetni ijro etmadi. [mounted](https://api.flutter.dev/flutter/widgets/State/mounted.html) widget hayot davrini bildiradi. So‘rov yangiligini ko‘rsatmaydi.

## Transport

- `V:lib/src/core/api/mobile_api.dart:313-339,363-471`. Zone ichida client reuse qilinadi. Oddiy timeout 10 soniya, ayrim chaqiriqdagi tashqi deadline bundan farqli. `_mutationRequest` yuborishda va finally ekvivalentida queue read epochni oshiradi. Oldingi future iste’molchisining natijasini majburan bekor qilmaydi. POSTda `invalidatesSnapshots` parametri ham bor.
- `V:lib/src/core/network/mobile_http_client.dart:13-77`. Tekshirilgan HTTP adapter API transportni cheklaydi, avtomatik redirect faqat GET yoki HEAD. `V:lib/src/core/network/resilient_api_read.dart:14-79` va `mobile_api.dart:363-390` dagi opt-in o‘qishda ikki urinishgacha, 10 s attempt, umumiy 15 s, 150 ms oraliq. AbortableRequest GET uchun. Mutation timeout SQL rollbacki yoki cancelni buyurmaydi. [Dart timeout](https://api.dart.dev/dart-async/Future/timeout.html).
- `V:lib/src/core/network/resilient_iroh_route.dart:254-308`. Tayyor native yo‘l kichik bodyda ishlashi mumkin. Native yozuvda aniq `iroh_not_sent` bo‘lmasa transport xatosidan so‘ng HTTPga o‘tish yo‘q. HTTPdan nativega xatoda faqat read. Native modul haqiqiy signalni qanday ajratishi bu auditda ijro etilmadi.
- `mobile_api.dart:505-616`. 401da saqlangan akkauntni qayta autentifikatsiyalab, `send`ni yana bir marta chaqiradi. Shared future faqat login uchun. `currentSessionReadScope` server, role, ref, capability va assignmentlarni qamraydi, token yangilanishini o‘zi scope almashuvi demaydi. `MOB-AUTH-RETRY-001` da qayta jo‘natish oldidan asl scope solishtirilmagan metodlarni, tayyorlov va apparat transferidagi musbat guardlar bilan qiyoslang.
- `DROP-WIP` transportda ikki urinishgacha. `SEQ-MOVE` 1–8 soniyada alohida rejalangan retry. Shu sababli barcha mutation faqat bir marta HTTPga chiqadi degan qoida yo‘q. R117 material-link GET ham serverda reconcile qilishi mumkin.

## Mahalliy holat va qayta ulanish

| Savol | Manba va baho |
|---|---|
| Double click, loading, disable, scan | `production_orders_state.dart:1092-1145` Set, `detail/read_only_sheet.dart:2145-2160,2467-2481` skan qiymati va counter. `wip/scanned_wip.dart:147-186,217-225` qaytarishdagi busy va button. `MOB-CAP-TAP-001` da boshqa yo‘l. Mustaqil State va ikkinchi telefon bu bloklarni ulashmaydi |
| Debounce va throttle | `V:lib/src/features/preparation/presentation/preparation_cutting_work_screen.dart:210-237` qidiruv 250 ms debounce. Queue live qayta bog‘lanishi `sync/live_state.dart:307-324`, scan Set va bir so‘rov tugaguncha bloklash turli mexanizmlar. Shu write oqimlariga umumiy vaqt bo‘yicha throttle topilmadi |
| Dedup va parallel Future | `mobile_api_admin_queue_state_models_part_02.dart:19-39` bir Zone, baseUrl, token, epoch, scope va cursor bilan read sharing, `fresh` bo‘lsa epoch oshadi. `admin_apparatus_capacity_panel__AdminApparatusCapacityPanelState_methods_01.dart:6-42` Future.wait bitta DB snapshotni bermaydi |
| Optimistic state va rollback | `transfer/move_state.dart:257-326,381-480` pendingni vaqtincha ko‘rsatadi. 409 queue_reorder_conflict yangi snapshot, version va key bilan cheklangan rebase. Timeout va ayrim boshqa holatlarda ayni buyruq yana ketadi. Qat’iy xatoda pendingni olib tashlab qayta o‘qiydi. Bu DB rollback emas |
| Lifecycle, disposal, navigatsiya | `production_orders_state.dart:307-385` dispose timerlarni bekor qiladi, backgroundda live to‘xtaydi, resume o‘qishni tiklaydi. `sync/live_state.dart:85-176,899-954` generation va reconnect. `MOB-CAP-DISPOSE-001` da clear chaqiruvini dispose bilan to‘qnashiring. Sahifadan chiqish server commitini bekor qilmaydi |
| Local pending, boshqa telefon | Tayyorlov, raw split, raw paddon, SWITCH, LAM-SHIFT va Rezka uchun maxsus preferences. Bosma request map va bichim action sheet pending process xotirasida. Tahlil qilingan yo‘llarda hamma yozuv uchun doimiy offline queue yoki global replay topilmadi. `MOB-LAM-SCOPE-001` da kalitda origin yo‘q. [Tiklash](../recovery/README.md) |
| Turli ekranlar | Admin va worker assignment alohida. Detail va queue ro‘yxati contract va snapshotni bo‘lishishi mumkin. Ombor, kunlik WIP correction va Rezka bir vaqtda boshqa holat ko‘radi. `_correctedBatches` UI cache, ERPga final qarorni revision va status guard beradi |

## O‘lchov chegarasi

[entrypoints.csv](entrypoints.csv) ichida 219 amaldagi 240 alohida UI manziliga 298 aloqa va 225 amaldagi 193 API manziliga 231 aloqa. Kiritilgan satr sonlari regex signallari. Masalan, 137 ta UI manzilining yaqin funksiyasida bandlikka oid nom, 202 tasida dispose yoki mountedga oid ibora bor. Bular 137 ta himoyalangan amal degani emas. Wrapper, ota widget, extension va callbackni tegishli [chaqiruvdan](../operations/ui.csv) kuzatish kerak. Yordamchi metodlar va ekrandagi actionlar umumiy bo‘lishi mumkin. Faqat `api` metodi bor yo‘lda tugma bosildi deb hisoblamadik. Asosiy holatlarning aniq manzillari [cases.md](cases.md) da.
