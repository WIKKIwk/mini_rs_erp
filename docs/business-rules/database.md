# PostgreSQL va boshqa saqlash joylari

[Indeks](INDEX.md) · [Amallar va ta’sir](dependencies.md) · [Holatlar](states.md) · [Xavflar](risks.md)

171 ta jadval, 3 ta ko‘rinish. 245 kartada tegishli SQL funksiyasi yoki migratsiyasiga havola bor. 197 kartaning manbasida tranzaksiya, qulf yoki to‘qnashuv tekshiruviga havola ajratildi. Bu sonlar bazadagi yozuvlar sanog‘i emas.

## Qanday o‘qiladi

- Har bir DB raqami dastlabki DDL, tanlangan cheklovlar, shu obyekt tilga olingan keyingi migratsiyalar, tegishli SQL va qoida ID lariga olib boradi. Bir xil amal bir necha jadvalga tegishi mumkin. ID bo‘yicha qaytish uchun qoidaning **Iz** havolasini oching.
- SQL manbasi kartada ko‘rsatilgan funksiya, konstanta yoki butun SQL so‘rovi doirasida olindi. SELECT ichiga JOIN ham kiradi. INSERT ichida ON CONFLICT bo‘lishi mumkin. Bir xil yordamchi bir necha tarmoqda ishlatiladi. Masalan, barcha Start lar yangi chiqish yozmaydi. Aniq shartni kartadagi holat va funksiya ichidagi shart bilan tekshiring. DDL sxema dalili. KEY dinamik jadval tanlovi.
- Dastlabki CREATE ichidagi birinchi PRIMARY KEY, UNIQUE, REFERENCES va CHECK nuqtalari, ALTER, indeks yoki trigger uchragan migratsiya uchun birinchi mos nuqta beriladi. Keyingi DROP, almashtirishlar, JSON ichki maydonlari va dinamik SQL uchun tegishli faylni to‘liq ko‘ring. Migratsiyalar repo holatini tavsiflaydi. Ishlayotgan PostgreSQL sxemasi yoki satrlari bilan solishtirish o‘tkazilmadi.

## Umumiy tranzaksiyalar

