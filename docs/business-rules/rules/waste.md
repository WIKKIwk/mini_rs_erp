# Chiqindi

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-waste) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/waste.md) · [Kirish va SQL](../trace/waste.md) · [Sinovlar](../coverage/waste.md)

**Har bir karta uchun oxirgi tekshiruv** — ERP `7f4bea35`, V2 `ed74dd5c`. [To‘liq SHA va talqin](../README.md). Ishtirokchi roli har bir so‘rovni bajarish huquqini anglatmaydi. [Rol doirasi](../roles.md).

## BR-WASTE-001

**Kunlik chiqindini o‘qish** — shaxsning sanaga tegishli sarfini ko‘rsatish. **CONFLICT** · [C-04](../inconsistencies.md#c-04) · ERP + V2

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`tayyorlov_ishchisi`](../roles/tayyorlov_ishchisi.md)
- **Kirish** [`GET /v1/mobile/waste/daily`](../http/part-19.md#api-440)
- **Shart va natija** Aparatchi va ApparatusQueueRead → rol va ref bo‘yicha Asia/Tashkent sanasi [00:00, keyingi 00:00) dagi musbat kg. V2 tayyorlov ishchisiga ham yo‘l ochadi, handler faol ishchi uchun m qaytarishni biladi.
- **Rad va istisno** Oddiy bearer bilan tayyorlov ishchisini avvalgi router filtri 403 bilan to‘xtatadi. Sananing formati YYYY-MM-DD. Boshqa rolga handler ruxsati yo‘q.
- **Ta’sir va saqlanadigan holat** Faqat o‘qish. V2 mock bilan muvaffaqiyatli ochilishi real ERP ruxsatini isbotlamaydi.
- **ERP** [`src/http/router/mobile/brigader.rs:29`](../../../src/http/router/mobile/brigader.rs#L29) `enforce_scope` · [`src/http/router/mobile/brigader.rs:54`](../../../src/http/router/mobile/brigader.rs#L54) `allows_preparation_cutting` · [`src/http/handlers/waste.rs:252`](../../../src/http/handlers/waste.rs#L252) `daily` · [`src/http/handlers/waste.rs:273`](../../../src/http/handlers/waste.rs#L273) `daily`
- **V2** [`lib/src/app/access/route_access.dart:32`](../../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L32) `allows` · [`lib/src/core/api/waste/mobile_api_waste.dart:255`](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L255) `workerDailyWaste`
- **Saqlash** [`src/db/postgres_waste_bins/read.rs:286`](../../../src/db/postgres_waste_bins/read.rs#L286) `daily_entries`
- **Tekshiruv** [Tafovut](../inconsistencies.md#c-04). [Testlar va yetishmagan ssenariy](../coverage/waste.md#br-waste-001) · [Iz](../trace/waste.md#br-waste-001)
- **O‘zgarish ta’siri** [BR-ACCESS-005](../rules/access.md#br-access-005) Tayyorlov ishchisi yo‘llari · [BR-CUT-011](../rules/cut.md#br-cut-011) Bichim tarixi va kunlik ish

## BR-WASTE-002

**Quti va sikllarni ko‘rish** — xodimga tegishli doirani chegaralash. **CONFLICT** · [C-05](../inconsistencies.md#c-05) · ERP asosiy

- **Ishtirokchilar** [`chiqindi_qabulchi`](../roles/chiqindi_qabulchi.md), [`admin`](../roles/admin.md), [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md), [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md), [`metalayzer`](../roles/metalayzer.md), [`homashyo_rezkachi`](../roles/homashyo_rezkachi.md)
- **Kirish** [`GET /v1/mobile/waste/bins`](../http/part-18.md#api-427) · [`GET /v1/mobile/waste/bins/active`](../http/part-18.md#api-428) · [`GET /v1/mobile/waste/bins/detail`](../http/part-18.md#api-432) · [`GET /v1/mobile/waste/bins/history`](../http/part-19.md#api-433) · [`GET /v1/mobile/waste/warehouses`](../http/part-19.md#api-441)
- **Shart va natija** WasteReceive bilan qabulchi yoki AdminAccess bilan admin to‘liq ko‘radi. Operator uchun faol canonical apparat, biriktirish va rolga mos o‘qish huquqi kerak. Sikl va quti mos keladi.
- **Rad va istisno** Tarix va omborlar operatorga yopiq. Rezka masterini handler tanisa ham router waste yo‘llarini ochmaydi. V2 detail kodi apparat ID yubormaydi, operator scope uchun apparat talab qilinadi.
- **Ta’sir va saqlanadigan holat** Operator ro‘yxatida apparatus_ids berilmaydi. active joriy sikl va biriktirilmagan yozuvlarni beradi. O‘qish sikl ochmaydi.
- **ERP** [`src/http/handlers/waste.rs:146`](../../../src/http/handlers/waste.rs#L146) `can_inspect_all` · [`src/http/handlers/waste.rs:202`](../../../src/http/handlers/waste.rs#L202) `operator_scope` · [`src/http/handlers/waste.rs:234`](../../../src/http/handlers/waste.rs#L234) `operator_capability` · [`src/http/router/mobile/rezka_master.rs:77`](../../../src/http/router/mobile/rezka_master.rs#L77) `allows` · [`src/http/handlers/waste.rs:359`](../../../src/http/handlers/waste.rs#L359) `detail`
- **V2** [`lib/src/core/api/waste/mobile_api_waste.dart:285`](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L285) `wasteBinDetail`
- **Saqlash** [`src/db/postgres_waste_bins/read.rs:376`](../../../src/db/postgres_waste_bins/read.rs#L376) `list_with_scope` · [`src/db/postgres_waste_bins.rs:109`](../../../src/db/postgres_waste_bins.rs#L109) `operator_snapshot` · [`src/db/postgres_waste_bins/read.rs:9`](../../../src/db/postgres_waste_bins/read.rs#L9) `BINS` · [`src/db/postgres_waste_bins/read.rs:34`](../../../src/db/postgres_waste_bins/read.rs#L34) `CYCLES`
- **Tekshiruv** [Tafovut](../inconsistencies.md#c-05). [Testlar va yetishmagan ssenariy](../coverage/waste.md#br-waste-002) · [Iz](../trace/waste.md#br-waste-002)
- **O‘zgarish ta’siri** [BR-MACHINE-001](../rules/machine.md#br-machine-001) Uskuna doirasini olish · [BR-WASTE-004](../rules/waste.md#br-waste-004) Qutini uskunaga bog‘lash

## BR-WASTE-003

**Quti ochish va sozlash** — tara, og‘ish va apparat doirasini belgilash. **VERIFIED** · ERP asosiy

- **Ishtirokchilar** [`chiqindi_qabulchi`](../roles/chiqindi_qabulchi.md)
- **Kirish** [`GET /v1/mobile/waste/bins/options`](../http/part-19.md#api-434) · [`POST /v1/mobile/waste/bins/register`](../http/part-19.md#api-437) · [`POST /v1/mobile/waste/bins/configure`](../http/part-18.md#api-430)
- **Shart va natija** WasteReceive, nazorat belgisiz 1–120 belgili nom, 1–128 faol apparat. ID lar tartiblanib takrorlar olib tashlanadi. request_id yoki eski code → server raqam beradi. Tolerance berilmasa 0.5 kg.
- **Rad va istisno** Shu qabulchi va request_id bilan vazn yoki doira o‘zgarsa conflict. Joriy sikl bo‘lsa vazn yoki ruxsatni almashtirish bloklanadi. Legacy operators ro‘yxati parametr sifatida e’tiborsiz.
- **Ta’sir va saqlanadigan holat** Quti va bog‘lanishlar tranzaksiyada. V2 faqat apparatlarni so‘raydi. O‘zgarmagan sozlama dublikat yaratmaydi.
- **ERP** [`src/http/handlers/waste.rs:405`](../../../src/http/handlers/waste.rs#L405) `options` · [`src/http/handlers/waste.rs:434`](../../../src/http/handlers/waste.rs#L434) `register` · [`src/http/handlers/waste.rs:470`](../../../src/http/handlers/waste.rs#L470) `configure` · [`src/http/handlers/waste/operators.rs:250`](../../../src/http/handlers/waste/operators.rs#L250) `validate_apparatuses`
- **V2** [`lib/src/core/api/waste/mobile_api_waste.dart:300`](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L300) `registerWasteBin`
- **Saqlash** [`src/db/postgres_waste_bins/access.rs:12`](../../../src/db/postgres_waste_bins/access.rs#L12) `normalized` · [`src/db/postgres_waste_bins.rs:268`](../../../src/db/postgres_waste_bins.rs#L268) `register` · [`src/db/postgres_waste_bins.rs:332`](../../../src/db/postgres_waste_bins.rs#L332) `configure` · [`migrations/postgres/0213_waste_bin_generated_codes.sql:4`](../../../migrations/postgres/0213_waste_bin_generated_codes.sql#L4) `mini_waste_bin_code_seq` · [`src/db/postgres_waste_bins/access.rs:53`](../../../src/db/postgres_waste_bins/access.rs#L53) `write` · [`src/db/postgres_waste_bins.rs:285`](../../../src/db/postgres_waste_bins.rs#L285) `register` · [`src/db/postgres_waste_bins.rs:294`](../../../src/db/postgres_waste_bins.rs#L294) `register` · [`src/db/postgres_waste_bins.rs:303`](../../../src/db/postgres_waste_bins.rs#L303) `register`
- **Tekshiruv** **ERP** [`receiver_can_configure_bins_with_apparatuses_and_no_operator_selection`:119](../../../tests/waste_bin_options.rs#L119) · o‘tdi [E08](../test-runs.md#e08). [Testlar va yetishmagan ssenariy](../coverage/waste.md#br-waste-003) · [Iz](../trace/waste.md#br-waste-003)
- **O‘zgarish ta’siri** [BR-WASTE-004](../rules/waste.md#br-waste-004) Qutini uskunaga bog‘lash · [BR-WASTE-008](../rules/waste.md#br-waste-008) Chiqindi qabul qilish

## BR-WASTE-004

**Qutini uskunaga bog‘lash** — bitta ochiq siklni saqlash. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md), [`metalayzer`](../roles/metalayzer.md), [`homashyo_rezkachi`](../roles/homashyo_rezkachi.md)
- **Kirish** [`POST /v1/mobile/waste/bins/assign`](../http/part-18.md#api-429)
- **Shart va natija** ApparatusQueueManage, PreparationAccess, MetalayzerAccess yoki RawMaterialSplitAccess roliga mos bo‘lishi va apparat biriktirilishi kerak. Bo‘sh ruxsatli quti → open. O‘sha uskuna va ochiq sikl → o‘sha ID.
- **Rad va istisno** Boshqa apparat yoki sealed, received sikl → rad. Eski opened_by_role null va reset qilinmagan sikl alohida moslashadi. Masterga router cheklovi amal qiladi.
- **Ta’sir va saqlanadigan holat** Apparat va quti lock, ochgan shaxs saqlanadi. Qutiga bittadan faol, apparatga bittadan ochiq sikl unique. Ruxsatli boshqa ishchi mavjud ochiq siklni olishi mumkin.
- **ERP** [`src/http/handlers/waste.rs:501`](../../../src/http/handlers/waste.rs#L501) `assign` · [`src/http/handlers/waste.rs:234`](../../../src/http/handlers/waste.rs#L234) `operator_capability`
- **V2** [`lib/src/core/api/waste/mobile_api_waste.dart:326`](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L326) `assignWasteBin`
- **Saqlash** [`src/db/postgres_waste_bins.rs:418`](../../../src/db/postgres_waste_bins.rs#L418) `assign` · [`src/db/postgres_waste_bins/read.rs:102`](../../../src/db/postgres_waste_bins/read.rs#L102) `is_legacy_holder` · [`migrations/postgres/0208_waste_bins.sql:30`](../../../migrations/postgres/0208_waste_bins.sql#L30) `mini_waste_bins_active_cycle` · [`src/db/postgres_waste_bins.rs:215`](../../../src/db/postgres_waste_bins.rs#L215) `create_cycle` · [`src/db/postgres_waste_bins.rs:427`](../../../src/db/postgres_waste_bins.rs#L427) `assign` · [`src/db/postgres_waste_bins.rs:428`](../../../src/db/postgres_waste_bins.rs#L428) `assign`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/waste.md#br-waste-004) · [Iz](../trace/waste.md#br-waste-004)
- **O‘zgarish ta’siri** [BR-WASTE-002](../rules/waste.md#br-waste-002) Quti va sikllarni ko‘rish · [BR-WASTE-007](../rules/waste.md#br-waste-007) Qutini topshirish va almashtirish

## BR-WASTE-005

**Hisobotdan chiqindi yozish** — oldin kiritilgan miqdorni ikki marta sanamaslik. **VERIFIED** · ERP alohida

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`rezka_master`](../roles/rezka_master.md)
- **Kirish** [`POST /v1/mobile/admin/production-maps/queue-action`](../http/part-06.md#api-140) · [`POST /v1/mobile/admin/production-maps/bosma-astatka`](../http/part-04.md#api-073) · [`POST /v1/mobile/admin/production-maps/laminatsiya-astatka`](../http/part-04.md#api-089) · [`POST /v1/mobile/admin/production-maps/rezka-astatka`](../http/part-07.md#api-149)
- **Shart va natija** Progress payloadidagi waste_bin_report_kg yoki hisobotdan hisoblangan kg, astatka turi bo‘yicha kg. Musbat birlikdan o‘sha uskuna, order, rol, shaxs va mos yoki null sessiyali eski manual yozuvlarning ochiq qismi avvalgisidan boshlab ayriladi.
- **Rad va istisno** Merge alohida, unda manual qoplanmaydi. Konvertatsiyadan keyingi 0 yangi yozuv bermaydi. Bir origin, actor va request_id uchun farqli hisobot conflict.
- **Ta’sir va saqlanadigan holat** Ishlab chiqarish tranzaksiyasida reported_units, haqiqiy units, qoplash aloqalari va musbat qoldiq uchun mavjud sikl saqlanadi. Bo‘sh apparatda keyin reconcile qilinadi.
- **Saqlash** [`src/db/postgres_production_map/waste.rs:10`](../../../src/db/postgres_production_map/waste.rs#L10) `record_progress` · [`src/db/postgres_production_map/waste.rs:48`](../../../src/db/postgres_production_map/waste.rs#L48) `record_astatka` · [`src/db/postgres_waste_bins/entries.rs:45`](../../../src/db/postgres_waste_bins/entries.rs#L45) `previously_recorded` · [`src/db/postgres_waste_bins/entries.rs:77`](../../../src/db/postgres_waste_bins/entries.rs#L77) `record_production_waste` · [`src/db/postgres_waste_bins/entries.rs:142`](../../../src/db/postgres_waste_bins/entries.rs#L142) `cover_manual` · [`migrations/postgres/0208_waste_bins.sql:57`](../../../migrations/postgres/0208_waste_bins.sql#L57) `mini_waste_bin_entries` · [`src/db/postgres_waste_bins/entries.rs:84`](../../../src/db/postgres_waste_bins/entries.rs#L84) `record_production_waste` · [`src/db/postgres_waste_bins/entries.rs:85`](../../../src/db/postgres_waste_bins/entries.rs#L85) `record_production_waste` · [`src/db/postgres_waste_bins/entries.rs:96`](../../../src/db/postgres_waste_bins/entries.rs#L96) `record_production_waste` · [`src/db/postgres_waste_bins/entries.rs:126`](../../../src/db/postgres_waste_bins/entries.rs#L126) `record_production_waste`
- **Tekshiruv** **ERP** [`a_rezka_total_covers_the_categories_and_category_only_reports_are_counted`:102](../../../src/db/postgres_production_map/waste.rs#L102) · o‘tdi [E27](../test-runs.md#e27). [Testlar va yetishmagan ssenariy](../coverage/waste.md#br-waste-005) · [Iz](../trace/waste.md#br-waste-005)
- **O‘zgarish ta’siri** [BR-RUN-005](../rules/run.md#br-run-005) Merge · [BR-REZKA-004](../rules/rezka.md#br-rezka-004) Rezka chiqindisini yakunlash · [BR-WASTE-006](../rules/waste.md#br-waste-006) Chiqindini siklga qo‘shish · [BR-REZKA-005](../rules/rezka.md#br-rezka-005) Rezka astatka

## BR-WASTE-006

**Chiqindini siklga qo‘shish** — qutisiz qolgan qaydlarni biriktirish. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md), [`metalayzer`](../roles/metalayzer.md), [`homashyo_rezkachi`](../roles/homashyo_rezkachi.md)
- **Kirish** [`POST /v1/mobile/waste/bins/reconcile`](../http/part-19.md#api-436)
- **Shart va natija** Yozish huquqi, mos quti, apparat va sikl. 1–200 noyob ID, shu apparatdagi musbat birlik va o‘z rol hamda ref yozuvlari → pending qismi joriy open siklga o‘tadi.
- **Rad va istisno** Boshqa siklga biriktirilgan qator yoki yangi yozuvni yopiq siklga qo‘shish conflict. Store dagi admin istisnosi HTTP operator scope dan o‘tmaydi.
- **Ta’sir va saqlanadigan holat** assigned_at va assigned_by_ref saqlanadi. To‘liq takrorda pending bo‘lmasa boshqa sikl ochilmaydi. Yot ID tarkibda bo‘lsa butun to‘plam rad.
- **ERP** [`src/http/handlers/waste.rs:560`](../../../src/http/handlers/waste.rs#L560) `reconcile`
- **V2** [`lib/src/core/api/waste/mobile_api_waste.dart:344`](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L344) `reconcileWasteEntries`
- **Saqlash** [`src/db/postgres_waste_bins/entries.rs:181`](../../../src/db/postgres_waste_bins/entries.rs#L181) `reconcile` · [`src/db/postgres_waste_bins/entries.rs:210`](../../../src/db/postgres_waste_bins/entries.rs#L210) `reconcile` · [`src/db/postgres_waste_bins/entries.rs:234`](../../../src/db/postgres_waste_bins/entries.rs#L234) `reconcile` · [`src/db/postgres_waste_bins/entries.rs:202`](../../../src/db/postgres_waste_bins/entries.rs#L202) `reconcile` · [`src/db/postgres_waste_bins/entries.rs:203`](../../../src/db/postgres_waste_bins/entries.rs#L203) `reconcile` · [`src/db/postgres_waste_bins/entries.rs:217`](../../../src/db/postgres_waste_bins/entries.rs#L217) `reconcile`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/waste.md#br-waste-006) · [Iz](../trace/waste.md#br-waste-006)
- **O‘zgarish ta’siri** [BR-WASTE-004](../rules/waste.md#br-waste-004) Qutini uskunaga bog‘lash · [BR-WASTE-005](../rules/waste.md#br-waste-005) Hisobotdan chiqindi yozish

## BR-WASTE-007

**Qutini topshirish va almashtirish** — kutilgan og‘irlikni muhrlash. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`aparatchi`](../roles/aparatchi.md), [`tayyorlov_masteri`](../roles/tayyorlov_masteri.md), [`metalayzer`](../roles/metalayzer.md), [`homashyo_rezkachi`](../roles/homashyo_rezkachi.md)
- **Kirish** [`POST /v1/mobile/waste/bins/submit`](../http/part-19.md#api-439)
- **Shart va natija** Yozish huquqi va mos sikl. open → sealed. Ixtiyoriy boshqa ruxsatli quti berilsa yangi open sikl shu tranzaksiyada yaratiladi.
- **Rad va istisno** Aynan eski kod yoki begona apparat rad. Takrorda avvalgi replacement kodi mos bo‘lishi, almashtiruvchi siklni ayni actor ochgan bo‘lishi kerak. Legacy holder ref bilan aniqlanadi.
- **Ta’sir va saqlanadigan holat** Eski visible_units expected sifatida qoladi. Yangi sikl ID tarixda. Birinchi topshirishni aynan ochgan odam qilishi shartligi bu tekshiruvda yo‘q.
- **ERP** [`src/http/handlers/waste.rs:524`](../../../src/http/handlers/waste.rs#L524) `submit`
- **V2** [`lib/src/core/api/waste/mobile_api_waste.dart:332`](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L332) `submitWasteBin`
- **Saqlash** [`src/db/postgres_waste_bins.rs:446`](../../../src/db/postgres_waste_bins.rs#L446) `submit` · [`src/db/postgres_waste_bins.rs:481`](../../../src/db/postgres_waste_bins.rs#L481) `submit` · [`src/db/postgres_waste_bins/read.rs:108`](../../../src/db/postgres_waste_bins/read.rs#L108) `held_by` · [`src/db/postgres_waste_bins.rs:215`](../../../src/db/postgres_waste_bins.rs#L215) `create_cycle` · [`src/db/postgres_waste_bins.rs:460`](../../../src/db/postgres_waste_bins.rs#L460) `submit` · [`src/db/postgres_waste_bins.rs:463`](../../../src/db/postgres_waste_bins.rs#L463) `submit` · [`src/db/postgres_waste_bins.rs:498`](../../../src/db/postgres_waste_bins.rs#L498) `submit`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/waste.md#br-waste-007) · [Iz](../trace/waste.md#br-waste-007)
- **O‘zgarish ta’siri** [BR-WASTE-004](../rules/waste.md#br-waste-004) Qutini uskunaga bog‘lash · [BR-WASTE-008](../rules/waste.md#br-waste-008) Chiqindi qabul qilish

## BR-WASTE-008

**Chiqindi qabul qilish** — haqiqiy nettoni belgilangan omborga kirim qilish. **IMPLEMENTED** · ERP + V2

- **Ishtirokchilar** [`chiqindi_qabulchi`](../roles/chiqindi_qabulchi.md)
- **Kirish** [`POST /v1/mobile/waste/bins/receive`](../http/part-19.md#api-435)
- **Shart va natija** WasteReceive va biriktirilgan ombor, manual yoki gscale, net = gross − tare ≥ 0. open bo‘lsa avval muhrlanadi. Farq tolerance dan katta bo‘lsa izoh kerak.
- **Rad va istisno** checked_expected_kg berilgan va o‘zgargan bo‘lsa ExpectedWeightChanged. Izoh 1000 baytdan oshsa rad. Oldingi kvitansiyaga actor, manba, gross, izoh yoki ombor mos kelmasa conflict. checked_expected tekshiruvi eski receiptni tanishdan ham oldin. Ombor tayinlovi store da yangi kirim tarmog‘ida olinadi.
- **Ta’sir va saqlanadigan holat** Lock ostida receipt va warehouse receipt bir marta. V2 open uchun kutilgan qiymatni yuboradi. Aniq takror eski sikl natijasini qaytaradi.
- **ERP** [`src/http/handlers/waste.rs:601`](../../../src/http/handlers/waste.rs#L601) `receive`
- **V2** [`lib/src/core/api/waste/mobile_api_waste.dart:355`](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L355) `receiveWasteBin`
- **Saqlash** [`src/db/postgres_waste_bins.rs:542`](../../../src/db/postgres_waste_bins.rs#L542) `receive_with_expected` · [`src/db/postgres_waste_bins.rs:587`](../../../src/db/postgres_waste_bins.rs#L587) `receive_with_expected` · [`src/db/postgres_waste_bins/warehouse.rs:16`](../../../src/db/postgres_waste_bins/warehouse.rs#L16) `assigned_warehouse` · [`src/db/postgres_waste_bins/warehouse.rs:39`](../../../src/db/postgres_waste_bins/warehouse.rs#L39) `stock_receipt` · [`migrations/postgres/0210_waste_warehouses.sql:1`](../../../migrations/postgres/0210_waste_warehouses.sql#L1) `mini_warehouses` · [`src/db/postgres_waste_bins/warehouse.rs:70`](../../../src/db/postgres_waste_bins/warehouse.rs#L70) `warehouses` · [`src/db/postgres_waste_bins.rs:565`](../../../src/db/postgres_waste_bins.rs#L565) `receive_with_expected` · [`src/db/postgres_waste_bins.rs:570`](../../../src/db/postgres_waste_bins.rs#L570) `receive_with_expected` · [`src/db/postgres_waste_bins.rs:574`](../../../src/db/postgres_waste_bins.rs#L574) `receive_with_expected` · [`src/db/postgres_waste_bins.rs:578`](../../../src/db/postgres_waste_bins.rs#L578) `receive_with_expected` · [`src/db/postgres_waste_bins.rs:591`](../../../src/db/postgres_waste_bins.rs#L591) `receive_with_expected`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/waste.md#br-waste-008) · [Iz](../trace/waste.md#br-waste-008)
- **O‘zgarish ta’siri** [BR-WASTE-007](../rules/waste.md#br-waste-007) Qutini topshirish va almashtirish · [BR-WASTE-009](../rules/waste.md#br-waste-009) Eski kirimga ombor tanlash va qutini bo‘shatish

## BR-WASTE-009

**Eski kirimga ombor tanlash va qutini bo‘shatish** — o‘lchov tarixini saqlab qutini qayta ishlatish. **IMPLEMENTED** · ERP asosiy

- **Ishtirokchilar** [`chiqindi_qabulchi`](../roles/chiqindi_qabulchi.md)
- **Kirish** [`POST /v1/mobile/waste/bins/destination`](../http/part-18.md#api-431) · [`POST /v1/mobile/waste/bins/reset`](../http/part-19.md#api-438)
- **Shart va natija** Kvitansiya bor, reset yo‘q, ombor yo‘q → biriktirilgan omborga mavjud o‘lchov bo‘yicha kirim. Reset uchun ombor va unga ruxsat zarur.
- **Rad va istisno** Boshqa omborga qayta yozish, resetdan keyin destination, qabul qilinmagan siklni reset qilish rad. Aynan o‘sha destination takrorida yangi kirim yo‘q.
- **Ta’sir va saqlanadigan holat** reset_at va shaxs yoziladi, o‘lchov o‘chmaydi. Avval reset qilingan eski siklni takrorlash yangi siklni bo‘shatmaydi. Destination va reset uchun mavjud natijani qaytarish yo‘lida store alohida assigned_warehouse so‘rovini takrorlamaydi. HTTP va receiver tekshiruvlari qoladi.
- **ERP** [`src/http/handlers/waste.rs:632`](../../../src/http/handlers/waste.rs#L632) `record_destination` · [`src/http/handlers/waste.rs:653`](../../../src/http/handlers/waste.rs#L653) `reset`
- **V2** [`lib/src/core/api/waste/mobile_api_waste.dart:372`](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L372) `assignWasteReceiptDestination` · [`lib/src/core/api/waste/mobile_api_waste.dart:381`](../../../../accord_mobile_v2/lib/src/core/api/waste/mobile_api_waste.dart#L381) `resetWasteBin`
- **Saqlash** [`src/db/postgres_waste_bins/warehouse.rs:84`](../../../src/db/postgres_waste_bins/warehouse.rs#L84) `record_legacy_destination` · [`src/db/postgres_waste_bins.rs:618`](../../../src/db/postgres_waste_bins.rs#L618) `reset` · [`src/db/postgres_waste_bins.rs:627`](../../../src/db/postgres_waste_bins.rs#L627) `reset` · [`src/db/postgres_waste_bins.rs:631`](../../../src/db/postgres_waste_bins.rs#L631) `reset` · [`src/db/postgres_waste_bins.rs:635`](../../../src/db/postgres_waste_bins.rs#L635) `reset` · [`src/db/postgres_waste_bins/warehouse.rs:99`](../../../src/db/postgres_waste_bins/warehouse.rs#L99) `record_legacy_destination` · [`src/db/postgres_waste_bins/warehouse.rs:103`](../../../src/db/postgres_waste_bins/warehouse.rs#L103) `record_legacy_destination` · [`src/db/postgres_waste_bins/warehouse.rs:106`](../../../src/db/postgres_waste_bins/warehouse.rs#L106) `record_legacy_destination`
- **Tekshiruv** Asosiy tarmoqda mos test bajarilgani tasdiqlanmadi. [Testlar va yetishmagan ssenariy](../coverage/waste.md#br-waste-009) · [Iz](../trace/waste.md#br-waste-009)
- **O‘zgarish ta’siri** [BR-WASTE-004](../rules/waste.md#br-waste-004) Qutini uskunaga bog‘lash · [BR-WASTE-008](../rules/waste.md#br-waste-008) Chiqindi qabul qilish
