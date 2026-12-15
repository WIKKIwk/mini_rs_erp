# ERP ruxsat zanjiri

Barcha fayllar Mini RS ERP ildiziga nisbatan. Aniq commit va atamalar [asosiy sahifada](../README.md). Doimiy ma’lumotlar o‘qilmadi. DB cheklovlari migratsiya, query va store kodidan olingan.

## Identifikatsiya va endpoint

1. `src/core/auth/service/login.rs:7–99,203` (login, authenticate, infer_role), `src/core/auth/service/worker_login.rs:8–177` va `src/http/handlers/auth.rs:26–145` principalni yaratadi. Loginning ayrim rollar uchun zarur kodlari [shu jadvalda](../roles/README.md). `LoginResponse` tuzilishi `src/core/auth/models.rs:58–73`. `capabilities` profilga qo‘shni, assigned maydonlar bo‘sh bo‘lsa tashlanadi. `/me` → Principal (`src/http/handlers/auth.rs:202–210`), `/profile` yangilashda `src/http/handlers/profile.rs:160` qayta hisoblaydi.
2. `src/app/session_security.rs:12–30` validatorni ulaydi. `AdminService::principal_is_active` (`src/core/admin/service/roles.rs:7–10`) ref bo‘yicha blocked va removed holatlarini inkor qiladi. `principal_has_capability` va `principal_capability_codes` (:113–190) ichida inactive, lookup xatosi yoki tayyorlov ishchisi → false / bo‘sh. Mavjud assignment noma’lum rolga qarasa `LookupFailed`, defaultga tushmaydi (:247–260).
3. `src/http/router/mobile.rs:14–37` → `live_auth::authenticate` → `brigader::enforce_scope` → `sales::enforce_scope` → handler. Oddiy HTTP da bu qatlam haqiqiy token topilganda rol doirasini cheklaydi. Xususiy handler ham principal olishi kerak. `src/http/handlers/admin/system/auth.rs:3–74` bearer va session, so‘ng bitta yoki OR. `authorize_any_capability_or_werka` Werka uchun alohida tarmoq. Keyingi `require_capability` oldingi shartga AND. Umumiy admin yordamchisidagina brigader istisnosi ishlaydi.
4. `src/http/router/mobile/brigader.rs:16–164` brigaderning prefix va method ro‘yxati, tayyorlov ishchisining aniq GET/POST yo‘llari (ijobiy ID), rezka masterda qo‘shimcha `rezka.master.access`. `src/http/router/mobile/rezka_master.rs:28–140` uning ro‘yxati. `src/http/router/mobile/sales.rs:13–130` rejalash va operatsion yozuvni ajratadi. Scope dan o‘tish handlerdan o‘tishni kafolatlamaydi.
5. Xususiy live yo‘llari `src/http/router/mobile/live_auth.rs:23–58,72–159` dagi ticket, scope, session va `LiveSession::protect` orqali qayta tekshiriladi. Oddiy middleware LiveSession bo‘lsa keyingi bosqichga o‘tadi. `role_allows` faqat sales, brigader va rezka uchun alohida tarmoq beradi. Ticket olish POST ham oddiy rol filtridan o‘tadi. WS oqimi, offline huquqlar va eski sessiyalar alohida sinov qilinmadi.

## Paket yaratish, o‘zgartirish, bekor qilish

