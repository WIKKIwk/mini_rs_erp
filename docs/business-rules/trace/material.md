# Material va sarf · kirishdan saqlashgacha

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-material) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/material.md) · [Kirish va SQL](../trace/material.md) · [Sinovlar](../coverage/material.md)

[RouteAccess](../navigation.md) · [HTTP filtr va vakolat](../HTTP.md) · [SQL talqini](../database.md) · [Holatlar](../states.md)

Ijrochi va takror haqidagi xulosa kartadagi manbaga, bog‘liq amallarga va [saqlash tartibiga](../database.md#umumiy-tranzaksiyalar) tayanadi. Qulf borligi haqiqiy parallel sinov o‘tganini anglatmaydi. V2 havolasi modulga kirish kontekstini bildiradi. API havolasida aniq topilgan chaqiruvchi, so‘rov, router, handler va vakolat belgilari bor. Domen, qaytgan natija va yon ta’sir asosiy kartada. SQL satrlari tegishli funksiyadagi imkoniyatlarni ko‘rsatadi. Barcha tarmoqlar bitta so‘rovda bajarilmaydi.

## BR-MATERIAL-001

[BR-MATERIAL-001](../rules/material.md#br-material-001) Start materialini tekshirish · ERP asosiy · [Test](../coverage/material.md#br-material-001)

- **Ijrochi va qaytarish** Amaldagi operatorga tegishli order va apparat tekshiriladi. Ta’minotchi bog‘laydi, ishga olish huquqi alohida. Qaytarish [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) · [BR-CANCEL-006](../rules/cancel.md#br-cancel-006) shartlariga bog‘liq.
- **Takror va parallel amal** Talab qayta hisoblanadi. O‘qish va Start orasida joylashuv yo bandlik o‘zgarsa eski skan yetarli dalil bo‘lmaydi. Commit va undan keyingi saqlashni ajrating.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-178](../http/part-08.md#api-178) `GET /v1/mobile/admin/raw-material-start-requirements` · [API-140](../http/part-06.md#api-140) `POST /v1/mobile/admin/production-maps/queue-action`
- **ERP tekshiruvi** [`validate_material_scan`:252](../../../src/core/production_map/materials/implementation_parts/prepare_apparatus_queue_action_with_material_scan_and_progress.rs#L252) · [`laminatsiya_material_scan_can_be_skipped_for_wip`:333](../../../src/core/production_map/materials/implementation_parts/prepare_apparatus_queue_action_with_material_scan_and_progress.rs#L333)
- **Tranzaksiya belgilari** [`BEGIN`:140](../../../src/db/postgres_production_map_parts/create_opening_wip.rs#L140) · [`Order va apparat qulfi`:70](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L70) · [`COMMIT`:142](../../../src/db/postgres_production_map_parts/create_opening_wip.rs#L142) · [`Stock FOR UPDATE`:444](../../../src/db/postgres_production_map/materials/stock.rs#L444)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`INSERT`:235](../../../src/db/postgres_raw_material_events.rs#L235) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:353](../../../src/db/postgres_production_map/materials/stock.rs#L353) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:442](../../../src/db/postgres_production_map/materials/stock.rs#L442) · [`UPDATE`:343](../../../src/db/postgres_production_map/materials/stock.rs#L343) |

**Boshqa murojaatlar** [BR-CANCEL-003](../rules/cancel.md#br-cancel-003) · [BR-CLOSE-002](../rules/close.md#br-close-002) · [BR-CLOSE-006](../rules/close.md#br-close-006) · [BR-MATERIAL-004](../rules/material.md#br-material-004) · [BR-MATERIAL-009](../rules/material.md#br-material-009) · [BR-MATERIAL-010](../rules/material.md#br-material-010) · [BR-QOLIP-002](../rules/qolip.md#br-qolip-002) · [BR-BATCH-001](../rules/batch.md#br-batch-001) · [BR-TRAIN-004](../rules/train.md#br-train-004)

## BR-MATERIAL-002

[BR-MATERIAL-002](../rules/material.md#br-material-002) Material bog‘lash · ERP asosiy · [Test](../coverage/material.md#br-material-002)

- **Ijrochi va qaytarish** Ijrochi role va ref bog‘lanishda qoladi. Ruxsatli boshqa shaxs uni [BR-MATERIAL-011](../rules/material.md#br-material-011) bilan ajratishi mumkin. Biriktirgan shaxsga tenglik sharti yo‘q.
- **Takror va parallel amal** Bir jarayonda queue_action_guard ishlaydi. PG stockni qulflaydi, bir vaqtdagi INSERT to‘qnashuvida ikkinchi yozuv yaratilmaydi. Takror avtomatik muvaffaqiyat hisoblanmaydi.
- **V2 konteksti** [`AppRoutes.adminRawMaterialAssignments`](../navigation.md#route-adminrawmaterialassignments)
- **So‘rov va qabul** [API-170](../http/part-08.md#api-170) `GET /v1/mobile/admin/raw-material-assignments/orders` · [API-167](../http/part-07.md#api-167) `GET /v1/mobile/admin/raw-material-assignments/candidates` · [API-164](../http/part-07.md#api-164) `GET /v1/mobile/admin/raw-material-assignments` · [API-165](../http/part-07.md#api-165) `POST /v1/mobile/admin/raw-material-assignments`
- **ERP tekshiruvi** [`prepare_raw_material_assignment`:349](../../../src/core/production_map/materials/implementation_parts/raw_material_assignment_orders.rs#L349) · [`assign_raw_material_to_order`:198](../../../src/core/production_map/materials/implementation_parts/raw_material_assignment_orders.rs#L198)
- **Tranzaksiya belgilari** [`ON CONFLICT`:205](../../../src/db/postgres_production_map/materials/rules.rs#L205) · [`BEGIN`:184](../../../src/db/postgres_production_map/materials/rules.rs#L184) · [`FOR UPDATE`:414](../../../src/db/postgres_production_map/materials/rules.rs#L414) · [`COMMIT`:188](../../../src/db/postgres_production_map/materials/rules.rs#L188)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:160](../../../src/db/postgres_production_map/materials/rules.rs#L160) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`INSERT`:202](../../../src/db/postgres_production_map/materials/rules.rs#L202) · [`SELECT`:156](../../../src/db/postgres_production_map/materials/rules.rs#L156) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`INSERT`:235](../../../src/db/postgres_raw_material_events.rs#L235) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:412](../../../src/db/postgres_production_map/materials/rules.rs#L412) |

**Boshqa murojaatlar** [BR-ACCESS-012](../rules/access.md#br-access-012) · [BR-MACHINE-012](../rules/machine.md#br-machine-012) · [BR-MAP-017](../rules/map.md#br-map-017) · [BR-MATERIAL-001](../rules/material.md#br-material-001) · [BR-MATERIAL-006](../rules/material.md#br-material-006) · [BR-SPLIT-005](../rules/split.md#br-split-005) · [BR-SYNC-007](../rules/sync.md#br-sync-007) · [BR-SYNC-008](../rules/sync.md#br-sync-008) · [BR-STOCK-013](../rules/stock.md#br-stock-013) · [BR-STOCK-016](../rules/stock.md#br-stock-016) · [BR-CATALOG-005](../rules/catalog.md#br-catalog-005)

## BR-MATERIAL-003

[BR-MATERIAL-003](../rules/material.md#br-material-003) Rulon eni · ERP asosiy · [Test](../coverage/material.md#br-material-003)

- **Ijrochi va qaytarish** Order va uskunaga doira barcha nomzodlarda saqlanadi. Master istisnosi boshqa rolga o‘tmaydi. O‘lchash tekshiruvida mustaqil qaytariladigan yozuv yo‘q.
- **Takror va parallel amal** O‘qilgan konfiguratsiya, stock yoki xarita o‘zgarsa qayta tekshiruv natijasi farq qilishi mumkin. Ro‘yxatga tushish bandlik yaratmaydi.
- **V2 konteksti** [`AppRoutes.adminRawMaterialAssignments`](../navigation.md#route-adminrawmaterialassignments)
- **So‘rov va qabul** [API-167](../http/part-07.md#api-167) `GET /v1/mobile/admin/raw-material-assignments/candidates` · [API-173](../http/part-08.md#api-173) `GET /v1/mobile/admin/raw-material-intake-candidates` · [API-165](../http/part-07.md#api-165) `POST /v1/mobile/admin/raw-material-assignments` · [API-168](../http/part-07.md#api-168) `GET /v1/mobile/admin/raw-material-assignments/diagnostics` · [API-166](../http/part-07.md#api-166) `GET /v1/mobile/admin/raw-material-assignments/candidate-orders` · [API-178](../http/part-08.md#api-178) `GET /v1/mobile/admin/raw-material-start-requirements` · [API-172](../http/part-08.md#api-172) `POST /v1/mobile/admin/raw-material-intake`
- **ERP tekshiruvi** [`roll_execution_status`:357](../../../src/http/handlers/admin/production_maps/raw_materials.rs#L357) · [`raw_material_assignment_candidates`:408](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs#L408) · [`raw_material_intake_candidates`:94](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_intake_candidates.rs#L94) · [`RULON_WIDTH_UNDERSIZE_TOLERANCE_MM`:8](../../../src/http/handlers/admin/production_maps/raw_material_details.rs#L8)

**Boshqa murojaatlar** [BR-MATERIAL-002](../rules/material.md#br-material-002) · [BR-STOCK-016](../rules/stock.md#br-stock-016)

## BR-MATERIAL-004

[BR-MATERIAL-004](../rules/material.md#br-material-004) Yetkazishni qabul qilish · ERP asosiy · [Test](../coverage/material.md#br-material-004)

- **Ijrochi va qaytarish** Kim yetkazgani harakatda qayd etiladi. O‘zga qabul qiluvchiga order va apparat vakolati qayta kerak. Bog‘lanishni uzish jismoniy ko‘chirishni qaytarmaydi.
- **Takror va parallel amal** Kalit bir harakatni takrorlash uchun. Boshqa kalit yoki o‘zgargan joylashuvda mavjud qabulni aniqlash va harakat tekshiruvlari qayta ishlaydi. Bir vaqtdagi ikki qurilma amalda sinalmagan.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-176](../http/part-08.md#api-176) `GET /v1/mobile/admin/raw-material-start-receipt` · [API-177](../http/part-08.md#api-177) `POST /v1/mobile/admin/raw-material-start-receipt`
- **ERP tekshiruvi** [`raw_material_start_receipt`:33](../../../src/http/handlers/admin/production_maps/raw_material_start_receipt.rs#L33) · [`receipt_context`:135](../../../src/http/handlers/admin/production_maps/raw_material_start_receipt.rs#L135) · [`receipt_context`:316](../../../src/http/handlers/admin/production_maps/raw_material_start_receipt.rs#L316)
- **Tranzaksiya belgilari** [`BEGIN`:189](../../../src/db/postgres_inventory_movements_impl_parts/part_01.rs#L189) · [`COMMIT`:200](../../../src/db/postgres_inventory_movements_impl_parts/part_01.rs#L200) · [`ON CONFLICT`:244](../../../src/db/postgres_inventory_movements_impl_parts/part_01.rs#L244)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_inventory_movement_events`](../db/part-03.md#db-031) | [`INSERT`:143](../../../src/db/postgres_inventory_movements_parts/part_04.rs#L143) |
| [`mini_inventory_placements`](../db/part-03.md#db-032) | [`INSERT`:239](../../../src/db/postgres_inventory_movements_impl_parts/part_01.rs#L239) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:216](../../../src/db/postgres_inventory_movements_impl_parts/part_01.rs#L216) |

**Boshqa murojaatlar** [BR-MATERIAL-002](../rules/material.md#br-material-002) · [BR-STOCK-002](../rules/stock.md#br-stock-002)

## BR-MATERIAL-005

[BR-MATERIAL-005](../rules/material.md#br-material-005) Ish vaqtida kirim · ERP asosiy · [Test](../coverage/material.md#br-material-005)

- **Ijrochi va qaytarish** Bog‘lagan va qabul qilgan shaxs farq qilishi mumkin. Tayinlov qabul qiluvchiga tekshiriladi. in_use ni oddiy DELETE bilan bo‘shatib bo‘lmaydi. [BR-CANCEL-003](../rules/cancel.md#br-cancel-003) · [BR-MATERIAL-011](../rules/material.md#br-material-011).
- **Takror va parallel amal** PG order va apparat, navbat, boshqaruv, assignment hamda stockni qulflab tekshiradi. Birinchi kirimdan keyin available sharti buziladi. Omborlar ro‘yxati bo‘sh qaytgan store da gscale alohida chaqiriladi.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-173](../http/part-08.md#api-173) `GET /v1/mobile/admin/raw-material-intake-candidates` · [API-172](../http/part-08.md#api-172) `POST /v1/mobile/admin/raw-material-intake`
- **ERP tekshiruvi** [`raw_material_intake_is_available`:63](../../../src/core/production_map/materials/implementation_parts/raw_material_assignment_orders.rs#L63) · [`receive_raw_material_for_active_order`:237](../../../src/core/production_map/materials/implementation_parts/raw_material_assignment_orders.rs#L237) · [`allows_material_intake`:51](../../../src/core/production_map/queue/state.rs#L51)
- **Tranzaksiya belgilari** [`FOR UPDATE`:254](../../../src/db/postgres_production_map_parts/create_opening_wip.rs#L254) · [`BEGIN`:173](../../../src/db/postgres_production_map_parts/create_opening_wip.rs#L173) · [`COMMIT`:266](../../../src/db/postgres_production_map_parts/create_opening_wip.rs#L266)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:205](../../../src/db/postgres_production_map_parts/create_opening_wip.rs#L205) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:238](../../../src/db/postgres_production_map/worker_material_use.rs#L238) · [`UPDATE`:271](../../../src/db/postgres_production_map/worker_material_use.rs#L271) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:184](../../../src/db/postgres_production_map_parts/create_opening_wip.rs#L184) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:228](../../../src/db/postgres_production_map_parts/create_opening_wip.rs#L228) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`INSERT`:235](../../../src/db/postgres_raw_material_events.rs#L235) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:252](../../../src/db/postgres_production_map_parts/create_opening_wip.rs#L252) · [`UPDATE`:343](../../../src/db/postgres_production_map/materials/stock.rs#L343) |

**Boshqa murojaatlar** [BR-CANCEL-001](../rules/cancel.md#br-cancel-001) · [BR-MATERIAL-003](../rules/material.md#br-material-003) · [BR-MATERIAL-004](../rules/material.md#br-material-004) · [BR-MATERIAL-007](../rules/material.md#br-material-007) · [BR-MATERIAL-010](../rules/material.md#br-material-010)

## BR-MATERIAL-006

[BR-MATERIAL-006](../rules/material.md#br-material-006) Bog‘lash so‘rovi · ERP asosiy · [Test](../coverage/material.md#br-material-006)

- **Ijrochi va qaytarish** So‘rovchi, uni hal qiluvchi va materialni oluvchi vazifalari alohida. Boshqa aparatchi bir xil uskunada ishlasa ham requester o‘rniga bekor qila olmaydi. Tasdiqlangan bog‘lanish uchun [BR-MATERIAL-011](../rules/material.md#br-material-011).
- **Takror va parallel amal** Pending yozuvi PG da qulf ostida ko‘riladi. Approve va cancel bir vaqtda kelsa eski holat asosida yana yakuniy qaror yozilmaydi. Jonli xabarni ikkinchi tasdiq deb olmang.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue) · [`AppRoutes.materialTasks`](../navigation.md#route-materialtasks)
- **So‘rov va qabul** [API-247](../http/part-11.md#api-247) `GET /v1/mobile/material-link-requests` · [API-248](../http/part-11.md#api-248) `POST /v1/mobile/material-link-requests`
- **ERP tekshiruvi** [`worker_scope`:53](../../../src/http/handlers/admin/production_maps/material_link_requests.rs#L53) · [`material_link_requests`:201](../../../src/http/handlers/admin/production_maps/material_link_requests.rs#L201) · [`material_link_requests`:255](../../../src/http/handlers/admin/production_maps/material_link_requests.rs#L255)
- **Tranzaksiya belgilari** [`BEGIN`:232](../../../src/db/postgres_production_map/material_link_requests.rs#L232) · [`COMMIT`:241](../../../src/db/postgres_production_map/material_link_requests.rs#L241) · [`FOR UPDATE`:259](../../../src/db/postgres_production_map/material_link_requests.rs#L259) · [`PG_ADVISORY_XACT_LOCK`:175](../../../src/db/postgres_production_map/material_link_requests.rs#L175)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_inventory_placements`](../db/part-03.md#db-032) | [`SELECT`:265](../../../src/db/postgres_production_map/material_link_requests.rs#L265) |
| [`mini_material_link_requests`](../db/part-04.md#db-045) | [`SELECT`:183](../../../src/db/postgres_production_map/material_link_requests.rs#L183) · [`INSERT`:201](../../../src/db/postgres_production_map/material_link_requests.rs#L201) · [`UPDATE`:434](../../../src/db/postgres_production_map/material_link_requests.rs#L434) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:259](../../../src/db/postgres_production_map/material_link_requests.rs#L259) |

## BR-MATERIAL-007

[BR-MATERIAL-007](../rules/material.md#br-material-007) Ishchi materialni o‘zi tanlashi · ERP + V2 · [Test](../coverage/material.md#br-material-007)

- **Ijrochi va qaytarish** Avvalgi actor va hozirgi role yoki ref farq qilsa takroriy muvaffaqiyat tarmog‘i ishlamaydi. Ishchining o‘zi tanlagani in_use ni erkin uzish huquqini bermaydi.
- **Takror va parallel amal** PG da apparat, order, navbat, stock, assignment va placement qayta tekshiriladi. Bir xil versiya boshqa order talabini bekor qilmaydi. Eski menyu bilan POST xato berishi mumkin.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-446](../http/part-19.md#api-446) `GET /v1/mobile/worker-material-use` · [API-447](../http/part-19.md#api-447) `POST /v1/mobile/worker-material-use`
- **ERP tekshiruvi** [`worker_material_use`:45](../../../src/http/handlers/admin/production_maps/worker_material_use.rs#L45) · [`worker_material_use`:71](../../../src/http/handlers/admin/production_maps/worker_material_use.rs#L71)
- **Tranzaksiya belgilari** [`BEGIN`:64](../../../src/db/postgres_production_map/worker_material_use.rs#L64) · [`FOR SHARE`:75](../../../src/db/postgres_production_map/worker_material_use.rs#L75) · [`FOR UPDATE`:86](../../../src/db/postgres_production_map/worker_material_use.rs#L86) · [`COMMIT`:148](../../../src/db/postgres_production_map/worker_material_use.rs#L148) · [`ON CONFLICT`:205](../../../src/db/postgres_production_map/materials/rules.rs#L205)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:75](../../../src/db/postgres_production_map/worker_material_use.rs#L75) |
| [`mini_inventory_placements`](../db/part-03.md#db-032) | [`SELECT`:165](../../../src/db/postgres_production_map/worker_material_use.rs#L165) |
| [`mini_items`](../db/part-03.md#db-039) | [`SELECT`:158](../../../src/db/postgres_production_map/worker_material_use.rs#L158) |
| [`mini_order_control_states`](../db/part-04.md#db-049) | [`SELECT`:102](../../../src/db/postgres_production_map/worker_material_use.rs#L102) |
| [`mini_production_maps`](../db/part-08.md#db-093) | [`SELECT`:86](../../../src/db/postgres_production_map/worker_material_use.rs#L86) |
| [`mini_queue_states`](../db/part-10.md#db-127) | [`SELECT`:114](../../../src/db/postgres_production_map/worker_material_use.rs#L114) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:136](../../../src/db/postgres_production_map/worker_material_use.rs#L136) · [`INSERT`:202](../../../src/db/postgres_production_map/materials/rules.rs#L202) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:129](../../../src/db/postgres_production_map/worker_material_use.rs#L129) |

**Boshqa murojaatlar** [BR-MATERIAL-006](../rules/material.md#br-material-006) · [BR-MATERIAL-009](../rules/material.md#br-material-009)

## BR-MATERIAL-008

[BR-MATERIAL-008](../rules/material.md#br-material-008) Qatlam hisoblagichi · ERP + V2 · [Test](../coverage/material.md#br-material-008)

- **Ijrochi va qaytarish** Yangi o‘lchov joriy vakolat, sessiya va qatlamga bog‘liq. Eski ijrochining yozuvi o‘z ref va ismi bilan qoladi. Yechish yangi revision, avvalgi o‘lchovni o‘chirmaydi.
- **Takror va parallel amal** Order va apparat qulfi olinadi. Takror topilsa counter_mm, barcode va actor_ref tengligi ko‘riladi. Shu tekshiruvda checkpoint va actor role alohida solishtirilmaydi. Boshqa qiymat eski versiya ziddiyati.
- **V2 konteksti** [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue)
- **So‘rov va qabul** [API-245](../http/part-11.md#api-245) `GET /v1/mobile/layer-roll-readings` · [API-246](../http/part-11.md#api-246) `POST /v1/mobile/layer-roll-readings`
- **ERP tekshiruvi** [`layer_roll_readings`:21](../../../src/http/handlers/admin/production_maps/layer_roll_readings.rs#L21)
- **Tranzaksiya belgilari** [`BEGIN`:312](../../../src/db/postgres_production_map/layer_roll_readings.rs#L312) · [`COMMIT`:345](../../../src/db/postgres_production_map/layer_roll_readings.rs#L345) · [`Order va apparat qulfi`:314](../../../src/db/postgres_production_map/layer_roll_readings.rs#L314)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_layer_roll_readings`](../db/part-04.md#db-044) | [`SELECT`:171](../../../src/db/postgres_production_map/layer_roll_readings.rs#L171) · [`INSERT`:395](../../../src/db/postgres_production_map/layer_roll_readings.rs#L395) |
| [`mini_order_run_sessions`](../db/part-05.md#db-058) | [`SELECT`:171](../../../src/db/postgres_production_map/layer_roll_readings.rs#L171) |

**Boshqa murojaatlar** [BR-CALC-003](../rules/calc.md#br-calc-003)

## BR-MATERIAL-009

[BR-MATERIAL-009](../rules/material.md#br-material-009) Apparatning material talabini o‘zgartirish · ERP asosiy · [Test](../coverage/material.md#br-material-009)

- **Ijrochi va qaytarish** Apparatga tayinlanganlik RawMaterialRuleManage o‘rnini bosmaydi. Oldingi konfiguratsiyani tiklash ham joriy revision bilan yangi tahrir.
- **Takror va parallel amal** Bitta kalit boshqa principalning buyrug‘ini takrorlamaydi. Qulf ostida tekshiriladigan versiya parallel tahrirda muhim. Yangi talab ochiq skan oynasidagi eski nomzodlarga ta’sir qiladi.
- **V2 konteksti** [`AppRoutes.adminRawMaterialRules`](../navigation.md#route-adminrawmaterialrules)
- **So‘rov va qabul** [API-174](../http/part-08.md#api-174) `GET /v1/mobile/admin/raw-material-rules` · [API-175](../http/part-08.md#api-175) `PUT /v1/mobile/admin/raw-material-rules`
- **ERP tekshiruvi** [`apply_patch`:248](../../../src/core/apparatus_standard/service/repository.rs#L248)
- **Tranzaksiya belgilari** [`BEGIN`:39](../../../src/db/postgres_canonical_apparatus/mutations.rs#L39) · [`PG_ADVISORY_XACT_LOCK`:47](../../../src/db/postgres_canonical_apparatus/mutations.rs#L47) · [`COMMIT`:118](../../../src/db/postgres_canonical_apparatus/mutations.rs#L118) · [`ON CONFLICT`:137](../../../src/db/postgres_canonical_apparatus/projections.rs#L137)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus_material_rules`](../db/part-01.md#db-007) | [`INSERT`:133](../../../src/db/postgres_canonical_apparatus/projections.rs#L133) |

**Boshqa murojaatlar** [BR-MACHINE-008](../rules/machine.md#br-machine-008)

## BR-MATERIAL-010

[BR-MATERIAL-010](../rules/material.md#br-material-010) Material balansi · ERP + V2 · [Test](../coverage/material.md#br-material-010)

- **Ijrochi va qaytarish** Javobni ko‘rish huquqi chaqiruvchi endpointga tegishli. Miqdor uchun qabul qiluvchi shaxsi emas, bandlikdagi order solishtiriladi. Hisobni o‘zi orqaga qaytarmaydi.
- **Takror va parallel amal** Qayta o‘qishda yangi stock ko‘rinishi mumkin. Bitta javobdagi nolni tarixda umuman sarf bo‘lmaganiga dalil qilib bo‘lmaydi. Yakka o‘qishda stock xatosi ham yo‘q qiymatga aylanishi mumkin.
- **V2 konteksti** [`AppRoutes.adminRawMaterialAssignments`](../navigation.md#route-adminrawmaterialassignments) · [`AppRoutes.apparatusQueue`](../navigation.md#route-apparatusqueue) · [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders) · [`AppRoutes.materialHome`](../navigation.md#route-materialhome) · [`AppRoutes.materialHistory`](../navigation.md#route-materialhistory)
- **V2 holati yoki taqdimot** [`remainingQty`:23](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_helpers.dart#L23) · [`_rawMaterialBalances`:29](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_helpers.dart#L29) · [`_rawMaterialBalances`:42](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_helpers.dart#L42) · [`build`:1774](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/detail_widgets.dart#L1774) · [`SizedBox`:890](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/detail_material_widgets.dart#L890)
- **So‘rov va qabul** [API-164](../http/part-07.md#api-164) `GET /v1/mobile/admin/raw-material-assignments` · [API-165](../http/part-07.md#api-165) `POST /v1/mobile/admin/raw-material-assignments` · [API-163](../http/part-07.md#api-163) `DELETE /v1/mobile/admin/raw-material-assignments` · [API-178](../http/part-08.md#api-178) `GET /v1/mobile/admin/raw-material-start-requirements` · [API-172](../http/part-08.md#api-172) `POST /v1/mobile/admin/raw-material-intake` · [API-171](../http/part-08.md#api-171) `GET /v1/mobile/admin/raw-material-history` · [API-173](../http/part-08.md#api-173) `GET /v1/mobile/admin/raw-material-intake-candidates`
- **ERP tekshiruvi** [`raw_material_assignment_response`:382](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_intake_candidates.rs#L382) · [`format_assignment_response`:421](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_intake_candidates.rs#L421) · [`raw_material_assignment_quantities`:461](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_intake_candidates.rs#L461) · [`raw_material_assignment_quantities`:473](../../../src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_intake_candidates.rs#L473)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`SELECT`:156](../../../src/db/postgres_production_map/materials/rules.rs#L156) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:193](../../../src/db/postgres_gscale_receipt_store.rs#L193) |

## BR-MATERIAL-011

[BR-MATERIAL-011](../rules/material.md#br-material-011) Materialni orderdan uzish · ERP + V2 · [Test](../coverage/material.md#br-material-011)

- **Ijrochi va qaytarish** Uzuvchi va dastlab bog‘lagan shaxs alohida qayd qilinadi. Qayta ulash yangi POST va dolzarb stock shartlariga bog‘liq. Alohida unassignment jurnalidagi xato ogohlantirishga tushadi.
- **Takror va parallel amal** queue_action_guard va PG stock qulfi bor. Birinchi uzishdan so‘ng takrorda yozuv topilmaydi. Inventar bir nechta DELETE ni ketma-ket yuboradi. Keyingi xatoda oldingi uzishlar saqlanishi mumkin.
- **V2 konteksti** [`AppRoutes.adminRawMaterialAssignments`](../navigation.md#route-adminrawmaterialassignments) · [`AppRoutes.adminProductionMapOrders`](../navigation.md#route-adminproductionmaporders) · [`AppRoutes.materialHome`](../navigation.md#route-materialhome) · [`AppRoutes.inventoryMovements`](../navigation.md#route-inventorymovements)
- **V2 holati yoki taqdimot** [`scannedRawMaterialStatus`:25](../../../../accord_mobile_v2/lib/src/features/raw_materials/logic/assignment_status.dart#L25) · [`scannedRawMaterialCanBeUnlinked`:40](../../../../accord_mobile_v2/lib/src/features/raw_materials/logic/assignment_status.dart#L40) · [`SizedBox`:496](../../../../accord_mobile_v2/lib/src/features/raw_materials/presentation/assignment/assignment_detail_cards.dart#L496) · [`SizedBox`:587](../../../../accord_mobile_v2/lib/src/features/raw_materials/presentation/assignment/assignment_detail_cards.dart#L587) · [`build`:82](../../../../accord_mobile_v2/lib/src/features/raw_materials/presentation/assignment/manual_assignment_sheets.dart#L82) · [`_unlink`:230](../../../../accord_mobile_v2/lib/src/features/raw_materials/presentation/assignment/assignment_actions_and_qr_tab.dart#L230) · [`_rawMaterialAssignmentIsLocked`:68](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_helpers.dart#L68) · [`_unlinkMaterialAssignment`:1317](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L1317) · [`ValueKey`:1343](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L1343) · [`_unlink`:300](../../../../accord_mobile_v2/lib/src/features/material_taminotchi/presentation/widgets/raw_material_order_assignment_section.dart#L300) · [`measureText`:415](../../../../accord_mobile_v2/lib/src/features/material_taminotchi/presentation/widgets/raw_material_order_assignment_section.dart#L415) · [`_unlinkSelectedRawMaterials`:203](../../../../accord_mobile_v2/lib/src/features/inventory/presentation/inventory_movements_screen__InventoryMovementsScreenState_methods_02.dart#L203)
- **So‘rov va qabul** [API-163](../http/part-07.md#api-163) `DELETE /v1/mobile/admin/raw-material-assignments`
- **ERP tekshiruvi** [`unlink_raw_material_assignment`:170](../../../src/core/production_map/materials/implementation_parts/raw_material_assignment_orders.rs#L170) · [`unlink_raw_material_assignment_under_queue_guard`:188](../../../src/core/production_map/materials/implementation_parts/raw_material_assignment_orders.rs#L188)
- **Tranzaksiya belgilari** [`BEGIN`:232](../../../src/db/postgres_production_map/materials/rules.rs#L232) · [`FOR UPDATE`:257](../../../src/db/postgres_production_map/materials/rules.rs#L257) · [`COMMIT`:304](../../../src/db/postgres_production_map/materials/rules.rs#L304)

| Jadval yoki ko‘rinish | SQL va sxema dalili |
|---|---|
| [`mini_apparatus`](../db/part-01.md#db-002) | [`SELECT`:276](../../../src/db/postgres_production_map/materials/rules.rs#L276) |
| [`mini_raw_material_assignments`](../db/part-10.md#db-130) | [`DELETE`:270](../../../src/db/postgres_production_map/materials/rules.rs#L270) |
| [`mini_raw_material_events`](../db/part-11.md#db-131) | [`INSERT`:235](../../../src/db/postgres_raw_material_events.rs#L235) |
| [`mini_raw_material_stock`](../db/part-11.md#db-141) | [`SELECT`:255](../../../src/db/postgres_production_map/materials/rules.rs#L255) · [`UPDATE`:288](../../../src/db/postgres_production_map/materials/rules.rs#L288) |
