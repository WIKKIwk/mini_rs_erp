# Oddiy Resume va Re-pause

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

**Xulosa** · Oddiy Resume uchun joriy kod oldingi va yangi operatorning ikkalasini ham A yoki R sifatida qabul qiladi. Bosma yoki laminatsiyaga R kira olmaydi. Quyidagi jadval umumiy apparat bo‘lgan **Cut** uchun. Oldingi shaxs, yangi ijrochi va ishga keyinchalik tegayotgan shaxsni ajratish kerak. Resume qilgan shaxs o‘zi qayta pauza qilsa, birinchi ikki qadam yetarli. Uchinchi shaxs aralashsa alohida ID bor.

## Oltita yo‘nalish

| Oldingi → Resume | Resume | Re-pause | Kim bosadi | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|---|
| A1 → A1 | [CR-RESUME-002](../operations/01-sessiya.md#cr-resume-002) | [CR-REPAUSE-002](../operations/01-sessiya.md#cr-repause-002) | A1 | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| A1 → A2 | [CR-RESUME-003](../operations/01-sessiya.md#cr-resume-003) | [CR-REPAUSE-003](../operations/01-sessiya.md#cr-repause-003) | A2 | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| A1 → R1 | [CR-RESUME-001](../operations/01-sessiya.md#cr-resume-001) | [CR-REPAUSE-001](../operations/01-sessiya.md#cr-repause-001) | R1 | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| R1 → A1 | [CR-RESUME-004](../operations/01-sessiya.md#cr-resume-004) | [CR-REPAUSE-004](../operations/01-sessiya.md#cr-repause-004) | A1 | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| R1 → R1 | [CR-RESUME-005](../operations/01-sessiya.md#cr-resume-005) | [CR-REPAUSE-005](../operations/01-sessiya.md#cr-repause-005) | R1 | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| R1 → R2 | [CR-RESUME-006](../operations/01-sessiya.md#cr-resume-006) | [CR-REPAUSE-006](../operations/01-sessiya.md#cr-repause-006) | R2 | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |

Har bir nusxada order, apparat va stage o‘zgarmagan. Ish paused yoki roll_detached. Yangi input, freeze, qayta navbatga qo‘yish, yangi resurs olish yoki worker_handoff yo‘q. Oldingi output va materiallar identifikatorlarini saqlang. Biriktirishning o‘zi Re-pause vakolati bermaydi.

## Chaqiruvdan saqlashgacha

1. V2 worker order detailida Resume tanlanadi. queue-action natijasidan joriy control yangilanadi. Re-pause menyusi o‘z profiliga mos worker_role va worker_ref bo‘lganda ishlatiladi. Backendga apparatus, order_id va resume_id yuboriladi.
2. ERP joriy principalni va apparat doirasini tekshiradi. Oddiy Resume dan keyin ayni session_id da operator o‘zgaradi. Avvalgi batch muallifi saqlanadi. Oldingi pause holati va yangi sessiyaning fingerprinti yagona checkpointni belgilaydi.
3. Re-pause order, apparat va session holatini yana o‘qiydi. Oldin muvaffaqiyatli yakunlangan buyruq kvitansiyasi tegishli actor va doiraga mos bo‘lsa retry faqat tasdiq qaytaradi. Aks holda joriy checkpoint, owner va resume_id mos bo‘lishi kerak.
4. Yaroqli qaytishda avvalgi paused yoki roll_detached holati tiklanadi. Yangi operator saqlanadi. Queue paused, schedule pauzada, Cut revision orqaga ketmaydi. Bir dona zero-quantity re_pause hodisasi va receipt. Material qaytimi, yangi mahsulot, ikkinchi chop yoki qolip harakati yo‘q.
5. Yangi ekran shu orderni pauzada ko‘radi. O‘sha eski batch va QRlar saqlangan. Oldingi operator qaytishi uchun yangi, ruxsatli amal kerak. Testdagi poygada bitta yozuv yutadi.

[`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_workerRePauseControl` · re_pause.dart:25](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/worker/re_pause.dart#L25) · [`belongsTo` · mobile_api_re_pause.dart:30](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_re_pause.dart#L30) · [`adminRePauseResumedWork` · mobile_api_re_pause.dart:53](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_re_pause.dart#L53) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`production_map_re_pause` · re_pause.rs:11](../../../src/http/handlers/admin/production_maps/re_pause.rs#L11) · [`principal_assigned_apparatus` · app.rs:144](../../../src/app.rs#L144) · [`build_resumed_progress` · build_resumed_progress.rs:331](../../../src/core/production_map/progress_session/service_progress_parts/build_resumed_progress.rs#L331) · [`attach_checkpoint` · re_pause.rs:39](../../../src/core/production_map/re_pause.rs#L39) · [`attach_checkpoint` · re_pause.rs:51](../../../src/core/production_map/re_pause.rs#L51) · [`checkpoint` · re_pause.rs:116](../../../src/core/production_map/re_pause.rs#L116) · [`validate_resume_checkpoint_tx` · re_pause.rs:20](../../../src/db/postgres_production_map/re_pause.rs#L20) · [`re_pause` · re_pause.rs:53](../../../src/db/postgres_production_map/re_pause.rs#L53) · [`re_pause` · re_pause.rs:76](../../../src/db/postgres_production_map/re_pause.rs#L76) · [`re_pause` · re_pause.rs:112](../../../src/db/postgres_production_map/re_pause.rs#L112) · [`resume-re-pause` · resume-re-pause.md:13](../../../docs/resume-re-pause.md#L13) · [`resume-re-pause` · resume-re-pause.md:25](../../../docs/resume-re-pause.md#L25)
## Oldingi va uchinchi xodim

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov | Nima ajratilgan |
|---|---|---|---|---|---|---|---|
| [CR-REPAUSE-009](../operations/01-sessiya.md#cr-repause-009) | A1 → A2 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED | aparatchi#1 endi Resume egasi emas. Sessiya aparatchi#2 da active qoladi. |
| [CR-REPAUSE-010](../operations/01-sessiya.md#cr-repause-010) | A1 → R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED | aparatchi#1 endi Resume egasi emas. Sessiya rezka_master#1 da active qoladi. |
| [CR-REPAUSE-011](../operations/01-sessiya.md#cr-repause-011) | R1 → A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED | rezka_master#1 endi Resume egasi emas. Sessiya aparatchi#1 da active qoladi. |
| [CR-REPAUSE-012](../operations/01-sessiya.md#cr-repause-012) | R1 → R2 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED | rezka_master#1 endi Resume egasi emas. Sessiya rezka_master#2 da active qoladi. |
| [CR-REPAUSE-013](../operations/01-sessiya.md#cr-repause-013) | A1 → A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| [CR-REPAUSE-014](../operations/01-sessiya.md#cr-repause-014) | A1 → A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| [CR-REPAUSE-015](../operations/01-sessiya.md#cr-repause-015) | A1 → A2 → A3 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| [CR-REPAUSE-016](../operations/01-sessiya.md#cr-repause-016) | A1 → A2 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| [CR-REPAUSE-017](../operations/01-sessiya.md#cr-repause-017) | A1 → R1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| [CR-REPAUSE-018](../operations/01-sessiya.md#cr-repause-018) | A1 → R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| [CR-REPAUSE-019](../operations/01-sessiya.md#cr-repause-019) | R1 → A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| [CR-REPAUSE-020](../operations/01-sessiya.md#cr-repause-020) | R1 → A1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| [CR-REPAUSE-021](../operations/01-sessiya.md#cr-repause-021) | R1 → R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| [CR-REPAUSE-022](../operations/01-sessiya.md#cr-repause-022) | R1 → R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| [CR-REPAUSE-023](../operations/01-sessiya.md#cr-repause-023) | R1 → R2 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| [CR-REPAUSE-024](../operations/01-sessiya.md#cr-repause-024) | R1 → R2 → R3 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED | Apparatga ruxsat berilgani Resume egaligini bermaydi. |
| [CR-REPAUSE-025](../operations/01-sessiya.md#cr-repause-025) | A1 → R1 → A2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED | Rol ham solishtiriladi. |
| [CR-REPAUSE-026](../operations/01-sessiya.md#cr-repause-026) | A1 → A2 → A1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED | A1 rad etilgach A2 o‘zi bajaradi. |

## Chegaralar

| Holat | Dalil | Kutiladigan tekshiruv |
|---|---|---|
| Bosma A1 va A2 | [CR-REPAUSE-007](../operations/01-sessiya.md#cr-repause-007) · [CR-REPAUSE-008](../operations/01-sessiya.md#cr-repause-008) · [CR-REPAUSE-026](../operations/01-sessiya.md#cr-repause-026) | Bosma testi Cut regressiyasini qoplamaydi. |
| Role boshqa, ref bir xil | [CR-REPAUSE-025](../operations/01-sessiya.md#cr-repause-025) | A2.ref=R1.ref bo‘lsa ham Resume roliga mos kelmasa rad. |
| Qo‘shimcha ish, sarf yoki ma’lumot o‘zgarishi | [CR-REPAUSE-027](../operations/01-sessiya.md#cr-repause-027) | Oldingi fingerprintga qaytib bo‘lmaydi. |
| Boshqa resume_id | [CR-REPAUSE-033](../operations/01-sessiya.md#cr-repause-033) | Bajarilgan kvitansiya ham, joriy authority ham bo‘lmasa rad. |
| Assignment olib tashlangan | [CR-REPAUSE-039](../operations/01-sessiya.md#cr-repause-039) | Eski ekran vakolati yo‘q. |
| Bajarilgan buyruq qaytadan keladi | [CR-REPAUSE-045](../operations/01-sessiya.md#cr-repause-045) | Avvalgi kvitansiya keyingi ishni qaytarmaydi. |
| Output bilan poyga | [CR-REPAUSE-051](../operations/01-sessiya.md#cr-repause-051) | Bitta commit va unga mos miqdor. |
| Reclose uchun allaqachon boshlangan | [CR-RECLOSE-008](../operations/01-sessiya.md#cr-reclose-008) | Re-pause ish boshlangani belgisini o‘chirmaydi. |
| Temporary yoki worker_handoff | [Vaqtinchalik pauzadan qaytish](../operations/01-sessiya.md#tempresume) · [Smena topshirish va jismoniy rulonni yechish](../operations/01-sessiya.md#shift) | Bu yo‘llarda ordinary checkpoint avtomatik kutilmaydi. |
| Qayta ochilgan ish | [Finishdan keyin Preview va Reopen](../operations/01-sessiya.md#reopen) · [Ish boshlanmasdan Reclose](../operations/01-sessiya.md#reclose) | Reopen qiluvchi uchun hali ish boshlanmagan continuation alohida. |

## Tarixiy tajribani joriy qamrovdan ajratish

[Eski tajriba xulosasi](../../../../outputs/mes-agent-study-20261215/NATIJALAR.md#L28) jadvalida o‘nta urinishning birortasi kengaytirilgan 47/47 ga yetmagan. Dastlabki 44 bo‘yicha natijalar turlicha. O‘sha hujjatdagi qabul qilingan versiya 44/44 va qo‘shimcha 3/3. [e9816861 tekshiruvi](../../../../outputs/mes-agent-study-20261215/checks/rezka-current-resume_re_pause.log) yetti mavjud va uch qo‘shimcha sinovdan o‘tgan.

Joriy saqlangan testda Cut uchun A → R, boshqa rolda bir xil ref, doirasiz so‘rov va qayta tiklangan WIP tekshiriladi. A → A o‘rinbosar sinovi Bosma uchun ham bor. Tarixdagi uch qo‘shimcha sinov joriy checkout natijasiga kiritilmadi. Bugungi olti Cut yo‘lidan faqat A1 → R1 ga shu aniq ijobiy assert topildi. Qolgan beshtasi uchun joriy Cut test bo‘shlig‘i qayd etildi. Hozirgi R → A xato deb e’lon qilinmadi.

[`re_pause_preserves_outputs_retries_and_repeated_resumes` · resume_re_pause.rs:325](../../../tests/resume_re_pause.rs#L325) · [`re_pause_belongs_to_the_worker_who_resumed_another_workers_session` · resume_re_pause.rs:389](../../../tests/resume_re_pause.rs#L389) · [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:453](../../../tests/resume_re_pause.rs#L453) · [`rezka_master_can_re_pause_after_resuming_an_apparatchi_run` · resume_re_pause.rs:545](../../../tests/resume_re_pause.rs#L545) · [`re_pause_rejects_work_materials_reports_admin_changes_and_wrong_owner` · resume_re_pause.rs:584](../../../tests/resume_re_pause.rs#L584) · [`re_pause_and_output_race_commits_exactly_one_effect` · resume_re_pause.rs:653](../../../tests/resume_re_pause.rs#L653)

### Tarixdagi identifikatorlar

[Qo‘shimcha testlarning asli](../../../../outputs/mes-agent-study-20261215/history/extra-pair-checks.rs) har bir oldingi operator uchun `study-previous-worker`, yangi ijrochi uchun `study-resumer` ishlatadi. Shuning uchun o‘sha 3/3 natija A1 → A2, R1 → A1 va R1 → R2 ga tegishli. U A1 → A1 yoki R1 → R1 ni alohida isbotlamaydi.
