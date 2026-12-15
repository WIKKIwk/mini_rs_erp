# Chiqindi · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-waste) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/waste.md) · [Kirish va SQL](../trace/waste.md) · [Sinovlar](../coverage/waste.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-WASTE-001

[BR-WASTE-001](../rules/waste.md#br-waste-001) Kunlik chiqindini o‘qish · ERP + V2 · [Test](../coverage/waste.md#br-waste-001)

- **Ijrochi va qaytarish** Sana bo‘yicha o‘qish joriy rol va xodimga tegishli. Boshqa xodimga o‘tishda uning kesimi olinadi. Tuzatish amali yo‘q. [BR-WASTE-005](../rules/waste.md#br-waste-005).
- **Takror va parallel amal** Bir sana qayta so‘ralganda orada qo‘shilgan yozuvlar hisobga kirishi mumkin. Nol va manfiy yozuvlar alohida kirim bo‘lmaydi.
- **V2 konteksti** [`AppRoutes.workerDailyWaste`](../navigation.md#route-workerdailywaste) · [`AppRoutes.workerDailyWaste`](../navigation.md#route-workerdailywaste)
- **So‘rov va qabul** [API-440](../http/part-19.md#api-440) `GET /v1/mobile/waste/daily`
- **ERP tekshiruvi** [`enforce_scope`:29](../../../src/http/router/mobile/brigader.rs#L29) · [`allows_preparation_cutting`:54](../../../src/http/router/mobile/brigader.rs#L54) · [`daily`:252](../../../src/http/handlers/waste.rs#L252) · [`daily`:273](../../../src/http/handlers/waste.rs#L273)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:299](../../../src/db/postgres_waste_bins/read.rs#L299) |
| [`mini_waste_bin_entries`](../db/part-13.md#db-166) | [`SELECT`:298](../../../src/db/postgres_waste_bins/read.rs#L298) |

## BR-WASTE-002

[BR-WASTE-002](../rules/waste.md#br-waste-002) Quti va sikllarni ko‘rish · ERP asosiy · [Test](../coverage/waste.md#br-waste-002)

- **Ijrochi va qaytarish** Operatorning bog‘lanishi hozirgi apparatga tekshiriladi. To‘liq ko‘rish siklni topshirish yoki bo‘shatish huquqini bermaydi. [BR-WASTE-007](../rules/waste.md#br-waste-007) · [BR-WASTE-009](../rules/waste.md#br-waste-009).
- **Takror va parallel amal** Apparat bo‘yicha faol ro‘yxat qulfli o‘qishdan keyin o‘zgarishi mumkin. Ro‘yxat va detail bir vaqtdagi holatni saqlashiga kafolat yo‘q.
- **V2 konteksti** [`AppRoutes.wasteReceiving`](../navigation.md#route-wastereceiving) · [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-427](../http/part-18.md#api-427) `GET /v1/mobile/waste/bins` · [API-428](../http/part-18.md#api-428) `GET /v1/mobile/waste/bins/active` · [API-432](../http/part-18.md#api-432) `GET /v1/mobile/waste/bins/detail` · [API-433](../http/part-19.md#api-433) `GET /v1/mobile/waste/bins/history` · [API-441](../http/part-19.md#api-441) `GET /v1/mobile/waste/warehouses`
- **ERP tekshiruvi** [`can_inspect_all`:146](../../../src/http/handlers/waste.rs#L146) · [`operator_scope`:202](../../../src/http/handlers/waste.rs#L202) · [`operator_capability`:234](../../../src/http/handlers/waste.rs#L234) · [`allows`:77](../../../src/http/router/mobile/rezka_master.rs#L77)
- **Tranzaksiya belgilari** [`BEGIN`:385](../../../src/db/postgres_waste_bins/read.rs#L385) · [`COMMIT`:395](../../../src/db/postgres_waste_bins/read.rs#L395) · [`Apparat bo‘yicha advisory lock`:159](../../../src/db/postgres_waste_bins.rs#L159)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:13](../../../src/db/postgres_waste_bins/read.rs#L13) |
| [`mini_waste_bin_apparatuses`](../db/part-13.md#db-164) | [`SELECT`:7](../../../src/db/postgres_waste_bins/read.rs#L7) |
| [`mini_waste_bin_cycles`](../db/part-13.md#db-165) | [`SELECT`:34](../../../src/db/postgres_waste_bins/read.rs#L34) |
| [`mini_waste_bin_entries`](../db/part-13.md#db-166) | [`SELECT`:17](../../../src/db/postgres_waste_bins/read.rs#L17) |
| [`mini_waste_bin_receipts`](../db/part-13.md#db-168) | [`SELECT`:35](../../../src/db/postgres_waste_bins/read.rs#L35) |
| [`mini_waste_bins`](../db/part-13.md#db-169) | [`SELECT`:9](../../../src/db/postgres_waste_bins/read.rs#L9) |
| [`mini_waste_warehouse_receipts`](../db/part-14.md#db-171) | [`SELECT`:36](../../../src/db/postgres_waste_bins/read.rs#L36) |

## BR-WASTE-003

[BR-WASTE-003](../rules/waste.md#br-waste-003) Quti ochish va sozlash · ERP asosiy · [Test](../coverage/waste.md#br-waste-003)

- **Ijrochi va qaytarish** Qabulchi apparat doirasini belgilaydi. Operatorlar ro‘yxati voris tanlamaydi. Faol sikl tugamaguncha cheklangan sozlamani bekor qilib almashtirib bo‘lmaydi. [BR-WASTE-009](../rules/waste.md#br-waste-009).
- **Takror va parallel amal** Yaratish kaliti qabulchi va so‘rovga bog‘liq. Boshqa qabulchining bir xil request_id si oldingisiga tenglashtirilmaydi. Quti qulfi tahrir va sikl ochishga taalluqli.
- **V2 konteksti** [`AppRoutes.wasteReceiving`](../navigation.md#route-wastereceiving)
- **So‘rov va qabul** [API-434](../http/part-19.md#api-434) `GET /v1/mobile/waste/bins/options` · [API-437](../http/part-19.md#api-437) `POST /v1/mobile/waste/bins/register` · [API-430](../http/part-18.md#api-430) `POST /v1/mobile/waste/bins/configure`
- **ERP tekshiruvi** [`options`:405](../../../src/http/handlers/waste.rs#L405) · [`register`:434](../../../src/http/handlers/waste.rs#L434) · [`configure`:470](../../../src/http/handlers/waste.rs#L470) · [`validate_apparatuses`:250](../../../src/http/handlers/waste/operators.rs#L250)
- **Tranzaksiya belgilari** [`BEGIN`:281](../../../src/db/postgres_waste_bins.rs#L281) · [`ON CONFLICT`:311](../../../src/db/postgres_waste_bins.rs#L311) · [`COMMIT`:328](../../../src/db/postgres_waste_bins.rs#L328) · [`Quti bo‘yicha advisory lock`:171](../../../src/db/postgres_waste_bins.rs#L171)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_waste_bin_apparatuses`](../db/part-13.md#db-164) | [`DELETE`:48](../../../src/db/postgres_waste_bins/access.rs#L48) · [`INSERT`:53](../../../src/db/postgres_waste_bins/access.rs#L53) |
| [`mini_waste_bins`](../db/part-13.md#db-169) | [`SELECT`:284](../../../src/db/postgres_waste_bins.rs#L284) · [`INSERT`:309](../../../src/db/postgres_waste_bins.rs#L309) · [`UPDATE`:362](../../../src/db/postgres_waste_bins.rs#L362) |

## BR-WASTE-004

[BR-WASTE-004](../rules/waste.md#br-waste-004) Qutini uskunaga bog‘lash · ERP asosiy · [Test](../coverage/waste.md#br-waste-004)

- **Ijrochi va qaytarish** Boshqa ruxsatli xodim shu apparatning ochiq sikliga kiradi. Ochuvchining tarixi saqlanadi. Qutini bo‘shatish uchun [BR-WASTE-007](../rules/waste.md#br-waste-007) · [BR-WASTE-008](../rules/waste.md#br-waste-008) · [BR-WASTE-009](../rules/waste.md#br-waste-009).
- **Takror va parallel amal** Apparat va quti qulflanadi. Bir xil ochiq sikl takrorida yangi ID berilmaydi. Bir qutini ikki apparat bir paytda olishiga faol sikl bo‘yicha noyoblik to‘sqinlik qiladi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-429](../http/part-18.md#api-429) `POST /v1/mobile/waste/bins/assign`
- **ERP tekshiruvi** [`assign`:501](../../../src/http/handlers/waste.rs#L501) · [`operator_capability`:234](../../../src/http/handlers/waste.rs#L234)
- **Tranzaksiya belgilari** [`BEGIN`:426](../../../src/db/postgres_waste_bins.rs#L426) · [`COMMIT`:442](../../../src/db/postgres_waste_bins.rs#L442) · [`Apparat bo‘yicha advisory lock`:159](../../../src/db/postgres_waste_bins.rs#L159) · [`Quti bo‘yicha advisory lock`:171](../../../src/db/postgres_waste_bins.rs#L171)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_waste_bin_cycles`](../db/part-13.md#db-165) | [`INSERT`:215](../../../src/db/postgres_waste_bins.rs#L215) |

**Boshqa murojaatlar** [BR-WASTE-003](../rules/waste.md#br-waste-003) · [BR-WASTE-006](../rules/waste.md#br-waste-006) · [BR-WASTE-009](../rules/waste.md#br-waste-009)

## BR-WASTE-005

[BR-WASTE-005](../rules/waste.md#br-waste-005) Hisobotdan chiqindi yozish · ERP alohida · [Test](../coverage/waste.md#br-waste-005)

- **Ijrochi va qaytarish** Keyingi ishchining hisoboti avvalgi xodim yoki boshqa rolning manual miqdorini yopmaydi. Quti reseti hisobot sarfini bekor qilmaydi. [BR-WASTE-009](../rules/waste.md#br-waste-009).
- **Takror va parallel amal** Bitta apparat uchun yozuvlar ketma-ket tekshiriladi. Bir xil origin, rol, ref va so‘rovda oldingi natija solishtiriladi. Boshqa kalit bilan takrorlashni bu himoya qamramaydi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action` · [API-073](../http/part-04.md#api-073) `POST /v1/mobile/admin/production-maps/bosma-astatka` · [API-089](../http/part-04.md#api-089) `POST /v1/mobile/admin/production-maps/laminatsiya-astatka` · [API-149](../http/part-07.md#api-149) `POST /v1/mobile/admin/production-maps/rezka-astatka`
- **Tranzaksiya belgilari** [`ON CONFLICT`:96](../../../src/db/postgres_waste_bins/entries.rs#L96) · [`Apparat bo‘yicha advisory lock`:159](../../../src/db/postgres_waste_bins.rs#L159)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_waste_bin_entries`](../db/part-13.md#db-166) | [`SELECT`:52](../../../src/db/postgres_waste_bins/entries.rs#L52) · [`INSERT`:92](../../../src/db/postgres_waste_bins/entries.rs#L92) · [`UPDATE`:128](../../../src/db/postgres_waste_bins/entries.rs#L128) · [`DDL`:57](../../../migrations/postgres/0208_waste_bins.sql#L57) |
| [`mini_waste_bin_manual_coverage`](../db/part-13.md#db-167) | [`SELECT`:149](../../../src/db/postgres_waste_bins/entries.rs#L149) · [`INSERT`:166](../../../src/db/postgres_waste_bins/entries.rs#L166) |

**Boshqa murojaatlar** [BR-RUN-006](../rules/run.md#br-run-006) · [BR-RUN-007](../rules/run.md#br-run-007) · [BR-HISTORY-009](../rules/history.md#br-history-009) · [BR-HISTORY-010](../rules/history.md#br-history-010)

## BR-WASTE-006

[BR-WASTE-006](../rules/waste.md#br-waste-006) Chiqindini siklga qo‘shish · ERP asosiy · [Test](../coverage/waste.md#br-waste-006)

- **Ijrochi va qaytarish** Keyingi operatorga apparat biriktirilgan bo‘lsa ham avvalgi xodimning yozuvini o‘ziniki qilib biriktira olmaydi. Bu yo‘lda sikldan yechish yo‘q.
- **Takror va parallel amal** Apparat va quti qulfi ostida ID lar tekshiriladi. Shu sikldagi tayyor qator qayta qo‘shilmaydi. Parallel biriktirishda boshqa siklga o‘tib ulgurgan qator to‘plamni to‘xtatadi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-436](../http/part-19.md#api-436) `POST /v1/mobile/waste/bins/reconcile`
- **ERP tekshiruvi** [`reconcile`:560](../../../src/http/handlers/waste.rs#L560)
- **Tranzaksiya belgilari** [`BEGIN`:200](../../../src/db/postgres_waste_bins/entries.rs#L200) · [`COMMIT`:249](../../../src/db/postgres_waste_bins/entries.rs#L249) · [`Apparat bo‘yicha advisory lock`:159](../../../src/db/postgres_waste_bins.rs#L159) · [`Quti bo‘yicha advisory lock`:171](../../../src/db/postgres_waste_bins.rs#L171)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_waste_bin_entries`](../db/part-13.md#db-166) | [`SELECT`:211](../../../src/db/postgres_waste_bins/entries.rs#L211) · [`UPDATE`:239](../../../src/db/postgres_waste_bins/entries.rs#L239) |

## BR-WASTE-007

[BR-WASTE-007](../rules/waste.md#br-waste-007) Qutini topshirish va almashtirish · ERP asosiy · [Test](../coverage/waste.md#br-waste-007)

- **Ijrochi va qaytarish** Ruxsatli voris birinchi marta topshirishi mumkin. Takrorda almashtiruvchi siklni ochgan shaxs muhim. Muhrni ochishga alohida yo‘l topilmadi. [BR-WASTE-008](../rules/waste.md#br-waste-008).
- **Takror va parallel amal** Apparat, eski va yangi qutilar qulflanadi. Kodlar tartiblanadi. Mos almashtirish takrorida mavjud natija ishlatiladi. Ikkinchi boshqa replacement rad etiladi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-439](../http/part-19.md#api-439) `POST /v1/mobile/waste/bins/submit`
- **ERP tekshiruvi** [`submit`:524](../../../src/http/handlers/waste.rs#L524)
- **Tranzaksiya belgilari** [`BEGIN`:458](../../../src/db/postgres_waste_bins.rs#L458) · [`COMMIT`:515](../../../src/db/postgres_waste_bins.rs#L515) · [`Apparat bo‘yicha advisory lock`:159](../../../src/db/postgres_waste_bins.rs#L159) · [`Quti bo‘yicha advisory lock`:171](../../../src/db/postgres_waste_bins.rs#L171)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_waste_bin_cycles`](../db/part-13.md#db-165) | [`UPDATE`:485](../../../src/db/postgres_waste_bins.rs#L485) · [`INSERT`:215](../../../src/db/postgres_waste_bins.rs#L215) |

## BR-WASTE-008

[BR-WASTE-008](../rules/waste.md#br-waste-008) Chiqindi qabul qilish · ERP + V2 · [Test](../coverage/waste.md#br-waste-008)

- **Ijrochi va qaytarish** Qabulchi operatorning chiqindisini qabul qiladi. Boshqa qabulchi tayyor kvitansiyani o‘zgartira olmaydi. Reset kvitansiyani saqlaydi. [BR-WASTE-009](../rules/waste.md#br-waste-009).
- **Takror va parallel amal** Apparat va quti qulflangach kutilma tekshiriladi. Birinchi muvaffaqiyatli kirimning o‘lchovi va ombori keyingi so‘rovga mezon bo‘ladi. Yangi kirimda ombor tayinlovi ham qulflanadi.
- **V2 konteksti** [`AppRoutes.wasteReceiving`](../navigation.md#route-wastereceiving)
- **So‘rov va qabul** [API-435](../http/part-19.md#api-435) `POST /v1/mobile/waste/bins/receive`
- **ERP tekshiruvi** [`receive`:601](../../../src/http/handlers/waste.rs#L601)
- **Tranzaksiya belgilari** [`BEGIN`:562](../../../src/db/postgres_waste_bins.rs#L562) · [`COMMIT`:614](../../../src/db/postgres_waste_bins.rs#L614) · [`FOR SHARE`:30](../../../src/db/postgres_waste_bins/warehouse.rs#L30) · [`Apparat bo‘yicha advisory lock`:159](../../../src/db/postgres_waste_bins.rs#L159) · [`Quti bo‘yicha advisory lock`:171](../../../src/db/postgres_waste_bins.rs#L171)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_warehouse_assignments`](../db/part-13.md#db-162) | [`SELECT`:26](../../../src/db/postgres_waste_bins/warehouse.rs#L26) |
| [`mini_warehouses`](../db/part-13.md#db-163) | [`SELECT`:25](../../../src/db/postgres_waste_bins/warehouse.rs#L25) · [`DDL`:1](../../../migrations/postgres/0210_waste_warehouses.sql#L1) |
| [`mini_waste_bin_receipts`](../db/part-13.md#db-168) | [`INSERT`:596](../../../src/db/postgres_waste_bins.rs#L596) |
| [`mini_waste_warehouse_balances`](../db/part-14.md#db-170) | [`SELECT`:70](../../../src/db/postgres_waste_bins/warehouse.rs#L70) |
| [`mini_waste_warehouse_receipts`](../db/part-14.md#db-171) | [`INSERT`:46](../../../src/db/postgres_waste_bins/warehouse.rs#L46) |

**Boshqa murojaatlar** [BR-WASTE-003](../rules/waste.md#br-waste-003) · [BR-STOCK-010](../rules/stock.md#br-stock-010) · [BR-STOCK-011](../rules/stock.md#br-stock-011)

## BR-WASTE-009

[BR-WASTE-009](../rules/waste.md#br-waste-009) Eski kirimga ombor tanlash va qutini bo‘shatish · ERP asosiy · [Test](../coverage/waste.md#br-waste-009)

- **Ijrochi va qaytarish** Vakolatli qabulchi eski o‘lchovga ombor tanlaydi. Bo‘shatganda qabul tarixini o‘chirib, omborni qayta tanlash imkoni berilmaydi.
- **Takror va parallel amal** Quti qulfi ostida sikl ID si tekshiriladi. Destination va reset tartibi muhim. Oldingi resetni qaytarish yangi siklni yopmaydi.
- **V2 konteksti** [`AppRoutes.wasteReceiving`](../navigation.md#route-wastereceiving) · [`AppRoutes.wasteWarehouses`](../navigation.md#route-wastewarehouses)
- **So‘rov va qabul** [API-431](../http/part-18.md#api-431) `POST /v1/mobile/waste/bins/destination` · [API-438](../http/part-19.md#api-438) `POST /v1/mobile/waste/bins/reset`
- **ERP tekshiruvi** [`record_destination`:632](../../../src/http/handlers/waste.rs#L632) · [`reset`:653](../../../src/http/handlers/waste.rs#L653)
- **Tranzaksiya belgilari** [`BEGIN`:94](../../../src/db/postgres_waste_bins/warehouse.rs#L94) · [`COMMIT`:111](../../../src/db/postgres_waste_bins/warehouse.rs#L111) · [`Quti bo‘yicha advisory lock`:171](../../../src/db/postgres_waste_bins.rs#L171)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_waste_bin_cycles`](../db/part-13.md#db-165) | [`UPDATE`:637](../../../src/db/postgres_waste_bins.rs#L637) |
