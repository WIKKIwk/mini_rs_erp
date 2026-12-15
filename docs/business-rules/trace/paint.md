# Bo‘yoq qaytarish · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-paint) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/paint.md) · [Kirish va SQL](../trace/paint.md) · [Sinovlar](../coverage/paint.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-PAINT-001

[BR-PAINT-001](../rules/paint.md#br-paint-001) Qaytarilgan bo‘yoq so‘rovini berish · ERP asosiy · [Test](../coverage/paint.md#br-paint-001)

- **Ijrochi va qaytarish** Alohida yuboruvchi va navbatni tugatuvchining kirish shartlari farq qiladi. Rasmli so‘rovni vakolatli bo‘yoqchi yakunlaydi. Yaratishni bekor qilish yo‘li ko‘rinmadi. [BR-PAINT-004](../rules/paint.md#br-paint-004).
- **Takror va parallel amal** Ikki mustaqil POST turli ID olishi mumkin. Queue kaliti bir xil bo‘lgandagi saqlashni mustaqil POST ga tatbiq qilib bo‘lmaydi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-406](../http/part-17.md#api-406) `POST /v1/mobile/returned-paint/requests` · [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action` · [API-073](../http/part-04.md#api-073) `POST /v1/mobile/admin/production-maps/bosma-astatka`
- **ERP tekshiruvi** [`Capability::ReturnedPaintRequestCreate`:162](../../../src/core/authz_catalog.rs#L162) · [`create`:204](../../../src/core/returned_paint.rs#L204) · [`prepare_request`:220](../../../src/core/returned_paint.rs#L220) · [`returned_paint_has_minimum_values_per_usage`:21](../../../src/core/returned_paint_calculations.rs#L21)
- **Tranzaksiya belgilari** [`ON CONFLICT`:315](../../../src/db/postgres_returned_paint.rs#L315)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_returned_paint_requests`](../db/part-11.md#db-143) | [`INSERT`:301](../../../src/db/postgres_returned_paint.rs#L301) |

**Boshqa murojaatlar** [BR-CALC-005](../rules/calc.md#br-calc-005) · [BR-PAINT-003](../rules/paint.md#br-paint-003) · [BR-PAINT-005](../rules/paint.md#br-paint-005) · [BR-TRAIN-005](../rules/train.md#br-train-005)

## BR-PAINT-002

[BR-PAINT-002](../rules/paint.md#br-paint-002) Bo‘yoq va spirt sarfini hisoblash · ERP + V2 · [Test](../coverage/paint.md#br-paint-002)

- **Ijrochi va qaytarish** Qiymatlarni ishchi yuborsa ham, bo‘yoqchi yakunlasa ham hisob kirish maydonlariga bog‘liq. Tugagan hisobni qayta yozish uchun [BR-PAINT-004](../rules/paint.md#br-paint-004) cheklovi amal qiladi.
- **Takror va parallel amal** Bir xil normallashgan sonlar bir xil hisoblanadi. Parallel natijalardan qaysi biri saqlanishini hisob funksiyasi belgilamaydi. Yakunlashda waiting sharti hal qiladi.
- **V2 konteksti** [`AppRoutes.boyoqchiAstatka`](../navigation.md#route-boyoqchiastatka)
- **V2 holati yoki taqdimot** [`returnedPaintAstatkaTotal`:41](../../../../accord_mobile_v2/lib/src/features/boyoqchi/models/returned_paint_models.dart#L41)
- **So‘rov va qabul** [API-406](../http/part-17.md#api-406) `POST /v1/mobile/returned-paint/requests` · [API-407](../http/part-17.md#api-407) `POST /v1/mobile/returned-paint/requests/complete` · [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action` · [API-073](../http/part-04.md#api-073) `POST /v1/mobile/admin/production-maps/bosma-astatka`
- **ERP tekshiruvi** [`returned_paint_astatka_total`:80](../../../src/core/returned_paint_calculations.rs#L80) · [`calculate_returned_paint`:93](../../../src/core/returned_paint_calculations.rs#L93) · [`DecimalAmount`:169](../../../src/core/returned_paint_calculations.rs#L169) · [`normalize_items`:371](../../../src/core/returned_paint_calculations.rs#L371)
- **Tranzaksiya belgilari** [`BEGIN`:86](../../../src/db/postgres_returned_paint.rs#L86) · [`COMMIT`:119](../../../src/db/postgres_returned_paint.rs#L119)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_returned_paint_requests`](../db/part-11.md#db-143) | [`UPDATE`:90](../../../src/db/postgres_returned_paint.rs#L90) |

## BR-PAINT-003

[BR-PAINT-003](../rules/paint.md#br-paint-003) Rasm yuklash, olish va o‘chirish · ERP asosiy · [Test](../coverage/paint.md#br-paint-003)

- **Ijrochi va qaytarish** Ko‘rish ruxsati rasmni o‘chirishga yetmaydi. Egasi bog‘lanmagan rasmni o‘chirishi mumkin. Boshqa shaxsga ko‘chirish topilmadi.
- **Takror va parallel amal** Har upload alohida ID oladi. Bir vaqtning o‘zida bog‘lash va o‘chirishda saqlangan so‘rovning tashqi kaliti rasmni himoyalaydi. Bog‘lanmay qolgan faylni tozalash vaqti noma’lum.
- **V2 konteksti** [`AppRoutes.boyoqchiAstatka`](../navigation.md#route-boyoqchiastatka)
- **So‘rov va qabul** [API-403](../http/part-17.md#api-403) `POST /v1/mobile/returned-paint/images` · [API-404](../http/part-17.md#api-404) `GET /v1/mobile/returned-paint/images/view` · [API-402](../http/part-17.md#api-402) `DELETE /v1/mobile/returned-paint/images`
- **ERP tekshiruvi** [`save_image`:318](../../../src/core/returned_paint.rs#L318) · [`delete_image`:374](../../../src/core/returned_paint.rs#L374)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_returned_paint_images`](../db/part-11.md#db-142) | [`INSERT`:130](../../../src/db/postgres_returned_paint.rs#L130) · [`DELETE`:172](../../../src/db/postgres_returned_paint.rs#L172) |
| [`mini_returned_paint_requests`](../db/part-11.md#db-143) | [`SELECT`:177](../../../src/db/postgres_returned_paint.rs#L177) |

**Boshqa murojaatlar** [BR-TRAIN-008](../rules/train.md#br-train-008)

## BR-PAINT-004

[BR-PAINT-004](../rules/paint.md#br-paint-004) Bo‘yoqchi hisobotni yakunlashi · ERP asosiy · [Test](../coverage/paint.md#br-paint-004)

- **Ijrochi va qaytarish** Huquqi bor boshqa bo‘yoqchi kutayotgan so‘rovni yakunlashi mumkin. Operator va tasvir saqlanadi. Completed → waiting o‘tishi topilmadi.
- **Takror va parallel amal** Ikki turli yaroqli hisobotda faqat waiting shartidan o‘tgan UPDATE ta’sir qiladi. Qayta o‘qilgan qiymat bilan yuborilgan qiymat tengligini javobning o‘zi kafolatlamaydi.
- **V2 konteksti** [`AppRoutes.boyoqchiHome`](../navigation.md#route-boyoqchihome) · [`AppRoutes.boyoqchiAstatka`](../navigation.md#route-boyoqchiastatka)
- **So‘rov va qabul** [API-405](../http/part-17.md#api-405) `GET /v1/mobile/returned-paint/requests` · [API-407](../http/part-17.md#api-407) `POST /v1/mobile/returned-paint/requests/complete`
- **ERP tekshiruvi** [`Capability::ReturnedPaintRequestRead`:168](../../../src/core/authz_catalog.rs#L168) · [`complete`:302](../../../src/core/returned_paint.rs#L302)
- **Tranzaksiya belgilari** [`BEGIN`:86](../../../src/db/postgres_returned_paint.rs#L86) · [`COMMIT`:119](../../../src/db/postgres_returned_paint.rs#L119)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_returned_paint_images`](../db/part-11.md#db-142) | [`SELECT`:62](../../../src/db/postgres_returned_paint.rs#L62) |
| [`mini_returned_paint_requests`](../db/part-11.md#db-143) | [`SELECT`:61](../../../src/db/postgres_returned_paint.rs#L61) · [`UPDATE`:90](../../../src/db/postgres_returned_paint.rs#L90) |

**Boshqa murojaatlar** [BR-PAINT-005](../rules/paint.md#br-paint-005)

## BR-PAINT-005

[BR-PAINT-005](../rules/paint.md#br-paint-005) Bo‘yoq qoralamasini tiklash · V2 · [Test](../coverage/paint.md#br-paint-005)

- **Ijrochi va qaytarish** Boshqa actorRef boshqa qoralamani oladi. Clear faqat shu mahalliy kalitni tozalaydi. ERP dagi kutayotgan so‘rov saqlanadi. [BR-PAINT-004](../rules/paint.md#br-paint-004).
- **Takror va parallel amal** Bitta kalitga ikki tahrir bo‘yicha versiya orqali kelishuv ko‘rinmadi. Qayta ochish oxirgi saqlangan qiymatga bog‘liq. Qurilmalararo tiklash isbotlanmagan.
- **V2 konteksti** [`AppRoutes.boyoqchiAstatka`](../navigation.md#route-boyoqchiastatka)
- **V2 holati yoki taqdimot** [`load`:108](../../../../accord_mobile_v2/lib/src/features/boyoqchi/state/returned_paint_draft_store.dart#L108) · [`clear`:191](../../../../accord_mobile_v2/lib/src/features/boyoqchi/state/returned_paint_draft_store.dart#L191) · [`returnedPaintWorkerDraftScope`:271](../../../../accord_mobile_v2/lib/src/features/boyoqchi/state/returned_paint_draft_store.dart#L271)
- **Kirish** Mustaqil HTTP yo‘li ajratilmadi.
