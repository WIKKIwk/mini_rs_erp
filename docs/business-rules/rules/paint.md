# Bo‘yoq qaytarish

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-paint) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/paint.md) · [Kirish va SQL](../trace/paint.md) · [Sinovlar](../coverage/paint.md)

**Har bir karta uchun oxirgi tekshiruv** — ERP `7f4bea35`, V2 `ed74dd5c`. [To‘liq SHA va talqin](../README.md). Ishtirokchi roli har bir so‘rovni bajarish huquqini anglatmaydi. [Rol doirasi](../roles.md).

## BR-PAINT-001

**Qaytarilgan bo‘yoq so‘rovini berish** — operator ma’lumotini bo‘yoqchiga yetkazish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`brigader`](../roles/brigader.md), [`admin`](../roles/admin.md)
- **Kirish** [`POST /v1/mobile/returned-paint/requests`](../http/part-17.md#api-406) · [`POST /v1/mobile/admin/production-maps/queue-action`](../http/part-06.md#api-140) · [`POST /v1/mobile/admin/production-maps/bosma-astatka`](../http/part-04.md#api-073)
- **Shart va natija** Alohida POST uchun ReturnedPaintRequestCreate. Order ID, canonical apparat va jo‘natuvchi shaxsi kerak. Faqat mos rasm → waiting_for_boyoqchi_input. Qiymatlar bilan → har ikki turda kamida 3 tadan maydon va hisob o‘tsa completed.
- **Rad va istisno** Rasm bilan ham 1–2 maydonli chala hisobot, bo‘sh nom yoki yorliq, begona image rad. Alohida create da apparat formati tekshiriladi, queue yoki amaldagi assignment tekshiruvi bu funksiyada ko‘rinmadi.
- **Ta’sir va saqlanadigan holat** Alohida yaratish tasodifiy ID oladi, javob yo‘qolsa dublikat xavfi bor. Queue Complete order va apparatga bog‘langan ID tayyorlaydi. Bosma astatka o‘z hisobotida saqlaydi.
- **ERP** [`src/core/authz_catalog.rs:162`](../../../src/core/authz_catalog.rs#L162) `Capability::ReturnedPaintRequestCreate` · [`src/http/handlers/returned_paint.rs:38`](../../../src/http/handlers/returned_paint.rs#L38) `requests` · [`src/core/returned_paint.rs:204`](../../../src/core/returned_paint.rs#L204) `create` · [`src/core/returned_paint.rs:220`](../../../src/core/returned_paint.rs#L220) `prepare_request` · [`src/core/returned_paint_calculations.rs:21`](../../../src/core/returned_paint_calculations.rs#L21) `returned_paint_has_minimum_values_per_usage` · [`src/http/handlers/admin/production_maps/queue_action_completion_support.rs:10`](../../../src/http/handlers/admin/production_maps/queue_action_completion_support.rs#L10) `prepare_returned_paint_report` · [`src/http/handlers/admin/production_maps/astatka.rs:74`](../../../src/http/handlers/admin/production_maps/astatka.rs#L74) `production_map_bosma_astatka`
- **V2** [`lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart:8`](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L8) `submitReturnedPaint`
- **Saqlash** [`src/db/postgres_returned_paint.rs:292`](../../../src/db/postgres_returned_paint.rs#L292) `insert_returned_paint_request_tx`
- **Tekshiruv** **ERP** [`aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it`:58](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L58) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/paint.md#br-paint-001) · [Iz](../trace/paint.md#br-paint-001)
- **O‘zgarish ta’siri** [BR-PAINT-002](../rules/paint.md#br-paint-002) Bo‘yoq va spirt sarfini hisoblash · [BR-PAINT-004](../rules/paint.md#br-paint-004) Bo‘yoqchi hisobotni yakunlashi · [BR-HISTORY-009](../rules/history.md#br-history-009) Bosma astatka · [BR-RUN-007](../rules/run.md#br-run-007) Finish / Complete

## BR-PAINT-002

**Bo‘yoq va spirt sarfini hisoblash** — sof sarf bilan qaytgan jami kg ni ajratish. **VERIFIED** · ERP + V2

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`brigader`](../roles/brigader.md), [`admin`](../roles/admin.md), [`boyoqchi`](../roles/boyoqchi.md)
- **Kirish** [`POST /v1/mobile/returned-paint/requests`](../http/part-17.md#api-406) · [`POST /v1/mobile/returned-paint/requests/complete`](../http/part-17.md#api-407) · [`POST /v1/mobile/admin/production-maps/queue-action`](../http/part-06.md#api-140) · [`POST /v1/mobile/admin/production-maps/bosma-astatka`](../http/part-04.md#api-073)
- **Shart va natija** Rasxot va astatka alohida. colors ichidagi Mix nomi yoki mix yorlig‘i 70% bo‘yoq va 30% spirt. Qolgan rang bo‘yoq, solvents to‘liq spirt. Har bir yakun rasxotdan astatkani ayiradi.
- **Rad va istisno** lacquers sof ikki hisobga kirmaydi, lekin astatka jami barcha qiymatlarni qo‘shadi. Manfiy yakun, noma’lum tur, bo‘sh qiymat yoki aniqlik chegarasidan tashqari son rad. Kirish 11, saqlash 12 kasr xonasigacha.
- **Ta’sir va saqlanadigan holat** Hisob NUMERIC ustunlarga tushadi. Queue completed uchun jami 0 odatda None, complete_without_output da 0 qolishi mumkin. Kutayotgan rasmda jami yo‘q. V2 double va ERP DecimalAmount farqi chegarada tekshiriladi.
- **ERP** [`src/core/returned_paint_calculations.rs:80`](../../../src/core/returned_paint_calculations.rs#L80) `returned_paint_astatka_total` · [`src/core/returned_paint_calculations.rs:93`](../../../src/core/returned_paint_calculations.rs#L93) `calculate_returned_paint` · [`src/core/returned_paint_calculations.rs:169`](../../../src/core/returned_paint_calculations.rs#L169) `DecimalAmount` · [`src/core/returned_paint_calculations.rs:371`](../../../src/core/returned_paint_calculations.rs#L371) `normalize_items` · [`src/http/handlers/admin/production_maps/queue_action_completion_support.rs:53`](../../../src/http/handlers/admin/production_maps/queue_action_completion_support.rs#L53) `effective_return_ink_kg`
- **V2** [`lib/src/features/boyoqchi/models/returned_paint_models.dart:41`](../../../../accord_mobile_v2/lib/src/features/boyoqchi/models/returned_paint_models.dart#L41) `returnedPaintAstatkaTotal`
- **Saqlash** [`src/db/postgres_returned_paint.rs:90`](../../../src/db/postgres_returned_paint.rs#L90) `complete`
- **Tekshiruv** **ERP** [`rasxot_and_astatka_stay_separate`:6](../../../src/core/returned_paint_inline_tests.rs#L6) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/paint.md#br-paint-002) · [Iz](../trace/paint.md#br-paint-002)
- **O‘zgarish ta’siri** [BR-CALC-005](../rules/calc.md#br-calc-005) Yakun metrikalarini tekshirish · [BR-PAINT-001](../rules/paint.md#br-paint-001) Qaytarilgan bo‘yoq so‘rovini berish · [BR-PAINT-004](../rules/paint.md#br-paint-004) Bo‘yoqchi hisobotni yakunlashi · [BR-CLOSE-007](../rules/close.md#br-close-007) Bosmada yechilgan rulon hisobini yopish

## BR-PAINT-003

**Rasm yuklash, olish va o‘chirish** — tasvirni tegishli orderga bog‘lash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`brigader`](../roles/brigader.md), [`admin`](../roles/admin.md), [`boyoqchi`](../roles/boyoqchi.md)
- **Kirish** [`POST /v1/mobile/returned-paint/images`](../http/part-17.md#api-403) · [`GET /v1/mobile/returned-paint/images/view`](../http/part-17.md#api-404) · [`DELETE /v1/mobile/returned-paint/images`](../http/part-17.md#api-402)
- **Shart va natija** Create huquqi bilan 1 baytdan 6 MiB gacha JPEG, PNG, WebP, HEIC yoki HEIF. Order, apparatus, owner_ref mos bo‘lsa hisobotga qo‘shiladi. Tasvirni egasi yoki Read egasi ko‘radi.
- **Rad va istisno** Create bilan ham yot yoki so‘rovga bog‘langan rasmni o‘chirib bo‘lmaydi. Bo‘sh ID rad. Owner tekshiruvi ref bilan, rollararo bir xil ref noyobligi noma’lum.
- **Ta’sir va saqlanadigan holat** Rasm alohida ID va mazmun bilan saqlanadi. Hisobot rad etilganda oldingi upload avtomatik o‘chishi ko‘rinmadi. Training uchun V2 boshqa yo‘l tanlaydi. So‘rovdagi image_id tashqi kaliti ON DELETE RESTRICT bilan himoyalangan.
- **ERP** [`src/http/handlers/returned_paint.rs:103`](../../../src/http/handlers/returned_paint.rs#L103) `images` · [`src/http/handlers/returned_paint.rs:164`](../../../src/http/handlers/returned_paint.rs#L164) `image_view` · [`src/core/returned_paint.rs:318`](../../../src/core/returned_paint.rs#L318) `save_image` · [`src/core/returned_paint.rs:374`](../../../src/core/returned_paint.rs#L374) `delete_image`
- **V2** [`lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart:70`](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L70) `uploadReturnedPaintImage` · [`lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart:129`](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L129) `deleteReturnedPaintImage`
- **Saqlash** [`src/db/postgres_returned_paint.rs:125`](../../../src/db/postgres_returned_paint.rs#L125) `save_image` · [`src/db/postgres_returned_paint.rs:166`](../../../src/db/postgres_returned_paint.rs#L166) `delete_image` · [`migrations/postgres/0010_returned_paint_image_workflow.sql:49`](../../../migrations/postgres/0010_returned_paint_image_workflow.sql#L49) `mini_returned_paint_requests_image_fk`
- **Tekshiruv** **ERP** [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once`:132](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L132) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/paint.md#br-paint-003) · [Iz](../trace/paint.md#br-paint-003)
- **O‘zgarish ta’siri** [BR-PAINT-001](../rules/paint.md#br-paint-001) Qaytarilgan bo‘yoq so‘rovini berish · [BR-TRAIN-001](../rules/train.md#br-train-001) O‘quv rejimini apparatga ulash

## BR-PAINT-004

**Bo‘yoqchi hisobotni yakunlashi** — kutilayotgan bitta yozuvni to‘ldirish. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`boyoqchi`](../roles/boyoqchi.md)
- **Kirish** [`GET /v1/mobile/returned-paint/requests`](../http/part-17.md#api-405) · [`POST /v1/mobile/returned-paint/requests/complete`](../http/part-17.md#api-407)
- **Shart va natija** ReturnedPaintRequestRead ikkala yo‘lga yetadi. target_role boyoqchi ro‘yxati vaqt va ID bo‘yicha teskari, limit 1–100. request_id va to‘liq normallashgan qiymatlar → waiting dan completed.
- **Rad va istisno** Noma’lum ID, chala yoki manfiy hisob rad. Qayta kelgan valid qiymatlar eski completed ni almashtirmaydi. Muayyan bo‘yoqchi ref bo‘yicha SQL filtri yo‘q.
- **Ta’sir va saqlanadigan holat** UPDATE faqat waiting holatida. So‘ng ID bo‘yicha qayta o‘qiladi. Parallel ikkinchi javob saqlangan birinchi qiymatlarni berishi mumkin. Dastlabki operator va rasm saqlanadi.
- **ERP** [`src/core/authz_catalog.rs:168`](../../../src/core/authz_catalog.rs#L168) `Capability::ReturnedPaintRequestRead` · [`src/http/handlers/returned_paint.rs:60`](../../../src/http/handlers/returned_paint.rs#L60) `requests` · [`src/http/handlers/returned_paint.rs:80`](../../../src/http/handlers/returned_paint.rs#L80) `complete_request` · [`src/core/returned_paint.rs:302`](../../../src/core/returned_paint.rs#L302) `complete`
- **V2** [`lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart:157`](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L157) `completeReturnedPaint` · [`lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart:249`](../../../../accord_mobile_v2/lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart#L249) `boyoqchiReturnedPaintRequests`
- **Saqlash** [`src/db/postgres_returned_paint.rs:40`](../../../src/db/postgres_returned_paint.rs#L40) `list` · [`src/db/postgres_returned_paint.rs:76`](../../../src/db/postgres_returned_paint.rs#L76) `complete` · [`src/db/postgres_returned_paint.rs:101`](../../../src/db/postgres_returned_paint.rs#L101) `complete`
- **Tekshiruv** **ERP** [`image_only_report_waits_for_boyoqchi_and_completes_same_record_once`:132](../../../src/http/admin_route_tests/boyoqchi_returned_paint.rs#L132) · o‘tdi [E04](../test-runs.md#e04). [Testlar va yetishmagan ssenariy](../coverage/paint.md#br-paint-004) · [Iz](../trace/paint.md#br-paint-004)
- **O‘zgarish ta’siri** [BR-PAINT-001](../rules/paint.md#br-paint-001) Qaytarilgan bo‘yoq so‘rovini berish · [BR-PAINT-002](../rules/paint.md#br-paint-002) Bo‘yoq va spirt sarfini hisoblash

## BR-PAINT-005

**Bo‘yoq qoralamasini tiklash** — qayta kirishda maydon va rasmni yo‘qotmaslik. **VERIFIED** · V2

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`boyoqchi`](../roles/boyoqchi.md)
- **Shart va natija** V2 ishchi uchun actorRef, orderId va apparatus, bo‘yoqchi uchun actorRef va requestId kaliti. Yuklanganda maydonlar, tanlangan bo‘lim, rasm va dinamik yorliqlar tiklanadi.
- **Rad va istisno** Boshqa doira boshqa kalit oladi. Eski dinamik maydonlar ko‘chiriladi. Kalitda alohida server manzili yo‘q.
- **Ta’sir va saqlanadigan holat** Mahalliy saqlash. clear qoralamani tozalaydi, ERP yozuvini o‘chirmaydi. Flush va app yopilishi orasidagi uzilish kafolati noma’lum.
- **V2** [`lib/src/features/boyoqchi/state/returned_paint_draft_store.dart:108`](../../../../accord_mobile_v2/lib/src/features/boyoqchi/state/returned_paint_draft_store.dart#L108) `load` · [`lib/src/features/boyoqchi/state/returned_paint_draft_store.dart:191`](../../../../accord_mobile_v2/lib/src/features/boyoqchi/state/returned_paint_draft_store.dart#L191) `clear` · [`lib/src/features/boyoqchi/state/returned_paint_draft_store.dart:271`](../../../../accord_mobile_v2/lib/src/features/boyoqchi/state/returned_paint_draft_store.dart#L271) `returnedPaintWorkerDraftScope`
- **Tekshiruv** **V2** [`returned paint draft restores named fields, tab and image`:13](../../../../accord_mobile_v2/test/returned_paint_draft_store_test.dart#L13) · o‘tdi [V02](../test-runs.md#v02). [Testlar va yetishmagan ssenariy](../coverage/paint.md#br-paint-005) · [Iz](../trace/paint.md#br-paint-005)
- **O‘zgarish ta’siri** [BR-PAINT-001](../rules/paint.md#br-paint-001) Qaytarilgan bo‘yoq so‘rovini berish · [BR-PAINT-004](../rules/paint.md#br-paint-004) Bo‘yoqchi hisobotni yakunlashi
