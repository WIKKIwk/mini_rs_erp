# Retsept va reja · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-formula) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/formula.md) · [Kirish va SQL](../trace/formula.md) · [Sinovlar](../coverage/formula.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-FORMULA-001

[BR-FORMULA-001](../rules/formula.md#br-formula-001) Retsept kutubxonasi va buyurtma doirasi · ERP asosiy · [Test](../coverage/formula.md#br-formula-001)

- **Ijrochi va qaytarish** Buyurtma orqali foydalanish va master kutubxonasidagi yozuvni ko‘rish alohida. Boshqa masterga o‘tishda doira yangilanadi. Ro‘yxat olish retseptni orderga mahkamlamaydi.
- **Takror va parallel amal** Bir egaga tegishli yangilanish oqimi ketma-ketligini yo‘qotsa to‘liq ma’lumot olinadi. Ikki tabda eski nusxani qoldirish yangi yozuv borligini inkor etmaydi.
- **V2 konteksti** [`AppRoutes.preparationFormulas`](../navigation.md#route-preparationformulas)
- **V2 holati yoki taqdimot** [`PreparationFormulaLibraryStore`:16](../../../../accord_mobile_v2/lib/src/features/preparation/state/preparation_formula_library_store.dart#L16)
- **So‘rov va qabul** [API-273](../http/part-12.md#api-273) `GET /v1/mobile/preparation/formula-orders` · [API-272](../http/part-12.md#api-272) `GET /v1/mobile/preparation/formula-catalog` · [API-274](../http/part-12.md#api-274) `GET /v1/mobile/preparation/formula-sets` · [API-276](../http/part-12.md#api-276) `GET /v1/mobile/preparation/formula-variants` · [API-286](../http/part-12.md#api-286) `GET /v1/mobile/preparation/formulas/live`
- **V2 yo‘li tasdiqlanmagan** [API-273](../http/part-12.md#api-273)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_calculate_materials`](../db/part-02.md#db-015) | [`SELECT`:89](../../../src/db/postgres_preparation/formula_catalog.rs#L89) |
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:53](../../../src/db/postgres_preparation/formula_orders.rs#L53) |
| [`mini_order_products`](../db/part-05.md#db-056) | [`SELECT`:20](../../../src/db/postgres_preparation/formula_orders.rs#L20) |
| [`mini_preparation_formula_sets`](../db/part-06.md#db-073) | [`SELECT`:71](../../../src/db/postgres_preparation/formula_sets.rs#L71) |
| [`mini_preparation_formula_variants`](../db/part-06.md#db-074) | [`SELECT`:15](../../../src/db/postgres_preparation/formula_orders.rs#L15) |
| [`mini_preparation_formulas`](../db/part-06.md#db-075) | [`SELECT`:14](../../../src/db/postgres_preparation/formula_orders.rs#L14) |
| [`mini_preparation_material_responsibilities`](../db/part-06.md#db-076) | [`SELECT`:16](../../../src/db/postgres_preparation/formula_orders.rs#L16) |
| [`mini_preparation_order_formula_exclusions`](../db/part-07.md#db-080) | [`SELECT`:95](../../../src/db/postgres_preparation/formula_catalog.rs#L95) |
| [`mini_preparation_order_formula_selections`](../db/part-07.md#db-081) | [`SELECT`:29](../../../src/db/postgres_preparation/formula_catalog.rs#L29) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:13](../../../src/db/postgres_preparation/formula_orders.rs#L13) |
| [`mini_quick_order_templates`](../db/part-10.md#db-129) | [`SELECT`:33](../../../src/db/postgres_preparation/formula_orders.rs#L33) |

**Boshqa murojaatlar** [BR-HISTORY-006](../rules/history.md#br-history-006) · [BR-CUT-001](../rules/cut.md#br-cut-001)

## BR-FORMULA-002

[BR-FORMULA-002](../rules/formula.md#br-formula-002) Shnek tarkibini yozish va o‘chirish · ERP asosiy · [Test](../coverage/formula.md#br-formula-002)

- **Ijrochi va qaytarish** Shnekni tahrir qiluvchi doira katalog, aniq order yoki eski saved yozuv bo‘lishi mumkin. O‘chirish ham o‘sha egaga va tanlangan doiraga bog‘liq. Tayyor rulon tarixini qaytarmaydi.
- **Takror va parallel amal** Retsept egasiga advisory lock olinadi. Shu egadagi yozuvlar tartiblanadi. Bir xil mazmunni qayta jo‘natish yangi retsept tarixiga qanday tushishini saved va order tarmoqlarida alohida tekshirish zarur.
- **V2 konteksti** [`AppRoutes.preparationFormulas`](../navigation.md#route-preparationformulas)
- **So‘rov va qabul** [API-284](../http/part-12.md#api-284) `GET /v1/mobile/preparation/formulas` · [API-285](../http/part-12.md#api-285) `POST /v1/mobile/preparation/formulas` · [API-283](../http/part-12.md#api-283) `DELETE /v1/mobile/preparation/formulas` · [API-288](../http/part-12.md#api-288) `GET /v1/mobile/preparation/formulas/saved` · [API-289](../http/part-13.md#api-289) `PATCH /v1/mobile/preparation/formulas/saved` · [API-287](../http/part-12.md#api-287) `DELETE /v1/mobile/preparation/formulas/saved`
- **ERP tekshiruvi** [`normalized_lines`:183](../../../src/core/preparation_parts/formula_variant_target.rs#L183)
- **Tranzaksiya belgilari** [`COMMIT`:186](../../../src/db/postgres_preparation_parts/consume.rs#L186) · [`ON CONFLICT`:195](../../../src/db/postgres_preparation_parts/consume.rs#L195) · [`BEGIN`:53](../../../src/db/postgres_preparation/saved_formulas.rs#L53) · [`PG_ADVISORY_XACT_LOCK`:58](../../../src/db/postgres_preparation/saved_formulas.rs#L58)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_formulas`](../db/part-06.md#db-075) | [`INSERT`:191](../../../src/db/postgres_preparation_parts/consume.rs#L191) · [`SELECT`:193](../../../src/db/postgres_preparation_parts/consume.rs#L193) · [`DELETE`:311](../../../src/db/postgres_preparation_parts/consume.rs#L311) · [`UPDATE`:81](../../../src/db/postgres_preparation/saved_formulas.rs#L81) |

**Boshqa murojaatlar** [BR-PREP-008](../rules/prep.md#br-prep-008) · [BR-PREP-014](../rules/prep.md#br-prep-014) · [BR-CUT-002](../rules/cut.md#br-cut-002)

## BR-FORMULA-003

[BR-FORMULA-003](../rules/formula.md#br-formula-003) Komplekt va variantni nomlash · ERP asosiy · [Test](../coverage/formula.md#br-formula-003)

- **Ijrochi va qaytarish** Komplekt nomi owner_ref va set_id bilan, variant nomi order bo‘lsa shu tanlov bilan cheklanadi. Avvalgi nomni tiklash ham yangi nomlash amali.
- **Takror va parallel amal** Variant yaratish egaga qulf oladi. Takrorda request_name, yo‘q bo‘lsa joriy nom solishtiriladi. Komplekt nomi uchun alohida UPDATE bor. Bu tarmoqda kutilgan versiya tekshiruvi ko‘rinmadi.
- **V2 konteksti** [`AppRoutes.preparationFormulas`](../navigation.md#route-preparationformulas)
- **So‘rov va qabul** [API-275](../http/part-12.md#api-275) `PATCH /v1/mobile/preparation/formula-sets` · [API-278](../http/part-12.md#api-278) `POST /v1/mobile/preparation/formula-variants` · [API-277](../http/part-12.md#api-277) `PATCH /v1/mobile/preparation/formula-variants`
- **ERP tekshiruvi** [`normalize_variant_name`:14](../../../src/core/preparation_parts/formula_variant_target.rs#L14) · [`normalized`:133](../../../src/core/preparation_parts/formula_variant_target.rs#L133)
- **Tranzaksiya belgilari** [`COMMIT`:108](../../../src/db/postgres_preparation/formula_variants.rs#L108) · [`Retsept egasiga advisory lock`:12](../../../src/db/postgres_preparation/formula_shares.rs#L12)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_formula_sets`](../db/part-06.md#db-073) | [`UPDATE`:97](../../../src/db/postgres_preparation/formula_sets.rs#L97) |
| [`mini_preparation_formula_variants`](../db/part-06.md#db-074) | [`SELECT`:82](../../../src/db/postgres_preparation/formula_variants.rs#L82) · [`INSERT`:100](../../../src/db/postgres_preparation/formula_variants.rs#L100) · [`UPDATE`:214](../../../src/db/postgres_preparation/formula_variant_orders.rs#L214) |
| [`mini_preparation_order_formula_exclusions`](../db/part-07.md#db-080) | [`SELECT`:192](../../../src/db/postgres_preparation/formula_variant_orders.rs#L192) |
| [`mini_preparation_order_formula_selections`](../db/part-07.md#db-081) | [`SELECT`:185](../../../src/db/postgres_preparation/formula_variant_orders.rs#L185) · [`UPDATE`:236](../../../src/db/postgres_preparation/formula_variant_orders.rs#L236) |

## BR-FORMULA-004

[BR-FORMULA-004](../rules/formula.md#br-formula-004) Variantni tanlash va orderdan olib tashlash · ERP asosiy · [Test](../coverage/formula.md#br-formula-004)

- **Ijrochi va qaytarish** Master o‘z orderidagi variantni yashirishi mumkin. Shu mahsulotdagi boshqa order yoki egaga exclusion yoyilmaydi. Ko‘rinishni qaytarish [BR-FORMULA-006](../rules/formula.md#br-formula-006) dagi qayta foydalanish yo‘li bilan bog‘liq.
- **Takror va parallel amal** Yangi revision faqat avvalgi tanlov pinned bo‘lmasa o‘rnini oladi. recipe_key berilib mos kelmasa commit bo‘lmaydi. Takror exclusion yozish dublikatni ko‘paytirmaydi.
- **V2 konteksti** [`AppRoutes.preparationFormulas`](../navigation.md#route-preparationformulas)
- **So‘rov va qabul** [API-281](../http/part-12.md#api-281) `POST /v1/mobile/preparation/formula-variants/order` · [API-280](../http/part-12.md#api-280) `DELETE /v1/mobile/preparation/formula-variants/order` · [API-276](../http/part-12.md#api-276) `GET /v1/mobile/preparation/formula-variants`
- **Tranzaksiya belgilari** [`COMMIT`:157](../../../src/db/postgres_preparation/formula_variant_orders.rs#L157) · [`ON CONFLICT`:278](../../../src/db/postgres_preparation/formula_variant_orders.rs#L278) · [`Retsept egasiga advisory lock`:12](../../../src/db/postgres_preparation/formula_shares.rs#L12)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_formula_revisions`](../db/part-06.md#db-072) | [`SELECT`:145](../../../src/db/postgres_preparation/formula_variant_orders.rs#L145) |
| [`mini_preparation_formula_variants`](../db/part-06.md#db-074) | [`SELECT`:179](../../../src/db/postgres_preparation/formula_revisions.rs#L179) |
| [`mini_preparation_order_formula_exclusions`](../db/part-07.md#db-080) | [`INSERT`:276](../../../src/db/postgres_preparation/formula_variant_orders.rs#L276) · [`SELECT`:356](../../../src/db/postgres_preparation/formula_variant_orders.rs#L356) |
| [`mini_preparation_order_formula_selections`](../db/part-07.md#db-081) | [`INSERT`:195](../../../src/db/postgres_preparation/formula_revisions.rs#L195) |

**Boshqa murojaatlar** [BR-FORMULA-001](../rules/formula.md#br-formula-001) · [BR-FORMULA-003](../rules/formula.md#br-formula-003)

## BR-FORMULA-005

[BR-FORMULA-005](../rules/formula.md#br-formula-005) Shnek ulushi va qo‘shimchalarni taqsimlash · ERP asosiy · [Test](../coverage/formula.md#br-formula-005)

- **Ijrochi va qaytarish** Katalogga umumiy qiymat yozish va orderdagi pinned retsept ikki nishon. Bir order qo‘shimchasini olib tashlash master kutubxonasidagi barcha variantlarni o‘chirmaydi.
- **Takror va parallel amal** Yozuvlar egaga qulf bilan ketma-ketlashadi. Ayni shnek ro‘yxati yana o‘qiladi. To‘plami o‘zgargan eski so‘rov rad. Tarkib bir xil qolib faqat foizlar o‘zgarsa alohida mijoz versiyasi kafolati topilmadi.
- **V2 konteksti** [`AppRoutes.preparationFormulas`](../navigation.md#route-preparationformulas)
- **So‘rov va qabul** [API-291](../http/part-13.md#api-291) `PATCH /v1/mobile/preparation/formulas/shares` · [API-290](../http/part-13.md#api-290) `PATCH /v1/mobile/preparation/formulas/saved/shares` · [API-279](../http/part-12.md#api-279) `PATCH /v1/mobile/preparation/formula-variants/additives`
- **ERP tekshiruvi** [`normalized`:73](../../../src/core/preparation_parts/formula_variant_target.rs#L73) · [`normalized`:102](../../../src/core/preparation_parts/formula_variant_target.rs#L102)
- **Tranzaksiya belgilari** [`COMMIT`:62](../../../src/db/postgres_preparation/formula_shares.rs#L62) · [`FOR UPDATE`:68](../../../src/db/postgres_preparation/formula_shares.rs#L68) · [`Retsept egasiga advisory lock`:12](../../../src/db/postgres_preparation/formula_shares.rs#L12)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_formula_variants`](../db/part-06.md#db-074) | [`UPDATE`:86](../../../src/db/postgres_preparation/order_formula_contents.rs#L86) |
| [`mini_preparation_formulas`](../db/part-06.md#db-075) | [`SELECT`:67](../../../src/db/postgres_preparation/formula_shares.rs#L67) · [`UPDATE`:88](../../../src/db/postgres_preparation/formula_shares.rs#L88) |

**Boshqa murojaatlar** [BR-PREP-014](../rules/prep.md#br-prep-014)

## BR-FORMULA-006

[BR-FORMULA-006](../rules/formula.md#br-formula-006) Boshqa retseptdan foydalanish · ERP asosiy · [Test](../coverage/formula.md#br-formula-006)

- **Ijrochi va qaytarish** Manba va nishon joriy master doirasida. Boshqa egadagi bir xil kod yetarli emas. Orderda qayta foydalanish exclusion ni tiklashi mumkin, manba retseptini yo‘q qilmaydi.
- **Takror va parallel amal** Kalit nishon mahsulot, material va manba variantdan olinadi. Mavjud nusxa, tarix yoki tanlov avval tekshiriladi. Egaga qulf boshqa foydalanuvchining ma’lumotini ulashmaydi.
- **V2 konteksti** [`AppRoutes.preparationFormulas`](../navigation.md#route-preparationformulas)
- **So‘rov va qabul** [API-282](../http/part-12.md#api-282) `POST /v1/mobile/preparation/formula-variants/reuse` · [API-272](../http/part-12.md#api-272) `GET /v1/mobile/preparation/formula-catalog`
- **Tranzaksiya belgilari** [`COMMIT`:82](../../../src/db/postgres_preparation/formula_variant_reuse.rs#L82) · [`Retsept egasiga advisory lock`:12](../../../src/db/postgres_preparation/formula_shares.rs#L12)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_preparation_formula_variants`](../db/part-06.md#db-074) | [`SELECT`:21](../../../src/db/postgres_preparation/formula_variant_reuse.rs#L21) · [`INSERT`:213](../../../src/db/postgres_preparation/formula_variant_reuse.rs#L213) |
| [`mini_preparation_formulas`](../db/part-06.md#db-075) | [`SELECT`:149](../../../src/db/postgres_preparation/formula_variant_reuse.rs#L149) · [`INSERT`:221](../../../src/db/postgres_preparation/formula_variant_reuse.rs#L221) |
| [`mini_preparation_order_formula_exclusions`](../db/part-07.md#db-080) | [`SELECT`:102](../../../src/db/postgres_preparation/formula_variant_reuse.rs#L102) · [`DELETE`:53](../../../src/db/postgres_preparation/formula_variant_orders.rs#L53) |
| [`mini_preparation_order_formula_selections`](../db/part-07.md#db-081) | [`SELECT`:97](../../../src/db/postgres_preparation/formula_variant_reuse.rs#L97) |

## BR-FORMULA-007

[BR-FORMULA-007](../rules/formula.md#br-formula-007) Retseptning hisobiy kg qiymatini ko‘rsatish · V2 · [Test](../coverage/formula.md#br-formula-007)

- **Ijrochi va qaytarish** Hisob tanlangan material va shnek tarkibiga tegishli. Ko‘rsatilgan kg sarf huquqini bermaydi. Saqlangan ombor miqdorini o‘zgartirish uchun [BR-PREP-014](../rules/prep.md#br-prep-014) alohida.
- **Takror va parallel amal** Ayni kirish tartibi bir xil natija beradi. Qoldiqlar teng bo‘lganda joylashuv almashsa oxirgi mikrokg boshqa qatorda ko‘rinishi mumkin. Formulani qayta olish ekranda yangi hisob beradi.
- **V2 konteksti** [`AppRoutes.preparationFormulas`](../navigation.md#route-preparationformulas)
- **V2 holati yoki taqdimot** [`preparationRecipeMasses`:100](../../../../accord_mobile_v2/lib/src/features/preparation/models/preparation_models.dart#L100) · [`_allocatePreparationMass`:135](../../../../accord_mobile_v2/lib/src/features/preparation/models/preparation_models.dart#L135) · [`preparationEstimatedKgDisplay`:179](../../../../accord_mobile_v2/lib/src/features/preparation/models/preparation_models.dart#L179) · [`_reload`:242](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_formula_screen.dart#L242)
- **Kirish** Mustaqil HTTP yo‘li ajratilmadi.

## BR-FORMULA-008

[BR-FORMULA-008](../rules/formula.md#br-formula-008) Rulon retseptini tarixga bog‘lash · ERP asosiy · [Test](../coverage/formula.md#br-formula-008)

- **Ijrochi va qaytarish** Rulonni chiqarayotgan master va tegishli order birga tekshiriladi. Keyin mas’ul o‘zgarishi eski snapshotni almashtirmaydi. Batch yangilanishi uchun saqlangan formula nazorati bor.
- **Takror va parallel amal** Snapshot egaga qulf bilan olinadi. Uning commitidan keyingi partiya yoki chop xatosi tanlovni avtomatik qaytarmaydi. Bir xil variant nomi boshqa revision yoki captured_at bilan farqlanishi mumkin.
- **V2 konteksti** [`AppRoutes.preparationFormulas`](../navigation.md#route-preparationformulas) · [`AppRoutes.preparationProduction`](../navigation.md#route-preparationproduction)
- **V2 holati yoki taqdimot** [`showPreparationFormulaDetails`:41](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_order_formula_screen.dart#L41)
- **So‘rov va qabul** [API-422](../http/part-18.md#api-422) `POST /v1/mobile/rps/batch/start` · [API-425](../http/part-18.md#api-425) `POST /v1/mobile/rps/batch/update`
- **ERP tekshiruvi** [`start`:20](../../../src/http/handlers/rps_batch.rs#L20) · [`normalize_material_batch_item`:25](../../../src/http/handlers/material_catalog.rs#L25) · [`normalize_material_batch_update_item`:56](../../../src/http/handlers/material_catalog.rs#L56)
- **Tranzaksiya belgilari** [`COMMIT`:69](../../../src/db/postgres_preparation/formula_print_snapshot.rs#L69) · [`Retsept egasiga advisory lock`:12](../../../src/db/postgres_preparation/formula_shares.rs#L12)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:36](../../../src/db/postgres_preparation/formula_print_snapshot.rs#L36) |
| [`mini_preparation_formula_revisions`](../db/part-06.md#db-072) | [`SELECT`:95](../../../src/db/postgres_preparation/formula_revisions.rs#L95) · [`INSERT`:107](../../../src/db/postgres_preparation/formula_revisions.rs#L107) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:28](../../../src/db/postgres_preparation/formula_print_snapshot.rs#L28) |

**Boshqa murojaatlar** [BR-FORMULA-002](../rules/formula.md#br-formula-002) · [BR-FORMULA-004](../rules/formula.md#br-formula-004)
