# Paddon

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

| Amal | Jami | To‘liq | Qisman | Yo‘q | Zid | Noma’lum | Amalda |
|---|---|---|---|---|---|---|---|
| [Cut paddonini yaratish, ko‘rish va o‘chirish](../operations/12-paddon.md#pallet) | 47 | 5 | 27 | 15 | 0 | 0 | 5 |
| [Paddon ko‘rinishi va erkin ko‘chirish](../operations/12-paddon.md#palpolicy) | 16 | 3 | 8 | 5 | 0 | 0 | 3 |
| [Faol paddon va Roll Complete chiqishi](../operations/12-paddon.md#activepal) | 24 | 5 | 12 | 7 | 0 | 0 | 5 |
| [WIPni qo‘shish va yechish](../operations/12-paddon.md#palitem) | 31 | 0 | 31 | 0 | 0 | 0 | 0 |
| [Paddonlar o‘rtasida atomar transfer](../operations/12-paddon.md#palmove) | 32 | 1 | 28 | 3 | 0 | 0 | 1 |
| [Paddon QR, qayta chop va fizik muhr](../operations/12-paddon.md#seal) | 39 | 2 | 22 | 15 | 0 | 0 | 2 |
| [Muhrlangan paddondan keyingi tanlov](../operations/12-paddon.md#palnext) | 9 | 2 | 2 | 5 | 0 | 0 | 2 |
| [Muhrni ochish va ko‘chirishga qaytish](../operations/12-paddon.md#unseal) | 18 | 4 | 14 | 0 | 0 | 0 | 4 |
| [Paddon brutto, netto, bobina va tuzatish](../operations/12-paddon.md#palkg) | 18 | 0 | 18 | 0 | 0 | 0 | 0 |
| [Yakuniy mahsulotni paddon bilan omborga topshirish](../operations/12-paddon.md#palin) | 20 | 1 | 11 | 8 | 0 | 0 | 0 |
| [Bitta WIPni tayyor mahsulotga olish](../operations/12-paddon.md#singlein) | 14 | 2 | 6 | 6 | 0 | 0 | 2 |
| [Xomashyo paddoni va shaxsiy qoldiq](../operations/12-paddon.md#rawpal) | 13 | 5 | 4 | 4 | 0 | 0 | 0 |
| [Tayyorlov va inventar rulonlarini yig‘ish](../operations/12-paddon.md#pack) | 13 | 2 | 9 | 2 | 0 | 0 | 0 |
| [Xomashyoni to‘liq yoki qisman chiqarish](../operations/12-paddon.md#unpack) | 11 | 2 | 7 | 2 | 0 | 0 | 0 |
| [Paddon chiqimi yorlig‘i va eski tasdiq](../operations/12-paddon.md#rawlabel) | 8 | 4 | 4 | 0 | 0 | 0 | 0 |

Har bir ID shu bo‘limdagi yo‘l va dalillarga tegishli. Jadvaldagi ID ostida shart, amal, saqlash natijasi va keyingi qadam berilgan. Test ustuni mavjud assertni, amalda ustuni faqat qayta bajarilgan aniq qarorni bildiradi. Jadvalga mavjud NOT_APPLICABLE holatlar ham kiradi.

## PALLET

### Cut paddonini yaratish, ko‘rish va o‘chirish

**Flutter va state** · [`_load` · paddon_list_screen.dart:129](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/paddon_list_screen.dart#L129) · [`_createPaddon` · paddon_list_screen.dart:186](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/paddon_list_screen.dart#L186) · [`adminPaddons` · mobile_api_paddons.dart:342](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L342) · [`adminPaddonDelete` · mobile_api_paddons.dart:502](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L502) · [`adminPaddons` · mobile_api_paddons.dart:348](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L348) · [`adminPaddonCreate` · mobile_api_paddons.dart:477](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L477) · [`adminPaddonDelete` · mobile_api_paddons.dart:506](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L506)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail` · `GET /v1/mobile/admin/production-maps/paddons/qr/report` · `POST /v1/mobile/admin/production-maps/paddons/create` · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Router** · [`production_routes` · production.rs:238](../../../src/http/router/mobile/admin_route_parts/production.rs#L238) · [`production_routes` · production.rs:246](../../../src/http/router/mobile/admin_route_parts/production.rs#L246) · [`production_routes` · production.rs:250](../../../src/http/router/mobile/admin_route_parts/production.rs#L250) · [`production_routes` · production.rs:263](../../../src/http/router/mobile/admin_route_parts/production.rs#L263) · [`production_routes` · production.rs:267](../../../src/http/router/mobile/admin_route_parts/production.rs#L267)

**Ruxsat** · D/G uchun admin.access yoki production.map.manage, A/R uchun apparatus.queue.manage. Operator uchun tanlangan Cut faol va ruxsatli. A ko‘rinishi created_by_ref hamda worker_visibility_enabled ga bog‘liq.

**ERP, domen va saqlash** · [`ensure_paddon_access` · paddons.rs:365](../../../src/http/handlers/admin/production_maps/paddons.rs#L365) · [`ensure_paddon_visible` · service.rs:104](../../../src/core/production_map/paddon/service.rs#L104) · [`allows` · rezka_master.rs:103](../../../src/http/router/mobile/rezka_master.rs#L103) · [`delete_paddon` · delete.rs:42](../../../src/db/postgres_production_map/paddon/delete.rs#L42) · [`production_map_paddons` · paddons.rs:127](../../../src/http/handlers/admin/production_maps/paddons.rs#L127) · [`resolve_paddon_apparatus` · paddons.rs:338](../../../src/http/handlers/admin/production_maps/paddons.rs#L338) · [`production_map_paddon_create` · production_map_paddon_create.rs:1](../../../src/http/handlers/admin/production_maps/paddons_parts/production_map_paddon_create.rs#L1) · [`visible_paddons` · service.rs:90](../../../src/core/production_map/paddon/service.rs#L90) · [`create_paddon_for_apparatus` · service.rs:172](../../../src/core/production_map/paddon/service.rs#L172) · [`delete_paddon` · delete.rs:5](../../../src/db/postgres_production_map/paddon/delete.rs#L5)

**Yaqin testlar** · [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5) · [`paddon_delete_requires_write_access_and_valid_input` · active_paddon.rs:7](../../../src/http/admin_route_tests/active_paddon.rs#L7) · [`paddon_visibility_defaults_to_owner_and_admin_can_enable_and_revoke_sharing` · paddon_visibility.rs:7](../../../src/http/admin_route_tests/paddon_visibility.rs#L7) · [`test · scoped route lists and creates only its apparatus paddons` · paddon_apparatus_scope_test.dart:272](../../../../accord_mobile_v2/test/paddon_apparatus_scope_test.dart#L272) · [`test · paddon with $count rolls remains when server rejects history` · aparatchi_paddons_test.dart:769](../../../../accord_mobile_v2/test/aparatchi_paddons_test.dart#L769)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-PALLET-001](../operations/12-paddon.md#cr-pallet-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-PALLET-002](../operations/12-paddon.md#cr-pallet-002) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-PALLET-003](../operations/12-paddon.md#cr-pallet-003) | A1 → A2 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-PALLET-004](../operations/12-paddon.md#cr-pallet-004) | A1 → D1 → A2 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-PALLET-005](../operations/12-paddon.md#cr-pallet-005) | A1 → D1 → A2 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-PALLET-006](../operations/12-paddon.md#cr-pallet-006) | A1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALLET-007](../operations/12-paddon.md#cr-pallet-007) | R1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALLET-008](../operations/12-paddon.md#cr-pallet-008) | R1 → R2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALLET-009](../operations/12-paddon.md#cr-pallet-009) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-010](../operations/12-paddon.md#cr-pallet-010) | D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-011](../operations/12-paddon.md#cr-pallet-011) | G1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-012](../operations/12-paddon.md#cr-pallet-012) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALLET-013](../operations/12-paddon.md#cr-pallet-013) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALLET-014](../operations/12-paddon.md#cr-pallet-014) | R1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALLET-015](../operations/12-paddon.md#cr-pallet-015) | R1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALLET-016](../operations/12-paddon.md#cr-pallet-016) | G1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALLET-017](../operations/12-paddon.md#cr-pallet-017) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALLET-018](../operations/12-paddon.md#cr-pallet-018) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALLET-019](../operations/12-paddon.md#cr-pallet-019) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALLET-020](../operations/12-paddon.md#cr-pallet-020) | D1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALLET-021](../operations/12-paddon.md#cr-pallet-021) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALLET-022](../operations/12-paddon.md#cr-pallet-022) | G1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALLET-023](../operations/12-paddon.md#cr-pallet-023) | D1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALLET-024](../operations/12-paddon.md#cr-pallet-024) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-025](../operations/12-paddon.md#cr-pallet-025) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-026](../operations/12-paddon.md#cr-pallet-026) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-027](../operations/12-paddon.md#cr-pallet-027) | A1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-028](../operations/12-paddon.md#cr-pallet-028) | A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-029](../operations/12-paddon.md#cr-pallet-029) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-030](../operations/12-paddon.md#cr-pallet-030) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-031](../operations/12-paddon.md#cr-pallet-031) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-032](../operations/12-paddon.md#cr-pallet-032) | R1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-033](../operations/12-paddon.md#cr-pallet-033) | R1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-034](../operations/12-paddon.md#cr-pallet-034) | G1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-035](../operations/12-paddon.md#cr-pallet-035) | G1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-036](../operations/12-paddon.md#cr-pallet-036) | G1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-037](../operations/12-paddon.md#cr-pallet-037) | G1 → G2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-038](../operations/12-paddon.md#cr-pallet-038) | G1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-039](../operations/12-paddon.md#cr-pallet-039) | D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-040](../operations/12-paddon.md#cr-pallet-040) | D1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-041](../operations/12-paddon.md#cr-pallet-041) | D1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-042](../operations/12-paddon.md#cr-pallet-042) | D1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-043](../operations/12-paddon.md#cr-pallet-043) | D1 → D2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-044](../operations/12-paddon.md#cr-pallet-044) | A1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-045](../operations/12-paddon.md#cr-pallet-045) | R1 → R1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-046](../operations/12-paddon.md#cr-pallet-046) | D1 → D1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALLET-047](../operations/12-paddon.md#cr-pallet-047) | G1 → G1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-PALLET-001

**aparatchi#1 → aparatchi#1** · P1 · COVERED

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. Ikkita Cut biriktirilgan. Har birida bittadan yaratildi.

**When** aparatchi#1 paddon ro‘yxati va detailni ochadi.

**Then** Tanlangan uskuna bo‘yicha bittadan ko‘rinadi. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#pallet).

Aniq dalil — [`worker_paddon_inventories_and_active_selections_are_isolated_by_cut_apparatus` · active_paddon.rs:158](../../../src/http/admin_route_tests/active_paddon.rs#L158). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-PALLET-002

**aparatchi#1 → aparatchi#1** · P1 · COVERED

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. Apparat parametrsiz, Cut emas yoki ruxsatsiz.

**When** aparatchi#1 yaratadi.

**Then** Yaratish rad qilinadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/create`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#pallet).

Aniq dalil — [`worker_paddon_inventories_and_active_selections_are_isolated_by_cut_apparatus` · active_paddon.rs:173](../../../src/http/admin_route_tests/active_paddon.rs#L173). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-PALLET-003

**aparatchi#1 → aparatchi#2** · P1 · COVERED

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. Bir Cut, sharing o‘chiq, free movement yoqilgan.

**When** aparatchi#2 paddon ro‘yxati va detailni ochadi.

**Then** Begona code bo‘yicha detail ham 404. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#pallet).

Aniq dalil — [`paddon_visibility_defaults_to_owner_and_admin_can_enable_and_revoke_sharing` · paddon_visibility.rs:164](../../../src/http/admin_route_tests/paddon_visibility.rs#L164). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-PALLET-004

**aparatchi#1 → admin#1 → aparatchi#2** · P1 · COVERED

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. D1 worker_visibility_enabled ni yoqdi, Cut umumiy.

**When** aparatchi#2 paddon ro‘yxati va detailni ochadi.

**Then** A2 A1 paddonini ko‘radi. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal A2.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#pallet).

Aniq dalil — [`paddon_visibility_defaults_to_owner_and_admin_can_enable_and_revoke_sharing` · paddon_visibility.rs:202](../../../src/http/admin_route_tests/paddon_visibility.rs#L202). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-PALLET-005

**aparatchi#1 → admin#1 → aparatchi#2** · P1 · COVERED

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. D1 sharing ni qayta o‘chirdi.

**When** aparatchi#2 paddon ro‘yxati va detailni ochadi.

**Then** Avval ochilgan detail qayta yuklanganda 404. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#pallet).

Aniq dalil — [`paddon_visibility_defaults_to_owner_and_admin_can_enable_and_revoke_sharing` · paddon_visibility.rs:229](../../../src/http/admin_route_tests/paddon_visibility.rs#L229). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-PALLET-006

**aparatchi#1 → rezka_master#1** · P1 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. R da faol Cut bor.

**When** rezka_master#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Creator filtri A ga xos. R uchun Cut chegarasi saqlanadi. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal R1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5) · [`paddon_delete_requires_write_access_and_valid_input` · active_paddon.rs:7](../../../src/http/admin_route_tests/active_paddon.rs#L7). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALLET-007

**rezka_master#1 → rezka_master#1** · P1 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. R da faol Cut bor.

**When** rezka_master#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Creator filtri A ga xos. R uchun Cut chegarasi saqlanadi. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal R1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5) · [`paddon_delete_requires_write_access_and_valid_input` · active_paddon.rs:7](../../../src/http/admin_route_tests/active_paddon.rs#L7). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALLET-008

**rezka_master#1 → rezka_master#2** · P1 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. R da faol Cut bor.

**When** rezka_master#2 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Creator filtri A ga xos. R uchun Cut chegarasi saqlanadi. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** R2 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal R2.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5) · [`paddon_delete_requires_write_access_and_valid_input` · active_paddon.rs:7](../../../src/http/admin_route_tests/active_paddon.rs#L7). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALLET-009

**rezka_master#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. Boshqa ref yaratgan paddon.

**When** aparatchi#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — A ga ko‘rinishi uchun sharing va Cut doirasi kerak. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_visibility_defaults_to_owner_and_admin_can_enable_and_revoke_sharing` · paddon_visibility.rs:98](../../../src/http/admin_route_tests/paddon_visibility.rs#L98).

#### CR-PALLET-010

**admin#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** admin#1 Cut hududida paddon bilan ishlagan. Boshqa ref yaratgan paddon.

**When** aparatchi#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — A ga ko‘rinishi uchun sharing va Cut doirasi kerak. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_visibility_defaults_to_owner_and_admin_can_enable_and_revoke_sharing` · paddon_visibility.rs:98](../../../src/http/admin_route_tests/paddon_visibility.rs#L98).

#### CR-PALLET-011

**brigader#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Boshqa ref yaratgan paddon.

**When** aparatchi#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — A ga ko‘rinishi uchun sharing va Cut doirasi kerak. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_visibility_defaults_to_owner_and_admin_can_enable_and_revoke_sharing` · paddon_visibility.rs:98](../../../src/http/admin_route_tests/paddon_visibility.rs#L98).

#### CR-PALLET-012

**aparatchi#1 → brigader#1** · P1 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** brigader#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5) · [`paddon_delete_requires_write_access_and_valid_input` · active_paddon.rs:7](../../../src/http/admin_route_tests/active_paddon.rs#L7). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALLET-013

**aparatchi#1 → admin#1** · P1 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** admin#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5) · [`paddon_delete_requires_write_access_and_valid_input` · active_paddon.rs:7](../../../src/http/admin_route_tests/active_paddon.rs#L7). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALLET-014

**rezka_master#1 → brigader#1** · P1 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** brigader#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5) · [`paddon_delete_requires_write_access_and_valid_input` · active_paddon.rs:7](../../../src/http/admin_route_tests/active_paddon.rs#L7). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALLET-015

**rezka_master#1 → admin#1** · P1 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** admin#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5) · [`paddon_delete_requires_write_access_and_valid_input` · active_paddon.rs:7](../../../src/http/admin_route_tests/active_paddon.rs#L7). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALLET-016

**brigader#1 → brigader#1** · P1 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** brigader#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5) · [`paddon_delete_requires_write_access_and_valid_input` · active_paddon.rs:7](../../../src/http/admin_route_tests/active_paddon.rs#L7). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALLET-017

**brigader#1 → brigader#2** · P1 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** brigader#2 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** G2 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G2.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5) · [`paddon_delete_requires_write_access_and_valid_input` · active_paddon.rs:7](../../../src/http/admin_route_tests/active_paddon.rs#L7). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALLET-018

**brigader#1 → admin#1** · P1 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** admin#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5) · [`paddon_delete_requires_write_access_and_valid_input` · active_paddon.rs:7](../../../src/http/admin_route_tests/active_paddon.rs#L7). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALLET-019

**admin#1 → brigader#1** · P1 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** admin#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** brigader#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5) · [`paddon_delete_requires_write_access_and_valid_input` · active_paddon.rs:7](../../../src/http/admin_route_tests/active_paddon.rs#L7). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALLET-020

**admin#1 → admin#1** · P1 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** admin#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** admin#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5) · [`paddon_delete_requires_write_access_and_valid_input` · active_paddon.rs:7](../../../src/http/admin_route_tests/active_paddon.rs#L7). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALLET-021

**admin#1 → admin#2** · P1 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** admin#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** admin#2 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** D2 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D2.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5) · [`paddon_delete_requires_write_access_and_valid_input` · active_paddon.rs:7](../../../src/http/admin_route_tests/active_paddon.rs#L7). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALLET-022

**brigader#1 → rezka_master#1** · P1 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** rezka_master#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5) · [`paddon_delete_requires_write_access_and_valid_input` · active_paddon.rs:7](../../../src/http/admin_route_tests/active_paddon.rs#L7). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALLET-023

**admin#1 → rezka_master#1** · P1 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** admin#1 Cut hududida paddon bilan ishlagan. Ruxsatli ro‘yxat.

**When** rezka_master#1 paddon ro‘yxati va detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Admin workspace yoki Cut filtri bilan o‘qish. Faqat ruxsatli ro‘yxat qaytadi. O‘qish tarkib yoki egani o‘zgartirmaydi. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5) · [`paddon_delete_requires_write_access_and_valid_input` · active_paddon.rs:7](../../../src/http/admin_route_tests/active_paddon.rs#L7). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALLET-024

**aparatchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** aparatchi#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-025

**aparatchi#1 → aparatchi#2** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** aparatchi#2 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-026

**aparatchi#1 → rezka_master#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** rezka_master#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-027

**aparatchi#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** brigader#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-028

**aparatchi#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** admin#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-029

**rezka_master#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** aparatchi#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-030

**rezka_master#1 → rezka_master#1** · P1 · PARTIALLY_COVERED

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** rezka_master#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-031

**rezka_master#1 → rezka_master#2** · P1 · PARTIALLY_COVERED

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** rezka_master#2 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-032

**rezka_master#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** brigader#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-033

**rezka_master#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** admin#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-034

**brigader#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** aparatchi#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-035

**brigader#1 → rezka_master#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** rezka_master#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-036

**brigader#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** brigader#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-037

**brigader#1 → brigader#2** · P1 · PARTIALLY_COVERED

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** brigader#2 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G2 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-038

**brigader#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** admin#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-039

**admin#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** aparatchi#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-040

**admin#1 → rezka_master#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** rezka_master#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-041

**admin#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** brigader#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-042

**admin#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** admin#1 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-043

**admin#1 → admin#2** · P1 · PARTIALLY_COVERED

**Given** admin#1 Cut hududida paddon bilan ishlagan. Hozir bo‘sh bo‘lsa ham oldin tarkibi, harakati yoki qabul tarixi bor.

**When** admin#2 paddonni o‘chiradi.

**Then** Tarixli paddon o‘chirilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D2 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-044

**aparatchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 Cut hududida paddon bilan ishlagan. Ishlatilmagan, yozish huquqi va to‘g‘ri code.

**When** aparatchi#1 paddonni o‘chiradi.

**Then** Server tarix yo‘qligini ham tekshiradi. Faqat ishlatilmagan obyekt o‘chadi. Eski code bo‘yicha yangi a’zolik yo‘q. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-045

**rezka_master#1 → rezka_master#1** · P1 · PARTIALLY_COVERED

**Given** rezka_master#1 Cut hududida paddon bilan ishlagan. Ishlatilmagan, yozish huquqi va to‘g‘ri code.

**When** rezka_master#1 paddonni o‘chiradi.

**Then** Server tarix yo‘qligini ham tekshiradi. Faqat ishlatilmagan obyekt o‘chadi. Eski code bo‘yicha yangi a’zolik yo‘q. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-046

**admin#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 Cut hududida paddon bilan ishlagan. Ishlatilmagan, yozish huquqi va to‘g‘ri code.

**When** admin#1 paddonni o‘chiradi.

**Then** Server tarix yo‘qligini ham tekshiradi. Faqat ishlatilmagan obyekt o‘chadi. Eski code bo‘yicha yangi a’zolik yo‘q. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).

#### CR-PALLET-047

**brigader#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 Cut hududida paddon bilan ishlagan. Ishlatilmagan, yozish huquqi va to‘g‘ri code.

**When** brigader#1 paddonni o‘chiradi.

**Then** Server tarix yo‘qligini ham tekshiradi. Faqat ishlatilmagan obyekt o‘chadi. Eski code bo‘yicha yangi a’zolik yo‘q. Ko‘rinadigan paddon tanlanishi mumkin. Ko‘rinishning o‘zi ko‘chirish huquqi emas.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/delete`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#pallet).

Yaqin test — [`paddon_delete_only_unused_and_serializes_with_roll_assignment` · paddon_delete.rs:5](../../../src/db/tests/paddon_delete.rs#L5).


## PALPOLICY

### Paddon ko‘rinishi va erkin ko‘chirish

**Flutter va state** · [`_rezkaMaster` · admin_additional_settings_screen.dart:31](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_additional_settings_screen.dart#L31) · [`_saveSettings` · admin_additional_settings_screen.dart:86](../../../../accord_mobile_v2/lib/src/features/admin/presentation/admin_additional_settings_screen.dart#L86) · [`updatePaddonManagementSettings` · mobile_api_paddons.dart:204](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L204) · [`paddonManagementSettings` · mobile_api_paddons.dart:191](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L191) · [`updatePaddonManagementSettings` · mobile_api_paddons.dart:209](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L209)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/paddons/management-settings` · `PUT /v1/mobile/admin/production-maps/paddons/management-settings` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Router** · [`production_routes` · production.rs:255](../../../src/http/router/mobile/admin_route_parts/production.rs#L255) · [`production_routes` · production.rs:246](../../../src/http/router/mobile/admin_route_parts/production.rs#L246)

**Ruxsat** · PUT da admin.access yoki rezka.master.access, keyin admin workspace manager yoki R. GET kengroq.

**ERP, domen va saqlash** · [`production_map_paddon_management_settings` · paddon_management.rs:35](../../../src/http/handlers/admin/production_maps/paddon_management.rs#L35) · [`production_map_paddon_management_settings` · paddon_management.rs:10](../../../src/http/handlers/admin/production_maps/paddon_management.rs#L10) · [`allows` · rezka_master.rs:109](../../../src/http/router/mobile/rezka_master.rs#L109) · [`update_paddon_settings` · service.rs:80](../../../src/core/production_map/paddon/service.rs#L80) · [`update` · management.rs:26](../../../src/db/postgres_production_map/paddon/management.rs#L26)

**Yaqin testlar** · [`paddon_free_movement_is_off_by_default_and_only_admin_can_toggle_it` · paddon_management.rs:6](../../../src/http/admin_route_tests/paddon_management.rs#L6) · [`paddon_visibility_defaults_to_owner_and_admin_can_enable_and_revoke_sharing` · paddon_visibility.rs:7](../../../src/http/admin_route_tests/paddon_visibility.rs#L7) · [`postgres_paddon_visibility_filters_before_limit_and_persists_independent_settings` · paddon_visibility.rs:5](../../../src/db/tests/paddon_visibility.rs#L5) · [`test · visible other-worker destination still requires free movement` · paddon_transfer_test.dart:315](../../../../accord_mobile_v2/test/paddon_transfer_test.dart#L315) · [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:644](../../../src/http/admin_route_tests/rezka_master.rs#L644)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [Cut paddonini yaratish, ko‘rish va o‘chirish](../operations/12-paddon.md#pallet)

**Obyektlar** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-PALPOLICY-001](../operations/12-paddon.md#cr-palpolicy-001) | D1 → D1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-PALPOLICY-002](../operations/12-paddon.md#cr-palpolicy-002) | D1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-PALPOLICY-003](../operations/12-paddon.md#cr-palpolicy-003) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALPOLICY-004](../operations/12-paddon.md#cr-palpolicy-004) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALPOLICY-005](../operations/12-paddon.md#cr-palpolicy-005) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALPOLICY-006](../operations/12-paddon.md#cr-palpolicy-006) | G1 → G1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALPOLICY-007](../operations/12-paddon.md#cr-palpolicy-007) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALPOLICY-008](../operations/12-paddon.md#cr-palpolicy-008) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALPOLICY-009](../operations/12-paddon.md#cr-palpolicy-009) | R1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALPOLICY-010](../operations/12-paddon.md#cr-palpolicy-010) | D1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALPOLICY-011](../operations/12-paddon.md#cr-palpolicy-011) | R1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALPOLICY-012](../operations/12-paddon.md#cr-palpolicy-012) | G1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALPOLICY-013](../operations/12-paddon.md#cr-palpolicy-013) | A1 → R1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALPOLICY-014](../operations/12-paddon.md#cr-palpolicy-014) | G1 → R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALPOLICY-015](../operations/12-paddon.md#cr-palpolicy-015) | R1 → D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALPOLICY-016](../operations/12-paddon.md#cr-palpolicy-016) | R1 → R1 | UNKNOWN | ALLOWED | ALLOWED | ALLOWED | COVERED |

#### CR-PALPOLICY-001

**admin#1 → admin#1** · P1 · COVERED

**Given** admin#1 foydalangan joriy sozlama bor. Yangi holatda ikkisi ham o‘chiq. Faqat free_movement yoqildi.

**When** admin#1 ikkita bayroqdan birini o‘zgartiradi.

**Then** worker_visibility_enabled o‘chiq qoladi. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/paddons/management-settings`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#palpolicy).

Aniq dalil — [`paddon_visibility_defaults_to_owner_and_admin_can_enable_and_revoke_sharing` · paddon_visibility.rs:164](../../../src/http/admin_route_tests/paddon_visibility.rs#L164). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-PALPOLICY-002

**admin#1 → aparatchi#1** · P1 · COVERED

**Given** admin#1 foydalangan joriy sozlama bor. A sozlamani bevosita PUT qilmoqda.

**When** aparatchi#1 ikkita bayroqdan birini o‘zgartiradi.

**Then** GET uchun ruxsat yetarli emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/paddons/management-settings`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#palpolicy).

Aniq dalil — [`paddon_free_movement_is_off_by_default_and_only_admin_can_toggle_it` · paddon_management.rs:34](../../../src/http/admin_route_tests/paddon_management.rs#L34). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-PALPOLICY-003

**admin#1 → admin#2** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** admin#1 foydalangan joriy sozlama bor. Joriy profil PUT capability va rol tekshiruvidan o‘tishi zarur.

**When** admin#2 ikkita bayroqdan birini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — GET qiymatini o‘zgartirish uchun alohida ruxsat kerak. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/paddons/management-settings`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palpolicy).

Yaqin test — [`paddon_free_movement_is_off_by_default_and_only_admin_can_toggle_it` · paddon_management.rs:6](../../../src/http/admin_route_tests/paddon_management.rs#L6).

#### CR-PALPOLICY-004

**admin#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** admin#1 foydalangan joriy sozlama bor. Joriy profil PUT capability va rol tekshiruvidan o‘tishi zarur.

**When** brigader#1 ikkita bayroqdan birini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — GET qiymatini o‘zgartirish uchun alohida ruxsat kerak. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/paddons/management-settings`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palpolicy).

Yaqin test — [`paddon_free_movement_is_off_by_default_and_only_admin_can_toggle_it` · paddon_management.rs:6](../../../src/http/admin_route_tests/paddon_management.rs#L6).

#### CR-PALPOLICY-005

**brigader#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 foydalangan joriy sozlama bor. Joriy profil PUT capability va rol tekshiruvidan o‘tishi zarur.

**When** admin#1 ikkita bayroqdan birini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — GET qiymatini o‘zgartirish uchun alohida ruxsat kerak. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/paddons/management-settings`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palpolicy).

Yaqin test — [`paddon_free_movement_is_off_by_default_and_only_admin_can_toggle_it` · paddon_management.rs:6](../../../src/http/admin_route_tests/paddon_management.rs#L6).

#### CR-PALPOLICY-006

**brigader#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 foydalangan joriy sozlama bor. Joriy profil PUT capability va rol tekshiruvidan o‘tishi zarur.

**When** brigader#1 ikkita bayroqdan birini o‘zgartiradi.

**Then** GET qiymatini o‘zgartirish uchun alohida ruxsat kerak. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/paddons/management-settings`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#palpolicy).

Yaqin test — [`paddon_free_movement_is_off_by_default_and_only_admin_can_toggle_it` · paddon_management.rs:6](../../../src/http/admin_route_tests/paddon_management.rs#L6).

#### CR-PALPOLICY-007

**brigader#1 → brigader#2** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 foydalangan joriy sozlama bor. Joriy profil PUT capability va rol tekshiruvidan o‘tishi zarur.

**When** brigader#2 ikkita bayroqdan birini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — GET qiymatini o‘zgartirish uchun alohida ruxsat kerak. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/paddons/management-settings`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palpolicy).

Yaqin test — [`paddon_free_movement_is_off_by_default_and_only_admin_can_toggle_it` · paddon_management.rs:6](../../../src/http/admin_route_tests/paddon_management.rs#L6).

#### CR-PALPOLICY-008

**rezka_master#1 → rezka_master#2** · P1 · NOT_COVERED · [Q27](../open-questions/README.md#q27)

**Given** rezka_master#1 foydalangan joriy sozlama bor. R boshqaruvga kirishi mumkin.

**When** rezka_master#2 ikkita bayroqdan birini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q27). Tekshiriladigan kod natijasi — Umumiy testda R tekshirilmaydi. Alohida master testi R uchun PUT ni tasdiqlaydi. Rol bo‘yicha o‘zgarish boshqa xodimlarning barcha Cut ishlariga tarqaladi. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/paddons/management-settings`

**Talab asosi** · Ochiq qaror Q27. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palpolicy).

Yaqin test — [`paddon_free_movement_is_off_by_default_and_only_admin_can_toggle_it` · paddon_management.rs:6](../../../src/http/admin_route_tests/paddon_management.rs#L6). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALPOLICY-009

**rezka_master#1 → admin#1** · P1 · NOT_COVERED · [Q27](../open-questions/README.md#q27)

**Given** rezka_master#1 foydalangan joriy sozlama bor. R boshqaruvga kirishi mumkin.

**When** admin#1 ikkita bayroqdan birini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q27). Tekshiriladigan kod natijasi — Umumiy testda R tekshirilmaydi. Alohida master testi R uchun PUT ni tasdiqlaydi. Rol bo‘yicha o‘zgarish boshqa xodimlarning barcha Cut ishlariga tarqaladi. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/paddons/management-settings`

**Talab asosi** · Ochiq qaror Q27. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palpolicy).

Yaqin test — [`paddon_free_movement_is_off_by_default_and_only_admin_can_toggle_it` · paddon_management.rs:6](../../../src/http/admin_route_tests/paddon_management.rs#L6). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALPOLICY-010

**admin#1 → rezka_master#1** · P1 · NOT_COVERED · [Q27](../open-questions/README.md#q27)

**Given** admin#1 foydalangan joriy sozlama bor. R boshqaruvga kirishi mumkin.

**When** rezka_master#1 ikkita bayroqdan birini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q27). Tekshiriladigan kod natijasi — Umumiy testda R tekshirilmaydi. Alohida master testi R uchun PUT ni tasdiqlaydi. Rol bo‘yicha o‘zgarish boshqa xodimlarning barcha Cut ishlariga tarqaladi. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/paddons/management-settings`

**Talab asosi** · Ochiq qaror Q27. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palpolicy).

Yaqin test — [`paddon_free_movement_is_off_by_default_and_only_admin_can_toggle_it` · paddon_management.rs:6](../../../src/http/admin_route_tests/paddon_management.rs#L6). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALPOLICY-011

**rezka_master#1 → brigader#1** · P1 · NOT_COVERED · [Q27](../open-questions/README.md#q27)

**Given** rezka_master#1 foydalangan joriy sozlama bor. R boshqaruvga kirishi mumkin.

**When** brigader#1 ikkita bayroqdan birini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q27). Tekshiriladigan kod natijasi — Umumiy testda R tekshirilmaydi. Alohida master testi R uchun PUT ni tasdiqlaydi. Rol bo‘yicha o‘zgarish boshqa xodimlarning barcha Cut ishlariga tarqaladi. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/paddons/management-settings`

**Talab asosi** · Ochiq qaror Q27. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palpolicy).

Yaqin test — [`paddon_free_movement_is_off_by_default_and_only_admin_can_toggle_it` · paddon_management.rs:6](../../../src/http/admin_route_tests/paddon_management.rs#L6). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALPOLICY-012

**brigader#1 → rezka_master#1** · P1 · NOT_COVERED · [Q27](../open-questions/README.md#q27)

**Given** brigader#1 foydalangan joriy sozlama bor. R boshqaruvga kirishi mumkin.

**When** rezka_master#1 ikkita bayroqdan birini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q27). Tekshiriladigan kod natijasi — Umumiy testda R tekshirilmaydi. Alohida master testi R uchun PUT ni tasdiqlaydi. Rol bo‘yicha o‘zgarish boshqa xodimlarning barcha Cut ishlariga tarqaladi. Tegishli global maydon yangilanadi. Ikkinchi bayroq berilmagan bo‘lsa o‘zgarmaydi. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/paddons/management-settings`

**Talab asosi** · Ochiq qaror Q27. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palpolicy).

Yaqin test — [`paddon_free_movement_is_off_by_default_and_only_admin_can_toggle_it` · paddon_management.rs:6](../../../src/http/admin_route_tests/paddon_management.rs#L6). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALPOLICY-013

**aparatchi#1 → rezka_master#1 → aparatchi#2** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 foydalangan joriy sozlama bor. O‘rtadagi rahbar sharing ni o‘zgartirgan.

**When** aparatchi#2 creator bo‘lmagan holda detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Joriy bayroqlarni yangi so‘rovda o‘qish kerak. A uchun sharing va assignment bo‘lsa ko‘rinadi. Boshqa holatda rad. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palpolicy).

Yaqin test — [`paddon_visibility_defaults_to_owner_and_admin_can_enable_and_revoke_sharing` · paddon_visibility.rs:202](../../../src/http/admin_route_tests/paddon_visibility.rs#L202).

#### CR-PALPOLICY-014

**brigader#1 → rezka_master#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 foydalangan joriy sozlama bor. O‘rtadagi rahbar sharing ni o‘zgartirgan.

**When** aparatchi#1 creator bo‘lmagan holda detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Joriy bayroqlarni yangi so‘rovda o‘qish kerak. A uchun sharing va assignment bo‘lsa ko‘rinadi. Boshqa holatda rad. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palpolicy).

Yaqin test — [`paddon_visibility_defaults_to_owner_and_admin_can_enable_and_revoke_sharing` · paddon_visibility.rs:202](../../../src/http/admin_route_tests/paddon_visibility.rs#L202).

#### CR-PALPOLICY-015

**rezka_master#1 → admin#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 foydalangan joriy sozlama bor. O‘rtadagi rahbar sharing ni o‘zgartirgan.

**When** aparatchi#1 creator bo‘lmagan holda detailni ochadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Joriy bayroqlarni yangi so‘rovda o‘qish kerak. A uchun sharing va assignment bo‘lsa ko‘rinadi. Boshqa holatda rad. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palpolicy).

Yaqin test — [`paddon_visibility_defaults_to_owner_and_admin_can_enable_and_revoke_sharing` · paddon_visibility.rs:202](../../../src/http/admin_route_tests/paddon_visibility.rs#L202).

#### CR-PALPOLICY-016

**rezka_master#1 → rezka_master#1** · P1 · COVERED · [Q27](../open-questions/README.md#q27)

**Given** rezka_master#1 foydalangan joriy sozlama bor. R1 faqat worker_visibility_enabled ni yoqadi.

**When** rezka_master#1 ikkita bayroqdan birini o‘zgartiradi.

**Then** Biznes qarori ochiq (Q27). Tekshiriladigan kod natijasi — Alohida master testi 200 kutadi. Boshqa rollarga ta’sir qiluvchi global vakolat bo‘yicha qaror ochiq. Ko‘rinish true, free_movement_enabled false. Keyingi o‘qishda A2 boshqa paddonni ko‘rishi mumkin, ko‘chirish alohida shartga bog‘liq. A list, detail, unlock, transfer vakolatlarini qayta hisoblaydi. Muhr o‘zidan ochilmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/paddons/management-settings`

**Talab asosi** · Ochiq qaror Q27. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palpolicy).

Aniq dalil — [`rezka_master_updates_order_flags_and_paddon_sharing_within_cut_scope` · rezka_master.rs:644](../../../src/http/admin_route_tests/rezka_master.rs#L644). [Bajarildi · E03](../test-coverage/runs.md).


## ACTIVEPAL

### Faol paddon va Roll Complete chiqishi

**Flutter va state** · [`_readSelection` · active_rezka_paddon_action.dart:160](../../../../accord_mobile_v2/lib/src/features/aparatchi/presentation/widgets/active_rezka_paddon_action.dart#L160) · [`_choose` · active_rezka_paddon_action.dart:275](../../../../accord_mobile_v2/lib/src/features/aparatchi/presentation/widgets/active_rezka_paddon_action.dart#L275) · [`_runProgressAction` · read_only_sheet.dart:3161](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/detail/read_only_sheet.dart#L3161) · [`_submitAdminApparatusQueueAction` · queue_helpers.dart:114](../../../../accord_mobile_v2/lib/src/features/production/presentation/orders/queue_helpers.dart#L114) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:77](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L77) · [`setActiveRezkaPaddon` · mobile_api_paddons.dart:318](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L318) · [`_adminApparatusQueueActionResultBackend` · mobile_api_admin_queue_action_result_backend.dart:86](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart#L86) · [`activeRezkaPaddon` · mobile_api_paddons.dart:311](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L311) · [`setActiveRezkaPaddon` · mobile_api_paddons.dart:320](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L320)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/paddons/active` · `PUT /v1/mobile/admin/production-maps/paddons/active` · `POST /v1/mobile/admin/production-maps/queue-action`

**Router** · [`production_routes` · production.rs:242](../../../src/http/router/mobile/admin_route_parts/production.rs#L242) · [`production_routes` · production.rs:178](../../../src/http/router/mobile/admin_route_parts/production.rs#L178)

**Ruxsat** · D/G uchun admin.access yoki production.map.manage, A/R uchun apparatus.queue.manage. Operator uchun tanlangan Cut faol va ruxsatli. A ko‘rinishi created_by_ref hamda worker_visibility_enabled ga bog‘liq. queue-action uchun admin.access, production.map.manage yoki apparatus.queue.manage va amaldagi canonical uskuna doirasi. R faqat faol Cut, training taqiqlangan.

**ERP, domen va saqlash** · [`ensure_paddon_access` · paddons.rs:365](../../../src/http/handlers/admin/production_maps/paddons.rs#L365) · [`ensure_paddon_visible` · service.rs:104](../../../src/core/production_map/paddon/service.rs#L104) · [`allows` · rezka_master.rs:103](../../../src/http/router/mobile/rezka_master.rs#L103) · [`lock_for_output` · output_assignment.rs:15](../../../src/db/postgres_production_map/paddon/output_assignment.rs#L15) · [`assign_outputs` · output_assignment.rs:64](../../../src/db/postgres_production_map/paddon/output_assignment.rs#L64) · [`production_map_queue_action` · queue_actions.rs:63](../../../src/http/handlers/admin/production_maps/queue_actions.rs#L63) · [`execute_queue_action` · queue_action_execution.rs:58](../../../src/http/handlers/admin/production_maps/queue_action_execution.rs#L58) · [`prepare_apparatus_queue_action_with_progress` · execution.rs:26](../../../src/core/production_map/queue/execution.rs#L26) · [`validate_queue_action_request` · support.rs:22](../../../src/core/production_map/queue/support.rs#L22) · [`apply_queue_progress_tx` · apply_queue_progress_tx.rs:186](../../../src/db/postgres_production_map_parts/apply_queue_progress_tx.rs#L186) · [`production_map_active_paddon` · paddons.rs:17](../../../src/http/handlers/admin/production_maps/paddons.rs#L17) · [`set_active_rezka_paddon` · service.rs:128](../../../src/core/production_map/paddon/service.rs#L128) · [`attach_active_paddon` · prepared_queue_action.rs:116](../../../src/core/production_map/prepared_queue_action.rs#L116) · [`save` · active.rs:61](../../../src/db/postgres_production_map/paddon/active.rs#L61) · [`selection_for_output` · output_assignment.rs:52](../../../src/db/postgres_production_map/paddon/output_assignment.rs#L52)

**Yaqin testlar** · [`active_paddon_is_shared_by_sessions_but_isolated_by_authenticated_user` · active_paddon.rs:43](../../../src/http/admin_route_tests/active_paddon.rs#L43) · [`selection_set_change_repeat_clear_leave_shared_snapshot_untouched` · active_paddon_snapshot_cache.rs:257](../../../tests/active_paddon_snapshot_cache.rs#L257) · [`selection_is_scoped_by_actor_role_reference_and_apparatus` · active_paddon_snapshot_cache.rs:314](../../../tests/active_paddon_snapshot_cache.rs#L314) · [`active_paddon_postgres_persists_scopes_validates_and_overrides_stale_output` · active.rs:114](../../../src/db/postgres_production_map/paddon/active.rs#L114) · [`test · late old-apparatus response cannot replace current selection` · active_rezka_paddon_test.dart:227](../../../../accord_mobile_v2/test/active_rezka_paddon_test.dart#L227)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [Roll Complete va waste chegarasi](../operations/03-reja.md#roll)

**Obyektlar** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-ACTIVEPAL-001](../operations/12-paddon.md#cr-activepal-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-ACTIVEPAL-002](../operations/12-paddon.md#cr-activepal-002) | A1 → A2 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-ACTIVEPAL-003](../operations/12-paddon.md#cr-activepal-003) | A1 → D1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-ACTIVEPAL-004](../operations/12-paddon.md#cr-activepal-004) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-ACTIVEPAL-005](../operations/12-paddon.md#cr-activepal-005) | D1 → D1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-ACTIVEPAL-006](../operations/12-paddon.md#cr-activepal-006) | A1 → R1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ACTIVEPAL-007](../operations/12-paddon.md#cr-activepal-007) | R1 → A1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ACTIVEPAL-008](../operations/12-paddon.md#cr-activepal-008) | R1 → R1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ACTIVEPAL-009](../operations/12-paddon.md#cr-activepal-009) | R1 → R2 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ACTIVEPAL-010](../operations/12-paddon.md#cr-activepal-010) | R1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ACTIVEPAL-011](../operations/12-paddon.md#cr-activepal-011) | A1 → G1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ACTIVEPAL-012](../operations/12-paddon.md#cr-activepal-012) | A1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ACTIVEPAL-013](../operations/12-paddon.md#cr-activepal-013) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ACTIVEPAL-014](../operations/12-paddon.md#cr-activepal-014) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ACTIVEPAL-015](../operations/12-paddon.md#cr-activepal-015) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ACTIVEPAL-016](../operations/12-paddon.md#cr-activepal-016) | R1 → R1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ACTIVEPAL-017](../operations/12-paddon.md#cr-activepal-017) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-ACTIVEPAL-018](../operations/12-paddon.md#cr-activepal-018) | A1 → A2 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ACTIVEPAL-019](../operations/12-paddon.md#cr-activepal-019) | A1 → R1 → A1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ACTIVEPAL-020](../operations/12-paddon.md#cr-activepal-020) | R1 → A1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ACTIVEPAL-021](../operations/12-paddon.md#cr-activepal-021) | A1 → D1 → A2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ACTIVEPAL-022](../operations/12-paddon.md#cr-activepal-022) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ACTIVEPAL-023](../operations/12-paddon.md#cr-activepal-023) | D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-ACTIVEPAL-024](../operations/12-paddon.md#cr-activepal-024) | D1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-ACTIVEPAL-001

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 o‘z Cut profilida faol code ni saqlagan. Boshqa login sessiyasi, rol va ref aynan bir xil.

**When** aparatchi#1 o‘z selectionini o‘qiydi.

**Then** Bir xil code. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/active`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#activepal).

Aniq dalil — [`active_paddon_is_shared_by_sessions_but_isolated_by_authenticated_user` · active_paddon.rs:97](../../../src/http/admin_route_tests/active_paddon.rs#L97). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-ACTIVEPAL-002

**aparatchi#1 → aparatchi#2** · P0 · COVERED

**Given** aparatchi#1 o‘z Cut profilida faol code ni saqlagan. A2 boshqa ref. D1 sinovida A1 bilan bir xil ref, roli boshqa.

**When** aparatchi#2 o‘z selectionini o‘qiydi.

**Then** So‘rov 200, A1 kodi meros bo‘lmaydi. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal A2.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/active`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#activepal).

Aniq dalil — [`active_paddon_is_shared_by_sessions_but_isolated_by_authenticated_user` · active_paddon.rs:88](../../../src/http/admin_route_tests/active_paddon.rs#L88). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-ACTIVEPAL-003

**aparatchi#1 → admin#1** · P0 · COVERED

**Given** aparatchi#1 o‘z Cut profilida faol code ni saqlagan. A2 boshqa ref. D1 sinovida A1 bilan bir xil ref, roli boshqa.

**When** admin#1 o‘z selectionini o‘qiydi.

**Then** So‘rov 200, A1 kodi meros bo‘lmaydi. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal D1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/active`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#activepal).

Aniq dalil — [`active_paddon_is_shared_by_sessions_but_isolated_by_authenticated_user` · active_paddon.rs:88](../../../src/http/admin_route_tests/active_paddon.rs#L88). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-ACTIVEPAL-004

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 o‘z Cut profilida faol code ni saqlagan. Ikki ruxsatli Cut dan ikkinchisiga birinchi code tanlanmoqda.

**When** aparatchi#1 tanlovni PUT qiladi.

**Then** Ikkala eski tanlov saqlanadi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/paddons/active`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#activepal).

Aniq dalil — [`worker_paddon_inventories_and_active_selections_are_isolated_by_cut_apparatus` · active_paddon.rs:197](../../../src/http/admin_route_tests/active_paddon.rs#L197). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-ACTIVEPAL-005

**admin#1 → admin#1** · P0 · COVERED

**Given** admin#1 o‘z Cut profilida faol code ni saqlagan. Cut bo‘lmagan uskuna.

**When** admin#1 Cut bo‘lmagan uskunani tanlaydi.

**Then** Hatto admin uchun ham Cut shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `PUT /v1/mobile/admin/production-maps/paddons/active`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#activepal).

Aniq dalil — [`active_paddon_rejects_non_cut_apparatus_even_for_admin` · active_paddon.rs:142](../../../src/http/admin_route_tests/active_paddon.rs#L142). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-ACTIVEPAL-006

**aparatchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 o‘z Cut profilida faol code ni saqlagan. O‘sha Cut uchun GET huquqi bor.

**When** rezka_master#1 o‘z selectionini o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Joriy profilning o‘z tanlovi yoki bo‘sh qiymat. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal R1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/active`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#activepal).

Yaqin test — [`active_paddon_is_shared_by_sessions_but_isolated_by_authenticated_user` · active_paddon.rs:43](../../../src/http/admin_route_tests/active_paddon.rs#L43).

#### CR-ACTIVEPAL-007

**rezka_master#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 o‘z Cut profilida faol code ni saqlagan. O‘sha Cut uchun GET huquqi bor.

**When** aparatchi#1 o‘z selectionini o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Joriy profilning o‘z tanlovi yoki bo‘sh qiymat. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/active`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#activepal).

Yaqin test — [`active_paddon_is_shared_by_sessions_but_isolated_by_authenticated_user` · active_paddon.rs:43](../../../src/http/admin_route_tests/active_paddon.rs#L43).

#### CR-ACTIVEPAL-008

**rezka_master#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 o‘z Cut profilida faol code ni saqlagan. O‘sha Cut uchun GET huquqi bor.

**When** rezka_master#1 o‘z selectionini o‘qiydi.

**Then** Joriy profilning o‘z tanlovi yoki bo‘sh qiymat. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal R1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/active`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#activepal).

Yaqin test — [`active_paddon_is_shared_by_sessions_but_isolated_by_authenticated_user` · active_paddon.rs:43](../../../src/http/admin_route_tests/active_paddon.rs#L43).

#### CR-ACTIVEPAL-009

**rezka_master#1 → rezka_master#2** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 o‘z Cut profilida faol code ni saqlagan. O‘sha Cut uchun GET huquqi bor.

**When** rezka_master#2 o‘z selectionini o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Joriy profilning o‘z tanlovi yoki bo‘sh qiymat. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** R2 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal R2.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/active`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#activepal).

Yaqin test — [`active_paddon_is_shared_by_sessions_but_isolated_by_authenticated_user` · active_paddon.rs:43](../../../src/http/admin_route_tests/active_paddon.rs#L43).

#### CR-ACTIVEPAL-010

**rezka_master#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 o‘z Cut profilida faol code ni saqlagan. O‘sha Cut uchun GET huquqi bor.

**When** admin#1 o‘z selectionini o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Joriy profilning o‘z tanlovi yoki bo‘sh qiymat. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal D1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/active`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#activepal).

Yaqin test — [`active_paddon_is_shared_by_sessions_but_isolated_by_authenticated_user` · active_paddon.rs:43](../../../src/http/admin_route_tests/active_paddon.rs#L43).

#### CR-ACTIVEPAL-011

**aparatchi#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 o‘z Cut profilida faol code ni saqlagan. O‘sha Cut uchun GET huquqi bor.

**When** brigader#1 o‘z selectionini o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Joriy profilning o‘z tanlovi yoki bo‘sh qiymat. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal G1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/active`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#activepal).

Yaqin test — [`active_paddon_is_shared_by_sessions_but_isolated_by_authenticated_user` · active_paddon.rs:43](../../../src/http/admin_route_tests/active_paddon.rs#L43).

#### CR-ACTIVEPAL-012

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 o‘z Cut profilida faol code ni saqlagan. Ishni olgan yangi profilning paddoni A/R shaxsiy tanlovidan olinadi.

**When** aparatchi#1 use_active_paddon bilan Roll Complete qiladi.

**Then** Kod bo‘lmasa WIP alohida qolishi mumkin. Peremotka avtomatik qo‘shilmaydi. Mos bo‘lsa batch va yagona aktiv membership bir commitda. Qayta yuklashda asl apparat va operator tarixi qoladi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#activepal).

Yaqin test — [`active_paddon_postgres_persists_scopes_validates_and_overrides_stale_output` · active.rs:114](../../../src/db/postgres_production_map/paddon/active.rs#L114) · [`paddon_apparatus_scope_routes_outputs_to_each_machines_active_package` · paddon_apparatus_scope.rs:50](../../../src/db/tests/paddon_apparatus_scope.rs#L50).

#### CR-ACTIVEPAL-013

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 o‘z Cut profilida faol code ni saqlagan. Ishni olgan yangi profilning paddoni A/R shaxsiy tanlovidan olinadi.

**When** aparatchi#2 use_active_paddon bilan Roll Complete qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Kod bo‘lmasa WIP alohida qolishi mumkin. Peremotka avtomatik qo‘shilmaydi. Mos bo‘lsa batch va yagona aktiv membership bir commitda. Qayta yuklashda asl apparat va operator tarixi qoladi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#activepal).

Yaqin test — [`active_paddon_postgres_persists_scopes_validates_and_overrides_stale_output` · active.rs:114](../../../src/db/postgres_production_map/paddon/active.rs#L114) · [`paddon_apparatus_scope_routes_outputs_to_each_machines_active_package` · paddon_apparatus_scope.rs:50](../../../src/db/tests/paddon_apparatus_scope.rs#L50).

#### CR-ACTIVEPAL-014

**aparatchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 o‘z Cut profilida faol code ni saqlagan. Ishni olgan yangi profilning paddoni A/R shaxsiy tanlovidan olinadi.

**When** rezka_master#1 use_active_paddon bilan Roll Complete qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Kod bo‘lmasa WIP alohida qolishi mumkin. Peremotka avtomatik qo‘shilmaydi. Mos bo‘lsa batch va yagona aktiv membership bir commitda. Qayta yuklashda asl apparat va operator tarixi qoladi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#activepal).

Yaqin test — [`active_paddon_postgres_persists_scopes_validates_and_overrides_stale_output` · active.rs:114](../../../src/db/postgres_production_map/paddon/active.rs#L114) · [`paddon_apparatus_scope_routes_outputs_to_each_machines_active_package` · paddon_apparatus_scope.rs:50](../../../src/db/tests/paddon_apparatus_scope.rs#L50).

#### CR-ACTIVEPAL-015

**rezka_master#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 o‘z Cut profilida faol code ni saqlagan. Ishni olgan yangi profilning paddoni A/R shaxsiy tanlovidan olinadi.

**When** aparatchi#1 use_active_paddon bilan Roll Complete qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Kod bo‘lmasa WIP alohida qolishi mumkin. Peremotka avtomatik qo‘shilmaydi. Mos bo‘lsa batch va yagona aktiv membership bir commitda. Qayta yuklashda asl apparat va operator tarixi qoladi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#activepal).

Yaqin test — [`active_paddon_postgres_persists_scopes_validates_and_overrides_stale_output` · active.rs:114](../../../src/db/postgres_production_map/paddon/active.rs#L114) · [`paddon_apparatus_scope_routes_outputs_to_each_machines_active_package` · paddon_apparatus_scope.rs:50](../../../src/db/tests/paddon_apparatus_scope.rs#L50).

#### CR-ACTIVEPAL-016

**rezka_master#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 o‘z Cut profilida faol code ni saqlagan. Ishni olgan yangi profilning paddoni A/R shaxsiy tanlovidan olinadi.

**When** rezka_master#1 use_active_paddon bilan Roll Complete qiladi.

**Then** Kod bo‘lmasa WIP alohida qolishi mumkin. Peremotka avtomatik qo‘shilmaydi. Mos bo‘lsa batch va yagona aktiv membership bir commitda. Qayta yuklashda asl apparat va operator tarixi qoladi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#activepal).

Yaqin test — [`active_paddon_postgres_persists_scopes_validates_and_overrides_stale_output` · active.rs:114](../../../src/db/postgres_production_map/paddon/active.rs#L114) · [`paddon_apparatus_scope_routes_outputs_to_each_machines_active_package` · paddon_apparatus_scope.rs:50](../../../src/db/tests/paddon_apparatus_scope.rs#L50).

#### CR-ACTIVEPAL-017

**rezka_master#1 → rezka_master#2** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 o‘z Cut profilida faol code ni saqlagan. Ishni olgan yangi profilning paddoni A/R shaxsiy tanlovidan olinadi.

**When** rezka_master#2 use_active_paddon bilan Roll Complete qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Kod bo‘lmasa WIP alohida qolishi mumkin. Peremotka avtomatik qo‘shilmaydi. Mos bo‘lsa batch va yagona aktiv membership bir commitda. Qayta yuklashda asl apparat va operator tarixi qoladi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** R2 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#activepal).

Yaqin test — [`active_paddon_postgres_persists_scopes_validates_and_overrides_stale_output` · active.rs:114](../../../src/db/postgres_production_map/paddon/active.rs#L114) · [`paddon_apparatus_scope_routes_outputs_to_each_machines_active_package` · paddon_apparatus_scope.rs:50](../../../src/db/tests/paddon_apparatus_scope.rs#L50).

#### CR-ACTIVEPAL-018

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 o‘z Cut profilida faol code ni saqlagan. Eski oynada yuborilgan aniq output_paddon_code allaqachon muhrlangan yoki qabul qilingan.

**When** aparatchi#1 eski code bilan output yozadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Lock yoki receipt ostida yangi batchni joylab bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#activepal).

Yaqin test — [`active_paddon_postgres_persists_scopes_validates_and_overrides_stale_output` · active.rs:114](../../../src/db/postgres_production_map/paddon/active.rs#L114). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ACTIVEPAL-019

**aparatchi#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 o‘z Cut profilida faol code ni saqlagan. Eski oynada yuborilgan aniq output_paddon_code allaqachon muhrlangan yoki qabul qilingan.

**When** aparatchi#1 eski code bilan output yozadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Lock yoki receipt ostida yangi batchni joylab bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#activepal).

Yaqin test — [`active_paddon_postgres_persists_scopes_validates_and_overrides_stale_output` · active.rs:114](../../../src/db/postgres_production_map/paddon/active.rs#L114). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ACTIVEPAL-020

**rezka_master#1 → aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 o‘z Cut profilida faol code ni saqlagan. Eski oynada yuborilgan aniq output_paddon_code allaqachon muhrlangan yoki qabul qilingan.

**When** rezka_master#1 eski code bilan output yozadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Lock yoki receipt ostida yangi batchni joylab bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#activepal).

Yaqin test — [`active_paddon_postgres_persists_scopes_validates_and_overrides_stale_output` · active.rs:114](../../../src/db/postgres_production_map/paddon/active.rs#L114). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ACTIVEPAL-021

**aparatchi#1 → admin#1 → aparatchi#2** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 o‘z Cut profilida faol code ni saqlagan. Eski oynada yuborilgan aniq output_paddon_code allaqachon muhrlangan yoki qabul qilingan.

**When** aparatchi#2 eski code bilan output yozadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Lock yoki receipt ostida yangi batchni joylab bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/queue-action`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#activepal).

Yaqin test — [`active_paddon_postgres_persists_scopes_validates_and_overrides_stale_output` · active.rs:114](../../../src/db/postgres_production_map/paddon/active.rs#L114). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ACTIVEPAL-022

**admin#1 → admin#2** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** admin#1 o‘z Cut profilida faol code ni saqlagan. D1 Cut uchun tanlov saqlagan. Ikkinchi profilga ushbu Cut doirasi bor.

**When** admin#2 o‘z selectionini o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Boshqa profilga D1 selectioni meros bo‘lmaydi. Har kim o‘z kalitini ko‘radi. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** D2 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D2.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/active`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#activepal).

Yaqin test — [`active_paddon_is_shared_by_sessions_but_isolated_by_authenticated_user` · active_paddon.rs:43](../../../src/http/admin_route_tests/active_paddon.rs#L43) · [`selection_set_change_repeat_clear_leave_shared_snapshot_untouched` · active_paddon_snapshot_cache.rs:257](../../../tests/active_paddon_snapshot_cache.rs#L257). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ACTIVEPAL-023

**admin#1 → aparatchi#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** admin#1 o‘z Cut profilida faol code ni saqlagan. D1 Cut uchun tanlov saqlagan. Ikkinchi profilga ushbu Cut doirasi bor.

**When** aparatchi#1 o‘z selectionini o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Boshqa profilga D1 selectioni meros bo‘lmaydi. Har kim o‘z kalitini ko‘radi. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/active`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#activepal).

Yaqin test — [`active_paddon_is_shared_by_sessions_but_isolated_by_authenticated_user` · active_paddon.rs:43](../../../src/http/admin_route_tests/active_paddon.rs#L43) · [`selection_set_change_repeat_clear_leave_shared_snapshot_untouched` · active_paddon_snapshot_cache.rs:257](../../../tests/active_paddon_snapshot_cache.rs#L257). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-ACTIVEPAL-024

**admin#1 → rezka_master#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** admin#1 o‘z Cut profilida faol code ni saqlagan. D1 Cut uchun tanlov saqlagan. Ikkinchi profilga ushbu Cut doirasi bor.

**When** rezka_master#1 o‘z selectionini o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Boshqa profilga D1 selectioni meros bo‘lmaydi. Har kim o‘z kalitini ko‘radi. Kalit actor_role, actor_ref, apparatus_id. Session token kalitga kirmaydi. GET o‘zgartirmaydi. use_active_paddon bilan output vaqtida selection tranzaksiyada qayta o‘qiladi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/active`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#activepal).

Yaqin test — [`active_paddon_is_shared_by_sessions_but_isolated_by_authenticated_user` · active_paddon.rs:43](../../../src/http/admin_route_tests/active_paddon.rs#L43) · [`selection_set_change_repeat_clear_leave_shared_snapshot_untouched` · active_paddon_snapshot_cache.rs:257](../../../tests/active_paddon_snapshot_cache.rs#L257). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## PALITEM

### WIPni qo‘shish va yechish

**Flutter va state** · [`_confirmScannedWips` · paddon_qr_addition.dart:180](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/detail/paddon_qr_addition.dart#L180) · [`_removeSelectedWips` · paddon_item_actions.dart:193](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/detail/paddon_item_actions.dart#L193) · [`adminPaddonAddWip` · mobile_api_paddons.dart:518](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L518) · [`adminPaddonRemoveWips` · mobile_api_paddons.dart:576](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L576) · [`adminPaddonAddWip` · mobile_api_paddons.dart:526](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L526) · [`adminPaddonRemoveWip` · mobile_api_paddons.dart:558](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L558)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Router** · [`production_routes` · production.rs:271](../../../src/http/router/mobile/admin_route_parts/production.rs#L271) · [`production_routes` · production.rs:275](../../../src/http/router/mobile/admin_route_parts/production.rs#L275) · [`production_routes` · production.rs:279](../../../src/http/router/mobile/admin_route_parts/production.rs#L279) · [`production_routes` · production.rs:283](../../../src/http/router/mobile/admin_route_parts/production.rs#L283)

**Ruxsat** · D/G uchun admin.access yoki production.map.manage, A/R uchun apparatus.queue.manage. Operator uchun tanlangan Cut faol va ruxsatli. A ko‘rinishi created_by_ref hamda worker_visibility_enabled ga bog‘liq.  Muhrsiz, qabul qilinmagan, roll turi mos.

**ERP, domen va saqlash** · [`ensure_paddon_access` · paddons.rs:365](../../../src/http/handlers/admin/production_maps/paddons.rs#L365) · [`ensure_paddon_visible` · service.rs:104](../../../src/core/production_map/paddon/service.rs#L104) · [`allows` · rezka_master.rs:103](../../../src/http/router/mobile/rezka_master.rs#L103) · [`move_items` · movement.rs:106](../../../src/db/postgres_production_map/paddon/movement.rs#L106) · [`enforce_roll_kind` · movement.rs:190](../../../src/db/postgres_production_map/paddon/movement.rs#L190) · [`production_map_paddon_item_add` · production_map_paddon_create.rs:84](../../../src/http/handlers/admin/production_maps/paddons_parts/production_map_paddon_create.rs#L84) · [`production_map_paddon_items_remove` · production_map_paddon_create.rs:203](../../../src/http/handlers/admin/production_maps/paddons_parts/production_map_paddon_create.rs#L203) · [`normalize_paddon_batch_ids` · service.rs:7](../../../src/core/production_map/paddon/service.rs#L7) · [`add_paddon_items_with_scope` · helpers.rs:350](../../../src/db/postgres_production_map/paddon/helpers.rs#L350) · [`remove_paddon_items` · remove_paddon_items.rs:1](../../../src/db/postgres_production_map/paddon/helpers_parts/remove_paddon_items.rs#L1) · [`move_items` · movement.rs:142](../../../src/db/postgres_production_map/paddon/movement.rs#L142)

**Yaqin testlar** · [`batch_ids_trim_and_deduplicate` · service.rs:346](../../../src/core/production_map/paddon/service.rs#L346) · [`batch_ids_reject_empty_and_oversized_inputs` · service.rs:360](../../../src/core/production_map/paddon/service.rs#L360) · [`paddon_free_movement_is_atomic_audited_and_preserves_receipts` · paddon_movement.rs:5](../../../src/db/tests/paddon_movement.rs#L5) · [`test · inline scanner stages unique rolls and confirms one bulk request` · aparatchi_paddon_qr_addition_test.dart:132](../../../../accord_mobile_v2/test/aparatchi_paddon_qr_addition_test.dart#L132) · [`test · manually adds a Peremotka WIP to an empty paddon` · aparatchi_paddons_test.dart:1494](../../../../accord_mobile_v2/test/aparatchi_paddons_test.dart#L1494)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-PALITEM-001](../operations/12-paddon.md#cr-palitem-001) | A1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-002](../operations/12-paddon.md#cr-palitem-002) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-003](../operations/12-paddon.md#cr-palitem-003) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-004](../operations/12-paddon.md#cr-palitem-004) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-005](../operations/12-paddon.md#cr-palitem-005) | R1 → R1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-006](../operations/12-paddon.md#cr-palitem-006) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-007](../operations/12-paddon.md#cr-palitem-007) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-008](../operations/12-paddon.md#cr-palitem-008) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-009](../operations/12-paddon.md#cr-palitem-009) | R1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-010](../operations/12-paddon.md#cr-palitem-010) | R1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-011](../operations/12-paddon.md#cr-palitem-011) | G1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-012](../operations/12-paddon.md#cr-palitem-012) | G1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-013](../operations/12-paddon.md#cr-palitem-013) | D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-014](../operations/12-paddon.md#cr-palitem-014) | D1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-015](../operations/12-paddon.md#cr-palitem-015) | G1 → G1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-016](../operations/12-paddon.md#cr-palitem-016) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-017](../operations/12-paddon.md#cr-palitem-017) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-018](../operations/12-paddon.md#cr-palitem-018) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-019](../operations/12-paddon.md#cr-palitem-019) | D1 → D1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-020](../operations/12-paddon.md#cr-palitem-020) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-021](../operations/12-paddon.md#cr-palitem-021) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-022](../operations/12-paddon.md#cr-palitem-022) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-023](../operations/12-paddon.md#cr-palitem-023) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-024](../operations/12-paddon.md#cr-palitem-024) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-025](../operations/12-paddon.md#cr-palitem-025) | A1 → A2 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-026](../operations/12-paddon.md#cr-palitem-026) | A1 → R1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-027](../operations/12-paddon.md#cr-palitem-027) | R1 → A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-028](../operations/12-paddon.md#cr-palitem-028) | A1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-029](../operations/12-paddon.md#cr-palitem-029) | R1 → R1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-030](../operations/12-paddon.md#cr-palitem-030) | D1 → D1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALITEM-031](../operations/12-paddon.md#cr-palitem-031) | G1 → G1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-PALITEM-001

**aparatchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** aparatchi#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-002

**aparatchi#1 → aparatchi#2** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** aparatchi#2 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-003

**aparatchi#1 → rezka_master#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** rezka_master#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-004

**rezka_master#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** aparatchi#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-005

**rezka_master#1 → rezka_master#1** · P1 · PARTIALLY_COVERED

**Given** rezka_master#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** rezka_master#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-006

**rezka_master#1 → rezka_master#2** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** rezka_master#2 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-007

**aparatchi#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** brigader#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-008

**aparatchi#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** admin#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-009

**rezka_master#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** brigader#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-010

**rezka_master#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** admin#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-011

**brigader#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** aparatchi#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-012

**brigader#1 → rezka_master#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** rezka_master#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-013

**admin#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** admin#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** aparatchi#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-014

**admin#1 → rezka_master#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** admin#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** rezka_master#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-015

**brigader#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** brigader#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-016

**brigader#1 → brigader#2** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** brigader#2 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** G2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-017

**brigader#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** admin#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-018

**admin#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** admin#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** brigader#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-019

**admin#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** admin#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-020

**admin#1 → admin#2** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** admin#1 ishlab chiqargan WIP bor. Kelib chiqqan Cut, manba va qabul qiluvchi doirasi, creator, tur va tayyorlik mosligi qayta tekshiriladi.

**When** admin#2 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Erkin ko‘chirish boshqa Cut assignmentini bermaydi. Batch a’zoligi yangilanadi, chiqaruvchi va QR bir xil qoladi. Bir batchda birgina aktiv aloqa. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** D2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-021

**aparatchi#1 → aparatchi#2** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 ishlab chiqargan WIP bor. Aralash peremotka va odatiy rulon yoki yaroqsiz bitta WIP.

**When** aparatchi#2 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Qisman saqlanmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_free_movement_is_atomic_audited_and_preserves_receipts` · paddon_movement.rs:5](../../../src/db/tests/paddon_movement.rs#L5).

#### CR-PALITEM-022

**aparatchi#1 → rezka_master#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 ishlab chiqargan WIP bor. Aralash peremotka va odatiy rulon yoki yaroqsiz bitta WIP.

**When** rezka_master#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Qisman saqlanmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_free_movement_is_atomic_audited_and_preserves_receipts` · paddon_movement.rs:5](../../../src/db/tests/paddon_movement.rs#L5).

#### CR-PALITEM-023

**rezka_master#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** rezka_master#1 ishlab chiqargan WIP bor. Aralash peremotka va odatiy rulon yoki yaroqsiz bitta WIP.

**When** aparatchi#1 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Qisman saqlanmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_free_movement_is_atomic_audited_and_preserves_receipts` · paddon_movement.rs:5](../../../src/db/tests/paddon_movement.rs#L5).

#### CR-PALITEM-024

**rezka_master#1 → rezka_master#2** · P1 · PARTIALLY_COVERED

**Given** rezka_master#1 ishlab chiqargan WIP bor. Aralash peremotka va odatiy rulon yoki yaroqsiz bitta WIP.

**When** rezka_master#2 uni bittalab yoki tanlov bilan paddonga kiritadi.

**Then** Qisman saqlanmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_free_movement_is_atomic_audited_and_preserves_receipts` · paddon_movement.rs:5](../../../src/db/tests/paddon_movement.rs#L5).

#### CR-PALITEM-025

**aparatchi#1 → aparatchi#2 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ishlab chiqargan WIP bor. O‘rtadagi operator eski a’zolikni olib tashladi.

**When** aparatchi#1 boshqa paddonga qo‘shadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi Cut ham, asl ishlab chiqargan Cut ham actor scope da bo‘lsin. Eski tarix saqlanib faqat bitta joriy bog‘lanish bo‘ladi. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-026

**aparatchi#1 → rezka_master#1 → aparatchi#2** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ishlab chiqargan WIP bor. O‘rtadagi operator eski a’zolikni olib tashladi.

**When** aparatchi#2 boshqa paddonga qo‘shadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi Cut ham, asl ishlab chiqargan Cut ham actor scope da bo‘lsin. Eski tarix saqlanib faqat bitta joriy bog‘lanish bo‘ladi. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-027

**rezka_master#1 → aparatchi#1 → rezka_master#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ishlab chiqargan WIP bor. O‘rtadagi operator eski a’zolikni olib tashladi.

**When** rezka_master#1 boshqa paddonga qo‘shadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi Cut ham, asl ishlab chiqargan Cut ham actor scope da bo‘lsin. Eski tarix saqlanib faqat bitta joriy bog‘lanish bo‘ladi. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_cross_apparatus_remove_then_add_preserves_provenance_and_available_scope` · paddon_cross_apparatus.rs:243](../../../src/db/tests/paddon_cross_apparatus.rs#L243).

#### CR-PALITEM-028

**aparatchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 ishlab chiqargan WIP bor. Amaldagi a’zolikni olib tashlash.

**When** aparatchi#1 elementni yechadi.

**Then** Yopilgan yoki qabul qilingan paddondan olish mumkin emas. Faqat tegishli joriy aloqa yopiladi. Batch tarixi o‘chmaydi. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_free_movement_is_atomic_audited_and_preserves_receipts` · paddon_movement.rs:5](../../../src/db/tests/paddon_movement.rs#L5).

#### CR-PALITEM-029

**rezka_master#1 → rezka_master#1** · P1 · PARTIALLY_COVERED

**Given** rezka_master#1 ishlab chiqargan WIP bor. Amaldagi a’zolikni olib tashlash.

**When** rezka_master#1 elementni yechadi.

**Then** Yopilgan yoki qabul qilingan paddondan olish mumkin emas. Faqat tegishli joriy aloqa yopiladi. Batch tarixi o‘chmaydi. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_free_movement_is_atomic_audited_and_preserves_receipts` · paddon_movement.rs:5](../../../src/db/tests/paddon_movement.rs#L5).

#### CR-PALITEM-030

**admin#1 → admin#1** · P1 · PARTIALLY_COVERED

**Given** admin#1 ishlab chiqargan WIP bor. Amaldagi a’zolikni olib tashlash.

**When** admin#1 elementni yechadi.

**Then** Yopilgan yoki qabul qilingan paddondan olish mumkin emas. Faqat tegishli joriy aloqa yopiladi. Batch tarixi o‘chmaydi. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_free_movement_is_atomic_audited_and_preserves_receipts` · paddon_movement.rs:5](../../../src/db/tests/paddon_movement.rs#L5).

#### CR-PALITEM-031

**brigader#1 → brigader#1** · P1 · PARTIALLY_COVERED

**Given** brigader#1 ishlab chiqargan WIP bor. Amaldagi a’zolikni olib tashlash.

**When** brigader#1 elementni yechadi.

**Then** Yopilgan yoki qabul qilingan paddondan olish mumkin emas. Faqat tegishli joriy aloqa yopiladi. Batch tarixi o‘chmaydi. Keyingi profil yangi tarkibni ko‘radi. Eski manbadan yechish removed_at tarixini qoldiradi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/add` · `POST /v1/mobile/admin/production-maps/paddons/items/add-batch` · `POST /v1/mobile/admin/production-maps/paddons/items/remove` · `POST /v1/mobile/admin/production-maps/paddons/items/remove-batch`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#palitem).

Yaqin test — [`paddon_free_movement_is_atomic_audited_and_preserves_receipts` · paddon_movement.rs:5](../../../src/db/tests/paddon_movement.rs#L5).


## PALMOVE

### Paddonlar o‘rtasida atomar transfer

**Flutter va state** · [`_move` · paddon_transfer_actions.dart:181](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/transfer/paddon_transfer_actions.dart#L181) · [`transferPaddonItems` · mobile_api_paddon_transfer.dart:4](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddon_transfer.dart#L4) · [`transferPaddonItems` · mobile_api_paddon_transfer.dart:27](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddon_transfer.dart#L27)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Router** · [`production_routes` · production.rs:257](../../../src/http/router/mobile/admin_route_parts/production.rs#L257)

**Ruxsat** · D/G uchun admin.access yoki production.map.manage, A/R uchun apparatus.queue.manage. Operator uchun tanlangan Cut faol va ruxsatli. A ko‘rinishi created_by_ref hamda worker_visibility_enabled ga bog‘liq.  Source va target alohida. Ikkala paddon, haqiqiy ishlab chiqaruvchi va har bir batch tekshiriladi.

**ERP, domen va saqlash** · [`ensure_paddon_access` · paddons.rs:365](../../../src/http/handlers/admin/production_maps/paddons.rs#L365) · [`ensure_paddon_visible` · service.rs:104](../../../src/core/production_map/paddon/service.rs#L104) · [`allows` · rezka_master.rs:103](../../../src/http/router/mobile/rezka_master.rs#L103) · [`transfer` · transfer.rs:43](../../../src/db/postgres_production_map/paddon/transfer.rs#L43) · [`transfer` · transfer.rs:57](../../../src/db/postgres_production_map/paddon/transfer.rs#L57) · [`production_map_paddon_items_transfer` · paddon_transfer.rs:4](../../../src/http/handlers/admin/production_maps/paddon_transfer.rs#L4) · [`transfer_paddon_items_with_scope` · service.rs:43](../../../src/core/production_map/paddon/service.rs#L43) · [`transfer` · transfer.rs:15](../../../src/db/postgres_production_map/paddon/transfer.rs#L15) · [`transfer` · transfer.rs:80](../../../src/db/postgres_production_map/paddon/transfer.rs#L80) · [`ensure_apparatus_access` · movement.rs:6](../../../src/db/postgres_production_map/paddon/movement.rs#L6)

**Yaqin testlar** · [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302) · [`paddon_cross_apparatus_http_uses_current_server_scope_and_refreshes_mutation_candidates` · paddon_cross_apparatus.rs:57](../../../src/http/admin_route_tests/paddon_cross_apparatus.rs#L57) · [`test · a pallet locked after selection is rejected and both sides are reloaded` · paddon_transfer_test.dart:275](../../../../accord_mobile_v2/test/paddon_transfer_test.dart#L275) · [`test · a lost response reloads committed membership without replaying the transfer` · paddon_transfer_test.dart:351](../../../../accord_mobile_v2/test/paddon_transfer_test.dart#L351)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-PALMOVE-001](../operations/12-paddon.md#cr-palmove-001) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-002](../operations/12-paddon.md#cr-palmove-002) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-003](../operations/12-paddon.md#cr-palmove-003) | A1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-004](../operations/12-paddon.md#cr-palmove-004) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-005](../operations/12-paddon.md#cr-palmove-005) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-006](../operations/12-paddon.md#cr-palmove-006) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-007](../operations/12-paddon.md#cr-palmove-007) | R1 → R1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-008](../operations/12-paddon.md#cr-palmove-008) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-009](../operations/12-paddon.md#cr-palmove-009) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-010](../operations/12-paddon.md#cr-palmove-010) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-011](../operations/12-paddon.md#cr-palmove-011) | R1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-012](../operations/12-paddon.md#cr-palmove-012) | R1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-013](../operations/12-paddon.md#cr-palmove-013) | G1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-014](../operations/12-paddon.md#cr-palmove-014) | G1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-015](../operations/12-paddon.md#cr-palmove-015) | D1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-016](../operations/12-paddon.md#cr-palmove-016) | D1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-017](../operations/12-paddon.md#cr-palmove-017) | G1 → G1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-018](../operations/12-paddon.md#cr-palmove-018) | G1 → G2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-019](../operations/12-paddon.md#cr-palmove-019) | G1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-020](../operations/12-paddon.md#cr-palmove-020) | D1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-021](../operations/12-paddon.md#cr-palmove-021) | D1 → D1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-022](../operations/12-paddon.md#cr-palmove-022) | D1 → D2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-023](../operations/12-paddon.md#cr-palmove-023) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-PALMOVE-024](../operations/12-paddon.md#cr-palmove-024) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-025](../operations/12-paddon.md#cr-palmove-025) | A1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-026](../operations/12-paddon.md#cr-palmove-026) | R1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-027](../operations/12-paddon.md#cr-palmove-027) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-028](../operations/12-paddon.md#cr-palmove-028) | D1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-029](../operations/12-paddon.md#cr-palmove-029) | G1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALMOVE-030](../operations/12-paddon.md#cr-palmove-030) | A1 → R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALMOVE-031](../operations/12-paddon.md#cr-palmove-031) | R1 → A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALMOVE-032](../operations/12-paddon.md#cr-palmove-032) | A1 → R1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-PALMOVE-001

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. Ikkalasi ko‘rinadi, biri begona va free_movement o‘chiq.

**When** aparatchi#2 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Ko‘rinish ruxsati transferga yetmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19).

#### CR-PALMOVE-002

**rezka_master#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ga bog‘liq manba va boshqa paddon mavjud. Ikkalasi ko‘rinadi, biri begona va free_movement o‘chiq.

**When** aparatchi#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Ko‘rinish ruxsati transferga yetmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19).

#### CR-PALMOVE-003

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** aparatchi#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-004

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** aparatchi#2 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-005

**aparatchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** rezka_master#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-006

**rezka_master#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** aparatchi#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-007

**rezka_master#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** rezka_master#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-008

**rezka_master#1 → rezka_master#2** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** rezka_master#2 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** R2 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-009

**aparatchi#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** brigader#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-010

**aparatchi#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** admin#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-011

**rezka_master#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** brigader#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-012

**rezka_master#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** admin#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-013

**brigader#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** aparatchi#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-014

**brigader#1 → rezka_master#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** rezka_master#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-015

**admin#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** admin#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** aparatchi#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-016

**admin#1 → rezka_master#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** admin#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** rezka_master#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-017

**brigader#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** brigader#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** brigader#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-018

**brigader#1 → brigader#2** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** brigader#2 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** G2 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-019

**brigader#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** brigader#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** admin#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-020

**admin#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** admin#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** brigader#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-021

**admin#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** admin#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-022

**admin#1 → admin#2** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** admin#1 ga bog‘liq manba va boshqa paddon mavjud. Ikki manzil ochiq. A uchun o‘ziniki yoki sharing va erkin ko‘chirish birga.

**When** admin#2 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R ikkita faol Cut bo‘yicha ham tekshiriladi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** D2 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19) · [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-023

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. Bitta Cut assignment olib tashlandi.

**When** aparatchi#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Eski oynadan transfer qabul qilinmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#palmove).

Aniq dalil — [`worker_paddon_inventories_and_active_selections_are_isolated_by_cut_apparatus` · active_paddon.rs:234](../../../src/http/admin_route_tests/active_paddon.rs#L234). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-PALMOVE-024

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. To‘plamda bittasi allaqachon muhrlangan, qabul qilingan yoki manbada yo‘q.

**When** aparatchi#2 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Butun so‘rov atomar rad etiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-025

**aparatchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. To‘plamda bittasi allaqachon muhrlangan, qabul qilingan yoki manbada yo‘q.

**When** rezka_master#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Butun so‘rov atomar rad etiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-026

**rezka_master#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ga bog‘liq manba va boshqa paddon mavjud. To‘plamda bittasi allaqachon muhrlangan, qabul qilingan yoki manbada yo‘q.

**When** aparatchi#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Butun so‘rov atomar rad etiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-027

**rezka_master#1 → rezka_master#2** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 ga bog‘liq manba va boshqa paddon mavjud. To‘plamda bittasi allaqachon muhrlangan, qabul qilingan yoki manbada yo‘q.

**When** rezka_master#2 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Butun so‘rov atomar rad etiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-028

**admin#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** admin#1 ga bog‘liq manba va boshqa paddon mavjud. To‘plamda bittasi allaqachon muhrlangan, qabul qilingan yoki manbada yo‘q.

**When** brigader#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Butun so‘rov atomar rad etiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt D1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-029

**brigader#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** brigader#1 ga bog‘liq manba va boshqa paddon mavjud. To‘plamda bittasi allaqachon muhrlangan, qabul qilingan yoki manbada yo‘q.

**When** admin#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Butun so‘rov atomar rad etiladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt G1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_cross_apparatus_authorizes_both_scopes_and_rolls_back_mixed_batches` · paddon_cross_apparatus.rs:302](../../../src/db/tests/paddon_cross_apparatus.rs#L302).

#### CR-PALMOVE-030

**aparatchi#1 → rezka_master#1 → aparatchi#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. O‘rtadagi xodim ko‘chirdi. Oxirgisi eski ro‘yxatdan qaytarishga urinadi.

**When** aparatchi#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi source, bog‘lanish va huquqlar mos bo‘lsagina qaytadi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALMOVE-031

**rezka_master#1 → aparatchi#1 → rezka_master#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ga bog‘liq manba va boshqa paddon mavjud. O‘rtadagi xodim ko‘chirdi. Oxirgisi eski ro‘yxatdan qaytarishga urinadi.

**When** rezka_master#1 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi source, bog‘lanish va huquqlar mos bo‘lsagina qaytadi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALMOVE-032

**aparatchi#1 → rezka_master#1 → aparatchi#2** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ga bog‘liq manba va boshqa paddon mavjud. O‘rtadagi xodim ko‘chirdi. Oxirgisi eski ro‘yxatdan qaytarishga urinadi.

**When** aparatchi#2 ro‘yxatni bir paddondan boshqasiga ko‘chiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi source, bog‘lanish va huquqlar mos bo‘lsagina qaytadi. Manbadagi aloqa yopiladi va maqsadda bittadan a’zolik ochiladi. Batch worker, session, order va QR saqlanadi. Ikkala ro‘yxatni qayta o‘qish. Qabul qiluvchi asl ishlab chiqaruvchini ko‘radi.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/items/transfer`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palmove).

Yaqin test — [`paddon_transfer_requires_unlocked_visible_pallets_and_commits_atomically` · paddon_transfer.rs:19](../../../src/db/tests/paddon_transfer.rs#L19). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## SEAL

### Paddon QR, qayta chop va fizik muhr

**Flutter va state** · [`_printPaddonQr` · paddon_print_workflow.dart:41](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/detail/paddon_print_workflow.dart#L41) · [`_printPaddonQr` · paddon_print_workflow.dart:68](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/detail/paddon_print_workflow.dart#L68) · [`adminPaddonPrintQr` · mobile_api_paddons.dart:398](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L398) · [`confirmPaddonPrint` · mobile_api_paddons.dart:247](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L247) · [`adminPaddonPrintQr` · mobile_api_paddons.dart:421](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L421) · [`confirmPaddonPrint` · mobile_api_paddons.dart:250](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L250)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/paddons/qr/print` · `POST /v1/mobile/admin/production-maps/paddons/qr/confirm`

**Router** · [`production_routes` · production.rs:259](../../../src/http/router/mobile/admin_route_parts/production.rs#L259) · [`production_routes` · production.rs:253](../../../src/http/router/mobile/admin_route_parts/production.rs#L253)

**Ruxsat** · Avval bearer va rol routerning yo‘lidan o‘tishi kerak. A/R uchun Cut va ko‘rinish. Chopdan keyin mustaqil confirm POST uchun queue.manage hamda operator Cut talab qilinadi.

**ERP, domen va saqlash** · [`ensure_paddon_access` · paddons.rs:365](../../../src/http/handlers/admin/production_maps/paddons.rs#L365) · [`ensure_paddon_visible` · service.rs:104](../../../src/core/production_map/paddon/service.rs#L104) · [`allows` · rezka_master.rs:103](../../../src/http/router/mobile/rezka_master.rs#L103) · [`enforce_scope` · brigader.rs:29](../../../src/http/router/mobile/brigader.rs#L29) · [`confirm` · print_lock.rs:99](../../../src/db/postgres_production_map/paddon/print_lock.rs#L99) · [`production_map_paddon_qr_print` · paddons.rs:252](../../../src/http/handlers/admin/production_maps/paddons.rs#L252) · [`production_map_paddon_print_confirm` · paddon_print_lock.rs:105](../../../src/http/handlers/admin/production_maps/paddon_print_lock.rs#L105) · [`confirm` · print_lock.rs:77](../../../src/db/postgres_production_map/paddon/print_lock.rs#L77)

**Yaqin testlar** · [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154) · [`paddon_qr_print_still_rejects_missing_invalid_revoked_and_expired_sessions` · paddon_qr_print.rs:221](../../../src/http/admin_route_tests/paddon_qr_print.rs#L221) · [`paddon_qr_first_print_only_offers_closing_to_an_authorized_cut_worker` · paddon_qr_print.rs:308](../../../src/http/admin_route_tests/paddon_qr_print.rs#L308) · [`test · a concurrent print confirmation does not repeat the prompt` · paddon_print_workflow_test.dart:241](../../../../accord_mobile_v2/test/paddon_print_workflow_test.dart#L241) · [`test · printer failure does not seal, clear selection or offer another paddon` · paddon_print_workflow_test.dart:268](../../../../accord_mobile_v2/test/paddon_print_workflow_test.dart#L268)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-SEAL-001](../operations/12-paddon.md#cr-seal-001) | A1 → A2 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-SEAL-002](../operations/12-paddon.md#cr-seal-002) | A1 → W1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-003](../operations/12-paddon.md#cr-seal-003) | A1 → Q1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-004](../operations/12-paddon.md#cr-seal-004) | A1 → B1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-005](../operations/12-paddon.md#cr-seal-005) | A1 → P1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-006](../operations/12-paddon.md#cr-seal-006) | A1 → D1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-007](../operations/12-paddon.md#cr-seal-007) | A1 → T1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-008](../operations/12-paddon.md#cr-seal-008) | A1 → H1 | UNKNOWN | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-009](../operations/12-paddon.md#cr-seal-009) | A1 → I1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SEAL-010](../operations/12-paddon.md#cr-seal-010) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-011](../operations/12-paddon.md#cr-seal-011) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-012](../operations/12-paddon.md#cr-seal-012) | R1 → R1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-013](../operations/12-paddon.md#cr-seal-013) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-014](../operations/12-paddon.md#cr-seal-014) | A1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-015](../operations/12-paddon.md#cr-seal-015) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-016](../operations/12-paddon.md#cr-seal-016) | A1 → C1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-017](../operations/12-paddon.md#cr-seal-017) | A1 → M1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-018](../operations/12-paddon.md#cr-seal-018) | A1 → A2 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-SEAL-019](../operations/12-paddon.md#cr-seal-019) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-020](../operations/12-paddon.md#cr-seal-020) | A1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-021](../operations/12-paddon.md#cr-seal-021) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-022](../operations/12-paddon.md#cr-seal-022) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-023](../operations/12-paddon.md#cr-seal-023) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-024](../operations/12-paddon.md#cr-seal-024) | R1 → R1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-025](../operations/12-paddon.md#cr-seal-025) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SEAL-026](../operations/12-paddon.md#cr-seal-026) | A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SEAL-027](../operations/12-paddon.md#cr-seal-027) | A1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SEAL-028](../operations/12-paddon.md#cr-seal-028) | R1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SEAL-029](../operations/12-paddon.md#cr-seal-029) | R1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SEAL-030](../operations/12-paddon.md#cr-seal-030) | A1 → W1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SEAL-031](../operations/12-paddon.md#cr-seal-031) | R1 → W1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SEAL-032](../operations/12-paddon.md#cr-seal-032) | R1 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SEAL-033](../operations/12-paddon.md#cr-seal-033) | R1 → H1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SEAL-034](../operations/12-paddon.md#cr-seal-034) | R1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SEAL-035](../operations/12-paddon.md#cr-seal-035) | R1 → Q1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SEAL-036](../operations/12-paddon.md#cr-seal-036) | R1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SEAL-037](../operations/12-paddon.md#cr-seal-037) | R1 → B1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SEAL-038](../operations/12-paddon.md#cr-seal-038) | R1 → C1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SEAL-039](../operations/12-paddon.md#cr-seal-039) | R1 → M1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-SEAL-001

**aparatchi#1 → aparatchi#2** · P0 · COVERED

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Ko‘rinish yoqilgan, A2 o‘sha Cut ga biriktirilgan. Paddon qabul qilingan.

**When** aparatchi#2 QR ni qayta chop qiladi.

**Then** Offline va Wi-Fi so‘rovlari bir xil code. can_close_after_print=false. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#seal).

Aniq dalil — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-SEAL-002

**aparatchi#1 → werka#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Boshqa ref yaratgan muhrlangan paddon.

**When** werka#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi yopish taklif qilinmaydi. Mock driver va offline payload tekshirilgan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154).

#### CR-SEAL-003

**aparatchi#1 → qolipchi#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Boshqa ref yaratgan muhrlangan paddon.

**When** qolipchi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi yopish taklif qilinmaydi. Mock driver va offline payload tekshirilgan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154).

#### CR-SEAL-004

**aparatchi#1 → boyoqchi#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Boshqa ref yaratgan muhrlangan paddon.

**When** boyoqchi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi yopish taklif qilinmaydi. Mock driver va offline payload tekshirilgan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** B1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154).

#### CR-SEAL-005

**aparatchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Boshqa ref yaratgan muhrlangan paddon.

**When** material_taminotchi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi yopish taklif qilinmaydi. Mock driver va offline payload tekshirilgan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154).

#### CR-SEAL-006

**aparatchi#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Boshqa ref yaratgan muhrlangan paddon.

**When** admin#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi yopish taklif qilinmaydi. Mock driver va offline payload tekshirilgan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154).

#### CR-SEAL-007

**aparatchi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Boshqa ref yaratgan muhrlangan paddon.

**When** tayyorlov_masteri#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi yopish taklif qilinmaydi. Mock driver va offline payload tekshirilgan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154).

#### CR-SEAL-008

**aparatchi#1 → homashyo_rezkachi#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Boshqa ref yaratgan muhrlangan paddon.

**When** homashyo_rezkachi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi yopish taklif qilinmaydi. Mock driver va offline payload tekshirilgan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154).

#### CR-SEAL-009

**aparatchi#1 → tayyorlov_ishchisi#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. I uchun umumiy POST ro‘yxatda yo‘q.

**When** tayyorlov_ishchisi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Test nomidagi every authenticated role I ni qamramaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SEAL-010

**aparatchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Yaroqli code va sessiya. Operator uchun ko‘rinish va Cut ham shart.

**When** rezka_master#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yaroqli chop usuli va qurilma profili zarur. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154).

#### CR-SEAL-011

**rezka_master#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. Yaroqli code va sessiya. Operator uchun ko‘rinish va Cut ham shart.

**When** aparatchi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yaroqli chop usuli va qurilma profili zarur. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154).

#### CR-SEAL-012

**rezka_master#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. Yaroqli code va sessiya. Operator uchun ko‘rinish va Cut ham shart.

**When** rezka_master#1 QR ni qayta chop qiladi.

**Then** Yaroqli chop usuli va qurilma profili zarur. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154).

#### CR-SEAL-013

**rezka_master#1 → rezka_master#2** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. Yaroqli code va sessiya. Operator uchun ko‘rinish va Cut ham shart.

**When** rezka_master#2 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yaroqli chop usuli va qurilma profili zarur. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154).

#### CR-SEAL-014

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Yaroqli code va sessiya. Operator uchun ko‘rinish va Cut ham shart.

**When** aparatchi#1 QR ni qayta chop qiladi.

**Then** Yaroqli chop usuli va qurilma profili zarur. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154).

#### CR-SEAL-015

**aparatchi#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Yaroqli code va sessiya. Operator uchun ko‘rinish va Cut ham shart.

**When** brigader#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yaroqli chop usuli va qurilma profili zarur. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154).

#### CR-SEAL-016

**aparatchi#1 → chiqindi_qabulchi#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Yaroqli code va sessiya. Operator uchun ko‘rinish va Cut ham shart.

**When** chiqindi_qabulchi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yaroqli chop usuli va qurilma profili zarur. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154).

#### CR-SEAL-017

**aparatchi#1 → metalayzer#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Yaroqli code va sessiya. Operator uchun ko‘rinish va Cut ham shart.

**When** metalayzer#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yaroqli chop usuli va qurilma profili zarur. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154).

#### CR-SEAL-018

**aparatchi#1 → aparatchi#2** · P0 · COVERED

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Birinchi chop, sharing yoqilgan, A2 tegishli Cut da.

**When** aparatchi#2 birinchi chop so‘rovini yuboradi.

**Then** can_close_after_print=true, paddon hali o‘zgarmadi. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#seal).

Aniq dalil — [`paddon_qr_first_print_only_offers_closing_to_an_authorized_cut_worker` · paddon_qr_print.rs:349](../../../src/http/admin_route_tests/paddon_qr_print.rs#L349). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-SEAL-019

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Mos Cut yo‘q, boshqa tur yoki assignment yo‘q.

**When** aparatchi#2 birinchi chop so‘rovini yuboradi.

**Then** HTTP 400. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_first_print_only_offers_closing_to_an_authorized_cut_worker` · paddon_qr_print.rs:344](../../../src/http/admin_route_tests/paddon_qr_print.rs#L344).

#### CR-SEAL-020

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Paddon ko‘rinadi, birinchi tasdiq yoki ayni code takrori.

**When** aparatchi#1 muvaffaqiyatli chopni tasdiqlaydi.

**Then** Yangi muhrda qulflagan ref va vaqt saqlanadi. Takrorda boshqa egaga almashmasin. Tarkibni qo‘shish yoki transfer bloklanadi, W uchun alohida preview va qabul qoladi. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/confirm`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`printed_paddon_is_sealed_and_successor_receives_subsequent_outputs` · paddon_print_lock.rs:14](../../../src/db/tests/paddon_print_lock.rs#L14).

#### CR-SEAL-021

**aparatchi#1 → aparatchi#2** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Paddon ko‘rinadi, birinchi tasdiq yoki ayni code takrori.

**When** aparatchi#2 muvaffaqiyatli chopni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi muhrda qulflagan ref va vaqt saqlanadi. Takrorda boshqa egaga almashmasin. Tarkibni qo‘shish yoki transfer bloklanadi, W uchun alohida preview va qabul qoladi. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/confirm`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`printed_paddon_is_sealed_and_successor_receives_subsequent_outputs` · paddon_print_lock.rs:14](../../../src/db/tests/paddon_print_lock.rs#L14).

#### CR-SEAL-022

**aparatchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. Paddon ko‘rinadi, birinchi tasdiq yoki ayni code takrori.

**When** rezka_master#1 muvaffaqiyatli chopni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi muhrda qulflagan ref va vaqt saqlanadi. Takrorda boshqa egaga almashmasin. Tarkibni qo‘shish yoki transfer bloklanadi, W uchun alohida preview va qabul qoladi. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/confirm`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`printed_paddon_is_sealed_and_successor_receives_subsequent_outputs` · paddon_print_lock.rs:14](../../../src/db/tests/paddon_print_lock.rs#L14).

#### CR-SEAL-023

**rezka_master#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. Paddon ko‘rinadi, birinchi tasdiq yoki ayni code takrori.

**When** aparatchi#1 muvaffaqiyatli chopni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi muhrda qulflagan ref va vaqt saqlanadi. Takrorda boshqa egaga almashmasin. Tarkibni qo‘shish yoki transfer bloklanadi, W uchun alohida preview va qabul qoladi. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/confirm`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`printed_paddon_is_sealed_and_successor_receives_subsequent_outputs` · paddon_print_lock.rs:14](../../../src/db/tests/paddon_print_lock.rs#L14).

#### CR-SEAL-024

**rezka_master#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. Paddon ko‘rinadi, birinchi tasdiq yoki ayni code takrori.

**When** rezka_master#1 muvaffaqiyatli chopni tasdiqlaydi.

**Then** Yangi muhrda qulflagan ref va vaqt saqlanadi. Takrorda boshqa egaga almashmasin. Tarkibni qo‘shish yoki transfer bloklanadi, W uchun alohida preview va qabul qoladi. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/confirm`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`printed_paddon_is_sealed_and_successor_receives_subsequent_outputs` · paddon_print_lock.rs:14](../../../src/db/tests/paddon_print_lock.rs#L14).

#### CR-SEAL-025

**rezka_master#1 → rezka_master#2** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. Paddon ko‘rinadi, birinchi tasdiq yoki ayni code takrori.

**When** rezka_master#2 muvaffaqiyatli chopni tasdiqlaydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Yangi muhrda qulflagan ref va vaqt saqlanadi. Takrorda boshqa egaga almashmasin. Tarkibni qo‘shish yoki transfer bloklanadi, W uchun alohida preview va qabul qoladi. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/confirm`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`printed_paddon_is_sealed_and_successor_receives_subsequent_outputs` · paddon_print_lock.rs:14](../../../src/db/tests/paddon_print_lock.rs#L14).

#### CR-SEAL-026

**aparatchi#1 → admin#1** · P0 · NOT_COVERED

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. QR chop huquqi bor, operator Cut yo‘q.

**When** admin#1 tasdiq yuboradi.

**Then** Confirm uchun assigned_cut_apparatuses bo‘sh. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154) · [`paddon_qr_print_still_rejects_missing_invalid_revoked_and_expired_sessions` · paddon_qr_print.rs:221](../../../src/http/admin_route_tests/paddon_qr_print.rs#L221). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SEAL-027

**aparatchi#1 → brigader#1** · P0 · NOT_COVERED

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. QR chop huquqi bor, operator Cut yo‘q.

**When** brigader#1 tasdiq yuboradi.

**Then** Confirm uchun assigned_cut_apparatuses bo‘sh. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154) · [`paddon_qr_print_still_rejects_missing_invalid_revoked_and_expired_sessions` · paddon_qr_print.rs:221](../../../src/http/admin_route_tests/paddon_qr_print.rs#L221). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SEAL-028

**rezka_master#1 → admin#1** · P0 · NOT_COVERED

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. QR chop huquqi bor, operator Cut yo‘q.

**When** admin#1 tasdiq yuboradi.

**Then** Confirm uchun assigned_cut_apparatuses bo‘sh. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154) · [`paddon_qr_print_still_rejects_missing_invalid_revoked_and_expired_sessions` · paddon_qr_print.rs:221](../../../src/http/admin_route_tests/paddon_qr_print.rs#L221). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SEAL-029

**rezka_master#1 → brigader#1** · P0 · NOT_COVERED

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. QR chop huquqi bor, operator Cut yo‘q.

**When** brigader#1 tasdiq yuboradi.

**Then** Confirm uchun assigned_cut_apparatuses bo‘sh. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154) · [`paddon_qr_print_still_rejects_missing_invalid_revoked_and_expired_sessions` · paddon_qr_print.rs:221](../../../src/http/admin_route_tests/paddon_qr_print.rs#L221). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SEAL-030

**aparatchi#1 → werka#1** · P0 · NOT_COVERED

**Given** aparatchi#1 yaratgan yoki ishlatgan paddon bor. QR chop huquqi bor, operator Cut yo‘q.

**When** werka#1 tasdiq yuboradi.

**Then** Confirm uchun assigned_cut_apparatuses bo‘sh. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154) · [`paddon_qr_print_still_rejects_missing_invalid_revoked_and_expired_sessions` · paddon_qr_print.rs:221](../../../src/http/admin_route_tests/paddon_qr_print.rs#L221). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SEAL-031

**rezka_master#1 → werka#1** · P0 · NOT_COVERED

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. QR chop huquqi bor, operator Cut yo‘q.

**When** werka#1 tasdiq yuboradi.

**Then** Confirm uchun assigned_cut_apparatuses bo‘sh. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/confirm`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154) · [`paddon_qr_print_still_rejects_missing_invalid_revoked_and_expired_sessions` · paddon_qr_print.rs:221](../../../src/http/admin_route_tests/paddon_qr_print.rs#L221). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SEAL-032

**rezka_master#1 → tayyorlov_ishchisi#1** · P0 · NOT_COVERED

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. R tayyorlagan va yopilgan paddon mavjud.

**When** tayyorlov_ishchisi#1 QR ni qayta chop qiladi.

**Then** I uchun POST chop marshruti ruxsat etilmagan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154) · [`paddon_qr_print_still_rejects_missing_invalid_revoked_and_expired_sessions` · paddon_qr_print.rs:221](../../../src/http/admin_route_tests/paddon_qr_print.rs#L221). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SEAL-033

**rezka_master#1 → homashyo_rezkachi#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. R1 yaratgan muhrlangan paddonning kodi mavjud.

**When** homashyo_rezkachi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Birinchi chop, yopish va qayta chopning huquqlari farq qiladi. Reprint bo‘yicha actor siyosati alohida tasdiqlanmagan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154) · [`paddon_qr_print_still_rejects_missing_invalid_revoked_and_expired_sessions` · paddon_qr_print.rs:221](../../../src/http/admin_route_tests/paddon_qr_print.rs#L221). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SEAL-034

**rezka_master#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. R1 yaratgan muhrlangan paddonning kodi mavjud.

**When** tayyorlov_masteri#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Birinchi chop, yopish va qayta chopning huquqlari farq qiladi. Reprint bo‘yicha actor siyosati alohida tasdiqlanmagan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154) · [`paddon_qr_print_still_rejects_missing_invalid_revoked_and_expired_sessions` · paddon_qr_print.rs:221](../../../src/http/admin_route_tests/paddon_qr_print.rs#L221). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SEAL-035

**rezka_master#1 → qolipchi#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. R1 yaratgan muhrlangan paddonning kodi mavjud.

**When** qolipchi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Birinchi chop, yopish va qayta chopning huquqlari farq qiladi. Reprint bo‘yicha actor siyosati alohida tasdiqlanmagan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** Q1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154) · [`paddon_qr_print_still_rejects_missing_invalid_revoked_and_expired_sessions` · paddon_qr_print.rs:221](../../../src/http/admin_route_tests/paddon_qr_print.rs#L221). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SEAL-036

**rezka_master#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. R1 yaratgan muhrlangan paddonning kodi mavjud.

**When** material_taminotchi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Birinchi chop, yopish va qayta chopning huquqlari farq qiladi. Reprint bo‘yicha actor siyosati alohida tasdiqlanmagan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154) · [`paddon_qr_print_still_rejects_missing_invalid_revoked_and_expired_sessions` · paddon_qr_print.rs:221](../../../src/http/admin_route_tests/paddon_qr_print.rs#L221). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SEAL-037

**rezka_master#1 → boyoqchi#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. R1 yaratgan muhrlangan paddonning kodi mavjud.

**When** boyoqchi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Birinchi chop, yopish va qayta chopning huquqlari farq qiladi. Reprint bo‘yicha actor siyosati alohida tasdiqlanmagan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** B1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154) · [`paddon_qr_print_still_rejects_missing_invalid_revoked_and_expired_sessions` · paddon_qr_print.rs:221](../../../src/http/admin_route_tests/paddon_qr_print.rs#L221). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SEAL-038

**rezka_master#1 → chiqindi_qabulchi#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. R1 yaratgan muhrlangan paddonning kodi mavjud.

**When** chiqindi_qabulchi#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Birinchi chop, yopish va qayta chopning huquqlari farq qiladi. Reprint bo‘yicha actor siyosati alohida tasdiqlanmagan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** C1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154) · [`paddon_qr_print_still_rejects_missing_invalid_revoked_and_expired_sessions` · paddon_qr_print.rs:221](../../../src/http/admin_route_tests/paddon_qr_print.rs#L221). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SEAL-039

**rezka_master#1 → metalayzer#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 yaratgan yoki ishlatgan paddon bor. R1 yaratgan muhrlangan paddonning kodi mavjud.

**When** metalayzer#1 QR ni qayta chop qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Birinchi chop, yopish va qayta chopning huquqlari farq qiladi. Reprint bo‘yicha actor siyosati alohida tasdiqlanmagan. Paddon payload va oldingi tarkib aynan qoladi. QR qayta chopning o‘zi lock yoki ombor kirimi emas. Birinchi chopdan keyingina eligible operator confirm orqali muhrlaydi.

**Amal ijrochisi** M1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/qr/print`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#seal).

Yaqin test — [`paddon_qr_reprint_allows_every_authenticated_role_without_changing_the_paddon` · paddon_qr_print.rs:154](../../../src/http/admin_route_tests/paddon_qr_print.rs#L154) · [`paddon_qr_print_still_rejects_missing_invalid_revoked_and_expired_sessions` · paddon_qr_print.rs:221](../../../src/http/admin_route_tests/paddon_qr_print.rs#L221). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## PALNEXT

### Muhrlangan paddondan keyingi tanlov

**Flutter va state** · [`_printPaddonQr` · paddon_print_workflow.dart:111](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/detail/paddon_print_workflow.dart#L111) · [`createActivePaddonSuccessor` · mobile_api_paddons.dart:282](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L282) · [`createActivePaddonSuccessor` · mobile_api_paddons.dart:286](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L286)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/paddons/active/next`

**Router** · [`production_routes` · production.rs:254](../../../src/http/router/mobile/admin_route_parts/production.rs#L254)

**Ruxsat** · D/G uchun admin.access yoki production.map.manage, A/R uchun apparatus.queue.manage. Operator uchun tanlangan Cut faol va ruxsatli. A ko‘rinishi created_by_ref hamda worker_visibility_enabled ga bog‘liq.  queue.manage va operator Cut, source muhrlangan.

**ERP, domen va saqlash** · [`ensure_paddon_access` · paddons.rs:365](../../../src/http/handlers/admin/production_maps/paddons.rs#L365) · [`ensure_paddon_visible` · service.rs:104](../../../src/core/production_map/paddon/service.rs#L104) · [`allows` · rezka_master.rs:103](../../../src/http/router/mobile/rezka_master.rs#L103) · [`successor` · print_lock.rs:143](../../../src/db/postgres_production_map/paddon/print_lock.rs#L143) · [`successor` · print_lock.rs:171](../../../src/db/postgres_production_map/paddon/print_lock.rs#L171) · [`production_map_paddon_next` · paddon_print_lock.rs:149](../../../src/http/handlers/admin/production_maps/paddon_print_lock.rs#L149) · [`successor` · print_lock.rs:120](../../../src/db/postgres_production_map/paddon/print_lock.rs#L120)

**Yaqin testlar** · [`worker_paddon_inventories_and_active_selections_are_isolated_by_cut_apparatus` · active_paddon.rs:215](../../../src/http/admin_route_tests/active_paddon.rs#L215) · [`printed_paddon_is_sealed_and_successor_receives_subsequent_outputs` · paddon_print_lock.rs:14](../../../src/db/tests/paddon_print_lock.rs#L14) · [`test · Yes seals the old paddon and selects one new paddon; reprint has no prompt` · paddon_print_workflow_test.dart:175](../../../../accord_mobile_v2/test/paddon_print_workflow_test.dart#L175) · [`test · No keeps the old paddon sealed and leaves no active selection` · paddon_print_workflow_test.dart:197](../../../../accord_mobile_v2/test/paddon_print_workflow_test.dart#L197)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-PALNEXT-001](../operations/12-paddon.md#cr-palnext-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-PALNEXT-002](../operations/12-paddon.md#cr-palnext-002) | A1 → A1 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-PALNEXT-003](../operations/12-paddon.md#cr-palnext-003) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALNEXT-004](../operations/12-paddon.md#cr-palnext-004) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALNEXT-005](../operations/12-paddon.md#cr-palnext-005) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALNEXT-006](../operations/12-paddon.md#cr-palnext-006) | R1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALNEXT-007](../operations/12-paddon.md#cr-palnext-007) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALNEXT-008](../operations/12-paddon.md#cr-palnext-008) | A1 → D1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALNEXT-009](../operations/12-paddon.md#cr-palnext-009) | A1 → R1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-PALNEXT-001

**aparatchi#1 → aparatchi#1** · P1 · COVERED

**Given** aparatchi#1 ning avvalgi paddoni yopilgan. Muhrlangan source apparati mos.

**When** aparatchi#1 next ni chaqiradi.

**Then** Yangi code aynan shu uskunada. source, actor_role, actor_ref va Cut bo‘yicha bitta successor qaytadi va shu profilning yangi active kodi bo‘ladi. Yangi Roll Complete eski muhrlangan tarkibga yozilmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/active/next`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#palnext).

Aniq dalil — [`worker_paddon_inventories_and_active_selections_are_isolated_by_cut_apparatus` · active_paddon.rs:218](../../../src/http/admin_route_tests/active_paddon.rs#L218). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-PALNEXT-002

**aparatchi#1 → aparatchi#1** · P1 · COVERED

**Given** aparatchi#1 ning avvalgi paddoni yopilgan. Boshqa ruxsatli Cut tanlandi.

**When** aparatchi#1 next ni chaqiradi.

**Then** Source ga boshqa apparat mos emas. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/active/next`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#palnext).

Aniq dalil — [`worker_paddon_inventories_and_active_selections_are_isolated_by_cut_apparatus` · active_paddon.rs:215](../../../src/http/admin_route_tests/active_paddon.rs#L215). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-PALNEXT-003

**aparatchi#1 → aparatchi#2** · P1 · NOT_COVERED · [Q28](../open-questions/README.md#q28)

**Given** aparatchi#1 ning avvalgi paddoni yopilgan. Creator yoki muhr egasi boshqa bo‘lishi mumkin.

**When** aparatchi#2 next ni chaqiradi.

**Then** Biznes qarori ochiq (Q28). Tekshiriladigan kod natijasi — Ko‘rinish va Cut mos bo‘lsa successor boshqa actor kalitida ochilishi mumkin. Bitta fizik davomchini barcha uchun talab qilish masalasi ochiq. source, actor_role, actor_ref va Cut bo‘yicha bitta successor qaytadi va shu profilning yangi active kodi bo‘ladi. Yangi Roll Complete eski muhrlangan tarkibga yozilmaydi.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/active/next`

**Talab asosi** · Ochiq qaror Q28. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palnext).

Yaqin test — [`printed_paddon_is_sealed_and_successor_receives_subsequent_outputs` · paddon_print_lock.rs:14](../../../src/db/tests/paddon_print_lock.rs#L14). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALNEXT-004

**aparatchi#1 → rezka_master#1** · P1 · NOT_COVERED · [Q28](../open-questions/README.md#q28)

**Given** aparatchi#1 ning avvalgi paddoni yopilgan. Creator yoki muhr egasi boshqa bo‘lishi mumkin.

**When** rezka_master#1 next ni chaqiradi.

**Then** Biznes qarori ochiq (Q28). Tekshiriladigan kod natijasi — Ko‘rinish va Cut mos bo‘lsa successor boshqa actor kalitida ochilishi mumkin. Bitta fizik davomchini barcha uchun talab qilish masalasi ochiq. source, actor_role, actor_ref va Cut bo‘yicha bitta successor qaytadi va shu profilning yangi active kodi bo‘ladi. Yangi Roll Complete eski muhrlangan tarkibga yozilmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/active/next`

**Talab asosi** · Ochiq qaror Q28. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palnext).

Yaqin test — [`printed_paddon_is_sealed_and_successor_receives_subsequent_outputs` · paddon_print_lock.rs:14](../../../src/db/tests/paddon_print_lock.rs#L14). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALNEXT-005

**rezka_master#1 → aparatchi#1** · P1 · NOT_COVERED · [Q28](../open-questions/README.md#q28)

**Given** rezka_master#1 ning avvalgi paddoni yopilgan. Creator yoki muhr egasi boshqa bo‘lishi mumkin.

**When** aparatchi#1 next ni chaqiradi.

**Then** Biznes qarori ochiq (Q28). Tekshiriladigan kod natijasi — Ko‘rinish va Cut mos bo‘lsa successor boshqa actor kalitida ochilishi mumkin. Bitta fizik davomchini barcha uchun talab qilish masalasi ochiq. source, actor_role, actor_ref va Cut bo‘yicha bitta successor qaytadi va shu profilning yangi active kodi bo‘ladi. Yangi Roll Complete eski muhrlangan tarkibga yozilmaydi.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/active/next`

**Talab asosi** · Ochiq qaror Q28. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palnext).

Yaqin test — [`printed_paddon_is_sealed_and_successor_receives_subsequent_outputs` · paddon_print_lock.rs:14](../../../src/db/tests/paddon_print_lock.rs#L14). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALNEXT-006

**rezka_master#1 → rezka_master#1** · P1 · NOT_COVERED · [Q28](../open-questions/README.md#q28)

**Given** rezka_master#1 ning avvalgi paddoni yopilgan. Creator yoki muhr egasi boshqa bo‘lishi mumkin.

**When** rezka_master#1 next ni chaqiradi.

**Then** Biznes qarori ochiq (Q28). Tekshiriladigan kod natijasi — Ko‘rinish va Cut mos bo‘lsa successor boshqa actor kalitida ochilishi mumkin. Bitta fizik davomchini barcha uchun talab qilish masalasi ochiq. source, actor_role, actor_ref va Cut bo‘yicha bitta successor qaytadi va shu profilning yangi active kodi bo‘ladi. Yangi Roll Complete eski muhrlangan tarkibga yozilmaydi.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/active/next`

**Talab asosi** · Ochiq qaror Q28. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palnext).

Yaqin test — [`printed_paddon_is_sealed_and_successor_receives_subsequent_outputs` · paddon_print_lock.rs:14](../../../src/db/tests/paddon_print_lock.rs#L14). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALNEXT-007

**rezka_master#1 → rezka_master#2** · P1 · NOT_COVERED · [Q28](../open-questions/README.md#q28)

**Given** rezka_master#1 ning avvalgi paddoni yopilgan. Creator yoki muhr egasi boshqa bo‘lishi mumkin.

**When** rezka_master#2 next ni chaqiradi.

**Then** Biznes qarori ochiq (Q28). Tekshiriladigan kod natijasi — Ko‘rinish va Cut mos bo‘lsa successor boshqa actor kalitida ochilishi mumkin. Bitta fizik davomchini barcha uchun talab qilish masalasi ochiq. source, actor_role, actor_ref va Cut bo‘yicha bitta successor qaytadi va shu profilning yangi active kodi bo‘ladi. Yangi Roll Complete eski muhrlangan tarkibga yozilmaydi.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/active/next`

**Talab asosi** · Ochiq qaror Q28. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palnext).

Yaqin test — [`printed_paddon_is_sealed_and_successor_receives_subsequent_outputs` · paddon_print_lock.rs:14](../../../src/db/tests/paddon_print_lock.rs#L14). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALNEXT-008

**aparatchi#1 → admin#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 ning avvalgi paddoni yopilgan. O‘rtadagi shaxs muhrni ochib bo‘ldi.

**When** aparatchi#1 next ni chaqiradi.

**Then** Eski successorni qaytarmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/active/next`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palnext).

Yaqin test — [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` · paddon_unlock.rs:146](../../../src/db/tests/paddon_unlock.rs#L146).

#### CR-PALNEXT-009

**aparatchi#1 → rezka_master#1 → aparatchi#2** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 ning avvalgi paddoni yopilgan. O‘rtadagi shaxs muhrni ochib bo‘ldi.

**When** aparatchi#2 next ni chaqiradi.

**Then** Eski successorni qaytarmaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/active/next`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palnext).

Yaqin test — [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` · paddon_unlock.rs:146](../../../src/db/tests/paddon_unlock.rs#L146).


## UNSEAL

### Muhrni ochish va ko‘chirishga qaytish

**Flutter va state** · [`_unlockPaddon` · paddon_print_workflow.dart:19](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/detail/paddon_print_workflow.dart#L19) · [`unlockPaddon` · mobile_api_paddons.dart:168](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L168) · [`unlockPaddon` · mobile_api_paddons.dart:171](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L171)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/admin/production-maps/paddons/unlock` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Router** · [`production_routes` · production.rs:256](../../../src/http/router/mobile/admin_route_parts/production.rs#L256) · [`production_routes` · production.rs:246](../../../src/http/router/mobile/admin_route_parts/production.rs#L246)

**Ruxsat** · D/G uchun admin.access yoki production.map.manage, A/R uchun apparatus.queue.manage. Operator uchun tanlangan Cut faol va ruxsatli. A ko‘rinishi created_by_ref hamda worker_visibility_enabled ga bog‘liq.  Apparatchi uchun locked_by_ref yoki free_movement, D/G/R uchun domen istisnosi. Qabul yozuvi mutlaq blok.

**ERP, domen va saqlash** · [`ensure_paddon_access` · paddons.rs:365](../../../src/http/handlers/admin/production_maps/paddons.rs#L365) · [`ensure_paddon_visible` · service.rs:104](../../../src/core/production_map/paddon/service.rs#L104) · [`allows` · rezka_master.rs:103](../../../src/http/router/mobile/rezka_master.rs#L103) · [`unlock` · print_lock.rs:52](../../../src/db/postgres_production_map/paddon/print_lock.rs#L52) · [`production_map_paddon_unlock` · paddon_print_lock.rs:44](../../../src/http/handlers/admin/production_maps/paddon_print_lock.rs#L44) · [`paddon_unlock_actor_allowed` · types.rs:94](../../../src/core/production_map/paddon/types.rs#L94) · [`unlock` · print_lock.rs:37](../../../src/db/postgres_production_map/paddon/print_lock.rs#L37)

**Yaqin testlar** · [`brigader_can_unlock_another_workers_paddon_without_free_movement` · brigader.rs:56](../../../src/core/production_map/tests/brigader.rs#L56) · [`paddon_unlock_permissions_follow_lock_owner_and_the_admin_setting` · paddon_unlock.rs:7](../../../src/http/admin_route_tests/paddon_unlock.rs#L7) · [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` · paddon_unlock.rs:5](../../../src/db/tests/paddon_unlock.rs#L5) · [`test · a revoked permission keeps the lock and refreshes the disabled action` · paddon_unlock_test.dart:161](../../../../accord_mobile_v2/test/paddon_unlock_test.dart#L161) · [`test · missing unlock permission fails closed` · paddon_unlock_test.dart:198](../../../../accord_mobile_v2/test/paddon_unlock_test.dart#L198)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Bog‘liq qadam** · [Cut paddonini yaratish, ko‘rish va o‘chirish](../operations/12-paddon.md#pallet)

**Obyektlar** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-UNSEAL-001](../operations/12-paddon.md#cr-unseal-001) | A1 → A1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-UNSEAL-002](../operations/12-paddon.md#cr-unseal-002) | A1 → A2 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-UNSEAL-003](../operations/12-paddon.md#cr-unseal-003) | A1 → D1 → A2 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-UNSEAL-004](../operations/12-paddon.md#cr-unseal-004) | A1 → D1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-UNSEAL-005](../operations/12-paddon.md#cr-unseal-005) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNSEAL-006](../operations/12-paddon.md#cr-unseal-006) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNSEAL-007](../operations/12-paddon.md#cr-unseal-007) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNSEAL-008](../operations/12-paddon.md#cr-unseal-008) | R1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNSEAL-009](../operations/12-paddon.md#cr-unseal-009) | R1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNSEAL-010](../operations/12-paddon.md#cr-unseal-010) | R1 → R1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNSEAL-011](../operations/12-paddon.md#cr-unseal-011) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNSEAL-012](../operations/12-paddon.md#cr-unseal-012) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNSEAL-013](../operations/12-paddon.md#cr-unseal-013) | W1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNSEAL-014](../operations/12-paddon.md#cr-unseal-014) | W1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNSEAL-015](../operations/12-paddon.md#cr-unseal-015) | W1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNSEAL-016](../operations/12-paddon.md#cr-unseal-016) | W1 → G1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNSEAL-017](../operations/12-paddon.md#cr-unseal-017) | A1 → W1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNSEAL-018](../operations/12-paddon.md#cr-unseal-018) | R1 → W1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-UNSEAL-001

**aparatchi#1 → aparatchi#1** · P0 · COVERED

**Given** aparatchi#1 paddonni muhrlagan. Sharing yoqilgan, erkin harakat o‘chiq.

**When** aparatchi#1 muhrni yechadi.

**Then** Lock egasi ochadi. can_manage_items=true. Lock va tegishli successor aloqasi tozalanadi. WIP, jami vazn, asl operator o‘zgarmaydi. Tarkibni qayta o‘qish, muhrlash va omborga topshirish mumkin.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/unlock` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#unseal).

Aniq dalil — [`paddon_unlock_permissions_follow_lock_owner_and_the_admin_setting` · paddon_unlock.rs:116](../../../src/http/admin_route_tests/paddon_unlock.rs#L116). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-UNSEAL-002

**aparatchi#1 → aparatchi#2** · P0 · COVERED

**Given** aparatchi#1 paddonni muhrlagan. Bir Cut va sharing. Boshqa locker, free_movement yo‘q.

**When** aparatchi#2 muhrni yechadi.

**Then** 403 paddon_unlock_forbidden. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/unlock` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#unseal).

Aniq dalil — [`paddon_unlock_permissions_follow_lock_owner_and_the_admin_setting` · paddon_unlock.rs:75](../../../src/http/admin_route_tests/paddon_unlock.rs#L75). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-UNSEAL-003

**aparatchi#1 → admin#1 → aparatchi#2** · P0 · COVERED

**Given** aparatchi#1 paddonni muhrlagan. Sharing bor, D1 erkin ko‘chirishni yoqdi.

**When** aparatchi#2 muhrni yechadi.

**Then** A2 can_unlock ko‘radi va ochadi. Lock va tegishli successor aloqasi tozalanadi. WIP, jami vazn, asl operator o‘zgarmaydi. Tarkibni qayta o‘qish, muhrlash va omborga topshirish mumkin.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal A2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/unlock` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#unseal).

Aniq dalil — [`paddon_unlock_permissions_follow_lock_owner_and_the_admin_setting` · paddon_unlock.rs:136](../../../src/http/admin_route_tests/paddon_unlock.rs#L136). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-UNSEAL-004

**aparatchi#1 → admin#1** · P0 · COVERED

**Given** aparatchi#1 paddonni muhrlagan. Qabul yo‘q.

**When** admin#1 can_unlock ni o‘qiydi.

**Then** GET detail da admin uchun can_unlock=true. Flag o‘qildi, lock o‘z joyida. POST alohida sinov. Tarkibni qayta o‘qish, muhrlash va omborga topshirish mumkin.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal D1.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#unseal).

Aniq dalil — [`paddon_unlock_permissions_follow_lock_owner_and_the_admin_setting` · paddon_unlock.rs:54](../../../src/http/admin_route_tests/paddon_unlock.rs#L54). [Bajarildi · E10](../test-coverage/runs.md).

#### CR-UNSEAL-005

**aparatchi#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 paddonni muhrlagan. Ruxsatli va qabul qilinmagan.

**When** admin#1 muhrni yechadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R uchun tegishli Cut. D/G/R uchun locker ref tengligi shart emas. Lock va tegishli successor aloqasi tozalanadi. WIP, jami vazn, asl operator o‘zgarmaydi. Tarkibni qayta o‘qish, muhrlash va omborga topshirish mumkin.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/unlock` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unseal).

Yaqin test — [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` · paddon_unlock.rs:5](../../../src/db/tests/paddon_unlock.rs#L5).

#### CR-UNSEAL-006

**aparatchi#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 paddonni muhrlagan. Ruxsatli va qabul qilinmagan.

**When** brigader#1 muhrni yechadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R uchun tegishli Cut. D/G/R uchun locker ref tengligi shart emas. Lock va tegishli successor aloqasi tozalanadi. WIP, jami vazn, asl operator o‘zgarmaydi. Tarkibni qayta o‘qish, muhrlash va omborga topshirish mumkin.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/unlock` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unseal).

Yaqin test — [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` · paddon_unlock.rs:5](../../../src/db/tests/paddon_unlock.rs#L5).

#### CR-UNSEAL-007

**aparatchi#1 → rezka_master#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 paddonni muhrlagan. Ruxsatli va qabul qilinmagan.

**When** rezka_master#1 muhrni yechadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R uchun tegishli Cut. D/G/R uchun locker ref tengligi shart emas. Lock va tegishli successor aloqasi tozalanadi. WIP, jami vazn, asl operator o‘zgarmaydi. Tarkibni qayta o‘qish, muhrlash va omborga topshirish mumkin.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/unlock` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unseal).

Yaqin test — [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` · paddon_unlock.rs:5](../../../src/db/tests/paddon_unlock.rs#L5).

#### CR-UNSEAL-008

**rezka_master#1 → admin#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 paddonni muhrlagan. Ruxsatli va qabul qilinmagan.

**When** admin#1 muhrni yechadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R uchun tegishli Cut. D/G/R uchun locker ref tengligi shart emas. Lock va tegishli successor aloqasi tozalanadi. WIP, jami vazn, asl operator o‘zgarmaydi. Tarkibni qayta o‘qish, muhrlash va omborga topshirish mumkin.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal D1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/unlock` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unseal).

Yaqin test — [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` · paddon_unlock.rs:5](../../../src/db/tests/paddon_unlock.rs#L5).

#### CR-UNSEAL-009

**rezka_master#1 → brigader#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 paddonni muhrlagan. Ruxsatli va qabul qilinmagan.

**When** brigader#1 muhrni yechadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R uchun tegishli Cut. D/G/R uchun locker ref tengligi shart emas. Lock va tegishli successor aloqasi tozalanadi. WIP, jami vazn, asl operator o‘zgarmaydi. Tarkibni qayta o‘qish, muhrlash va omborga topshirish mumkin.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal G1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/unlock` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unseal).

Yaqin test — [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` · paddon_unlock.rs:5](../../../src/db/tests/paddon_unlock.rs#L5).

#### CR-UNSEAL-010

**rezka_master#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 paddonni muhrlagan. Ruxsatli va qabul qilinmagan.

**When** rezka_master#1 muhrni yechadi.

**Then** R uchun tegishli Cut. D/G/R uchun locker ref tengligi shart emas. Lock va tegishli successor aloqasi tozalanadi. WIP, jami vazn, asl operator o‘zgarmaydi. Tarkibni qayta o‘qish, muhrlash va omborga topshirish mumkin.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/unlock` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#unseal).

Yaqin test — [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` · paddon_unlock.rs:5](../../../src/db/tests/paddon_unlock.rs#L5).

#### CR-UNSEAL-011

**rezka_master#1 → rezka_master#2** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 paddonni muhrlagan. Ruxsatli va qabul qilinmagan.

**When** rezka_master#2 muhrni yechadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — R uchun tegishli Cut. D/G/R uchun locker ref tengligi shart emas. Lock va tegishli successor aloqasi tozalanadi. WIP, jami vazn, asl operator o‘zgarmaydi. Tarkibni qayta o‘qish, muhrlash va omborga topshirish mumkin.

**Amal ijrochisi** R2 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal R2.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/unlock` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unseal).

Yaqin test — [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` · paddon_unlock.rs:5](../../../src/db/tests/paddon_unlock.rs#L5).

#### CR-UNSEAL-012

**rezka_master#1 → aparatchi#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 paddonni muhrlagan. R muhrlagan. Sharing va erkin ko‘chirish, yoki ref teng.

**When** aparatchi#1 muhrni yechadi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Taqqoslash locked_by_ref bilan. Role bir xilligi tekshirilmaydi. Lock va tegishli successor aloqasi tozalanadi. WIP, jami vazn, asl operator o‘zgarmaydi. Tarkibni qayta o‘qish, muhrlash va omborga topshirish mumkin.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal A1.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/unlock` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unseal).

Yaqin test — [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` · paddon_unlock.rs:5](../../../src/db/tests/paddon_unlock.rs#L5).

#### CR-UNSEAL-013

**werka#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** werka#1 paddonni muhrlagan. W1 kirimni saqladi.

**When** aparatchi#1 muhrni yechadi.

**Then** Qabuldan so‘ng hech qanday free movement yordam bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt W1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/unlock` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unseal).

Yaqin test — [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` · paddon_unlock.rs:252](../../../src/db/tests/paddon_unlock.rs#L252).

#### CR-UNSEAL-014

**werka#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** werka#1 paddonni muhrlagan. W1 kirimni saqladi.

**When** rezka_master#1 muhrni yechadi.

**Then** Qabuldan so‘ng hech qanday free movement yordam bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt W1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/unlock` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unseal).

Yaqin test — [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` · paddon_unlock.rs:252](../../../src/db/tests/paddon_unlock.rs#L252).

#### CR-UNSEAL-015

**werka#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** werka#1 paddonni muhrlagan. W1 kirimni saqladi.

**When** admin#1 muhrni yechadi.

**Then** Qabuldan so‘ng hech qanday free movement yordam bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt W1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/unlock` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unseal).

Yaqin test — [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` · paddon_unlock.rs:252](../../../src/db/tests/paddon_unlock.rs#L252).

#### CR-UNSEAL-016

**werka#1 → brigader#1** · P0 · PARTIALLY_COVERED

**Given** werka#1 paddonni muhrlagan. W1 kirimni saqladi.

**When** brigader#1 muhrni yechadi.

**Then** Qabuldan so‘ng hech qanday free movement yordam bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** G1 · **Avval** oldingi yozuv yoki obyekt W1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/unlock` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unseal).

Yaqin test — [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` · paddon_unlock.rs:252](../../../src/db/tests/paddon_unlock.rs#L252).

#### CR-UNSEAL-017

**aparatchi#1 → werka#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 paddonni muhrlagan. W1 kirimni saqladi.

**When** aparatchi#1 muhrni yechadi.

**Then** Qabuldan so‘ng hech qanday free movement yordam bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/unlock` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unseal).

Yaqin test — [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` · paddon_unlock.rs:252](../../../src/db/tests/paddon_unlock.rs#L252).

#### CR-UNSEAL-018

**rezka_master#1 → werka#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 paddonni muhrlagan. W1 kirimni saqladi.

**When** rezka_master#1 muhrni yechadi.

**Then** Qabuldan so‘ng hech qanday free movement yordam bermaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/admin/production-maps/paddons/unlock` · `GET /v1/mobile/admin/production-maps/paddons/detail`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unseal).

Yaqin test — [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` · paddon_unlock.rs:252](../../../src/db/tests/paddon_unlock.rs#L252).


## PALKG

### Paddon brutto, netto, bobina va tuzatish

**Flutter va state** · [`_buildBody` · paddon_detail_view.dart:285](../../../../accord_mobile_v2/lib/src/features/paddons/presentation/detail/paddon_detail_view.dart#L285) · [`_sharedSnapshot` · werka_paddon_receive_screen.dart:159](../../../../accord_mobile_v2/lib/src/features/werka/presentation/werka_paddon_receive_screen.dart#L159) · [`adminPaddonDetail` · mobile_api_paddons.dart:371](../../../../accord_mobile_v2/lib/src/core/api/admin/mobile_api_paddons.dart#L371) · [`werkaPaddonPreview` · mobile_api_werka_paddons.dart:44](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_paddons.dart#L44) · [`werkaPaddonPreview` · mobile_api_werka_paddons.dart:46](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_paddons.dart#L46)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/admin/production-maps/paddons/detail` · `GET /v1/mobile/admin/production-maps/paddons/qr/report` · `GET /v1/mobile/werka/paddons/preview`

**Router** · [`production_routes` · production.rs:246](../../../src/http/router/mobile/admin_route_parts/production.rs#L246) · [`production_routes` · production.rs:250](../../../src/http/router/mobile/admin_route_parts/production.rs#L250) · [`routes` · core.rs:40](../../../src/http/router/mobile/core.rs#L40)

**Ruxsat** · Paddon detail vakolati yoki W preview. Xuddi shu batch_id takrorlansa bir marta olinadi.

**ERP, domen va saqlash** · [`ensure_paddon_access` · paddons.rs:365](../../../src/http/handlers/admin/production_maps/paddons.rs#L365) · [`ensure_paddon_visible` · service.rs:104](../../../src/core/production_map/paddon/service.rs#L104) · [`allows` · rezka_master.rs:103](../../../src/http/router/mobile/rezka_master.rs#L103) · [`kg_from_values` · weights.rs:35](../../../src/core/production_map/paddon/weights.rs#L35) · [`product_weights` · weights.rs:40](../../../src/core/production_map/paddon/weights.rs#L40) · [`set_totals` · weights.rs:70](../../../src/core/production_map/paddon/weights.rs#L70) · [`weights` · weights.rs:1](../../../src/db/postgres_production_map/paddon/weights.rs#L1)

**Yaqin testlar** · [`postgres_paddon_product_totals_membership_corrections_and_frozen_receipts` · paddon_weights.rs:6](../../../src/db/tests/paddon_weights.rs#L6) · [`missing_gross_or_core_is_unknown_independently` · weights.rs:157](../../../src/core/production_map/paddon/weights.rs#L157) · [`sold_bobina_counts_in_net_even_when_its_weight_is_unknown` · weights.rs:167](../../../src/core/production_map/paddon/weights.rs#L167) · [`empty_is_zero_and_duplicate_members_are_counted_once` · weights.rs:180](../../../src/core/production_map/paddon/weights.rs#L180) · [`partial_pallet_does_not_report_a_partial_sum_as_total` · weights.rs:189](../../../src/core/production_map/paddon/weights.rs#L189) · [`overflowing_sums_are_unknown` · weights.rs:286](../../../src/core/production_map/paddon/weights.rs#L286) · [`test · unknown differs from zero` · paddon_weight_totals_test.dart:92](../../../../accord_mobile_v2/test/paddon_weight_totals_test.dart#L92)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-PALKG-001](../operations/12-paddon.md#cr-palkg-001) | A1 → A1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALKG-002](../operations/12-paddon.md#cr-palkg-002) | A1 → A2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALKG-003](../operations/12-paddon.md#cr-palkg-003) | A1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALKG-004](../operations/12-paddon.md#cr-palkg-004) | R1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALKG-005](../operations/12-paddon.md#cr-palkg-005) | R1 → R1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALKG-006](../operations/12-paddon.md#cr-palkg-006) | R1 → R2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALKG-007](../operations/12-paddon.md#cr-palkg-007) | A1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALKG-008](../operations/12-paddon.md#cr-palkg-008) | A1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALKG-009](../operations/12-paddon.md#cr-palkg-009) | R1 → D1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALKG-010](../operations/12-paddon.md#cr-palkg-010) | R1 → G1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALKG-011](../operations/12-paddon.md#cr-palkg-011) | A1 → W1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALKG-012](../operations/12-paddon.md#cr-palkg-012) | R1 → W1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALKG-013](../operations/12-paddon.md#cr-palkg-013) | A1 → A2 → W1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALKG-014](../operations/12-paddon.md#cr-palkg-014) | R1 → R2 → W1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALKG-015](../operations/12-paddon.md#cr-palkg-015) | A1 → R1 → W1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALKG-016](../operations/12-paddon.md#cr-palkg-016) | R1 → A1 → W1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALKG-017](../operations/12-paddon.md#cr-palkg-017) | A1 → W1 → A1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALKG-018](../operations/12-paddon.md#cr-palkg-018) | R1 → W1 → R1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |

#### CR-PALKG-001

**aparatchi#1 → aparatchi#1** · P1 · PARTIALLY_COVERED

**Given** aparatchi#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** aparatchi#1 jami vaznni o‘qiydi.

**Then** Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail` · `GET /v1/mobile/admin/production-maps/paddons/qr/report` · `GET /v1/mobile/werka/paddons/preview`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#palkg).

Yaqin test — [`missing_gross_or_core_is_unknown_independently` · weights.rs:157](../../../src/core/production_map/paddon/weights.rs#L157) · [`sold_bobina_counts_in_net_even_when_its_weight_is_unknown` · weights.rs:167](../../../src/core/production_map/paddon/weights.rs#L167).

#### CR-PALKG-002

**aparatchi#1 → aparatchi#2** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** aparatchi#2 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** A2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail` · `GET /v1/mobile/admin/production-maps/paddons/qr/report` · `GET /v1/mobile/werka/paddons/preview`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palkg).

Yaqin test — [`missing_gross_or_core_is_unknown_independently` · weights.rs:157](../../../src/core/production_map/paddon/weights.rs#L157) · [`sold_bobina_counts_in_net_even_when_its_weight_is_unknown` · weights.rs:167](../../../src/core/production_map/paddon/weights.rs#L167).

#### CR-PALKG-003

**aparatchi#1 → rezka_master#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** rezka_master#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail` · `GET /v1/mobile/admin/production-maps/paddons/qr/report` · `GET /v1/mobile/werka/paddons/preview`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palkg).

Yaqin test — [`missing_gross_or_core_is_unknown_independently` · weights.rs:157](../../../src/core/production_map/paddon/weights.rs#L157) · [`sold_bobina_counts_in_net_even_when_its_weight_is_unknown` · weights.rs:167](../../../src/core/production_map/paddon/weights.rs#L167).

#### CR-PALKG-004

**rezka_master#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** aparatchi#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail` · `GET /v1/mobile/admin/production-maps/paddons/qr/report` · `GET /v1/mobile/werka/paddons/preview`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palkg).

Yaqin test — [`missing_gross_or_core_is_unknown_independently` · weights.rs:157](../../../src/core/production_map/paddon/weights.rs#L157) · [`sold_bobina_counts_in_net_even_when_its_weight_is_unknown` · weights.rs:167](../../../src/core/production_map/paddon/weights.rs#L167).

#### CR-PALKG-005

**rezka_master#1 → rezka_master#1** · P1 · PARTIALLY_COVERED

**Given** rezka_master#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** rezka_master#1 jami vaznni o‘qiydi.

**Then** Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail` · `GET /v1/mobile/admin/production-maps/paddons/qr/report` · `GET /v1/mobile/werka/paddons/preview`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#palkg).

Yaqin test — [`missing_gross_or_core_is_unknown_independently` · weights.rs:157](../../../src/core/production_map/paddon/weights.rs#L157) · [`sold_bobina_counts_in_net_even_when_its_weight_is_unknown` · weights.rs:167](../../../src/core/production_map/paddon/weights.rs#L167).

#### CR-PALKG-006

**rezka_master#1 → rezka_master#2** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** rezka_master#2 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** R2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail` · `GET /v1/mobile/admin/production-maps/paddons/qr/report` · `GET /v1/mobile/werka/paddons/preview`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palkg).

Yaqin test — [`missing_gross_or_core_is_unknown_independently` · weights.rs:157](../../../src/core/production_map/paddon/weights.rs#L157) · [`sold_bobina_counts_in_net_even_when_its_weight_is_unknown` · weights.rs:167](../../../src/core/production_map/paddon/weights.rs#L167).

#### CR-PALKG-007

**aparatchi#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** admin#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail` · `GET /v1/mobile/admin/production-maps/paddons/qr/report` · `GET /v1/mobile/werka/paddons/preview`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palkg).

Yaqin test — [`missing_gross_or_core_is_unknown_independently` · weights.rs:157](../../../src/core/production_map/paddon/weights.rs#L157) · [`sold_bobina_counts_in_net_even_when_its_weight_is_unknown` · weights.rs:167](../../../src/core/production_map/paddon/weights.rs#L167).

#### CR-PALKG-008

**aparatchi#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** brigader#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail` · `GET /v1/mobile/admin/production-maps/paddons/qr/report` · `GET /v1/mobile/werka/paddons/preview`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palkg).

Yaqin test — [`missing_gross_or_core_is_unknown_independently` · weights.rs:157](../../../src/core/production_map/paddon/weights.rs#L157) · [`sold_bobina_counts_in_net_even_when_its_weight_is_unknown` · weights.rs:167](../../../src/core/production_map/paddon/weights.rs#L167).

#### CR-PALKG-009

**rezka_master#1 → admin#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** admin#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail` · `GET /v1/mobile/admin/production-maps/paddons/qr/report` · `GET /v1/mobile/werka/paddons/preview`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palkg).

Yaqin test — [`missing_gross_or_core_is_unknown_independently` · weights.rs:157](../../../src/core/production_map/paddon/weights.rs#L157) · [`sold_bobina_counts_in_net_even_when_its_weight_is_unknown` · weights.rs:167](../../../src/core/production_map/paddon/weights.rs#L167).

#### CR-PALKG-010

**rezka_master#1 → brigader#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** brigader#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** G1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail` · `GET /v1/mobile/admin/production-maps/paddons/qr/report` · `GET /v1/mobile/werka/paddons/preview`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palkg).

Yaqin test — [`missing_gross_or_core_is_unknown_independently` · weights.rs:157](../../../src/core/production_map/paddon/weights.rs#L157) · [`sold_bobina_counts_in_net_even_when_its_weight_is_unknown` · weights.rs:167](../../../src/core/production_map/paddon/weights.rs#L167).

#### CR-PALKG-011

**aparatchi#1 → werka#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** werka#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail` · `GET /v1/mobile/admin/production-maps/paddons/qr/report` · `GET /v1/mobile/werka/paddons/preview`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palkg).

Yaqin test — [`missing_gross_or_core_is_unknown_independently` · weights.rs:157](../../../src/core/production_map/paddon/weights.rs#L157) · [`sold_bobina_counts_in_net_even_when_its_weight_is_unknown` · weights.rs:167](../../../src/core/production_map/paddon/weights.rs#L167).

#### CR-PALKG-012

**rezka_master#1 → werka#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ning o‘lchovli mahsuloti paddonda. Ruxsatli ko‘rinish va bir necha batch.

**When** werka#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Tara yo‘q yoki net manfiy bo‘lsa net noma’lum. Missing qiymat 0 qilinmaydi. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail` · `GET /v1/mobile/admin/production-maps/paddons/qr/report` · `GET /v1/mobile/werka/paddons/preview`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palkg).

Yaqin test — [`missing_gross_or_core_is_unknown_independently` · weights.rs:157](../../../src/core/production_map/paddon/weights.rs#L157) · [`sold_bobina_counts_in_net_even_when_its_weight_is_unknown` · weights.rs:167](../../../src/core/production_map/paddon/weights.rs#L167).

#### CR-PALKG-013

**aparatchi#1 → aparatchi#2 → werka#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ning o‘lchovli mahsuloti paddonda. Ikkinchi profil ruxsatli kg correction qildi.

**When** werka#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Faqat meter yoki izoh o‘zgargan bo‘lsa explicit gross yo‘qolmasin. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail` · `GET /v1/mobile/admin/production-maps/paddons/qr/report` · `GET /v1/mobile/werka/paddons/preview`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palkg).

Yaqin test — [`postgres_paddon_product_totals_membership_corrections_and_frozen_receipts` · paddon_weights.rs:6](../../../src/db/tests/paddon_weights.rs#L6).

#### CR-PALKG-014

**rezka_master#1 → rezka_master#2 → werka#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ning o‘lchovli mahsuloti paddonda. Ikkinchi profil ruxsatli kg correction qildi.

**When** werka#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Faqat meter yoki izoh o‘zgargan bo‘lsa explicit gross yo‘qolmasin. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail` · `GET /v1/mobile/admin/production-maps/paddons/qr/report` · `GET /v1/mobile/werka/paddons/preview`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palkg).

Yaqin test — [`postgres_paddon_product_totals_membership_corrections_and_frozen_receipts` · paddon_weights.rs:6](../../../src/db/tests/paddon_weights.rs#L6).

#### CR-PALKG-015

**aparatchi#1 → rezka_master#1 → werka#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ning o‘lchovli mahsuloti paddonda. Ikkinchi profil ruxsatli kg correction qildi.

**When** werka#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Faqat meter yoki izoh o‘zgargan bo‘lsa explicit gross yo‘qolmasin. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail` · `GET /v1/mobile/admin/production-maps/paddons/qr/report` · `GET /v1/mobile/werka/paddons/preview`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palkg).

Yaqin test — [`postgres_paddon_product_totals_membership_corrections_and_frozen_receipts` · paddon_weights.rs:6](../../../src/db/tests/paddon_weights.rs#L6).

#### CR-PALKG-016

**rezka_master#1 → aparatchi#1 → werka#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ning o‘lchovli mahsuloti paddonda. Ikkinchi profil ruxsatli kg correction qildi.

**When** werka#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Faqat meter yoki izoh o‘zgargan bo‘lsa explicit gross yo‘qolmasin. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** W1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail` · `GET /v1/mobile/admin/production-maps/paddons/qr/report` · `GET /v1/mobile/werka/paddons/preview`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palkg).

Yaqin test — [`postgres_paddon_product_totals_membership_corrections_and_frozen_receipts` · paddon_weights.rs:6](../../../src/db/tests/paddon_weights.rs#L6).

#### CR-PALKG-017

**aparatchi#1 → werka#1 → aparatchi#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 ning o‘lchovli mahsuloti paddonda. W qabul qilib bo‘ldi.

**When** aparatchi#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Qabuldagi vazn keyingi hisoblash tarixidan mustaqil saqlanishi kerak. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail` · `GET /v1/mobile/admin/production-maps/paddons/qr/report` · `GET /v1/mobile/werka/paddons/preview`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palkg).

Yaqin test — [`postgres_paddon_product_totals_membership_corrections_and_frozen_receipts` · paddon_weights.rs:6](../../../src/db/tests/paddon_weights.rs#L6).

#### CR-PALKG-018

**rezka_master#1 → werka#1 → rezka_master#1** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 ning o‘lchovli mahsuloti paddonda. W qabul qilib bo‘ldi.

**When** rezka_master#1 jami vaznni o‘qiydi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Qabuldagi vazn keyingi hisoblash tarixidan mustaqil saqlanishi kerak. O‘lchov tuzatilgan bo‘lsa corrected gross, aks holda explicit gross yoki finished_goods_kg. include_bobina_in_net bo‘lsa netto brutto bilan bir xil, aks holda bobina ayriladi. Detail, QR va W preview bir xil natija berishi kerak. Qabul snapshoti va jonli qiymatni farqlash.

**Amal ijrochisi** R1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/admin/production-maps/paddons/detail` · `GET /v1/mobile/admin/production-maps/paddons/qr/report` · `GET /v1/mobile/werka/paddons/preview`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palkg).

Yaqin test — [`postgres_paddon_product_totals_membership_corrections_and_frozen_receipts` · paddon_weights.rs:6](../../../src/db/tests/paddon_weights.rs#L6).


## PALIN

### Yakuniy mahsulotni paddon bilan omborga topshirish

**Flutter va state** · [`_accept` · werka_paddon_receive_screen.dart:223](../../../../accord_mobile_v2/lib/src/features/werka/presentation/werka_paddon_receive_screen.dart#L223) · [`werkaReceivePaddon` · mobile_api_werka_paddons.dart:57](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_paddons.dart#L57) · [`werkaPaddonPreview` · mobile_api_werka_paddons.dart:46](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_paddons.dart#L46) · [`werkaQrPreview` · mobile_api_werka_paddons.dart:148](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_paddons.dart#L148) · [`werkaReceivePaddon` · mobile_api_werka_paddons.dart:60](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_paddons.dart#L60)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Router** · [`routes` · core.rs:40](../../../src/http/router/mobile/core.rs#L40) · [`routes` · core.rs:38](../../../src/http/router/mobile/core.rs#L38) · [`routes` · core.rs:41](../../../src/http/router/mobile/core.rs#L41)

**Ruxsat** · W aynan werka, werka.access va tayinlangan ombor. Service dagi omborchi satri yangi login roli emas. Har bir batch final, finished goods, Waiting va mahsulot kodi bilan.

**ERP, domen va saqlash** · [`assigned_finished_goods_warehouse` · wip.rs:395](../../../src/http/handlers/admin/production_maps/wip.rs#L395) · [`validate_paddon_receiving_items` · receive.rs:25](../../../src/core/production_map/paddon/receive.rs#L25) · [`commit` · receipts.rs:89](../../../src/db/postgres_production_map/paddon/receipts.rs#L89) · [`werka_paddon_preview` · wip.rs:249](../../../src/http/handlers/admin/production_maps/wip.rs#L249) · [`werka_paddon_receive` · wip.rs:329](../../../src/http/handlers/admin/production_maps/wip.rs#L329) · [`receive_paddon` · receive.rs:50](../../../src/core/production_map/paddon/receive.rs#L50) · [`validate_receipt_retry` · receive.rs:163](../../../src/core/production_map/paddon/receive.rs#L163) · [`commit` · receipts.rs:49](../../../src/db/postgres_production_map/paddon/receipts.rs#L49) · [`insert_paddon_receipt_lines` · receipts.rs:215](../../../src/db/postgres_production_map/paddon/receipts.rs#L215) · [`receive_finished_goods_batches_tx` · put_order_progress_batch_tx.rs:431](../../../src/db/postgres_production_map/progress/helpers_parts/put_order_progress_batch_tx.rs#L431)

**Yaqin testlar** · [`werka_paddon_receipt_requires_auth_and_exact_role` · werka_paddon_receipt.rs:8](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L8) · [`werka_paddon_receipt_rejects_unassigned_warehouse_before_lookup` · werka_paddon_receipt.rs:33](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L33) · [`postgres_werka_paddon_receipt_atomic_retry_and_locks` · paddon_receipt.rs:7](../../../src/db/tests/paddon_receipt.rs#L7) · [`paddon_cross_apparatus_receipt_preserves_each_rolls_producer_and_stock_identity` · paddon_cross_apparatus.rs:184](../../../src/db/tests/paddon_cross_apparatus.rs#L184) · [`test · preview shows all rolls; confirm receives whole pallet once` · werka_paddon_receive_test.dart:379](../../../../accord_mobile_v2/test/werka_paddon_receive_test.dart#L379) · [`test · uncertain write forces reload and does not repeat receipt` · werka_paddon_receive_test.dart:445](../../../../accord_mobile_v2/test/werka_paddon_receive_test.dart#L445)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-PALIN-001](../operations/12-paddon.md#cr-palin-001) | A1 → W1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-PALIN-002](../operations/12-paddon.md#cr-palin-002) | R1 → W1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALIN-003](../operations/12-paddon.md#cr-palin-003) | A1 → R1 → W1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALIN-004](../operations/12-paddon.md#cr-palin-004) | R1 → A1 → W1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALIN-005](../operations/12-paddon.md#cr-palin-005) | A1 → W1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALIN-006](../operations/12-paddon.md#cr-palin-006) | A1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALIN-007](../operations/12-paddon.md#cr-palin-007) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALIN-008](../operations/12-paddon.md#cr-palin-008) | A1 → W1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALIN-009](../operations/12-paddon.md#cr-palin-009) | R1 → W1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALIN-010](../operations/12-paddon.md#cr-palin-010) | A1 → R1 → W1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALIN-011](../operations/12-paddon.md#cr-palin-011) | W1 → W1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALIN-012](../operations/12-paddon.md#cr-palin-012) | W1 → W2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALIN-013](../operations/12-paddon.md#cr-palin-013) | A1 → W1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALIN-014](../operations/12-paddon.md#cr-palin-014) | R1 → W1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALIN-015](../operations/12-paddon.md#cr-palin-015) | R1 → W1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PALIN-016](../operations/12-paddon.md#cr-palin-016) | A1 → A2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALIN-017](../operations/12-paddon.md#cr-palin-017) | W1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALIN-018](../operations/12-paddon.md#cr-palin-018) | R1 → D1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALIN-019](../operations/12-paddon.md#cr-palin-019) | R1 → R1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PALIN-020](../operations/12-paddon.md#cr-palin-020) | R1 → R2 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-PALIN-001

**aparatchi#1 → werka#1** · P0 · COVERED

**Given** aparatchi#1 tayyorlagan paddon uchun preview olindi. Bir nechta Cut ning ruxsatli batchlari bir paddonda.

**When** werka#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Ikkita stockda asl QR, order va warehouse saqlanadi. Orderlar, apparatlar va paddon qulflanadi. Barcha batch, stock, receipt lines va qabulchi bitta tranzaksiyada. Asl batch QR va worker saqlanadi. W kirimini ko‘radi. A/R bu tarkibga endi boshqa rulon qo‘sha olmaydi.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal W1.

**So‘rov** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#palin).

Aniq dalil — [`paddon_cross_apparatus_receipt_preserves_each_rolls_producer_and_stock_identity` · paddon_cross_apparatus.rs:184](../../../src/db/tests/paddon_cross_apparatus.rs#L184).

#### CR-PALIN-002

**rezka_master#1 → werka#1** · P0 · NOT_COVERED · [Q29](../open-questions/README.md#q29)

**Given** rezka_master#1 tayyorlagan paddon uchun preview olindi. Hali muhrlanmagan paddonda hamma partiyalar final va eligible, tarkib tekshiriladi.

**When** werka#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Biznes qarori ochiq (Q29). Tekshiriladigan kod natijasi — Muhrni tasdiqlash va ombor kirimi alohida. receive tekshiruvida locked_at majburiy shart sifatida topilmadi. Orderlar, apparatlar va paddon qulflanadi. Barcha batch, stock, receipt lines va qabulchi bitta tranzaksiyada. Asl batch QR va worker saqlanadi. W kirimini ko‘radi. A/R bu tarkibga endi boshqa rulon qo‘sha olmaydi.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal W1.

**So‘rov** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Talab asosi** · Ochiq qaror Q29. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palin).

Yaqin test — [`postgres_werka_paddon_receipt_atomic_retry_and_locks` · paddon_receipt.rs:7](../../../src/db/tests/paddon_receipt.rs#L7). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALIN-003

**aparatchi#1 → rezka_master#1 → werka#1** · P0 · NOT_COVERED · [Q29](../open-questions/README.md#q29)

**Given** aparatchi#1 tayyorlagan paddon uchun preview olindi. Hali muhrlanmagan paddonda hamma partiyalar final va eligible, tarkib tekshiriladi.

**When** werka#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Biznes qarori ochiq (Q29). Tekshiriladigan kod natijasi — Muhrni tasdiqlash va ombor kirimi alohida. receive tekshiruvida locked_at majburiy shart sifatida topilmadi. Orderlar, apparatlar va paddon qulflanadi. Barcha batch, stock, receipt lines va qabulchi bitta tranzaksiyada. Asl batch QR va worker saqlanadi. W kirimini ko‘radi. A/R bu tarkibga endi boshqa rulon qo‘sha olmaydi.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal W1.

**So‘rov** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Talab asosi** · Ochiq qaror Q29. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palin).

Yaqin test — [`postgres_werka_paddon_receipt_atomic_retry_and_locks` · paddon_receipt.rs:7](../../../src/db/tests/paddon_receipt.rs#L7). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALIN-004

**rezka_master#1 → aparatchi#1 → werka#1** · P0 · NOT_COVERED · [Q29](../open-questions/README.md#q29)

**Given** rezka_master#1 tayyorlagan paddon uchun preview olindi. Hali muhrlanmagan paddonda hamma partiyalar final va eligible, tarkib tekshiriladi.

**When** werka#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Biznes qarori ochiq (Q29). Tekshiriladigan kod natijasi — Muhrni tasdiqlash va ombor kirimi alohida. receive tekshiruvida locked_at majburiy shart sifatida topilmadi. Orderlar, apparatlar va paddon qulflanadi. Barcha batch, stock, receipt lines va qabulchi bitta tranzaksiyada. Asl batch QR va worker saqlanadi. W kirimini ko‘radi. A/R bu tarkibga endi boshqa rulon qo‘sha olmaydi.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal W1.

**So‘rov** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Talab asosi** · Ochiq qaror Q29. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palin).

Yaqin test — [`postgres_werka_paddon_receipt_atomic_retry_and_locks` · paddon_receipt.rs:7](../../../src/db/tests/paddon_receipt.rs#L7). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALIN-005

**aparatchi#1 → werka#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 tayyorlagan paddon uchun preview olindi. W ga ombor biriktirilmagan yoki boshqa warehouse.

**When** werka#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Lookup dan oldin 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palin).

Yaqin test — [`werka_paddon_receipt_rejects_unassigned_warehouse_before_lookup` · werka_paddon_receipt.rs:33](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L33).

#### CR-PALIN-006

**aparatchi#1 → admin#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 tayyorlagan paddon uchun preview olindi. W endpointini ishlab chiqaruvchi yoki admin chaqiradi.

**When** admin#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Rol to‘g‘ri bo‘lishi shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palin).

Yaqin test — [`werka_paddon_receipt_requires_auth_and_exact_role` · werka_paddon_receipt.rs:8](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L8).

#### CR-PALIN-007

**aparatchi#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 tayyorlagan paddon uchun preview olindi. W endpointini ishlab chiqaruvchi yoki admin chaqiradi.

**When** aparatchi#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Rol to‘g‘ri bo‘lishi shart. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palin).

Yaqin test — [`werka_paddon_receipt_requires_auth_and_exact_role` · werka_paddon_receipt.rs:8](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L8).

#### CR-PALIN-008

**aparatchi#1 → werka#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 tayyorlagan paddon uchun preview olindi. Snapshot eskirdi, bir batch o‘zgargan yoki yakuniy emas.

**When** werka#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Butun to‘plam rad, qisman kirim bo‘lmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palin).

Yaqin test — [`postgres_werka_paddon_receipt_atomic_retry_and_locks` · paddon_receipt.rs:63](../../../src/db/tests/paddon_receipt.rs#L63).

#### CR-PALIN-009

**rezka_master#1 → werka#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 tayyorlagan paddon uchun preview olindi. Snapshot eskirdi, bir batch o‘zgargan yoki yakuniy emas.

**When** werka#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Butun to‘plam rad, qisman kirim bo‘lmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palin).

Yaqin test — [`postgres_werka_paddon_receipt_atomic_retry_and_locks` · paddon_receipt.rs:63](../../../src/db/tests/paddon_receipt.rs#L63).

#### CR-PALIN-010

**aparatchi#1 → rezka_master#1 → werka#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 tayyorlagan paddon uchun preview olindi. Snapshot eskirdi, bir batch o‘zgargan yoki yakuniy emas.

**When** werka#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Butun to‘plam rad, qisman kirim bo‘lmasin. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palin).

Yaqin test — [`postgres_werka_paddon_receipt_atomic_retry_and_locks` · paddon_receipt.rs:63](../../../src/db/tests/paddon_receipt.rs#L63).

#### CR-PALIN-011

**werka#1 → werka#1** · P0 · PARTIALLY_COVERED

**Given** werka#1 tayyorlagan paddon uchun preview olindi. Oldin qabul qilingan.

**When** werka#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Ombor va batchlar ayni to‘plam bo‘lsa mavjud receipt, boshqa bo‘lsa AlreadyReceived. Qabulchi qayta yozilmaydi. Ikkinchi zaxira yaratmaydi. W kirimini ko‘radi. A/R bu tarkibga endi boshqa rulon qo‘sha olmaydi.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt W1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal W1.

**So‘rov** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#palin).

Yaqin test — [`postgres_werka_paddon_receipt_atomic_retry_and_locks` · paddon_receipt.rs:7](../../../src/db/tests/paddon_receipt.rs#L7).

#### CR-PALIN-012

**werka#1 → werka#2** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** werka#1 tayyorlagan paddon uchun preview olindi. Oldin qabul qilingan.

**When** werka#2 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Ombor va batchlar ayni to‘plam bo‘lsa mavjud receipt, boshqa bo‘lsa AlreadyReceived. Qabulchi qayta yozilmaydi. Ikkinchi zaxira yaratmaydi. W kirimini ko‘radi. A/R bu tarkibga endi boshqa rulon qo‘sha olmaydi.

**Amal ijrochisi** W2 · **Avval** oldingi yozuv yoki obyekt W1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal W2.

**So‘rov** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palin).

Yaqin test — [`postgres_werka_paddon_receipt_atomic_retry_and_locks` · paddon_receipt.rs:7](../../../src/db/tests/paddon_receipt.rs#L7).

#### CR-PALIN-013

**aparatchi#1 → werka#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 tayyorlagan paddon uchun preview olindi. O‘rtada qabul saqlandi.

**When** aparatchi#1 eskirgan detaildan muhrni ochadi.

**Then** A’zolik va muhr endi o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palin).

Yaqin test — [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` · paddon_unlock.rs:252](../../../src/db/tests/paddon_unlock.rs#L252).

#### CR-PALIN-014

**rezka_master#1 → werka#1 → rezka_master#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 tayyorlagan paddon uchun preview olindi. O‘rtada qabul saqlandi.

**When** rezka_master#1 eskirgan detaildan muhrni ochadi.

**Then** A’zolik va muhr endi o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palin).

Yaqin test — [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` · paddon_unlock.rs:252](../../../src/db/tests/paddon_unlock.rs#L252).

#### CR-PALIN-015

**rezka_master#1 → werka#1 → aparatchi#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 tayyorlagan paddon uchun preview olindi. O‘rtada qabul saqlandi.

**When** aparatchi#1 eskirgan detaildan muhrni ochadi.

**Then** A’zolik va muhr endi o‘zgarmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palin).

Yaqin test — [`paddon_unlock_checks_owner_setting_receipt_and_resets_print_successors` · paddon_unlock.rs:252](../../../src/db/tests/paddon_unlock.rs#L252).

#### CR-PALIN-016

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** aparatchi#1 tayyorlagan paddon uchun preview olindi. Ikkala A ham ishlab chiqaruvchi.

**When** aparatchi#2 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Ombor receive so‘rovi W uchun. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palin).

Yaqin test — [`werka_paddon_receipt_requires_auth_and_exact_role` · werka_paddon_receipt.rs:8](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L8) · [`werka_paddon_receipt_rejects_unassigned_warehouse_before_lookup` · werka_paddon_receipt.rs:33](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L33). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALIN-017

**werka#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** werka#1 tayyorlagan paddon uchun preview olindi. Birinchi kirim bajarilgan.

**When** aparatchi#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** A uchun W receipt endpointi yopiq. Takroriy stock hosil bo‘lmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt W1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#palin).

Yaqin test — [`werka_paddon_receipt_requires_auth_and_exact_role` · werka_paddon_receipt.rs:8](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L8) · [`werka_paddon_receipt_rejects_unassigned_warehouse_before_lookup` · werka_paddon_receipt.rs:33](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L33). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALIN-018

**rezka_master#1 → admin#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 tayyorlagan paddon uchun preview olindi. Paddon uchun master tayyorlagan tarkib bor, W tasdig‘i yo‘q.

**When** admin#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Operator yoki admin W sifatida kirim qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palin).

Yaqin test — [`werka_paddon_receipt_requires_auth_and_exact_role` · werka_paddon_receipt.rs:8](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L8) · [`werka_paddon_receipt_rejects_unassigned_warehouse_before_lookup` · werka_paddon_receipt.rs:33](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L33). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALIN-019

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 tayyorlagan paddon uchun preview olindi. Paddon uchun master tayyorlagan tarkib bor, W tasdig‘i yo‘q.

**When** rezka_master#1 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Operator yoki admin W sifatida kirim qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palin).

Yaqin test — [`werka_paddon_receipt_requires_auth_and_exact_role` · werka_paddon_receipt.rs:8](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L8) · [`werka_paddon_receipt_rejects_unassigned_warehouse_before_lookup` · werka_paddon_receipt.rs:33](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L33). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PALIN-020

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** rezka_master#1 tayyorlagan paddon uchun preview olindi. Paddon uchun master tayyorlagan tarkib bor, W tasdig‘i yo‘q.

**When** rezka_master#2 batchlar, ombor va snapshot_token bilan receive qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Operator yoki admin W sifatida kirim qilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/paddons/preview` · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/paddons/receive`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#palin).

Yaqin test — [`werka_paddon_receipt_requires_auth_and_exact_role` · werka_paddon_receipt.rs:8](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L8) · [`werka_paddon_receipt_rejects_unassigned_warehouse_before_lookup` · werka_paddon_receipt.rs:33](../../../src/http/admin_route_tests/werka_paddon_receipt.rs#L33). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## SINGLEIN

### Bitta WIPni tayyor mahsulotga olish

**Flutter va state** · [`_accept` · werka_qr_preview_screen.dart:170](../../../../accord_mobile_v2/lib/src/features/werka/presentation/werka_qr_preview_screen.dart#L170) · [`werkaReceiveWip` · mobile_api_werka_paddons.dart:159](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_paddons.dart#L159) · [`werkaQrPreview` · mobile_api_werka_paddons.dart:148](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_paddons.dart#L148) · [`werkaReceiveWip` · mobile_api_werka_paddons.dart:162](../../../../accord_mobile_v2/lib/src/core/api/werka/mobile_api_werka_paddons.dart#L162)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/wip/receive` · `POST /v1/mobile/admin/production-maps/finished-goods/receive`

**Router** · [`routes` · core.rs:38](../../../src/http/router/mobile/core.rs#L38) · [`routes` · core.rs:39](../../../src/http/router/mobile/core.rs#L39) · [`production_routes` · production.rs:291](../../../src/http/router/mobile/admin_route_parts/production.rs#L291)

**Ruxsat** · W rol va ombor doirasi shart. QR preview mutatsiyasiz. Paddon a’zoligi yoki boshqa stage bilan mustaqil kirim bloklanadi.

**ERP, domen va saqlash** · [`production_map_finished_goods_receive` · wip.rs:364](../../../src/http/handlers/admin/production_maps/wip.rs#L364) · [`assigned_finished_goods_warehouse` · wip.rs:395](../../../src/http/handlers/admin/production_maps/wip.rs#L395) · [`werka_qr_preview` · warehouse_qr.rs:70](../../../src/http/handlers/admin/production_maps/warehouse_qr.rs#L70) · [`werka_wip_receive` · warehouse_qr.rs:153](../../../src/http/handlers/admin/production_maps/warehouse_qr.rs#L153) · [`receive_blocked_reason` · warehouse.rs:74](../../../src/core/production_map/wip/warehouse.rs#L74) · [`receive_warehouse_wip` · warehouse.rs:135](../../../src/core/production_map/wip/warehouse.rs#L135) · [`production_map_finished_goods_receive` · wip.rs:358](../../../src/http/handlers/admin/production_maps/wip.rs#L358) · [`receive_finished_goods` · service.rs:187](../../../src/core/production_map/wip/service.rs#L187) · [`commit` · warehouse_wip.rs:87](../../../src/db/postgres_production_map/warehouse_wip.rs#L87) · [`store_finished_goods_batch_tx` · store_finished_goods_batch_tx.rs:1](../../../src/db/postgres_production_map/progress/helpers_parts/store_finished_goods_batch_tx.rs#L1)

**Yaqin testlar** · [`warehouse_wip_snapshot_rejects_every_nonreceivable_state` · warehouse_qr.rs:164](../../../tests/warehouse_qr.rs#L164) · [`warehouse_wip_scan_is_read_only_and_receipt_retries_are_bounded` · warehouse_qr.rs:204](../../../tests/warehouse_qr.rs#L204) · [`warehouse_wip_rejects_duplicate_qr_and_postscan_corrections` · warehouse_qr.rs:313](../../../tests/warehouse_qr.rs#L313) · [`warehouse_wip_independent_services_recover_one_persisted_receipt` · warehouse_qr.rs:357](../../../tests/warehouse_qr.rs#L357) · [`finished_goods_stays_free_wip_until_assigned_warehouse_accepts` · laminatsiya.rs:672](../../../src/http/admin_route_tests/queue_progress/laminatsiya.rs#L672) · [`test · single WIP stale token returns conflict without automatic POST retry` · werka_paddon_api_test.dart:141](../../../../accord_mobile_v2/test/werka_paddon_api_test.dart#L141)

**Yozma asos** · [`warehouse-qr-preview` · warehouse-qr-preview.md:3](../../../docs/warehouse-qr-preview.md#L3)

**Obyektlar** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-SINGLEIN-001](../operations/12-paddon.md#cr-singlein-001) | A1 → W1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SINGLEIN-002](../operations/12-paddon.md#cr-singlein-002) | R1 → W1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SINGLEIN-003](../operations/12-paddon.md#cr-singlein-003) | A1 → W1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SINGLEIN-004](../operations/12-paddon.md#cr-singlein-004) | R1 → W1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SINGLEIN-005](../operations/12-paddon.md#cr-singlein-005) | A1 → R1 → W1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SINGLEIN-006](../operations/12-paddon.md#cr-singlein-006) | R1 → A1 → W1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-SINGLEIN-007](../operations/12-paddon.md#cr-singlein-007) | W1 → W2 | DENIED | DENIED | DENIED | DENIED | COVERED |
| [CR-SINGLEIN-008](../operations/12-paddon.md#cr-singlein-008) | W1 → W1 | ALLOWED | ALLOWED | ALLOWED | ALLOWED | COVERED |
| [CR-SINGLEIN-009](../operations/12-paddon.md#cr-singlein-009) | A1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SINGLEIN-010](../operations/12-paddon.md#cr-singlein-010) | A1 → A2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SINGLEIN-011](../operations/12-paddon.md#cr-singlein-011) | R1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SINGLEIN-012](../operations/12-paddon.md#cr-singlein-012) | R1 → R2 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SINGLEIN-013](../operations/12-paddon.md#cr-singlein-013) | W1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-SINGLEIN-014](../operations/12-paddon.md#cr-singlein-014) | W1 → R1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-SINGLEIN-001

**aparatchi#1 → werka#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 dan chiqqan final mahsulot QR i bor. Bitta yaroqli QR, final Waiting, ishlatilmagan va paddonda emas.

**When** werka#1 previewdan so‘ng alohida receive yuboradi.

**Then** W kirim natijasini qayta o‘qiydi. Snapshot va batch tekshiriladi. Bir stock, bir receipt, ishlab chiqargan operator o‘zgarmaydi. Qayta preview da receipt bor, qabul tugmasi o‘chiq.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal W1.

**So‘rov** · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/wip/receive`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. warehouse-qr-preview. [Yo‘l va funksiyalar](#singlein).

Yaqin test — [`warehouse_qr_preview_never_receives_and_explicit_receipt_is_scoped` · warehouse_qr.rs:393](../../../tests/warehouse_qr.rs#L393).

#### CR-SINGLEIN-002

**rezka_master#1 → werka#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 dan chiqqan final mahsulot QR i bor. Bitta yaroqli QR, final Waiting, ishlatilmagan va paddonda emas.

**When** werka#1 previewdan so‘ng alohida receive yuboradi.

**Then** W kirim natijasini qayta o‘qiydi. Snapshot va batch tekshiriladi. Bir stock, bir receipt, ishlab chiqargan operator o‘zgarmaydi. Qayta preview da receipt bor, qabul tugmasi o‘chiq.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal W1.

**So‘rov** · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/wip/receive`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. warehouse-qr-preview. [Yo‘l va funksiyalar](#singlein).

Yaqin test — [`warehouse_qr_preview_never_receives_and_explicit_receipt_is_scoped` · warehouse_qr.rs:393](../../../tests/warehouse_qr.rs#L393).

#### CR-SINGLEIN-003

**aparatchi#1 → werka#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 dan chiqqan final mahsulot QR i bor. Paddonda, QR ning o‘zi paddon yoki allaqachon olingan.

**When** werka#1 previewdan so‘ng alohida receive yuboradi.

**Then** Bitta WIP endpointida ikkinchi stock yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/wip/receive`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. warehouse-qr-preview. [Yo‘l va funksiyalar](#singlein).

Yaqin test — [`warehouse_wip_snapshot_rejects_every_nonreceivable_state` · warehouse_qr.rs:164](../../../tests/warehouse_qr.rs#L164).

#### CR-SINGLEIN-004

**rezka_master#1 → werka#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 dan chiqqan final mahsulot QR i bor. Paddonda, QR ning o‘zi paddon yoki allaqachon olingan.

**When** werka#1 previewdan so‘ng alohida receive yuboradi.

**Then** Bitta WIP endpointida ikkinchi stock yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/wip/receive`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. warehouse-qr-preview. [Yo‘l va funksiyalar](#singlein).

Yaqin test — [`warehouse_wip_snapshot_rejects_every_nonreceivable_state` · warehouse_qr.rs:164](../../../tests/warehouse_qr.rs#L164).

#### CR-SINGLEIN-005

**aparatchi#1 → rezka_master#1 → werka#1** · P0 · PARTIALLY_COVERED

**Given** aparatchi#1 dan chiqqan final mahsulot QR i bor. O‘rtadagi actor skandan so‘ng o‘lchovni tuzatdi.

**When** werka#1 previewdan so‘ng alohida receive yuboradi.

**Then** Eski token bo‘yicha yozilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/wip/receive`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. warehouse-qr-preview. [Yo‘l va funksiyalar](#singlein).

Yaqin test — [`warehouse_wip_rejects_duplicate_qr_and_postscan_corrections` · warehouse_qr.rs:313](../../../tests/warehouse_qr.rs#L313).

#### CR-SINGLEIN-006

**rezka_master#1 → aparatchi#1 → werka#1** · P0 · PARTIALLY_COVERED

**Given** rezka_master#1 dan chiqqan final mahsulot QR i bor. O‘rtadagi actor skandan so‘ng o‘lchovni tuzatdi.

**When** werka#1 previewdan so‘ng alohida receive yuboradi.

**Then** Eski token bo‘yicha yozilmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/wip/receive`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. warehouse-qr-preview. [Yo‘l va funksiyalar](#singlein).

Yaqin test — [`warehouse_wip_rejects_duplicate_qr_and_postscan_corrections` · warehouse_qr.rs:313](../../../tests/warehouse_qr.rs#L313).

#### CR-SINGLEIN-007

**werka#1 → werka#2** · P0 · COVERED

**Given** werka#1 dan chiqqan final mahsulot QR i bor. W1 WH-1 ga oldi. W2 faqat WH-2 ga biriktirilgan.

**When** werka#2 qabul qilingan QR previewini ochadi.

**Then** Receiptni o‘qish ham 403. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** W2 · **Avval** oldingi yozuv yoki obyekt W1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/qr/preview`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#singlein).

Aniq dalil — [`warehouse_qr_preview_never_receives_and_explicit_receipt_is_scoped` · warehouse_qr.rs:483](../../../tests/warehouse_qr.rs#L483). [Bajarildi · E11](../test-coverage/runs.md).

#### CR-SINGLEIN-008

**werka#1 → werka#1** · P0 · COVERED

**Given** werka#1 dan chiqqan final mahsulot QR i bor. Bir xil warehouse va bir xil so‘rov.

**When** werka#1 previewdan so‘ng alohida receive yuboradi.

**Then** Birinchi natija qaytishi, ikkinchi kirim yo‘qligi tekshiriladi. Receipt va stock nusxalanmaydi. Qayta preview da receipt bor, qabul tugmasi o‘chiq.

**Amal ijrochisi** W1 · **Avval** oldingi yozuv yoki obyekt W1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal W1.

**So‘rov** · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/wip/receive`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#singlein).

Aniq dalil — [`warehouse_wip_scan_is_read_only_and_receipt_retries_are_bounded` · warehouse_qr.rs:204](../../../tests/warehouse_qr.rs#L204). [Bajarildi · E11](../test-coverage/runs.md).

#### CR-SINGLEIN-009

**aparatchi#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** aparatchi#1 dan chiqqan final mahsulot QR i bor. Yakuniy WIP uchun QR bor. Yangi so‘rovchi aniq W rolida emas.

**When** aparatchi#1 previewdan so‘ng alohida receive yuboradi.

**Then** Operator ushbu warehouse kirimini tasdiqlay olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/wip/receive`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. warehouse-qr-preview. [Yo‘l va funksiyalar](#singlein).

Yaqin test — [`warehouse_wip_snapshot_rejects_every_nonreceivable_state` · warehouse_qr.rs:164](../../../tests/warehouse_qr.rs#L164) · [`warehouse_wip_scan_is_read_only_and_receipt_retries_are_bounded` · warehouse_qr.rs:204](../../../tests/warehouse_qr.rs#L204). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SINGLEIN-010

**aparatchi#1 → aparatchi#2** · P0 · NOT_COVERED

**Given** aparatchi#1 dan chiqqan final mahsulot QR i bor. Yakuniy WIP uchun QR bor. Yangi so‘rovchi aniq W rolida emas.

**When** aparatchi#2 previewdan so‘ng alohida receive yuboradi.

**Then** Operator ushbu warehouse kirimini tasdiqlay olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A2 · **Avval** oldingi yozuv yoki obyekt A1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/wip/receive`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. warehouse-qr-preview. [Yo‘l va funksiyalar](#singlein).

Yaqin test — [`warehouse_wip_snapshot_rejects_every_nonreceivable_state` · warehouse_qr.rs:164](../../../tests/warehouse_qr.rs#L164) · [`warehouse_wip_scan_is_read_only_and_receipt_retries_are_bounded` · warehouse_qr.rs:204](../../../tests/warehouse_qr.rs#L204). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SINGLEIN-011

**rezka_master#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** rezka_master#1 dan chiqqan final mahsulot QR i bor. Yakuniy WIP uchun QR bor. Yangi so‘rovchi aniq W rolida emas.

**When** rezka_master#1 previewdan so‘ng alohida receive yuboradi.

**Then** Operator ushbu warehouse kirimini tasdiqlay olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/wip/receive`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. warehouse-qr-preview. [Yo‘l va funksiyalar](#singlein).

Yaqin test — [`warehouse_wip_snapshot_rejects_every_nonreceivable_state` · warehouse_qr.rs:164](../../../tests/warehouse_qr.rs#L164) · [`warehouse_wip_scan_is_read_only_and_receipt_retries_are_bounded` · warehouse_qr.rs:204](../../../tests/warehouse_qr.rs#L204). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SINGLEIN-012

**rezka_master#1 → rezka_master#2** · P0 · NOT_COVERED

**Given** rezka_master#1 dan chiqqan final mahsulot QR i bor. Yakuniy WIP uchun QR bor. Yangi so‘rovchi aniq W rolida emas.

**When** rezka_master#2 previewdan so‘ng alohida receive yuboradi.

**Then** Operator ushbu warehouse kirimini tasdiqlay olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R2 · **Avval** oldingi yozuv yoki obyekt R1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/wip/receive`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. warehouse-qr-preview. [Yo‘l va funksiyalar](#singlein).

Yaqin test — [`warehouse_wip_snapshot_rejects_every_nonreceivable_state` · warehouse_qr.rs:164](../../../tests/warehouse_qr.rs#L164) · [`warehouse_wip_scan_is_read_only_and_receipt_retries_are_bounded` · warehouse_qr.rs:204](../../../tests/warehouse_qr.rs#L204). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SINGLEIN-013

**werka#1 → aparatchi#1** · P0 · NOT_COVERED

**Given** werka#1 dan chiqqan final mahsulot QR i bor. Yakuniy WIP uchun QR bor. Yangi so‘rovchi aniq W rolida emas.

**When** aparatchi#1 previewdan so‘ng alohida receive yuboradi.

**Then** Operator ushbu warehouse kirimini tasdiqlay olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** oldingi yozuv yoki obyekt W1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/wip/receive`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. warehouse-qr-preview. [Yo‘l va funksiyalar](#singlein).

Yaqin test — [`warehouse_wip_snapshot_rejects_every_nonreceivable_state` · warehouse_qr.rs:164](../../../tests/warehouse_qr.rs#L164) · [`warehouse_wip_scan_is_read_only_and_receipt_retries_are_bounded` · warehouse_qr.rs:204](../../../tests/warehouse_qr.rs#L204). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-SINGLEIN-014

**werka#1 → rezka_master#1** · P0 · NOT_COVERED

**Given** werka#1 dan chiqqan final mahsulot QR i bor. Yakuniy WIP uchun QR bor. Yangi so‘rovchi aniq W rolida emas.

**When** rezka_master#1 previewdan so‘ng alohida receive yuboradi.

**Then** Operator ushbu warehouse kirimini tasdiqlay olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** R1 · **Avval** oldingi yozuv yoki obyekt W1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/werka/qr/preview` · `POST /v1/mobile/werka/wip/receive`

**Talab asosi** · Yozma shartnoma va shu ssenariydagi shart. warehouse-qr-preview. [Yo‘l va funksiyalar](#singlein).

Yaqin test — [`warehouse_wip_snapshot_rejects_every_nonreceivable_state` · warehouse_qr.rs:164](../../../tests/warehouse_qr.rs#L164) · [`warehouse_wip_scan_is_read_only_and_receipt_retries_are_bounded` · warehouse_qr.rs:204](../../../tests/warehouse_qr.rs#L204). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## RAWPAL

### Xomashyo paddoni va shaxsiy qoldiq

**Flutter va state** · [`_submit` · material_paddon_receipt_dialog.dart:224](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/material_paddon_receipt_dialog.dart#L224) · [`_receivePaddon` · preparation_production_screen.dart:529](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_screen.dart#L529) · [`receiveMaterialPaddon` · mobile_api_material_paddons.dart:82](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L82) · [`materialPaddons` · mobile_api_material_paddons.dart:41](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L41)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/raw-material-paddons` · `POST /v1/mobile/raw-material-paddons`

**Router** · [`routes` · core.rs:25](../../../src/http/router/mobile/core.rs#L25)

**Ruxsat** · T uchun preparation.access, P uchun GScale catalog/read yoki yozishda print. P inventar yig‘ishida alohida material.paddon.pack, ko‘chirishda inventory.movement.manage. O‘z role, ref, haqiqiy warehouse va tegishli item scope kerak.

**ERP, domen va saqlash** · [`paddon_actor` · paddons.rs:9](../../../src/http/handlers/preparation/paddons.rs#L9) · [`inventory_paddon_actor` · paddons.rs:60](../../../src/http/handlers/preparation/paddons.rs#L60) · [`scoped_paddon` · paddons.rs:357](../../../src/db/postgres_preparation/paddons.rs#L357) · [`receive_raw_material_paddon` · paddons.rs:133](../../../src/http/handlers/preparation/paddons.rs#L133) · [`validate` · paddons.rs:61](../../../src/db/postgres_preparation/paddons.rs#L61) · [`receive_raw_material_paddon` · paddons.rs:214](../../../src/db/postgres_preparation/paddons.rs#L214) · [`paddon_material` · paddons.rs:379](../../../src/db/postgres_preparation/paddons.rs#L379) · [`receive_paddon_unit` · paddons.rs:447](../../../src/db/postgres_preparation/paddons.rs#L447)

**Yaqin testlar** · [`both_roles_receive_only_their_paddons_and_read_live_stock` · raw_material_paddons.rs:52](../../../tests/raw_material_paddons.rs#L52)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-RAWPAL-001](../operations/12-paddon.md#cr-rawpal-001) | T1 → T1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-RAWPAL-002](../operations/12-paddon.md#cr-rawpal-002) | P1 → P1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-RAWPAL-003](../operations/12-paddon.md#cr-rawpal-003) | T1 → T1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-RAWPAL-004](../operations/12-paddon.md#cr-rawpal-004) | P1 → P1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-RAWPAL-005](../operations/12-paddon.md#cr-rawpal-005) | T1 → T1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-RAWPAL-006](../operations/12-paddon.md#cr-rawpal-006) | T1 → P1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-RAWPAL-007](../operations/12-paddon.md#cr-rawpal-007) | P1 → T1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-RAWPAL-008](../operations/12-paddon.md#cr-rawpal-008) | T1 → T2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-RAWPAL-009](../operations/12-paddon.md#cr-rawpal-009) | P1 → P2 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-RAWPAL-010](../operations/12-paddon.md#cr-rawpal-010) | T1 → I1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RAWPAL-011](../operations/12-paddon.md#cr-rawpal-011) | P1 → H1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RAWPAL-012](../operations/12-paddon.md#cr-rawpal-012) | P1 → A1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-RAWPAL-013](../operations/12-paddon.md#cr-rawpal-013) | T1 → D1 | DENIED | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-RAWPAL-001

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · COVERED

**Given** tayyorlov_masteri#1 roli va ombori bilan kirim boshlangan. Tayinlangan shared ombor, bo‘sh paddon, ikki parallel bir xil request.

**When** tayyorlov_masteri#1 o‘z nomidan shu kalit bilan kirim yuboradi.

**Then** Bitta code. Bo‘sh tarkib stock va sarf yaratmaydi. Bitta bo‘sh paddon. Rulon keyin biriktiriladi. Ombor yangilanishi yuboriladi. T va P faqat o‘z paddonlarini o‘qiydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/raw-material-paddons`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#rawpal).

Aniq dalil — [`verify_empty_paddon` · raw_material_paddons.rs:1160](../../../tests/raw_material_paddons.rs#L1160).

#### CR-RAWPAL-002

**material_taminotchi#1 → material_taminotchi#1** · P1 · COVERED

**Given** material_taminotchi#1 roli va ombori bilan kirim boshlangan. P bo‘sh paddon so‘ramoqda.

**When** material_taminotchi#1 o‘z nomidan shu kalit bilan kirim yuboradi.

**Then** T uchun istisno P da yo‘q. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-paddons`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#rawpal).

Aniq dalil — [`verify_empty_paddon` · raw_material_paddons.rs:1149](../../../tests/raw_material_paddons.rs#L1149).

#### CR-RAWPAL-003

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · COVERED

**Given** tayyorlov_masteri#1 roli va ombori bilan kirim boshlangan. T tayinlanmagan omborga yozmoqchi.

**When** tayyorlov_masteri#1 o‘z nomidan shu kalit bilan kirim yuboradi.

**Then** Material yoki ombor scope buzilgan. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-paddons`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#rawpal).

Aniq dalil — [`verify_empty_paddon` · raw_material_paddons.rs:1153](../../../tests/raw_material_paddons.rs#L1153).

#### CR-RAWPAL-004

**material_taminotchi#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED

**Given** material_taminotchi#1 roli va ombori bilan kirim boshlangan. Tarkib bor.

**When** material_taminotchi#1 o‘z nomidan shu kalit bilan kirim yuboradi.

**Then** Oila va item group, legacy tarozi materiali uchun T eksklyuzivligi, warehouse tekshiruvi. role, ref, request_id bo‘yicha mos retry bir natijaga keladi. Har bir tarkib uchun stock, T da tayyorlov kirimi ham saqlanadi. Ombor yangilanishi yuboriladi. T va P faqat o‘z paddonlarini o‘qiydi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/raw-material-paddons`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#rawpal).

Yaqin test — [`verify` · raw_material_paddons.rs:139](../../../tests/raw_material_paddons.rs#L139).

#### CR-RAWPAL-005

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 roli va ombori bilan kirim boshlangan. Tarkib bor.

**When** tayyorlov_masteri#1 o‘z nomidan shu kalit bilan kirim yuboradi.

**Then** Oila va item group, legacy tarozi materiali uchun T eksklyuzivligi, warehouse tekshiruvi. role, ref, request_id bo‘yicha mos retry bir natijaga keladi. Har bir tarkib uchun stock, T da tayyorlov kirimi ham saqlanadi. Ombor yangilanishi yuboriladi. T va P faqat o‘z paddonlarini o‘qiydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/raw-material-paddons`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#rawpal).

Yaqin test — [`verify` · raw_material_paddons.rs:139](../../../tests/raw_material_paddons.rs#L139).

#### CR-RAWPAL-006

**tayyorlov_masteri#1 → material_taminotchi#1** · P1 · COVERED

**Given** tayyorlov_masteri#1 roli va ombori bilan kirim boshlangan. Har birida ruxsatli ombor. Ikkalasi o‘z kirimini yaratgan.

**When** material_taminotchi#1 qoldiq ro‘yxatini o‘qiydi.

**Then** Listda begona code qaytmaydi. Faqat o‘z paddonlari va jonli remaining_count hamda remaining_kg. Ombor yangilanishi yuboriladi. T va P faqat o‘z paddonlarini o‘qiydi.

**Amal ijrochisi** P1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/raw-material-paddons`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#rawpal).

Aniq dalil — [`verify` · raw_material_paddons.rs:176](../../../tests/raw_material_paddons.rs#L176).

#### CR-RAWPAL-007

**material_taminotchi#1 → tayyorlov_masteri#1** · P1 · COVERED

**Given** material_taminotchi#1 roli va ombori bilan kirim boshlangan. Har birida ruxsatli ombor. Ikkalasi o‘z kirimini yaratgan.

**When** tayyorlov_masteri#1 qoldiq ro‘yxatini o‘qiydi.

**Then** Listda begona code qaytmaydi. Faqat o‘z paddonlari va jonli remaining_count hamda remaining_kg. Ombor yangilanishi yuboriladi. T va P faqat o‘z paddonlarini o‘qiydi.

**Amal ijrochisi** T1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** amal natijasiga qarang.

**So‘rov** · `GET /v1/mobile/raw-material-paddons`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#rawpal).

Aniq dalil — [`verify` · raw_material_paddons.rs:176](../../../tests/raw_material_paddons.rs#L176).

#### CR-RAWPAL-008

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** tayyorlov_masteri#1 roli va ombori bilan kirim boshlangan. Hatto bir warehouse va request_id bo‘lsa ham ref boshqa.

**When** tayyorlov_masteri#2 o‘z nomidan shu kalit bilan kirim yuboradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Boshqa egada alohida kirim bo‘lishi mumkin. Oldingi qoldiq ko‘chmaydi. role, ref, request_id bo‘yicha mos retry bir natijaga keladi. Har bir tarkib uchun stock, T da tayyorlov kirimi ham saqlanadi. Ombor yangilanishi yuboriladi. T va P faqat o‘z paddonlarini o‘qiydi.

**Amal ijrochisi** T2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/raw-material-paddons`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rawpal).

Yaqin test — [`both_roles_receive_only_their_paddons_and_read_live_stock` · raw_material_paddons.rs:52](../../../tests/raw_material_paddons.rs#L52).

#### CR-RAWPAL-009

**material_taminotchi#1 → material_taminotchi#2** · P1 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** material_taminotchi#1 roli va ombori bilan kirim boshlangan. Hatto bir warehouse va request_id bo‘lsa ham ref boshqa.

**When** material_taminotchi#2 o‘z nomidan shu kalit bilan kirim yuboradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Boshqa egada alohida kirim bo‘lishi mumkin. Oldingi qoldiq ko‘chmaydi. role, ref, request_id bo‘yicha mos retry bir natijaga keladi. Har bir tarkib uchun stock, T da tayyorlov kirimi ham saqlanadi. Ombor yangilanishi yuboriladi. T va P faqat o‘z paddonlarini o‘qiydi.

**Amal ijrochisi** P2 · **Avval** alohida sessiya egasi mezon emas · **Keyin** shart bajarilsa amal natijasiga qarang.

**So‘rov** · `POST /v1/mobile/raw-material-paddons`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#rawpal).

Yaqin test — [`both_roles_receive_only_their_paddons_and_read_live_stock` · raw_material_paddons.rs:52](../../../tests/raw_material_paddons.rs#L52).

#### CR-RAWPAL-010

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1** · P1 · NOT_COVERED

**Given** tayyorlov_masteri#1 roli va ombori bilan kirim boshlangan. Xomashyo paddoniga bevosita kirim.

**When** tayyorlov_ishchisi#1 o‘z nomidan shu kalit bilan kirim yuboradi.

**Then** Yordamchi, iste’molchi yoki admin ushbu endpoint egasi bo‘la olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** I1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-paddons`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#rawpal).

Yaqin test — [`both_roles_receive_only_their_paddons_and_read_live_stock` · raw_material_paddons.rs:52](../../../tests/raw_material_paddons.rs#L52). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RAWPAL-011

**material_taminotchi#1 → homashyo_rezkachi#1** · P1 · NOT_COVERED

**Given** material_taminotchi#1 roli va ombori bilan kirim boshlangan. Xomashyo paddoniga bevosita kirim.

**When** homashyo_rezkachi#1 o‘z nomidan shu kalit bilan kirim yuboradi.

**Then** Yordamchi, iste’molchi yoki admin ushbu endpoint egasi bo‘la olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** H1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-paddons`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#rawpal).

Yaqin test — [`both_roles_receive_only_their_paddons_and_read_live_stock` · raw_material_paddons.rs:52](../../../tests/raw_material_paddons.rs#L52). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RAWPAL-012

**material_taminotchi#1 → aparatchi#1** · P1 · NOT_COVERED

**Given** material_taminotchi#1 roli va ombori bilan kirim boshlangan. Xomashyo paddoniga bevosita kirim.

**When** aparatchi#1 o‘z nomidan shu kalit bilan kirim yuboradi.

**Then** Yordamchi, iste’molchi yoki admin ushbu endpoint egasi bo‘la olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** A1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-paddons`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#rawpal).

Yaqin test — [`both_roles_receive_only_their_paddons_and_read_live_stock` · raw_material_paddons.rs:52](../../../tests/raw_material_paddons.rs#L52). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-RAWPAL-013

**tayyorlov_masteri#1 → admin#1** · P1 · NOT_COVERED

**Given** tayyorlov_masteri#1 roli va ombori bilan kirim boshlangan. Xomashyo paddoniga bevosita kirim.

**When** admin#1 o‘z nomidan shu kalit bilan kirim yuboradi.

**Then** Yordamchi, iste’molchi yoki admin ushbu endpoint egasi bo‘la olmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** D1 · **Avval** alohida sessiya egasi mezon emas · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-paddons`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#rawpal).

Yaqin test — [`both_roles_receive_only_their_paddons_and_read_live_stock` · raw_material_paddons.rs:52](../../../tests/raw_material_paddons.rs#L52). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## PACK

### Tayyorlov va inventar rulonlarini yig‘ish

**Flutter va state** · [`_save` · preparation_production_paddon_picker.dart:370](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/preparation_production_paddon_picker.dart#L370) · [`attachInventoryRollsToPaddon` · mobile_api_material_paddons.dart:165](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L165) · [`attachPreparationRollsToPaddon` · mobile_api_material_paddons.dart:256](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L256) · [`_preparationPaddonOptions` · mobile_api_material_paddons.dart:241](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L241) · [`inventoryPaddonOptions` · mobile_api_material_paddons.dart:152](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L152)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/preparation/production/paddon-options` · `POST /v1/mobile/preparation/production/paddon-attach` · `POST /v1/mobile/raw-material-paddons/roll-options` · `POST /v1/mobile/raw-material-paddons/roll-attach`

**Router** · [`routes` · core.rs:82](../../../src/http/router/mobile/core.rs#L82) · [`routes` · core.rs:83](../../../src/http/router/mobile/core.rs#L83) · [`routes` · core.rs:29](../../../src/http/router/mobile/core.rs#L29) · [`routes` · core.rs:30](../../../src/http/router/mobile/core.rs#L30)

**Ruxsat** · T uchun preparation.access, P uchun GScale catalog/read yoki yozishda print. P inventar yig‘ishida alohida material.paddon.pack, ko‘chirishda inventory.movement.manage. O‘z role, ref, haqiqiy warehouse va tegishli item scope kerak.  Prepared yo‘lida faqat T. Inventory yo‘lida T yoki P.

**ERP, domen va saqlash** · [`paddon_actor` · paddons.rs:9](../../../src/http/handlers/preparation/paddons.rs#L9) · [`inventory_paddon_actor` · paddons.rs:60](../../../src/http/handlers/preparation/paddons.rs#L60) · [`scoped_paddon` · paddons.rs:357](../../../src/db/postgres_preparation/paddons.rs#L357) · [`attach_prepared_rolls` · attachments.rs:237](../../../src/db/postgres_preparation/paddons/attachments.rs#L237) · [`inventory_rolls` · inventory_attachments.rs:169](../../../src/db/postgres_preparation/paddons/inventory_attachments.rs#L169) · [`attach_prepared_rolls` · paddons.rs:179](../../../src/http/handlers/preparation/paddons.rs#L179) · [`attach_prepared_rolls` · attachments.rs:214](../../../src/db/postgres_preparation/paddons/attachments.rs#L214) · [`save_paddon_attachment` · attachments.rs:340](../../../src/db/postgres_preparation/paddons/attachments.rs#L340) · [`attach_inventory_rolls` · inventory_attachments.rs:88](../../../src/db/postgres_preparation/paddons/inventory_attachments.rs#L88)

**Yaqin testlar** · [`both_roles_receive_only_their_paddons_and_read_live_stock` · raw_material_paddons.rs:52](../../../tests/raw_material_paddons.rs#L52)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-PACK-001](../operations/12-paddon.md#cr-pack-001) | T1 → T1 | ALLOWED | ALLOWED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PACK-002](../operations/12-paddon.md#cr-pack-002) | T1 → T2 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-PACK-003](../operations/12-paddon.md#cr-pack-003) | T1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PACK-004](../operations/12-paddon.md#cr-pack-004) | T1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PACK-005](../operations/12-paddon.md#cr-pack-005) | P1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PACK-006](../operations/12-paddon.md#cr-pack-006) | T1 → T2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PACK-007](../operations/12-paddon.md#cr-pack-007) | P1 → P2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PACK-008](../operations/12-paddon.md#cr-pack-008) | P1 → P1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PACK-009](../operations/12-paddon.md#cr-pack-009) | T1 → T1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PACK-010](../operations/12-paddon.md#cr-pack-010) | I1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-PACK-011](../operations/12-paddon.md#cr-pack-011) | T1 → I1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PACK-012](../operations/12-paddon.md#cr-pack-012) | I1 → T1 → P1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-PACK-013](../operations/12-paddon.md#cr-pack-013) | T1 → T1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |

#### CR-PACK-001

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Tegishli receiptlar, yaroqli tanlov va maqsad.

**When** tayyorlov_masteri#1 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** Prepared yoki batch manbasini qayta sanash talab etiladi. Tanlov o‘zgarmagan bo‘lsa rollar on_paddon. Transfer so‘ralganda manba va qabul warehouse yangilanadi. Avvalgi order rezervi va QR saqlanishi lozim. Yangi owner, ombor va on_paddon holatida erkin iste’mol blokini qayta o‘qish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/preparation/production/paddon-options` · `POST /v1/mobile/preparation/production/paddon-attach` · `POST /v1/mobile/raw-material-paddons/roll-options` · `POST /v1/mobile/raw-material-paddons/roll-attach`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#pack).

Yaqin test — [`verify_prepared_roll_packing` · raw_material_paddons.rs:1267](../../../tests/raw_material_paddons.rs#L1267).

#### CR-PACK-002

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · COVERED

**Given** tayyorlov_masteri#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. T2 yot batchni o‘z tanloviga qo‘shmoqchi.

**When** tayyorlov_masteri#2 yot batch uchun options oladi.

**Then** Optionsning o‘zida Forbidden. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/production/paddon-options` · `POST /v1/mobile/preparation/production/paddon-attach` · `POST /v1/mobile/raw-material-paddons/roll-options` · `POST /v1/mobile/raw-material-paddons/roll-attach`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#pack).

Aniq dalil — [`verify_batch_packing` · raw_material_paddons.rs:1378](../../../tests/raw_material_paddons.rs#L1378).

#### CR-PACK-003

**tayyorlov_masteri#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. P tayyorlov masterining production/paddon-attach yo‘lini ishlatmoqda.

**When** material_taminotchi#1 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** Prepared faqat T. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/production/paddon-options` · `POST /v1/mobile/preparation/production/paddon-attach` · `POST /v1/mobile/raw-material-paddons/roll-options` · `POST /v1/mobile/raw-material-paddons/roll-attach`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pack).

Yaqin test — [`verify_prepared_roll_packing` · raw_material_paddons.rs:1258](../../../tests/raw_material_paddons.rs#L1258).

#### CR-PACK-004

**tayyorlov_masteri#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Maqsad paddon birinchi xodimga tegishli. Ikkinchisi shu omborda.

**When** material_taminotchi#1 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** shared warehouse shaxsiy paddonni ulashmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/production/paddon-options` · `POST /v1/mobile/preparation/production/paddon-attach` · `POST /v1/mobile/raw-material-paddons/roll-options` · `POST /v1/mobile/raw-material-paddons/roll-attach`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pack).

Yaqin test — [`verify_prepared_roll_packing` · raw_material_paddons.rs:1258](../../../tests/raw_material_paddons.rs#L1258).

#### CR-PACK-005

**material_taminotchi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Maqsad paddon birinchi xodimga tegishli. Ikkinchisi shu omborda.

**When** tayyorlov_masteri#1 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** shared warehouse shaxsiy paddonni ulashmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/production/paddon-options` · `POST /v1/mobile/preparation/production/paddon-attach` · `POST /v1/mobile/raw-material-paddons/roll-options` · `POST /v1/mobile/raw-material-paddons/roll-attach`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pack).

Yaqin test — [`verify_prepared_roll_packing` · raw_material_paddons.rs:1258](../../../tests/raw_material_paddons.rs#L1258).

#### CR-PACK-006

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Maqsad paddon birinchi xodimga tegishli. Ikkinchisi shu omborda.

**When** tayyorlov_masteri#2 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** shared warehouse shaxsiy paddonni ulashmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/production/paddon-options` · `POST /v1/mobile/preparation/production/paddon-attach` · `POST /v1/mobile/raw-material-paddons/roll-options` · `POST /v1/mobile/raw-material-paddons/roll-attach`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pack).

Yaqin test — [`verify_prepared_roll_packing` · raw_material_paddons.rs:1258](../../../tests/raw_material_paddons.rs#L1258).

#### CR-PACK-007

**material_taminotchi#1 → material_taminotchi#2** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Maqsad paddon birinchi xodimga tegishli. Ikkinchisi shu omborda.

**When** material_taminotchi#2 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** shared warehouse shaxsiy paddonni ulashmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P2 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/production/paddon-options` · `POST /v1/mobile/preparation/production/paddon-attach` · `POST /v1/mobile/raw-material-paddons/roll-options` · `POST /v1/mobile/raw-material-paddons/roll-attach`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#pack).

Yaqin test — [`verify_prepared_roll_packing` · raw_material_paddons.rs:1258](../../../tests/raw_material_paddons.rs#L1258).

#### CR-PACK-008

**material_taminotchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Inventory ruxsati, mos guruh va ombor.

**When** material_taminotchi#1 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** Bir tanlovda yaroqsiz stock bo‘lsa qisman o‘tkazilmaydi. Tanlov o‘zgarmagan bo‘lsa rollar on_paddon. Transfer so‘ralganda manba va qabul warehouse yangilanadi. Avvalgi order rezervi va QR saqlanishi lozim. Yangi owner, ombor va on_paddon holatida erkin iste’mol blokini qayta o‘qish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/preparation/production/paddon-options` · `POST /v1/mobile/preparation/production/paddon-attach` · `POST /v1/mobile/raw-material-paddons/roll-options` · `POST /v1/mobile/raw-material-paddons/roll-attach`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#pack).

Yaqin test — [`verify_material_inventory_packing` · raw_material_paddons.rs:741](../../../tests/raw_material_paddons.rs#L741) · [`verify_cross_warehouse_packing` · raw_material_paddons.rs:944](../../../tests/raw_material_paddons.rs#L944).

#### CR-PACK-009

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Inventory ruxsati, mos guruh va ombor.

**When** tayyorlov_masteri#1 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** Bir tanlovda yaroqsiz stock bo‘lsa qisman o‘tkazilmaydi. Tanlov o‘zgarmagan bo‘lsa rollar on_paddon. Transfer so‘ralganda manba va qabul warehouse yangilanadi. Avvalgi order rezervi va QR saqlanishi lozim. Yangi owner, ombor va on_paddon holatida erkin iste’mol blokini qayta o‘qish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/preparation/production/paddon-options` · `POST /v1/mobile/preparation/production/paddon-attach` · `POST /v1/mobile/raw-material-paddons/roll-options` · `POST /v1/mobile/raw-material-paddons/roll-attach`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#pack).

Yaqin test — [`verify_material_inventory_packing` · raw_material_paddons.rs:741](../../../tests/raw_material_paddons.rs#L741) · [`verify_cross_warehouse_packing` · raw_material_paddons.rs:944](../../../tests/raw_material_paddons.rs#L944).

#### CR-PACK-010

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** tayyorlov_ishchisi#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Tayyorlangan rulon master hisobi orqali haqiqiy inventarga kirgan. Oxirgi shaxs faqat ruxsatli o‘z paddonini tanlaydi.

**When** tayyorlov_masteri#1 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — I login bilan attach bajarilmaydi. P da inventory sharti qo‘shimcha. Tanlov o‘zgarmagan bo‘lsa rollar on_paddon. Transfer so‘ralganda manba va qabul warehouse yangilanadi. Avvalgi order rezervi va QR saqlanishi lozim. Yangi owner, ombor va on_paddon holatida erkin iste’mol blokini qayta o‘qish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/preparation/production/paddon-options` · `POST /v1/mobile/preparation/production/paddon-attach` · `POST /v1/mobile/raw-material-paddons/roll-options` · `POST /v1/mobile/raw-material-paddons/roll-attach`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pack).

Yaqin test — [`verify_batch_packing` · raw_material_paddons.rs:1314](../../../tests/raw_material_paddons.rs#L1314).

#### CR-PACK-011

**tayyorlov_masteri#1 → tayyorlov_ishchisi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** tayyorlov_masteri#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Tayyorlangan rulon master hisobi orqali haqiqiy inventarga kirgan. Oxirgi shaxs faqat ruxsatli o‘z paddonini tanlaydi.

**When** tayyorlov_masteri#1 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — I login bilan attach bajarilmaydi. P da inventory sharti qo‘shimcha. Tanlov o‘zgarmagan bo‘lsa rollar on_paddon. Transfer so‘ralganda manba va qabul warehouse yangilanadi. Avvalgi order rezervi va QR saqlanishi lozim. Yangi owner, ombor va on_paddon holatida erkin iste’mol blokini qayta o‘qish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/preparation/production/paddon-options` · `POST /v1/mobile/preparation/production/paddon-attach` · `POST /v1/mobile/raw-material-paddons/roll-options` · `POST /v1/mobile/raw-material-paddons/roll-attach`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pack).

Yaqin test — [`verify_batch_packing` · raw_material_paddons.rs:1314](../../../tests/raw_material_paddons.rs#L1314). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PACK-012

**tayyorlov_ishchisi#1 → tayyorlov_masteri#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** tayyorlov_ishchisi#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Tayyorlangan rulon master hisobi orqali haqiqiy inventarga kirgan. Oxirgi shaxs faqat ruxsatli o‘z paddonini tanlaydi.

**When** material_taminotchi#1 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — I login bilan attach bajarilmaydi. P da inventory sharti qo‘shimcha. Tanlov o‘zgarmagan bo‘lsa rollar on_paddon. Transfer so‘ralganda manba va qabul warehouse yangilanadi. Avvalgi order rezervi va QR saqlanishi lozim. Yangi owner, ombor va on_paddon holatida erkin iste’mol blokini qayta o‘qish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `POST /v1/mobile/preparation/production/paddon-options` · `POST /v1/mobile/preparation/production/paddon-attach` · `POST /v1/mobile/raw-material-paddons/roll-options` · `POST /v1/mobile/raw-material-paddons/roll-attach`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#pack).

Yaqin test — [`verify_batch_packing` · raw_material_paddons.rs:1314](../../../tests/raw_material_paddons.rs#L1314). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-PACK-013

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 tayyorlagan yoki hisobda saqlagan rulonlar mavjud. Batchdagi rulonlar ro‘yxati optionsdan so‘ng o‘zgardi.

**When** tayyorlov_masteri#1 variantlarni o‘qib tanlangan rulonlarni paddonga biriktiradi.

**Then** Stale tanlovni saqlamaslik. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/preparation/production/paddon-options` · `POST /v1/mobile/preparation/production/paddon-attach` · `POST /v1/mobile/raw-material-paddons/roll-options` · `POST /v1/mobile/raw-material-paddons/roll-attach`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#pack).

Aniq dalil — [`verify_batch_packing` · raw_material_paddons.rs:1430](../../../tests/raw_material_paddons.rs#L1430).


## UNPACK

### Xomashyoni to‘liq yoki qisman chiqarish

**Flutter va state** · [`_save` · material_paddon_issue_dialog.dart:177](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/material_paddon_issue_dialog.dart#L177) · [`issueMaterialPaddon` · mobile_api_material_paddons.dart:299](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L299) · [`materialPaddonIssues` · mobile_api_material_paddons.dart:399](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L399)

**Amal va bog‘liq API yo‘llari** · `GET /v1/mobile/raw-material-paddons/issues` · `POST /v1/mobile/raw-material-paddons/issues`

**Router** · [`routes` · core.rs:33](../../../src/http/router/mobile/core.rs#L33)

**Ruxsat** · T uchun preparation.access, P uchun GScale catalog/read yoki yozishda print. P inventar yig‘ishida alohida material.paddon.pack, ko‘chirishda inventory.movement.manage. O‘z role, ref, haqiqiy warehouse va tegishli item scope kerak.  State yo‘nalishi faqat P. Ochiq birlikda expected_open_kg va open_unit_no kerak.

**ERP, domen va saqlash** · [`paddon_actor` · paddons.rs:9](../../../src/http/handlers/preparation/paddons.rs#L9) · [`inventory_paddon_actor` · paddons.rs:60](../../../src/http/handlers/preparation/paddons.rs#L60) · [`scoped_paddon` · paddons.rs:357](../../../src/db/postgres_preparation/paddons.rs#L357) · [`issue_raw_material_paddon` · issues.rs:123](../../../src/db/postgres_preparation/paddons/issues.rs#L123) · [`issue_raw_material_paddon` · issues.rs:150](../../../src/db/postgres_preparation/paddons/issues.rs#L150) · [`weigh_paddon_unit` · issues.rs:465](../../../src/db/postgres_preparation/paddons/issues.rs#L465) · [`issue_raw_material_paddon` · paddons.rs:217](../../../src/http/handlers/preparation/paddons.rs#L217) · [`quantities` · issues.rs:42](../../../src/db/postgres_preparation/paddons/issues.rs#L42) · [`issue_raw_material_paddon` · issues.rs:109](../../../src/db/postgres_preparation/paddons/issues.rs#L109) · [`issue_raw_material_paddon` · issues.rs:185](../../../src/db/postgres_preparation/paddons/issues.rs#L185) · [`weigh_paddon_unit` · issues.rs:434](../../../src/db/postgres_preparation/paddons/issues.rs#L434)

**Yaqin testlar** · [`both_roles_receive_only_their_paddons_and_read_live_stock` · raw_material_paddons.rs:52](../../../tests/raw_material_paddons.rs#L52)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-UNPACK-001](../operations/12-paddon.md#cr-unpack-001) | P1 → P1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-UNPACK-002](../operations/12-paddon.md#cr-unpack-002) | T1 → T1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-UNPACK-003](../operations/12-paddon.md#cr-unpack-003) | P1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNPACK-004](../operations/12-paddon.md#cr-unpack-004) | T1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNPACK-005](../operations/12-paddon.md#cr-unpack-005) | P1 → P2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNPACK-006](../operations/12-paddon.md#cr-unpack-006) | T1 → T2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNPACK-007](../operations/12-paddon.md#cr-unpack-007) | T1 → T1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNPACK-008](../operations/12-paddon.md#cr-unpack-008) | P1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNPACK-009](../operations/12-paddon.md#cr-unpack-009) | P1 → T1 | UNKNOWN | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-UNPACK-010](../operations/12-paddon.md#cr-unpack-010) | P1 → T1 → P1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |
| [CR-UNPACK-011](../operations/12-paddon.md#cr-unpack-011) | T1 → P1 → T1 | UNKNOWN | DENIED | UNKNOWN | UNKNOWN | NOT_COVERED |

#### CR-UNPACK-001

**material_taminotchi#1 → material_taminotchi#1** · P0 · COVERED

**Given** material_taminotchi#1 ga tegishli fizik birlik paddonda turibdi. 25 kg dan 10 kg ajratilib, 15 kg qoldi. Ikki bir xil parallel request.

**When** material_taminotchi#1 bir yoki bir necha birlik uchun chiqim qiladi.

**Then** Bitta natija, 15 kg ochiq birlik, jami event delta 25 kg, adjustment 0. Paddon qulfi ostida oldingi og‘irlik, bo‘linish va transfer holati tekshiriladi. Qoldiq bo‘lsa ochiq birlik, to‘liq bo‘lsa available yoki transfer va issue tarixi. Oluvchi transfer holatini tekshiradi. Keyingi chiqim yangi qoldiq bilan ishlaydi.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `GET /v1/mobile/raw-material-paddons/issues` · `POST /v1/mobile/raw-material-paddons/issues`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#unpack).

Aniq dalil — [`verify_partial_and_transfer` · raw_material_paddons.rs:1586](../../../tests/raw_material_paddons.rs#L1586).

#### CR-UNPACK-002

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · COVERED

**Given** tayyorlov_masteri#1 ga tegishli fizik birlik paddonda turibdi. Ko‘chirilgan tayyor rulon to‘liq yechiladi.

**When** tayyorlov_masteri#1 bir yoki bir necha birlik uchun chiqim qiladi.

**Then** Avvalgi QR, order rezervi va qabul qiluvchi ombor qoladi. Paddon qulfi ostida oldingi og‘irlik, bo‘linish va transfer holati tekshiriladi. Qoldiq bo‘lsa ochiq birlik, to‘liq bo‘lsa available yoki transfer va issue tarixi. Oluvchi transfer holatini tekshiradi. Keyingi chiqim yangi qoldiq bilan ishlaydi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `GET /v1/mobile/raw-material-paddons/issues` · `POST /v1/mobile/raw-material-paddons/issues`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#unpack).

Aniq dalil — [`verify_cross_warehouse_packing` · raw_material_paddons.rs:1111](../../../tests/raw_material_paddons.rs#L1111).

#### CR-UNPACK-003

**material_taminotchi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 ga tegishli fizik birlik paddonda turibdi. Bir warehouse yoki oldingi release kodi boshqa shaxsga tegishli.

**When** tayyorlov_masteri#1 bir yoki bir necha birlik uchun chiqim qiladi.

**Then** scoped_paddon owner_role va owner_ref ni tekshiradi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-paddons/issues` · `POST /v1/mobile/raw-material-paddons/issues`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unpack).

Yaqin test — [`both_roles_receive_only_their_paddons_and_read_live_stock` · raw_material_paddons.rs:52](../../../tests/raw_material_paddons.rs#L52).

#### CR-UNPACK-004

**tayyorlov_masteri#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 ga tegishli fizik birlik paddonda turibdi. Bir warehouse yoki oldingi release kodi boshqa shaxsga tegishli.

**When** material_taminotchi#1 bir yoki bir necha birlik uchun chiqim qiladi.

**Then** scoped_paddon owner_role va owner_ref ni tekshiradi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-paddons/issues` · `POST /v1/mobile/raw-material-paddons/issues`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unpack).

Yaqin test — [`both_roles_receive_only_their_paddons_and_read_live_stock` · raw_material_paddons.rs:52](../../../tests/raw_material_paddons.rs#L52).

#### CR-UNPACK-005

**material_taminotchi#1 → material_taminotchi#2** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 ga tegishli fizik birlik paddonda turibdi. Bir warehouse yoki oldingi release kodi boshqa shaxsga tegishli.

**When** material_taminotchi#2 bir yoki bir necha birlik uchun chiqim qiladi.

**Then** scoped_paddon owner_role va owner_ref ni tekshiradi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P2 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-paddons/issues` · `POST /v1/mobile/raw-material-paddons/issues`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unpack).

Yaqin test — [`both_roles_receive_only_their_paddons_and_read_live_stock` · raw_material_paddons.rs:52](../../../tests/raw_material_paddons.rs#L52).

#### CR-UNPACK-006

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 ga tegishli fizik birlik paddonda turibdi. Bir warehouse yoki oldingi release kodi boshqa shaxsga tegishli.

**When** tayyorlov_masteri#2 bir yoki bir necha birlik uchun chiqim qiladi.

**Then** scoped_paddon owner_role va owner_ref ni tekshiradi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-paddons/issues` · `POST /v1/mobile/raw-material-paddons/issues`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unpack).

Yaqin test — [`both_roles_receive_only_their_paddons_and_read_live_stock` · raw_material_paddons.rs:52](../../../tests/raw_material_paddons.rs#L52).

#### CR-UNPACK-007

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 ga tegishli fizik birlik paddonda turibdi. Ochiq qoldiq eskirgan yoki oldingi request_id bilan qiymatlar boshqacha.

**When** tayyorlov_masteri#1 bir yoki bir necha birlik uchun chiqim qiladi.

**Then** Yana chiqim qilinmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-paddons/issues` · `POST /v1/mobile/raw-material-paddons/issues`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unpack).

Yaqin test — [`verify_partial_and_transfer` · raw_material_paddons.rs:1659](../../../tests/raw_material_paddons.rs#L1659).

#### CR-UNPACK-008

**material_taminotchi#1 → material_taminotchi#1** · P0 · PARTIALLY_COVERED

**Given** material_taminotchi#1 ga tegishli fizik birlik paddonda turibdi. Ochiq qoldiq eskirgan yoki oldingi request_id bilan qiymatlar boshqacha.

**When** material_taminotchi#1 bir yoki bir necha birlik uchun chiqim qiladi.

**Then** Yana chiqim qilinmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-paddons/issues` · `POST /v1/mobile/raw-material-paddons/issues`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#unpack).

Yaqin test — [`verify_partial_and_transfer` · raw_material_paddons.rs:1659](../../../tests/raw_material_paddons.rs#L1659).

#### CR-UNPACK-009

**material_taminotchi#1 → tayyorlov_masteri#1** · P0 · PARTIALLY_COVERED · [Q49](../open-questions/README.md#q49)

**Given** material_taminotchi#1 ga tegishli fizik birlik paddonda turibdi. P qisman chiqarib T omboriga transfer qildi.

**When** tayyorlov_masteri#1 o‘ziga kelgan transferni qabul qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Transfer qabulini foydalanuvchi vakolati va statusi belgilaydi. Receipt transferga bog‘lanadi. P dagi qolgan birlik egasi saqlanadi. Oluvchi transfer holatini tekshiradi. Keyingi chiqim yangi qoldiq bilan ishlaydi.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** shart bajarilsa custody faqat tasdiqlangan ombor harakatida o‘zgaradi.

**So‘rov** · `GET /v1/mobile/raw-material-paddons/issues` · `POST /v1/mobile/raw-material-paddons/issues`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unpack).

Yaqin test — [`verify_seriyo_workflow` · raw_material_paddons.rs:689](../../../tests/raw_material_paddons.rs#L689) · [`verify_partial_and_transfer` · raw_material_paddons.rs:1586](../../../tests/raw_material_paddons.rs#L1586).

#### CR-UNPACK-010

**material_taminotchi#1 → tayyorlov_masteri#1 → material_taminotchi#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** material_taminotchi#1 ga tegishli fizik birlik paddonda turibdi. Birinchi so‘rovdan keyin transfer qabul qilindi, eski expected_open_kg bilan yangi kalit ishlatilmoqda.

**When** material_taminotchi#1 bir yoki bir necha birlik uchun chiqim qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Eski qoldiq qiymatida qayta yozish rad etilishi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-paddons/issues` · `POST /v1/mobile/raw-material-paddons/issues`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unpack).

Yaqin test — [`verify_partial_and_transfer` · raw_material_paddons.rs:1586](../../../tests/raw_material_paddons.rs#L1586). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.

#### CR-UNPACK-011

**tayyorlov_masteri#1 → material_taminotchi#1 → tayyorlov_masteri#1** · P0 · NOT_COVERED · [Q49](../open-questions/README.md#q49)

**Given** tayyorlov_masteri#1 ga tegishli fizik birlik paddonda turibdi. Birinchi so‘rovdan keyin transfer qabul qilindi, eski expected_open_kg bilan yangi kalit ishlatilmoqda.

**When** tayyorlov_masteri#1 bir yoki bir necha birlik uchun chiqim qiladi.

**Then** Biznes qarori ochiq (Q49). Tekshiriladigan kod natijasi — Eski qoldiq qiymatida qayta yozish rad etilishi kerak. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** asl custody va holat · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `GET /v1/mobile/raw-material-paddons/issues` · `POST /v1/mobile/raw-material-paddons/issues`

**Talab asosi** · Ochiq qaror Q49. Koddagi natija talab sifatida olinmadi. [Yo‘l va funksiyalar](#unpack).

Yaqin test — [`verify_partial_and_transfer` · raw_material_paddons.rs:1586](../../../tests/raw_material_paddons.rs#L1586). Ushbu juftlik va holat to‘g‘ridan-to‘g‘ri sinalmagan.


## RAWLABEL

### Paddon chiqimi yorlig‘i va eski tasdiq

**Flutter va state** · [`_print` · material_paddon_details_sheet.dart:599](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/material_paddon_details_sheet.dart#L599) · [`_print` · material_paddon_details_sheet.dart:610](../../../../accord_mobile_v2/lib/src/features/preparation/presentation/material_paddon_details_sheet.dart#L610) · [`trackPaddonLabel` · mobile_api_material_paddons.dart:334](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L334) · [`trackPaddonLabel` · mobile_api_material_paddons.dart:372](../../../../accord_mobile_v2/lib/src/core/api/preparation/mobile_api_material_paddons.dart#L372)

**Amal va bog‘liq API yo‘llari** · `POST /v1/mobile/raw-material-paddons/issues/print`

**Router** · [`routes` · core.rs:37](../../../src/http/router/mobile/core.rs#L37)

**Ruxsat** · T uchun preparation.access, P uchun GScale catalog/read yoki yozishda print. P inventar yig‘ishida alohida material.paddon.pack, ko‘chirishda inventory.movement.manage. O‘z role, ref, haqiqiy warehouse va tegishli item scope kerak.  Issue ga tegishli barcode, source split emas, aktiv attempt va oldingi attempt solishtiriladi.

**ERP, domen va saqlash** · [`paddon_actor` · paddons.rs:9](../../../src/http/handlers/preparation/paddons.rs#L9) · [`inventory_paddon_actor` · paddons.rs:60](../../../src/http/handlers/preparation/paddons.rs#L60) · [`scoped_paddon` · paddons.rs:357](../../../src/db/postgres_preparation/paddons.rs#L357) · [`track_paddon_print` · printing.rs:34](../../../src/db/postgres_preparation/paddons/printing.rs#L34) · [`track_paddon_print` · paddons.rs:258](../../../src/http/handlers/preparation/paddons.rs#L258) · [`track_paddon_print` · printing.rs:22](../../../src/db/postgres_preparation/paddons/printing.rs#L22) · [`track_paddon_print` · printing.rs:60](../../../src/db/postgres_preparation/paddons/printing.rs#L60)

**Yaqin testlar** · [`verify_partial_and_transfer` · raw_material_paddons.rs:1616](../../../tests/raw_material_paddons.rs#L1616) · [`both_roles_receive_only_their_paddons_and_read_live_stock` · raw_material_paddons.rs:52](../../../tests/raw_material_paddons.rs#L52)

**Talab manbasi** · Har bir ID ostida mustaqil dalil darajasi yoki ochiq savol ko‘rsatilgan.

**Obyektlar** · paddon va tarkib, QR, creator, seal, kg, receipt va custody.

**Chegara** · Birinchi shaxs bu amal uchun boshlang‘ich obyektni shu yo‘l bilan yaratmaydi yoki ikkinchi shaxs bu jarayonga kirmaydi.

| ID | Ketma-ketlik | Talab | Kod | Test | Amalda | Qamrov |
|---|---|---|---|---|---|---|
| [CR-RAWLABEL-001](../operations/12-paddon.md#cr-rawlabel-001) | P1 → P1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |
| [CR-RAWLABEL-002](../operations/12-paddon.md#cr-rawlabel-002) | P1 → P1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-RAWLABEL-003](../operations/12-paddon.md#cr-rawlabel-003) | P1 → T1 | DENIED | DENIED | DENIED | UNKNOWN | COVERED |
| [CR-RAWLABEL-004](../operations/12-paddon.md#cr-rawlabel-004) | T1 → P1 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-RAWLABEL-005](../operations/12-paddon.md#cr-rawlabel-005) | T1 → T2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-RAWLABEL-006](../operations/12-paddon.md#cr-rawlabel-006) | P1 → P2 | DENIED | DENIED | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-RAWLABEL-007](../operations/12-paddon.md#cr-rawlabel-007) | T1 → T1 | CONDITIONAL | CONDITIONAL | UNKNOWN | UNKNOWN | PARTIALLY_COVERED |
| [CR-RAWLABEL-008](../operations/12-paddon.md#cr-rawlabel-008) | P1 → T1 → P1 | ALLOWED | ALLOWED | ALLOWED | UNKNOWN | COVERED |

#### CR-RAWLABEL-001

**material_taminotchi#1 → material_taminotchi#1** · P1 · COVERED

**Given** material_taminotchi#1 ning issue qilingan birligi yorliq kutmoqda. To‘g‘ri attempt.

**When** material_taminotchi#1 start dan so‘ng ayni attemptni confirm qiladi.

**Then** Oldin false, tasdiqdan so‘ng true. issue_id va barcode bo‘yicha qulf. Faqat dolzarb urinish printed=true. Stockga yangi kirim yo‘q. Tarixdan chop holati qayta o‘qiladi. Qurilma qog‘ozi mustaqil tekshiruv.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal P1.

**So‘rov** · `POST /v1/mobile/raw-material-paddons/issues/print`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#rawlabel).

Aniq dalil — [`verify_partial_and_transfer` · raw_material_paddons.rs:1636](../../../tests/raw_material_paddons.rs#L1636).

#### CR-RAWLABEL-002

**material_taminotchi#1 → material_taminotchi#1** · P1 · COVERED

**Given** material_taminotchi#1 ning issue qilingan birligi yorliq kutmoqda. Boshqa qurilma yangi attempt ochgan. Eski confirm.

**When** material_taminotchi#1 start dan so‘ng ayni attemptni confirm qiladi.

**Then** Yangi urinishga tasdiq o‘tmaydi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-paddons/issues/print`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#rawlabel).

Aniq dalil — [`verify_partial_and_transfer` · raw_material_paddons.rs:1655](../../../tests/raw_material_paddons.rs#L1655).

#### CR-RAWLABEL-003

**material_taminotchi#1 → tayyorlov_masteri#1** · P1 · COVERED

**Given** material_taminotchi#1 ning issue qilingan birligi yorliq kutmoqda. Boshqa rol bir xil issue va barcode bilan start qiladi.

**When** tayyorlov_masteri#1 start dan so‘ng ayni attemptni confirm qiladi.

**Then** Forbidden. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-paddons/issues/print`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#rawlabel).

Aniq dalil — [`verify_partial_and_transfer` · raw_material_paddons.rs:1616](../../../tests/raw_material_paddons.rs#L1616).

#### CR-RAWLABEL-004

**tayyorlov_masteri#1 → material_taminotchi#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 ning issue qilingan birligi yorliq kutmoqda. Yot owner yoki ombor.

**When** material_taminotchi#1 start dan so‘ng ayni attemptni confirm qiladi.

**Then** Egalik qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-paddons/issues/print`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#rawlabel).

Yaqin test — [`verify_partial_and_transfer` · raw_material_paddons.rs:1616](../../../tests/raw_material_paddons.rs#L1616).

#### CR-RAWLABEL-005

**tayyorlov_masteri#1 → tayyorlov_masteri#2** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 ning issue qilingan birligi yorliq kutmoqda. Yot owner yoki ombor.

**When** tayyorlov_masteri#2 start dan so‘ng ayni attemptni confirm qiladi.

**Then** Egalik qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** T2 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-paddons/issues/print`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#rawlabel).

Yaqin test — [`verify_partial_and_transfer` · raw_material_paddons.rs:1616](../../../tests/raw_material_paddons.rs#L1616).

#### CR-RAWLABEL-006

**material_taminotchi#1 → material_taminotchi#2** · P1 · PARTIALLY_COVERED

**Given** material_taminotchi#1 ning issue qilingan birligi yorliq kutmoqda. Yot owner yoki ombor.

**When** material_taminotchi#2 start dan so‘ng ayni attemptni confirm qiladi.

**Then** Egalik qayta tekshiriladi. Oxirgi so‘rov rad. Undan oldin saqlangan amallar qoladi. Rad sababli egalik, miqdor, sarf yoki ijro tarixi o‘zgarmasin. Obyektni qayta o‘qish va dastlabki ruxsatli amalni tekshirish.

**Amal ijrochisi** P2 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** oxirgi urinishdan oldingi holat saqlanadi.

**So‘rov** · `POST /v1/mobile/raw-material-paddons/issues/print`

**Talab asosi** · Salbiy tekshiruv. Buzilgan shart bo‘yicha ruxsat, holat yoki yaxlitlik chegarasi. Maxsus istisno tasdiqlanmagan. [Yo‘l va funksiyalar](#rawlabel).

Yaqin test — [`verify_partial_and_transfer` · raw_material_paddons.rs:1616](../../../tests/raw_material_paddons.rs#L1616).

#### CR-RAWLABEL-007

**tayyorlov_masteri#1 → tayyorlov_masteri#1** · P1 · PARTIALLY_COVERED

**Given** tayyorlov_masteri#1 ning issue qilingan birligi yorliq kutmoqda. O‘z issue, amaldagi ruxsat va tasdiq.

**When** tayyorlov_masteri#1 start dan so‘ng ayni attemptni confirm qiladi.

**Then** Split bo‘yicha berilgan issue alohida endpoint talab qiladi. issue_id va barcode bo‘yicha qulf. Faqat dolzarb urinish printed=true. Stockga yangi kirim yo‘q. Tarixdan chop holati qayta o‘qiladi. Qurilma qog‘ozi mustaqil tekshiruv.

**Amal ijrochisi** T1 · **Avval** oldingi yozuv yoki obyekt T1 · **Keyin** shart bajarilsa asl yozuv tarixi saqlanadi, joriy amal T1.

**So‘rov** · `POST /v1/mobile/raw-material-paddons/issues/print`

**Talab asosi** · Yaqin testdagi shu profilning asosiy sharti. Qo‘shimcha bosqich alohida sinov talab qiladi. [Yo‘l va funksiyalar](#rawlabel).

Yaqin test — [`verify_partial_and_transfer` · raw_material_paddons.rs:1636](../../../tests/raw_material_paddons.rs#L1636).

#### CR-RAWLABEL-008

**material_taminotchi#1 → tayyorlov_masteri#1 → material_taminotchi#1** · P1 · COVERED

**Given** material_taminotchi#1 ning issue qilingan birligi yorliq kutmoqda. T1 ning yot issue urinishidan so‘ng P1 hali o‘z holatida.

**When** material_taminotchi#1 start dan so‘ng ayni attemptni confirm qiladi.

**Then** Yot urinish P1 ning lockini egallamagan. issue_id va barcode bo‘yicha qulf. Faqat dolzarb urinish printed=true. Stockga yangi kirim yo‘q. Tarixdan chop holati qayta o‘qiladi. Qurilma qog‘ozi mustaqil tekshiruv.

**Amal ijrochisi** P1 · **Avval** oldingi yozuv yoki obyekt P1 · **Keyin** asl yozuv tarixi saqlanadi, joriy amal P1.

**So‘rov** · `POST /v1/mobile/raw-material-paddons/issues/print`

**Talab asosi** · Shu kesimdagi test talabi. Biznes egasining alohida tasdig‘i qayd etilmagan. [Yo‘l va funksiyalar](#rawlabel).

Aniq dalil — [`verify_partial_and_transfer` · raw_material_paddons.rs:1616](../../../tests/raw_material_paddons.rs#L1616).