- [BR-RUN-001](rules/run.md#br-run-001) · [BR-PAUSE-003](rules/pause.md#br-pause-003) · [BR-PAUSE-006](rules/pause.md#br-pause-006) · [BR-RUN-005](rules/run.md#br-run-005) · [BR-RUN-007](rules/run.md#br-run-007) uchun [`apply_queue_progress_tx`:135](../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L135) holat, checkpoint, resurs va bosqichni tekshiradi. [`apply_queue_progress_tx`:246](../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L246) navbat va eventni, [`apply_queue_progress_tx`:317](../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L317) mavjud payloadga qarab session, progress, chiqindi, batch, paddon, kirim, qolip va bo‘yoqni bir tx ichida yozadi. [`apply_queue_progress_tx`:368](../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L368) skan kvitansiyasi va lifecycle ga o‘tadi. [BR-SYNC-006](rules/sync.md#br-sync-006) commitdan keyingi javob chegarasidir.
- [BR-CANCEL-001](rules/cancel.md#br-cancel-001) · [BR-CANCEL-003](rules/cancel.md#br-cancel-003) · [BR-CANCEL-005](rules/cancel.md#br-cancel-005) · [BR-CLOSE-002](rules/close.md#br-close-002) · [BR-CLOSE-004](rules/close.md#br-close-004) ning o‘z lock, receipt va saqlash yo‘llari bor. Rollback so‘zi biznesdagi qaytarish, SQL xatodagi rollback va saqlanib ulgurgan amal uchun kompensatsiya ma’nolarida keladi. Birinchisi tarix qoldiradi. Qayta o‘qish yoki tashqi jo‘natish xatosi oldingi commitni bekor qilmaydi.
- [BR-ACCESS-007](rules/access.md#br-access-007) · [BR-ACCESS-008](rules/access.md#br-access-008) · [BR-MACHINE-002](rules/machine.md#br-machine-002) rol va assignment uchun [`put_role_definition`:53](../../src/store/role_store.rs#L53) hamda [`put_role_assignment`:66](../../src/store/role_store.rs#L66) fayl saqlagichiga qarang. [BR-ACCESS-015](rules/access.md#br-access-015) login sessiyasi, [BR-RUN-001](rules/run.md#br-run-001) ish sessiyasi. [BR-SYNC-013](rules/sync.md#br-sync-013) · [BR-PAINT-005](rules/paint.md#br-paint-005) V2 mahalliy saqlashga ham tegishli.
- [BR-RUN-005](rules/run.md#br-run-005) · [BR-QR-002](rules/qr.md#br-qr-002) da `mini_order_run_input_links`, `mini_rezka_active_partial_rolls` va `mini_progress_batch_input_links` eski nusxalar. [`mini_progress_batch_input_links`:70](../../migrations/postgres/0085_rezka_merge_lineage.sql#L70) bilan birga [`mini_progress_batch_input_links`:577](../../migrations/postgres/0092_rezka_lineage_payload_cutover.sql#L577) ni o‘qing. [BR-HISTORY-004](rules/history.md#br-history-004) uchun `mini_audit_qr_groups` tarixiy yechim, [`mini_audit_qr_change`:1](../../migrations/postgres/0223_read_time_qr_audit.sql#L1) dagi o‘zgarishga qarang.

## Nom bo‘yicha qidiruv

| DDL va kod | PostgreSQL obyekti | Turi | Karta | Modul |
|---|---|---|---|---|
| [DB-001](db/part-01.md#db-001) | `mini_active_rezka_paddons` | TABLE | 3 | PADDON |
| [DB-002](db/part-01.md#db-002) | `mini_apparatus` | TABLE | 52 | MACHINE, QUEUE, RUN, PAUSE, CANCEL, CLOSE, MAP, REZKA, MATERIAL, HISTORY, PADDON, QOLIP, WASTE, TRAIN |
| [DB-003](db/part-01.md#db-003) | `mini_apparatus_capacity_profiles` | TABLE | 1 | QUEUE |
| [DB-004](db/part-01.md#db-004) | `mini_apparatus_collection_members` | TABLE | 1 | MACHINE |
| [DB-005](db/part-01.md#db-005) | `mini_apparatus_collections` | TABLE | 1 | MACHINE |
| [DB-006](db/part-01.md#db-006) | `mini_apparatus_downtimes` | TABLE | 2 | QUEUE |
| [DB-007](db/part-01.md#db-007) | `mini_apparatus_material_rules` | TABLE | 1 | MATERIAL |
| [DB-008](db/part-01.md#db-008) | `mini_apparatus_order_transfers` | TABLE | 3 | MAP, HISTORY |
| [DB-009](db/part-01.md#db-009) | `mini_apparatus_queue_policies` | TABLE | 1 | QUEUE |
| [DB-010](db/part-01.md#db-010) | `mini_apparatus_schedule_reservations` | TABLE | 7 | QUEUE, CANCEL, CLOSE, MAP |
| [DB-011](db/part-01.md#db-011) | `mini_auth_accounts` | TABLE | 3 | ACCESS |
| [DB-012](db/part-01.md#db-012) | `mini_auth_builtin_identities` | TABLE | 1 | ACCESS |
| [DB-013](db/part-01.md#db-013) | `mini_auth_code_vault` | TABLE | 2 | ACCESS |
| [DB-014](db/part-02.md#db-014) | `mini_bosma_astatka_reports` | TABLE | 1 | HISTORY |
| [DB-015](db/part-02.md#db-015) | `mini_calculate_materials` | TABLE | 3 | CALC, FORMULA |
| [DB-016](db/part-02.md#db-016) | `mini_canonical_apparatus_change_outbox` | TABLE | 3 | MACHINE |
| [DB-017](db/part-02.md#db-017) | `mini_canonical_apparatus_heads` | TABLE | 1 | MACHINE |
| [DB-018](db/part-02.md#db-018) | `mini_canonical_apparatus_identities` | TABLE | 1 | MACHINE |
| [DB-019](db/part-02.md#db-019) | `mini_canonical_apparatus_revisions` | TABLE | 3 | MACHINE |
| [DB-020](db/part-02.md#db-020) | `mini_combo_masters` | TABLE | 1 | PLAN |
| [DB-021](db/part-02.md#db-021) | `mini_combo_revisions` | TABLE | 3 | PLAN |
| [DB-022](db/part-02.md#db-022) | `mini_customer_items` | TABLE | 7 | PREP, QOLIP, PLAN, CATALOG |
| [DB-023](db/part-02.md#db-023) | `mini_customers` | TABLE | 5 | QOLIP, PLAN, CATALOG |
| [DB-024](db/part-02.md#db-024) | `mini_engine_events` | TABLE | 4 | MAP, QOLIP |
| [DB-025](db/part-02.md#db-025) | `mini_factory_location_apparatus_links` | TABLE | 1 | MACHINE |
| [DB-026](db/part-02.md#db-026) | `mini_factory_locations` | TABLE | 1 | MACHINE |
| [DB-027](db/part-03.md#db-027) | `mini_finished_goods_stock` | TABLE | 11 | MAP, PREP, PADDON, STOCK, CATALOG |
| [DB-028](db/part-03.md#db-028) | `mini_gscale_receipts` | TABLE | 18 | HISTORY, PREP, CUT, SYNC, BATCH, STOCK, CATALOG |
| [DB-029](db/part-03.md#db-029) | `mini_idempotency_keys` | TABLE | 1 | MAP |
| [DB-030](db/part-03.md#db-030) | `mini_inventory_locations` | TABLE | 7 | PREP, PADDON, STOCK |
| [DB-031](db/part-03.md#db-031) | `mini_inventory_movement_events` | TABLE | 5 | MATERIAL, PADDON, STOCK |
| [DB-032](db/part-03.md#db-032) | `mini_inventory_placements` | TABLE | 12 | WIP, MATERIAL, PREP, STOCK |
| [DB-033](db/part-03.md#db-033) | `mini_inventory_transfer_actions` | TABLE | 2 | STOCK |
| [DB-034](db/part-03.md#db-034) | `mini_inventory_transfer_chat_outbox` | TABLE | 2 | STOCK |
| [DB-035](db/part-03.md#db-035) | `mini_inventory_transfer_lines` | TABLE | 5 | PREP, STOCK |
| [DB-036](db/part-03.md#db-036) | `mini_inventory_transfers` | TABLE | 7 | PREP, PADDON, STOCK |
| [DB-037](db/part-03.md#db-037) | `mini_item_groups` | TABLE | 4 | PREP, QOLIP, PLAN, CATALOG |
| [DB-038](db/part-03.md#db-038) | `mini_item_manual_covers` | TABLE | 1 | CATALOG |
| [DB-039](db/part-03.md#db-039) | `mini_items` | TABLE | 28 | MATERIAL, HISTORY, PREP, CUT, FORMULA, PADDON, QOLIP, STOCK, PLAN, CATALOG |
| [DB-040](db/part-04.md#db-040) | `mini_lamination_astatka_operations` | TABLE | 1 | HISTORY |
| [DB-041](db/part-04.md#db-041) | `mini_lamination_settings` | TABLE | 1 | MACHINE |
| [DB-042](db/part-04.md#db-042) | `mini_laminatsiya_astatka_reports` | TABLE | 3 | MAP, HISTORY |
| [DB-043](db/part-04.md#db-043) | `mini_layer_remainder_operations` | TABLE | 7 | CLOSE, MAP, WIP, HISTORY |
| [DB-044](db/part-04.md#db-044) | `mini_layer_roll_readings` | TABLE | 4 | CANCEL, MATERIAL |
| [DB-045](db/part-04.md#db-045) | `mini_material_link_requests` | TABLE | 1 | MATERIAL |
| [DB-046](db/part-04.md#db-046) | `mini_material_warehouse_receipts` | TABLE | 1 | PREP |
| [DB-047](db/part-04.md#db-047) | `mini_opening_wip_batches` | TABLE | 13 | RUN, PAUSE, CANCEL, CLOSE, MAP, WIP |
| [DB-048](db/part-04.md#db-048) | `mini_opening_wip_intakes` | TABLE | 7 | CLOSE, MAP, WIP |
| [DB-049](db/part-04.md#db-049) | `mini_order_control_states` | TABLE | 30 | QUEUE, RUN, PAUSE, CANCEL, CLOSE, MAP, WIP, REZKA, MATERIAL, HISTORY, PREP, PADDON, QOLIP |
| [DB-050](db/part-04.md#db-050) | `mini_order_creation_receipts` | TABLE | 1 | PLAN |
| [DB-051](db/part-04.md#db-051) | `mini_order_document_numbers` | TABLE | 3 | MAP, HISTORY |
| [DB-052](db/part-04.md#db-052) | `mini_order_freeze_chat_outbox` | TABLE | 3 | MAP, HISTORY |
| [DB-053](db/part-05.md#db-053) | `mini_order_freeze_requests` | TABLE | 4 | MAP, HISTORY |
| [DB-054](db/part-05.md#db-054) | `mini_order_page_revision` | TABLE | 1 | SYNC |
| [DB-055](db/part-05.md#db-055) | `mini_order_print_side_preferences` | TABLE | 1 | PLAN |
| [DB-056](db/part-05.md#db-056) | `mini_order_products` | TABLE | 7 | MAP, PREP, FORMULA, PLAN, CATALOG |
| [DB-057](db/part-05.md#db-057) | `mini_order_progress_events` | TABLE | 19 | RUN, PAUSE, CANCEL, CLOSE, MAP, WIP, REZKA, CALC |
| [DB-058](db/part-05.md#db-058) | `mini_order_run_sessions` | TABLE | 50 | QUEUE, RUN, PAUSE, CANCEL, CLOSE, MAP, WIP, QR, REZKA, MATERIAL, HISTORY, PREP, PADDON, QOLIP, SYNC, CATALOG |
| [DB-059](db/part-05.md#db-059) | `mini_orders` | TABLE | 12 | MACHINE, MAP, CALC, HISTORY, PREP, SYNC, PLAN, CATALOG |
| [DB-060](db/part-05.md#db-060) | `mini_paddon_items` | TABLE | 7 | CLOSE, MAP, PADDON |
| [DB-061](db/part-05.md#db-061) | `mini_paddon_management_settings` | TABLE | 3 | PADDON |
| [DB-062](db/part-05.md#db-062) | `mini_paddon_print_successors` | TABLE | 2 | PADDON |
| [DB-063](db/part-05.md#db-063) | `mini_paddon_receipt_lines` | TABLE | 5 | CLOSE, PADDON, STOCK |
| [DB-064](db/part-05.md#db-064) | `mini_paddon_sequence` | TABLE | 1 | PADDON |
| [DB-065](db/part-05.md#db-065) | `mini_paddons` | TABLE | 11 | CLOSE, MAP, PADDON |
| [DB-066](db/part-06.md#db-066) | `mini_pending_orders` | TABLE | 4 | MAP |
| [DB-067](db/part-06.md#db-067) | `mini_preparation_allocations` | TABLE | 2 | PREP |
| [DB-068](db/part-06.md#db-068) | `mini_preparation_apparatus_settings` | TABLE | 3 | PREP, CUT |
| [DB-069](db/part-06.md#db-069) | `mini_preparation_cutting_events` | TABLE | 6 | CUT |
| [DB-070](db/part-06.md#db-070) | `mini_preparation_cutting_jobs` | TABLE | 15 | HISTORY, PREP, CUT, SYNC |
| [DB-071](db/part-06.md#db-071) | `mini_preparation_cutting_plan_edits` | TABLE | 1 | CUT |
| [DB-072](db/part-06.md#db-072) | `mini_preparation_formula_revisions` | TABLE | 2 | FORMULA |
| [DB-073](db/part-06.md#db-073) | `mini_preparation_formula_sets` | TABLE | 2 | FORMULA |
| [DB-074](db/part-06.md#db-074) | `mini_preparation_formula_variants` | TABLE | 5 | FORMULA |
| [DB-075](db/part-06.md#db-075) | `mini_preparation_formulas` | TABLE | 5 | PREP, FORMULA |
| [DB-076](db/part-06.md#db-076) | `mini_preparation_material_responsibilities` | TABLE | 6 | PREP, CUT, FORMULA |
| [DB-077](db/part-06.md#db-077) | `mini_preparation_material_warehouse_scopes` | TABLE | 5 | PREP, STOCK |
| [DB-078](db/part-06.md#db-078) | `mini_preparation_materials` | TABLE | 6 | PREP, STOCK |
| [DB-079](db/part-07.md#db-079) | `mini_preparation_operations` | TABLE | 6 | PREP |
| [DB-080](db/part-07.md#db-080) | `mini_preparation_order_formula_exclusions` | TABLE | 4 | FORMULA |
| [DB-081](db/part-07.md#db-081) | `mini_preparation_order_formula_selections` | TABLE | 4 | FORMULA |
| [DB-082](db/part-07.md#db-082) | `mini_preparation_output_notes` | TABLE | 2 | HISTORY |
| [DB-083](db/part-07.md#db-083) | `mini_preparation_production_order_notes` | TABLE | 3 | MAP, HISTORY |
| [DB-084](db/part-07.md#db-084) | `mini_preparation_receipt_reversals` | TABLE | 1 | PREP |
| [DB-085](db/part-07.md#db-085) | `mini_preparation_receipts` | TABLE | 7 | PREP, PADDON, STOCK |
| [DB-086](db/part-07.md#db-086) | `mini_preparation_team_memberships` | TABLE | 7 | ACCESS, PREP, CUT |
| [DB-087](db/part-07.md#db-087) | `mini_preparation_teams` | TABLE | 1 | PREP |
| [DB-088](db/part-07.md#db-088) | `mini_preparation_warehouse_history_names` | TABLE | 3 | PREP |
| [DB-089](db/part-07.md#db-089) | `mini_preparation_worker_credentials` | TABLE | 4 | ACCESS, PREP, CUT |
| [DB-090](db/part-07.md#db-090) | `mini_print_preflight_holds` | TABLE | 11 | QUEUE, RUN, CLOSE, MAP, PREP |
| [DB-091](db/part-07.md#db-091) | `mini_production_map_edges` | TABLE | 6 | MAP |
| [DB-092](db/part-08.md#db-092) | `mini_production_map_nodes` | TABLE | 7 | MAP, PREP |
| [DB-093](db/part-08.md#db-093) | `mini_production_maps` | TABLE | 58 | MACHINE, RUN, PAUSE, CANCEL, CLOSE, MAP, WIP, REZKA, MATERIAL, CALC, HISTORY, PREP, FORMULA, PADDON, QOLIP, SYNC, PLAN, CATALOG |
| [DB-094](db/part-08.md#db-094) | `mini_production_order_creators` | TABLE | 1 | PLAN |
| [DB-095](db/part-08.md#db-095) | `mini_production_order_lifecycle_events` | TABLE | 7 | RUN, CLOSE, MAP, PADDON |
| [DB-096](db/part-08.md#db-096) | `mini_progress_batch_corrections` | TABLE | 4 | MAP, QR, CALC, HISTORY |
| [DB-097](db/part-08.md#db-097) | `mini_progress_batch_lifecycle_totals` | TABLE | 5 | RUN, CLOSE, REZKA, PADDON |
| [DB-098](db/part-08.md#db-098) | `mini_progress_batch_work_inputs` | TABLE | 2 | MAP, WIP |
| [DB-099](db/part-08.md#db-099) | `mini_progress_batches` | TABLE | 37 | RUN, PAUSE, CANCEL, CLOSE, MAP, WIP, QR, REZKA, CALC, HISTORY, PREP, PADDON, CATALOG |
| [DB-100](db/part-08.md#db-100) | `mini_qolip_archive_entries` | TABLE | 1 | QOLIP |
| [DB-101](db/part-08.md#db-101) | `mini_qolip_archive_paddon_information` | TABLE | 1 | QOLIP |
| [DB-102](db/part-08.md#db-102) | `mini_qolip_cell_qrs` | TABLE | 2 | PREP, QOLIP |
| [DB-103](db/part-08.md#db-103) | `mini_qolip_checkouts` | TABLE | 13 | CLOSE, MAP, PREP, QOLIP, CATALOG |
| [DB-104](db/part-08.md#db-104) | `mini_qolip_effective_product_molds` | VIEW | 4 | QOLIP |
| [DB-105](db/part-09.md#db-105) | `mini_qolip_locations` | TABLE | 14 | MAP, PREP, QOLIP, STOCK, CATALOG |
| [DB-106](db/part-09.md#db-106) | `mini_qolip_mileage_contributions` | TABLE | 1 | QOLIP |
| [DB-107](db/part-09.md#db-107) | `mini_qolip_mileage_cycles` | TABLE | 1 | QOLIP |
| [DB-108](db/part-09.md#db-108) | `mini_qolip_order_notes` | TABLE | 1 | MAP |
| [DB-109](db/part-09.md#db-109) | `mini_qolip_paddon_events` | TABLE | 1 | QOLIP |
| [DB-110](db/part-09.md#db-110) | `mini_qolip_paddon_information` | TABLE | 1 | QOLIP |
| [DB-111](db/part-09.md#db-111) | `mini_qolip_paddon_members` | TABLE | 1 | QOLIP |
| [DB-112](db/part-09.md#db-112) | `mini_qolip_paddons` | TABLE | 1 | QOLIP |
| [DB-113](db/part-09.md#db-113) | `mini_qolip_product_information` | TABLE | 1 | QOLIP |
| [DB-114](db/part-09.md#db-114) | `mini_qolip_product_overrides` | TABLE | 2 | QOLIP |
| [DB-115](db/part-09.md#db-115) | `mini_qolip_product_specs` | TABLE | 7 | PREP, QOLIP, CATALOG |
| [DB-116](db/part-09.md#db-116) | `mini_qolip_rework_requests` | TABLE | 1 | QOLIP |
| [DB-117](db/part-09.md#db-117) | `mini_qolip_reworks` | TABLE | 2 | QOLIP |
| [DB-118](db/part-10.md#db-118) | `mini_qolip_set_names` | TABLE | 1 | QOLIP |
| [DB-119](db/part-10.md#db-119) | `mini_qolip_set_products` | TABLE | 2 | QOLIP |
| [DB-120](db/part-10.md#db-120) | `mini_qolip_sets` | TABLE | 1 | QOLIP |
| [DB-121](db/part-10.md#db-121) | `mini_qolip_start_settings` | TABLE | 1 | QOLIP |
| [DB-122](db/part-10.md#db-122) | `mini_qolip_storage_requests` | TABLE | 1 | QOLIP |
| [DB-123](db/part-10.md#db-123) | `mini_queue_action_events` | TABLE | 26 | RUN, PAUSE, CANCEL, CLOSE, MAP, HISTORY, PADDON |
| [DB-124](db/part-10.md#db-124) | `mini_queue_events` | TABLE | 4 | QUEUE, MAP, SYNC |
| [DB-125](db/part-10.md#db-125) | `mini_queue_reorder_commands` | TABLE | 1 | QUEUE |
| [DB-126](db/part-10.md#db-126) | `mini_queue_sequences` | TABLE | 12 | QUEUE, RUN, PAUSE, MAP, HISTORY, PREP |
| [DB-127](db/part-10.md#db-127) | `mini_queue_states` | TABLE | 39 | QUEUE, RUN, PAUSE, CANCEL, CLOSE, MAP, MATERIAL, HISTORY, PREP, PADDON, QOLIP, CATALOG |
| [DB-128](db/part-10.md#db-128) | `mini_quick_order_images` | TABLE | 4 | MAP, HISTORY, PLAN |
| [DB-129](db/part-10.md#db-129) | `mini_quick_order_templates` | TABLE | 11 | MAP, HISTORY, PREP, FORMULA, PLAN, CATALOG |
| [DB-130](db/part-10.md#db-130) | `mini_raw_material_assignments` | TABLE | 29 | RUN, PAUSE, CLOSE, MAP, WIP, MATERIAL, PREP, CUT, SPLIT, BATCH, STOCK, CATALOG |
| [DB-131](db/part-11.md#db-131) | `mini_raw_material_events` | TABLE | 26 | RUN, PAUSE, CANCEL, CLOSE, MAP, WIP, MATERIAL, HISTORY, PREP, SPLIT, SYNC, STOCK |
| [DB-132](db/part-11.md#db-132) | `mini_raw_material_paddon_attachments` | TABLE | 1 | PADDON |
| [DB-133](db/part-11.md#db-133) | `mini_raw_material_paddon_issue_history` | VIEW | 1 | PADDON |
| [DB-134](db/part-11.md#db-134) | `mini_raw_material_paddon_issues` | TABLE | 2 | PADDON |
| [DB-135](db/part-11.md#db-135) | `mini_raw_material_paddon_label_prints` | TABLE | 1 | PADDON |
| [DB-136](db/part-11.md#db-136) | `mini_raw_material_paddon_units` | TABLE | 6 | HISTORY, SPLIT, PADDON, STOCK |
| [DB-137](db/part-11.md#db-137) | `mini_raw_material_paddons` | TABLE | 4 | SPLIT, PADDON, STOCK |
| [DB-138](db/part-11.md#db-138) | `mini_raw_material_split_issues` | TABLE | 4 | SPLIT |
| [DB-139](db/part-11.md#db-139) | `mini_raw_material_split_outputs` | TABLE | 6 | PREP, SPLIT, STOCK |
| [DB-140](db/part-11.md#db-140) | `mini_raw_material_splits` | TABLE | 11 | MAP, HISTORY, PREP, CUT, SPLIT, SYNC |
| [DB-141](db/part-11.md#db-141) | `mini_raw_material_stock` | TABLE | 51 | RUN, PAUSE, CANCEL, CLOSE, MAP, WIP, MATERIAL, HISTORY, PREP, CUT, SPLIT, PADDON, METAL, SYNC, BATCH, STOCK, CATALOG |
| [DB-142](db/part-11.md#db-142) | `mini_returned_paint_images` | TABLE | 3 | MAP, PAINT |
| [DB-143](db/part-11.md#db-143) | `mini_returned_paint_requests` | TABLE | 5 | MAP, PAINT |
| [DB-144](db/part-12.md#db-144) | `mini_rezka_astatka_operations` | TABLE | 2 | REZKA |
| [DB-145](db/part-12.md#db-145) | `mini_rezka_astatka_reports` | TABLE | 2 | MAP, REZKA |
| [DB-146](db/part-12.md#db-146) | `mini_rps_batch_history` | TABLE | 5 | HISTORY, SYNC, BATCH |
| [DB-147](db/part-12.md#db-147) | `mini_rps_batch_identities` | TABLE | 1 | BATCH |
| [DB-148](db/part-12.md#db-148) | `mini_rps_batches` | TABLE | 12 | HISTORY, PREP, SYNC, BATCH, CATALOG |
| [DB-149](db/part-12.md#db-149) | `mini_scanned_wip_inputs` | TABLE | 6 | RUN, PAUSE, CANCEL |
| [DB-150](db/part-12.md#db-150) | `mini_stage_order_controls` | TABLE | 15 | RUN, CANCEL, CLOSE, MAP, PREP, PADDON, QOLIP |
| [DB-151](db/part-12.md#db-151) | `mini_system_users` | TABLE | 2 | ACCESS, PREP |
| [DB-152](db/part-12.md#db-152) | `mini_training_apparatus_modes` | TABLE | 1 | TRAIN |
| [DB-153](db/part-12.md#db-153) | `mini_training_input_batches` | TABLE | 2 | TRAIN |
| [DB-154](db/part-12.md#db-154) | `mini_training_order_images` | TABLE | 2 | TRAIN |
| [DB-155](db/part-12.md#db-155) | `mini_training_production_maps` | TABLE | 1 | TRAIN |
| [DB-156](db/part-12.md#db-156) | `mini_training_progress_batches` | TABLE | 3 | TRAIN |
| [DB-157](db/part-13.md#db-157) | `mini_training_queue_events` | TABLE | 4 | TRAIN |
| [DB-158](db/part-13.md#db-158) | `mini_training_queue_states` | TABLE | 4 | TRAIN |
| [DB-159](db/part-13.md#db-159) | `mini_training_quick_order_templates` | TABLE | 1 | TRAIN |
| [DB-160](db/part-13.md#db-160) | `mini_training_raw_material_assignments` | TABLE | 2 | TRAIN |
| [DB-161](db/part-13.md#db-161) | `mini_training_returned_paint_reports` | TABLE | 1 | TRAIN |
| [DB-162](db/part-13.md#db-162) | `mini_warehouse_assignments` | TABLE | 16 | HISTORY, PREP, CUT, SPLIT, PADDON, WASTE, STOCK |
| [DB-163](db/part-13.md#db-163) | `mini_warehouses` | TABLE | 20 | HISTORY, PREP, SPLIT, PADDON, WASTE, STOCK |
| [DB-164](db/part-13.md#db-164) | `mini_waste_bin_apparatuses` | TABLE | 2 | WASTE |
| [DB-165](db/part-13.md#db-165) | `mini_waste_bin_cycles` | TABLE | 4 | WASTE |
| [DB-166](db/part-13.md#db-166) | `mini_waste_bin_entries` | TABLE | 8 | REZKA, HISTORY, WASTE |
| [DB-167](db/part-13.md#db-167) | `mini_waste_bin_manual_coverage` | TABLE | 1 | WASTE |
| [DB-168](db/part-13.md#db-168) | `mini_waste_bin_receipts` | TABLE | 2 | WASTE |
| [DB-169](db/part-13.md#db-169) | `mini_waste_bins` | TABLE | 2 | WASTE |
| [DB-170](db/part-14.md#db-170) | `mini_waste_warehouse_balances` | VIEW | 1 | WASTE |
| [DB-171](db/part-14.md#db-171) | `mini_waste_warehouse_receipts` | TABLE | 3 | WASTE, STOCK |
| [DB-172](db/part-14.md#db-172) | `mini_worker_groups` | TABLE | 1 | MACHINE |
| [DB-173](db/part-14.md#db-173) | `mini_worker_identity_aliases` | TABLE | 4 | ACCESS, QR, HISTORY |
| [DB-174](db/part-14.md#db-174) | `mini_workers` | TABLE | 9 | ACCESS, MACHINE, PREP, CUT |