| Amal | Guard va natija | Manba |
| --- | --- | --- |
| GET capabilities, roles, role-assignments | Har biri `role.capability.read`. Roles va assignmentda dastlab read OR manage, keyin read | `src/http/handlers/admin/system/roles.rs:3–42,59–86` |
| PUT roles | `role.capability.manage`. ID trim + lowercase, ruxsatlar trim, dedupe, katalog tartibi. Bo‘sh, noma’lum kod, noto‘g‘ri ID rad. Custom `base_role=None` | `src/http/handlers/admin/system/roles.rs:43–53`, `src/core/authz/normalize.rs:12–62` |
| PUT role-assignments | Manage yoki brigader uchun avval read OR manage, so‘ng brigader.access va target tekshiruvlari. Admin principal va rezerv reflar yopiq. Xodim system roli yoki brigader katalogining qism to‘plami bo‘lgan custom paket | `src/http/handlers/admin/system/roles.rs:87–132`, `src/http/handlers/admin/system_users.rs:184–197` |
| Scope saqlash | Native system base mos, aparatchida base yo‘q. Material tizim rolida kamida bir item group va mahalliy ref. Canonical uskuna ID, takrorlar olib tashlanadi. Guruh avlodlari alohida yoyiladi | `src/core/authz/normalize.rs:64–99,147–178`, `src/core/admin/service/roles.rs:225–245,283–349` |
| Olib tashlash | Shu kalit bo‘yicha PUT almashtiradi. Worker DELETE dependency va tasdiqdan keyin session va assignmentni o‘chiradi. Alohida DELETE roles / role-assignments yo‘q. Paket olib tashlanganda faol principal uchun katalogga qaytish va defaultlarni ham hisoblash kerak | `src/http/handlers/admin/workers.rs:75–168`, `src/core/admin/service/roles.rs:62–87,137–142` |

`src/app_parts/build_admin_service.rs:16` → `src/store/role_store.rs:35–88,90–145` JSON faylli RoleDefinitionStore. Kalit yagona, parallel saqlash Mutex bilan. `src/core/authz/store.rs` xotiradagi variant. PostgreSQL ishlab chiqarish operatsiyalariga oid predicate va transactionlar modul bo‘yicha ko‘rsatilgan. `migrations/postgres` ichidagi `ROW LEVEL SECURITY` va `CREATE POLICY` qidiruvida rolga asoslangan policy topilmadi. Ishchi bazaning joriy konfiguratsiyasi haqida xulosa qilinmadi.

### Tekshiruv dalili

`src/core/authz_tests.rs`, `src/http/router/mobile/brigader.rs:166–256`, `src/http/router/mobile/sales.rs:132–171` ichidagi 15 ta mavjud test tanasi vaqtinchalik Rust muhitida ishlatildi. `src/http/admin_route_tests/auth_roles.rs:60,103,164,199,382,465` va `src/http/admin_route_tests/brigader_permissions.rs:147,215` HTTP testlari manbadan o‘qildi. Natijalar [test jadvalida](../test-coverage/README.md).

## Endpointlar reyestri

[Endpointlar](endpoints.csv) · [Doiradan tashqaridagi yo‘llar](out-of-scope.csv) · [Amallar](../end-to-end/actions.csv) · [Formulalar](../permissions/aliases.md)

`src/http/router/mobile.rs`, `src/http/router/mobile/` va `src/http/handlers/waste.rs` bo‘yicha 470 ta route–handler bog‘lanishi ajratildi. `any` bo‘lganda handlerning Method tarmoqlari va delegatsiya qilingan chaqiriq tekshirildi. Alohida HTTP usuli va shablon bitta endpoint sanaldi. HEAD va OPTIONS avtomatik varianti, query qiymati, ID qiymati yoki POST ichidagi har bir komanda yangi endpoint sifatida sanalmadi. GET ichidagi WebSocket ulanishi va uning POST ticketi alohida.

331 manzilda **429** ta tegishli endpoint bor. GET 186, POST 163, PUT 44, PATCH 18, DELETE 18. Shundan 402 tasiga faol UI yo‘li, 410 tasiga V2 so‘rov yordamchisi bog‘landi. Tashqaridagi 126 ta yozuvda `any` turib qolsa, boshqa sohaning qo‘llaydigan usullari ajratilmagan. Bu yozuvlar umumiy songa qo‘shilmaydi.

B/R/S/I scope ustunlarida faol, tegishli tizim paketiga ega principal uchun yo‘l va HTTP usuli filtri ko‘rsatilgan. `1` keyingi guardga o‘tishni bildiradi. S uchun bu ustun faqat router inventari. S va L bo‘yicha matritsa umumiy amallar bilan cheklangan. Live uchun GET shartiga oldindan olingan haqiqiy ticket kerak. ID parametrida namuna musbat qiymat. Bitta endpointdagi shartlar `•` bilan ajratilgan. Tegishli X qatoriga qarab variantni tanlang. Shartlarni mexanik OR bilan birlashtirmang.
