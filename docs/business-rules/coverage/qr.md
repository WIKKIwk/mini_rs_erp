# QR va chop etish · qamrov

[Indeks](../INDEX.md) · [Ta’sir](../dependencies.md#module-qr) · [Qarorlar](../decisions.md) · [Qoidalar](../rules/qr.md) · [Kirish va SQL](../trace/qr.md) · [Sinovlar](../coverage/qr.md) · [Test matritsasi](../TESTS.md)

Natija ayni testga tegishli. Bir kartadagi qo‘shni tekshiruvlar barcha tarmoqlarni qoplamaydi. Given / When / Then — taklif etilgan, bajarilmagan ssenariy.

## BR-QR-001

[BR-QR-001](../rules/qr.md#br-qr-001) QR lookup · **VERIFIED** · qisman · rollar qisman

- [`src/http/admin_route_tests/progress_qr_order_control.rs:13`](../../../src/http/admin_route_tests/progress_qr_order_control.rs#L13) `worker_progress_qr_checks_global_freeze_before_downstream_route` — o‘tdi [E04](../test-runs.md#e04)
- **Tayanch** [`src/http/admin_route_tests/queue_progress/wip_route_continuity.rs:73`](../../../src/http/admin_route_tests/queue_progress/wip_route_continuity.rs#L73) `old_qr_lookup_returns_backend_effective_route_without_rewriting_the_batch` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/wip_route_continuity.rs:148`](../../../src/http/admin_route_tests/queue_progress/wip_route_continuity.rs#L148) `unscoped_old_qr_reports_precise_route_failure_and_scoped_lookup_fails_closed` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Eski QR uchun yangi yo‘l remapped sifatida beriladi. Saqlangan batch o‘zgarmaydi. [`tekshiruv`:97](../../../src/http/admin_route_tests/queue_progress/wip_route_continuity.rs#L97) · [`tekshiruv`:111](../../../src/http/admin_route_tests/queue_progress/wip_route_continuity.rs#L111) · [`tekshiruv`:137](../../../src/http/admin_route_tests/queue_progress/wip_route_continuity.rs#L137)

**Given** master o‘z apparatini, boshqa orderning QR ini beradi

**When** scoped lookup

**Then** order statusidan oldin mismatch rad

## BR-QR-002

[BR-QR-002](../rules/qr.md#br-qr-002) QR pasporti · **VERIFIED** · qisman · istisno qisman

- **Tayanch** [`src/core/production_map/tests/progress_qr_lineage.rs:88`](../../../src/core/production_map/tests/progress_qr_lineage.rs#L88) `progress_qr_report_excludes_split_siblings_and_same_order_histories` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/progress_qr_lineage.rs:219`](../../../src/core/production_map/tests/progress_qr_lineage.rs#L219) `progress_qr_report_never_infers_legacy_merge_outputs_from_shared_session` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/progress_qr_lineage.rs:278`](../../../src/core/production_map/tests/progress_qr_lineage.rs#L278) `progress_qr_report_accepts_single_session_input_evidence_and_flags_cycles` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/progress_qr_lineage.rs:320`](../../../src/core/production_map/tests/progress_qr_lineage.rs#L320) `qr_resources_follow_exact_merge_sessions_without_other_outputs_or_live_assignments` — o‘tdi [E04](../test-runs.md#e04)
- [`src/db/tests/rezka_lineage_cutover.rs:38`](../../../src/db/tests/rezka_lineage_cutover.rs#L38) `rezka_lineage_payload_cutover_backfills_and_drops_mirrors` — DB testi bajarilmadi
- [`src/core/production_map/progress_session/runs/tests.rs:18`](../../../src/core/production_map/progress_session/runs/tests.rs#L18) `memory_store_persists_session_partial_roll_and_output_source_lineage` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/progress_qr_lineage.rs:257`](../../../src/core/production_map/tests/progress_qr_lineage.rs#L257) `progress_qr_report_marks_missing_legacy_provenance_without_order_fallback` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/progress_qr_lineage.rs:421`](../../../src/core/production_map/tests/progress_qr_lineage.rs#L421) `qr_resources_survive_validated_start_pause_resume_and_complete` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:5380`](../../../src/core/production_map/tests/service_flow.rs#L5380) `progress_qr_report_uses_child_batch_as_current_even_when_scanned_batch_sorts_first` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/progress_session/merge_lineage_payload_tests.rs:18`](../../../src/core/production_map/progress_session/merge_lineage_payload_tests.rs#L18) `lineage_round_trip_preserves_splice_order_and_active_roll_sources` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/progress_session/merge_lineage_payload_tests.rs:66`](../../../src/core/production_map/progress_session/merge_lineage_payload_tests.rs#L66) `output_lineage_rejects_duplicate_sequences` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/tests/service_flow.rs:5431`](../../../src/core/production_map/tests/service_flow.rs#L5431) `progress_qr_report_keeps_lineage_when_order_has_more_than_500_batches` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/report.rs:4`](../../../src/http/admin_route_tests/queue_progress/report.rs#L4) `progress_qr_report_marks_processed_qr_as_stale_and_returns_order_flow` — o‘tdi [E04](../test-runs.md#e04)

**Tayanch natijasi** Hisobotdagi joriy batch final, ikki kelib chiqish bog‘lanishi bor, eski QR eskirgan deb topiladi. [`tekshiruv`:145](../../../src/core/production_map/tests/progress_qr_lineage.rs#L145) · [`tekshiruv`:147](../../../src/core/production_map/tests/progress_qr_lineage.rs#L147) · [`tekshiruv`:180](../../../src/core/production_map/tests/progress_qr_lineage.rs#L180)

**Given** bir yo‘q link va bitta haqiqiy link bor

**When** pasport so‘raladi

**Then** ishonchli qism va incomplete belgisi saqlanadi

## BR-QR-003

[BR-QR-003](../rules/qr.md#br-qr-003) Rulon qiymatini tuzatish · **VERIFIED** · qisman · rol qisman

- **Tayanch** [`src/core/production_map/progress_session/service_progress_correction.rs:257`](../../../src/core/production_map/progress_session/service_progress_correction.rs#L257) `correction_refreshes_rezka_measurements_without_replacing_slot_identity_or_waste` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/progress_session/service_progress_correction.rs:345`](../../../src/core/production_map/progress_session/service_progress_correction.rs#L345) `correction_rejects_negative_nonfinite_and_nonpositive_physical_measurements` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/correction_integrity.rs:240`](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L240) `final_frame_keeps_its_measured_tare` — o‘tdi [E28](../test-runs.md#e28)
- [`src/db/postgres_production_map/progress/correction_tests.rs:10`](../../../src/db/postgres_production_map/progress/correction_tests.rs#L10) `recorded_rezka_correction_updates_batch_and_reference_in_isolated_postgres` — DB testi bajarilmadi
- [`src/core/production_map/paddon/weights.rs:242`](../../../src/core/production_map/paddon/weights.rs#L242) `actual_kg_correction_synchronizes_gross_and_metadata_preserves_it` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/paddon/weights.rs:134`](../../../src/core/production_map/paddon/weights.rs#L134) `correction_bobina_validation_uses_resulting_measured_gross` — o‘tdi [E04](../test-runs.md#e04)
- [`src/core/production_map/paddon/weights.rs:276`](../../../src/core/production_map/paddon/weights.rs#L276) `removed_correction_is_unknown_and_zero_core_is_known` — o‘tdi [E04](../test-runs.md#e04)
- [`src/http/admin_route_tests/queue_progress/correction_integrity.rs:225`](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L225) `recorded_diameter_cannot_be_cleared_by_omission_or_null` — o‘tdi [E28](../test-runs.md#e28)
- [`src/http/admin_route_tests/queue_progress/correction_integrity.rs:230`](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L230) `recorded_gross_cannot_be_cleared_by_omission_or_null` — o‘tdi [E28](../test-runs.md#e28)
- [`src/http/admin_route_tests/queue_progress/correction_integrity.rs:235`](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L235) `recorded_length_cannot_be_replaced_by_kilograms_alone` — o‘tdi [E28](../test-runs.md#e28)
- [`src/http/admin_route_tests/queue_progress/correction_integrity.rs:259`](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L259) `final_frame_keeps_its_measured_tare_after_the_cycle_closes` — o‘tdi [E28](../test-runs.md#e28)
- [`src/http/admin_route_tests/queue_progress/correction_integrity.rs:275`](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L275) `intermediate_zero_waste_survives_description_replacement_as_a_known_zero` — o‘tdi [E28](../test-runs.md#e28)
- [`src/http/admin_route_tests/queue_progress/correction_integrity.rs:301`](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L301) `meter_aliases_keep_the_saved_frame_closeable_and_preserve_the_measured_gross` — o‘tdi [E28](../test-runs.md#e28)
- [`src/http/admin_route_tests/queue_progress/correction_integrity.rs:331`](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L331) `concurrent_description_replacements_keep_the_original_card_and_one_audit_record` — o‘tdi [E28](../test-runs.md#e28)
- [`src/http/admin_route_tests/queue_progress/correction_integrity.rs:369`](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L369) `historical_final_frame_without_a_tare_remains_correctable` — o‘tdi [E28](../test-runs.md#e28)
- [`src/http/admin_route_tests/queue_progress/correction_integrity.rs:392`](../../../src/http/admin_route_tests/queue_progress/correction_integrity.rs#L392) `peremotka_card_stays_locked_and_out_of_the_healthy_reference` — o‘tdi [E28](../test-runs.md#e28)

**Tayanch natijasi** Rezka o‘lchovi 12.6 ga yangilanganida QR identifikatori va 1.5 chiqindi saqlanadi. [`tekshiruv`:264](../../../src/core/production_map/progress_session/service_progress_correction.rs#L264) · [`tekshiruv`:266](../../../src/core/production_map/progress_session/service_progress_correction.rs#L266) · [`tekshiruv`:267](../../../src/core/production_map/progress_session/service_progress_correction.rs#L267)

**Given** faqat ApparatusQueueRead bo‘lgan ikki xodim, Waiting, musbat reviziyali yaroqli batch faqat birinchisiga tegishli

**When** avval begona, so‘ng egasi ayni reviziya bilan miqdorni sabab ko‘rsatib tuzatadi

**Then** begonaga ProgressBatchCorrectionForbidden, reviziya o‘zgarmaydi. Egasining kiritishi o‘tadi, yagona correction va yangilangan miqdor qaytadi

## BR-QR-004

[BR-QR-004](../rules/qr.md#br-qr-004) QR qayta chop etish · **IMPLEMENTED** · qisman · faqat klient

- [`test/wip_qr_reprint_test.dart:42`](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L42) `missing printer fails before requesting a print` — o‘tdi [V01](../test-runs.md#v01)
- [`test/wip_qr_reprint_test.dart:49`](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L49) `a network reprint submits one copy with the original QR and batch` — o‘tdi [V01](../test-runs.md#v01)
- [`test/wip_qr_reprint_test.dart:73`](../../../../accord_mobile_v2/test/wip_qr_reprint_test.dart#L73) `server failures keep their status and local printing requires a job` — o‘tdi [V01](../test-runs.md#v01)

**Given** begona apparatdagi batch va read granti

**When** master va aparatchi reprint qiladi

**Then** role branch qarorlari hamda printerga chiqishlar alohida qayd qilinadi

## BR-QR-005

[BR-QR-005](../rules/qr.md#br-qr-005) Skan uchun boshlang‘ich ma’lumot · **VERIFIED** · qisman · parallel holat qisman

- **Tayanch** [`tests/order_scan_bootstrap.rs:604`](../../../tests/order_scan_bootstrap.rs#L604) `bootstrap_matches_three_legacy_requests_and_reports_cold_warm_bytes_without_writes` — o‘tdi [E01](../test-runs.md#e01)
- [`tests/order_scan_bootstrap.rs:1302`](../../../tests/order_scan_bootstrap.rs#L1302) `oversized_section_is_bounded_and_preserves_the_control_and_other_section` — o‘tdi [E01](../test-runs.md#e01)
- [`tests/order_scan_bootstrap.rs:1975`](../../../tests/order_scan_bootstrap.rs#L1975) `prepare_extra_sections_run_in_parallel_and_reauthenticate_after_reads` — o‘tdi [E01](../test-runs.md#e01)
- [`tests/order_scan_bootstrap.rs:1776`](../../../tests/order_scan_bootstrap.rs#L1776) `prepare_discards_validation_when_target_freezes_during_the_read` — o‘tdi [E01](../test-runs.md#e01)
- [`tests/order_scan_bootstrap.rs:1996`](../../../tests/order_scan_bootstrap.rs#L1996) `prepare_extra_sections_retry_after_wip_changes_during_read` — o‘tdi [E01](../test-runs.md#e01)

**Tayanch natijasi** Bir so‘rovda no-store va ishlab chiqarishning joriy reviziyasi qaytadi. [`tekshiruv`:659](../../../tests/order_scan_bootstrap.rs#L659) · [`tekshiruv`:661](../../../tests/order_scan_bootstrap.rs#L661) · [`tekshiruv`:666](../../../tests/order_scan_bootstrap.rs#L666)

**Given** bootstrapdan keyin qolip boshqa ishga berildi

**When** eski natija bilan Start

**Then** eskirgan preview bilan yangi checkout yoki Start saqlanmaydi, qolip ikkinchi ishda qoladi
