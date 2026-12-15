# Manba dalillari

ERP `3419a1200b57a00a8890892e59042d25c9753c58` · V2 `23d3404308e5d666e50a5a6733ccb436229fb366`. [Manbalar](../decision-tables/evidence.md) · [Indeks](../INDEX.md)

T vaqti va ssenariy bir xil dalilni qayta ishlatishi mumkin. Test havolasi yonma-yon holatni ham ko‘rsatadi. Bevosita lifecycle testlari qamrovi [15-bosqichda](../PROGRESS.md) ajratilishi kerak. Bu havolalar test ishga tushirilganini bildirmaydi. Barcha yo‘llar ko‘rsatilgan repo ildizidan.

## E01

**ERP · `AuthService::login, authenticate, infer_role`** · `src/core/auth/service/login.rs:7-99,203-239`

Telefon normallanadi. Bitta raqam bo‘yicha kirish tartiblanadi. Avval built-in admin, keyin koddan rol aniqlanib tegishli identifikatsiya ishlaydi. Kod o‘zgarsa yangi login bu tanlovni qayta bajaradi.

Test yoki chegara · src/core/auth/service_tests.rs:38,101,113,136,154,179

## E02

**ERP · `login_preparation_worker, login_aparatchi, login_system_user_by_role, login_worker_by_role`** · `src/core/auth/service/worker_login.rs:8-174`

Tayyorlov ishchisi alohida credential va worker ID bilan kiradi. Aparatchi worker, so‘ng customer party orqali izlanadi. System userda rol, telefon va holat filtri bor. Blocked yoki removed nomzod tashlanadi.

Test yoki chegara · src/core/auth/service_tests.rs:38,333

## E03

**ERP · `LoginThrottle::for_phone, Attempts::check, record_failure, reset`** · `src/core/auth/service/throttle.rs:9-74`

Login urinishlari bir jarayon xotirasida. 60 soniya oynasi, 5 xato va 10 000 raqam chegarasi. Muvaffaqiyat urinishni tozalaydi.

Test yoki chegara · src/core/auth/service/throttle.rs:81,96,117

## E04

**ERP · `login`** · `src/http/handlers/auth.rs:16-147`

Login profilni yangilaydi. To‘qqiz rol uchun alohida kirish kodi kerak. Grant, apparat, yorliq, tovar guruhi va omborlar yig‘iladi. Token yaratilgach tayyorlov ishchisi qayta tekshiriladi, mos kelmasa token o‘chiriladi.

Test yoki chegara · src/core/auth/service_tests.rs:38 · xizmat darajasi

## E05

**ERP · `logout, me, bearer_token`** · `src/http/handlers/auth.rs:183-224`

Logout berilgan token yozuvini o‘chiradi. Me principalni yangilab shu sessiyani update qiladi, to‘liq grantlarni qaytarmaydi.

Test yoki chegara · src/core/session/manager.rs:283,359

## E06

**ERP · `profile, avatar_upload, profile_payload`** · `src/http/handlers/profile.rs:29-75,144-200`

Profil GET, nickname PUT va rasm amali sessiyani yangilaydi. Payload uchun huquq va assignmentlar yana olinadi. Ombor xatosi update dan keyin ham yuz berishi mumkin.

Test yoki chegara · test/mobile_api_auth_profile_test.dart:55 · mobil iste’molchi

## E07

**ERP · `ProfileService::refresh`** · `src/core/profile/service.rs:46-98`

Ayrim rollarda telefon, profil va avatar didi yangilanadi. Principalning rolini yoki refini yangi rolga ko‘chirmaydi.

Test yoki chegara · src/core/profile/service_tests.rs:141

## E08

**ERP · `mobile auth va profile route ro‘yxati`** · `src/http/router/mobile/core.rs:164-207`

Login, logout, me va profile alohida HTTP manzillar. Ularning javob shakli va token bilan amali turlicha.

Test yoki chegara · test/mobile_api_auth_profile_test.dart:24,55

## M01

**V2 · `main, _runStartupStep`** · `lib/main.dart:26-50,72-81`

Endpoint → saqlangan akkauntlar → sessiya → unread → xavfsizlik → UI. Xato yozib olinadi, keyingi qadam bajariladi.

Test yoki chegara · test/saved_account_runtime_failure_test.dart:55

## M02

**V2 · `AppSession.load, isLoggedIn, restore`** · `lib/src/core/session/state/app_session.dart:22-45,146-230`

Token va ref mavjudligi lokal kirish uchun yetadi. Aktiv metadata va maxfiy yozuvning endpointi mos bo‘lishi shart. Eski saqlash va migratsiya xatosining alohida yo‘li bor.

Test yoki chegara · test/app_session_saved_account_test.dart:11,122

## M03

**V2 · `AppSession.setSession, clear, updateProfile`** · `lib/src/core/session/state/app_session.dart:235-327`

accessRole yoki custom hamda ref kaliti almashuvi yoki forced reset sessiyaga tegishli holatni tozalaydi. updateProfile profilni saqlab revisionni oshiradi. U umumiy resetni chaqirmaydi. clear xotiradan boshlanadi.

Test yoki chegara · test/app_session_saved_account_test.dart:48,81

## M04

**V2 · `MobileApiAuthProfile.login, authenticateAccount, _performLogin, _loginAt`** · `lib/src/core/api/auth/mobile_api_auth_profile.dart:6-150`

Ajratilgan login natijasi token va profil. Umumiy login saqlash, faollashtirish va setSession ni tartiblaydi, mahalliy xatoda avvalgi holatni tiklashga urinadi. Grantlar javobning tashqi maydonidan.

Test yoki chegara · test/mobile_api_saved_accounts_test_helpers_part_01.dart:18,45,97

## M05

**V2 · `MobileApiAuthProfile.profile, _profilePreservingCapabilities, updateNickname, uploadAvatar`** · `lib/src/core/api/auth/mobile_api_auth_profile.dart:262-348`

GET boshida readScope olinadi. Javobda o‘zgarsa qaytarilmaydi. onlyWhenApparatusChanged holatida to‘plam bir xil bo‘lsa yangi profil qaytadi, AppSession ga yozilmaydi. Nom va avatar yo‘llarida bu GET sharti yo‘q.

Test yoki chegara · test/mobile_api_auth_profile_test.dart:55

## M06

**V2 · `SessionProfile.fromJson, toJson, effectiveCapabilities, hasCapability`** · `lib/src/features/shared/models/app_models_declarations_part_06.dart:4-96`

Grantlar berilgan ro‘yxat. Yo‘q yoki null ro‘yxat bo‘sh. Role avtomatik grant yaratmaydi. Apparat ID lar alohida parserdan o‘tadi.

Test yoki chegara · test/mobile_api_auth_profile_test.dart:24

## M07

**V2 · `currentSessionReadScope`** · `lib/src/core/session/session_read_scope.dart:5-22`

Server, role, ref, takrorsiz saralangan capabilities, apparatus, item groups va warehouses. Token, revision, nom, vaqt hamda label kalitga kirmaydi.

Test yoki chegara · test/app_session_saved_account_test.dart:48 · yon holat

## M08

**V2 · `MobileApi.requireToken, _sendAuthorized, _sendStreamedAuthorized, _reauthenticateFromStorage, _performStoredAccountReauthentication`** · `lib/src/core/api/mobile_api.dart:487-615`

401 da umumiy Future orqali saqlangan aktiv akkaunt bilan qayta login qilinadi va muvaffaqiyatdan keyin send bir marta takrorlanadi. 403 buni yoqmaydi. Bu callback berilgan so‘rovlarga tegishli.

Test yoki chegara · test/mobile_api_saved_accounts_test_helpers_part_01.dart:141,182,234,427

## M09

**V2 · `SavedAccountRuntime.initialize, _migrateProductionEndpoint`** · `lib/src/core/session/accounts/saved_account_runtime.dart:29-94`

Metadata va maxfiy yozuvlar yuklanadi. Legacy migratsiyasi va endpoint almashuvi tekshiriladi. Xatoda initialization failure belgilanadi.

Test yoki chegara · test/saved_account_runtime_failure_test.dart:55

## M10

**V2 · `createDefaultAccountSecretStore, PlatformAccountSecretStore, _SharedPreferencesAccountSecretStore`** · `lib/src/core/session/accounts/platform_account_secret_store.dart:6-77`

Android va iOS da platforma kanali. Web va boshqa platformalarda SharedPreferences implementatsiyasi. Qurilma himoyasi darajasi o‘lchanmadi.

Test yoki chegara · test/saved_account_runtime_failure_test.dart:17 · fallback

## M11

**V2 · `_AppEntryScreenState._bootstrap`** · `lib/src/features/auth/presentation/app_entry_screen.dart:35-100`

Profil uchun ikki soniyalik kutish. Xatoda lokal isLoggedIn yana ko‘riladi. Session qolsa homeRoute ga o‘tiladi. Future timeout asosiy operatsiyani bekor qilmaydi.

Test yoki chegara · test/app_entry_saved_accounts_test.dart:36 · yuklanish

## M12

**V2 · `MobileApiAuthProfile.logout, logoutSavedSession`** · `lib/src/core/api/auth/mobile_api_auth_profile.dart:205-260`

Push va sessiyani serverda o‘chirishga urinadi. HTTP status bu yerda tekshirilmaydi. Aktiv akkaunt olib tashlanadi, finally ichida AppSession.clear ishlaydi.

Test yoki chegara · test/mobile_api_saved_accounts_test_helpers_part_01.dart:234 · 401 alohida yo‘l

## M13

**V2 · `SecureAccountStorageChannelBridge.read, write, delete`** · `ios/Runner/SceneDelegate.swift:45-164`

Saqlangan akkaunt siri iOS Keychain kanaliga uzatiladi, yozuv shu qurilma bilan chegaralanadi.

Test yoki chegara · Native muhit bajarilmadi

## M14

**V2 · `SecureAccountStorageChannel.read, write, encrypt, decrypt, getOrCreateKey`** · `android/app/src/main/kotlin/com/example/accord_mobile_v2/SecureAccountStorageChannel.kt:17-125`

Android Keystore kaliti bilan shifrlangan qiymat private preferences ga yuboriladi.

Test yoki chegara · Native muhit bajarilmadi

## M15

**V2 · `LoginScreen, _openPostLoginRoute`** · `lib/src/features/auth/presentation/login_screen__LoginScreenState_methods_01.dart:90-134,140-187`

Yangi akkaunt qo‘shish ajratilgan login va addAndSwitch dan foydalanadi. Oddiy kirish login, push sync, unlock va homeRoute ni ishlatadi. Preview va test rejimi boshqa yo‘l.

Test yoki chegara · test/mobile_api_saved_accounts_test_helpers_part_01.dart:18

## E09

**ERP · `login_werka, login_material_taminotchi`** · `src/core/auth/service/login.rs:101-153`

Omborchi uchun built-in identifikatsiya. Ta’minotchi uchun built-in yoki party tekshiruvi. Bu yerda faqat ishlab chiqarishga tutashuvchi yo‘llari olingan.

Test yoki chegara · src/core/auth/service_tests.rs:233,251,273

## E10

**ERP · `AppState::build, build_auth_service`** · `src/app.rs:283-319,379,476-489`

werka_pool bo‘lsa PostgresAuthStore login state lookup va AdminService.state_port o‘rnini oladi. Tayyorlov ishchisi uchun maxsus PostgreSQL lookup ulanadi. Built-in maxfiy qiymatlarning config fallbacksiz yo‘li shu yerda.

Test yoki chegara · src/core/admin/service/session_security_tests.rs:29 · memory fixture

## E11

**ERP · `PostgresAuthStore::state, put_state, AdminAccessStateLookup`** · `src/db/postgres_auth.rs:248-269,298-312,365-391`

mini_auth_accounts principal_ref bo‘yicha o‘qiladi. Yozuv yo‘q bo‘lsa AdminState::default, ombor xatosi LookupFailed. Hash va access_state transaksiyada saqlanadi.

Test yoki chegara · src/core/admin/service/session_security_tests.rs:69,186 · port nazorati

## E12

**ERP · `build_admin_service, build_session_manager`** · `src/app_parts/build_admin_service.rs:1-18,63-98`

RoleDefinitionStore alohida. PostgreSQL credential ombori ulanganida ham role_store lokal qoladi. Session LMDB yoki JSON. Tanlangan rejimni runtime da o‘qimadik.

Test yoki chegara · src/app_tests.rs:16,26

## E13

**ERP · `local_store_backend_from, session_lmdb_path, build_profile_store, role_store_path`** · `src/app_local_store.rs:20-50,63-78,220-224`

Session va profil store uchun default LMDB. JSON konfiguratsiyasi ham bor. Role store default data/mobile_roles.json, yo‘li sozlanadi.

Test yoki chegara · src/app_tests.rs:16,26

## E14

**ERP · `RoleDefinitionStore, load_if_needed, put_role_definition, put_role_assignment, delete_role_assignment, save`** · `src/store/role_store.rs:16-104,123-151,225-236`

Fayl birinchi o‘qishda yuklanadi. Arc/Mutex dagi ikki map o‘zgarib, so‘ng fayl saqlanadi. Bu funksiyalarda save xatosida eski mapni qaytarish yo‘q. Boshqa instance avtomatik qayta o‘qimaydi.

Test yoki chegara · src/store/role_store.rs:247,272,353,443

## E15

**ERP · `capability_catalog, system_role_definitions, capability_codes_for_role, has_capability`** · `src/core/authz/queries.rs:6-109`

Statik katalogning default roli va alohida tayyorlangan aparatchi system paketi turli kirish shartlaridir.

Test yoki chegara · src/core/authz_tests.rs:32,67,124,140

## E16

**ERP · `normalize_custom_role, normalize_role_assignment, role_assignment_key, system_role_ids`** · `src/core/authz/normalize.rs:12-102,126-170`

Custom ID, nom va katalog kodlari tekshiriladi. Assignment kaliti role va trim qilingan ref. Baza roli, canonical ID, material guruhlari cheklanadi. Bu yerda faol ish so‘ralmaydi.

Test yoki chegara · src/core/authz_tests.rs:86,169,192,209

## E17

**ERP · `AdminService::principal_is_active, all_role_definitions, upsert_role_assignment, principal_assigned_role, principal_assignment`** · `src/core/admin/service/roles.rs:7-87,245-302`

Holat ref bo‘yicha. System ID custom nusxani yashiradi. Exact role/ref ustuvor, faqat aparatchida customer/ref ikkinchi. Assignment bor-u ID topilmasa LookupFailed.

Test yoki chegara · src/http/admin_route_tests/auth_roles.rs:103,164,199,382,465

## E18

**ERP · `principal_has_capability, principal_capability_codes, principal_assigned_apparatus, principal_assigned_item_group_scope`** · `src/core/admin/service/roles.rs:89-232`

Tayyorlov ishchisi kodsiz. Beshta yopiq rolda katalog bilan kesishma. Boshqada explicit paket, assignment bo‘lmasa default. Nofaol va o‘qish xatosida grant false yoki bo‘sh. Brigader workspace uchun alohida shart.

Test yoki chegara · src/core/admin/service/session_security_tests.rs:69,186,225

## E19

**ERP · `capabilities, roles, role_assignments`** · `src/http/handlers/admin/system/roles.rs:3-55,59-133`

Roles PUT ombor inventarini yangilash signali beradi. Assignments PUT queue_action_guard ichida yozib, inventar va production_maps.notify_live yuboradi. Bu joylarda token revoke yoki profil push yo‘q. DELETE qo‘llanmaydi.

Test yoki chegara · src/http/admin_route_tests/auth_roles.rs:103,382

## E20

**ERP · `AppState::rezka_apparatus, principal_assigned_apparatus, show_all_worker_apparatus`** · `src/app.rs:134-177`

Rezka master apparatlari aktiv Cut proyeksiyasidan olinadi. Oddiy aparatchining Cut assignmenti global barcha tablar istisnosini yopadi.

Test yoki chegara · src/http/admin_route_tests/rezka_master.rs:90 · tests/worker_queue_window/worker_list.rs:259,301

## E21

**ERP · `system_users`** · `src/http/handlers/admin/system_users.rs:11-45`

Admin POST/PUT bir xil upsert xizmatiga jo‘natadi. Bu tarmoqda avvalgi principalga revoke chaqirilmaydi.

Test yoki chegara · src/http/admin_route_tests/users_settings.rs:367 · fixture

## E22

**ERP · `SystemUserService::upsert_user, validate_role`** · `src/core/system_users.rs:85-110,139-151`

Mavjud ID yuborilsa saqlanadi. To‘qqiz system roli qabul qilinadi. Aparatchi yoki tayyorlov ishchisini shu ro‘yxat orqali o‘zgartirish tasdiqlanmadi.

Test yoki chegara · src/http/admin_route_tests/users_settings.rs:367 · rol almashuvi qoplanmagan

## E23

**ERP · `PostgresSystemUserStore::users, upsert_user`** · `src/db/postgres_system_user.rs:20-45,69-93`

mini_system_users da bir xil id uchun conflict update role, name, phone va payloadni almashtiradi. mini_auth_accounts va session store ga yozish bu yerda yo‘q.

Test yoki chegara · src/http/admin_route_tests/users_settings.rs:367 · bevosita lifecycle emas

## E24

**ERP · `PostgresPreparationStore::worker_login_profile, preparation_worker_credentials`** · `src/db/postgres_preparation/worker_credentials.rs:52-151,153-178`

Alohida mini_preparation_worker_credentials va mini_workers.active, preparation_only login shartlari.

Test yoki chegara · src/http/admin_route_tests/preparation_orders.rs:303 · faol ishchi

## E25

**ERP · `change_worker_login`** · `src/http/handlers/preparation/worker_login.rs:56-96`

Master telefon, generate yoki disable bilan credentialni o‘zgartiradi. changed qaytsa aynan TayyorlovIshchisi va worker ID sessiyalari o‘chiriladi.

Test yoki chegara · src/http/admin_route_tests/preparation_orders.rs:303 · qo‘shni

## E26

**ERP · `workers, worker_deletion_check`** · `src/http/handlers/admin/workers.rs:147-175,195-358`

DELETE queue lock ostida aloqalar va blokni tekshiradi. 409 bo‘lsa keyingi yozuvlar yo‘q. O‘tsa A sessiyalarini, guruhni, A assignmentni olib tashlab keyin deactivate qiladi.

Test yoki chegara · src/core/session/manager.rs:359 · revoke qismi

## E27

**ERP · `PostgresWorkerStore::workers, deactivate_worker`** · `src/db/postgres_worker.rs:20-42,215-250`

Oddiy worker ma’lumoti alohida mini_workers jadvalida. Faolsizlantirish active bayrog‘ini o‘zgartiradi. U umumiy blocked va removed bilan bir maydon emas.

Test yoki chegara · src/http/admin_route_tests/users_settings.rs:224 · ro‘yxat

## E28

**ERP · `JsonAdminStore::state, put_state`** · `src/store/admin_store/access_ports.rs:5-46`

PostgreSQL state port o‘rnatilmagan yig‘ilishdagi muqobil rolga bog‘liq bo‘lmagan ref holati. Missing ref uchun default.

Test yoki chegara · src/core/admin/service/session_security_tests.rs:29 · muqobil port

## M16

**V2 · `RouteAccess.canOpen, allows`** · `lib/src/app/access/route_access.dart:8-122`

Marshrut so‘ralganda AppSession va rolga xos shart hamda routeCapabilities tekshiriladi. Ochiq ekran bunday chaqiruvni majburiy takrorlamaydi.

Test yoki chegara · test/route_access_test.dart:32,53 · test/app_route_capability_test.dart:12,35,170

## M17

**V2 · `_appRouterOnGenerateRoute`** · `lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart:4-17`

Nomlangan route yaratilayotganda canOpenRoute false bo‘lsa rad ekrani quriladi. Bu oldingi route stackni aylanib chiqmaydi.

Test yoki chegara · test/app_route_capability_test.dart:35,79,96

## M18

**V2 · `_startWorkerLive, _refreshWorkerAssignments, _resumeWorkerLive`** · `lib/src/features/production/presentation/orders/sync/live_state.dart:107-181`

Worker va operator sharti bilan profile onlyWhenApparatusChanged. Scope o‘zgarsa QR/tab, reconcile va sheet qiymati yangilanadi. Xato false, mos scope va cursor bo‘lsa qayta ulanish yo‘li bor.

Test yoki chegara · test/app_session_saved_account_test.dart:48 · metadata qismi

## M19

**V2 · `_handleQueueAction, _syncAdminWarmSession`** · `lib/src/features/production/presentation/orders/production_orders_state.dart:249-258,305-310,1105-1143,1288-1320`

Queue amalida joriy scope olinadi, awaitdan keyin mounted va scope tekshiriladi. Saqlangan detail scope bilan chegaralangan. Bu serverga allaqachon ketgan so‘rovni to‘xtatmaydi.

Test yoki chegara · test/app_route_capability_test.dart:170 · faqat kirish

## E29

**ERP · `Principal, LoginResponse`** · `src/core/auth/models.rs:38-77`

Principal role, ref va foydalanuvchi maydonlarini ushlaydi. LoginResponse ga capabilities va assignmentlar tashqi maydon sifatida qo‘shiladi.

Test yoki chegara · src/core/auth/models.rs:147,165

## E30

**ERP · `protect_sessions, SessionAccessValidator::is_active, revoke_principal_sessions`** · `src/app/session_security.rs:12-59`

Session validator AdminService dan ref holatini oladi. Umumiy revoke ro‘yxatida 15 rol bor. Tayyorlov ishchisining alohida revoke yo‘li E25.

Test yoki chegara · src/core/admin/service/session_security_tests.rs:69,100,142,172,186,200

## E31

**ERP · `AdminService::persist_access_state`** · `src/core/admin/service/session_security.rs:8-31`

Blocked, removed yoki bo‘sh bo‘lmagan boshqa custom_code uchun avval holat yoziladi, keyin revoke. Yozuv commitidan keyin revoker xatosi qaytishi mumkin.

Test yoki chegara · src/core/admin/service/session_security_tests.rs:100,142,172

## E32

**ERP · `SessionManager::create, get, require_active`** · `src/core/session/manager.rs:17-104`

Har bir login uchun yangi bearer va SessionRecord. Digestli RAM hit ham expiry va active shartlarini tekshiradi. Active false bo‘lsa shu role+ref uchun o‘chiradi. Hitda store qayta o‘qilmaydi.

Test yoki chegara · src/core/admin/service/session_security_tests.rs:69,186 · src/core/session/manager.rs:359

## E33

**ERP · `SessionManager::get_by_digest, resolve_ticket, require_unexpired`** · `src/core/session/manager.rs:106-146`

Ticket va digest yo‘li storedan qayta topadi. Expiry va active nazorati bor. Muddati o‘tgan yozuv shartli o‘chirilib cache chiqariladi.

Test yoki chegara · src/core/session/expiry_policy_tests.rs:28,66

## E34

**ERP · `SessionManager::delete, delete_for_principal, update`** · `src/core/session/manager.rs:149-209`

Revoke write lock ostida store va cache dan olib tashlaydi. Update mavjud, aktiv, hali amal qiladigan yozuvni saqlaydi. created_at qoladi, updated_at va expiry yangilanadi.

Test yoki chegara · src/core/session/revocation_tests.rs:63 · src/core/session/manager.rs:283,359

## E35

**ERP · `SessionRecord::new, is_expired`** · `src/core/session/models.rs:7-46`

expires_at ga teng vaqt ham expired. Eski yozuvda expiry yo‘q va TTL sozlangan bo‘lsa expired. Grant yoki apparat nusxasi yo‘q.

Test yoki chegara · src/core/session/expiry_policy_tests.rs:15,28

## E36

**ERP · `AppConfig, session_ttl_seconds`** · `src/config.rs:35-64`

Konfiguratsiya musbat MOBILE_API_SESSION_TTL_HOURS ni oladi. Default 24 × 30 soat. Haqiqiy deployment qiymati olinmadi.

Test yoki chegara · src/config/tests.rs:41

## E37

**ERP · `LmdbSessionStore::get, put, delete, delete_if_expired, delete_for_principal`** · `src/core/session/store/lmdb.rs:58-181,198-266`

Digest va expiry indeksi, eski yozuv migratsiyasi, vaqt bo‘yicha tozalash hamda aniq principalni o‘chirish.

Test yoki chegara · src/core/session/store_tests.rs:10,52,84,130,159

## E38

**ERP · `JsonSessionStore::read, mutate, get_by_digest, delete_if_expired`** · `src/core/session/store/json.rs:27-96,119-187`

Muqobil lokal snapshotdagi o‘qish, yozuv va shartli revoke. SessionManager yuqorisidagi RAM hit boshqa.

Test yoki chegara · src/core/session/store/json.rs:195

## E39

**ERP · `TicketScope::ttl_seconds, issue_ticket, ScopedTicket::verify`** · `src/core/session/scoped_ticket.rs:11-55,77-109`

Live 30 soniya va yo‘l bilan, avatar 300 soniya va nishon/version bilan chegaralangan. Session qolishi shart. Ticket muddati ochiq socketning alohida TTL i emas.

Test yoki chegara · src/core/session/scoped_ticket.rs:126,150

## E40

**ERP · `routes`** · `src/http/router/mobile.rs:14-37`

Kirish tartibi Trace, live_auth, brigader, sales va handler. Ticket olish POST i bilan socket GET i ikki alohida qaror.

Test yoki chegara · src/http/admin_route_tests/sales_permissions.rs:301

## E41

**ERP · `enforce_scope, allows_preparation_cutting, allows`** · `src/http/router/mobile/brigader.rs:16-69,80-159`

Oddiy autentifikatsiyalangan R so‘rovida yo‘l AND RezkaMasterAccess, I uchun alohida ro‘yxat, B uchun yo‘l. Oldin tasdiqlangan LiveSession bilan bu qadam o‘tkaziladi.

Test yoki chegara · src/http/admin_route_tests/rezka_master.rs:90 · src/http/admin_route_tests/preparation_orders.rs:701

## E42

**ERP · `LiveSession::protect, is_private_live_path, issue, authenticate`** · `src/http/router/mobile/live_auth.rs:18-58,72-158`

Sakkiz xususiy live yo‘li. Ticket, bearer yoki vaqtli legacy mosligi. Protect chaqirilganda store digest, role/ref, R granti va endpointga xos predicate tekshiriladi.

Test yoki chegara · src/http/admin_route_tests/sales_permissions.rs:301

## E43

**ERP · `production_map_queue_action`** · `src/http/handlers/admin/production_maps/queue_actions.rs:63-106,144-256`

POST grant va actor tekshiruvi, apparat va navbat biznes cheklovlari. Login nusxasidagi grantlar buyruqqa ishonch sifatida olinmaydi.

Test yoki chegara · src/http/admin_route_tests/rezka_master.rs:90 · src/http/admin_route_tests/paddon_cross_apparatus.rs:195

## E44

**ERP · `allows`** · `src/http/router/mobile/rezka_master.rs:28-140`

Rezka ro‘yxatida profile va auth yo‘llari bor, lekin E41 ularning barchasidan qo‘shimcha rezka.master.access so‘raydi.

Test yoki chegara · src/http/admin_route_tests/rezka_master.rs:90

## E45

**ERP · `WebSocket::send, recv, deny, with_authorization`** · `src/http/ws.rs:138-194,260-288`

Authorization callback bor socketda close dan boshqa har send oldidan tekshiruv. recv kutayotganda saqlangan deadline 20 soniya oralig‘ida. Deny channelni uzadi, xabar sozlangan bo‘lsa terminal xabar va close ga urinadi.

Test yoki chegara · src/http/admin_route_tests/sales_permissions.rs:301 · handshake

## E46

**ERP · `OrderRunSession`** · `src/core/production_map/progress_session/progress.rs:293-306`

Ishda session_id, order_id, stage_node_id, apparatus, status, worker_role, worker_ref, vaqt va payload bor. Bearer yo‘q.

Test yoki chegara · tests/resume_re_pause.rs:389,453,584

## M20

**V2 · `connectPrivateLive, issue, expire, checkSession`** · `lib/src/core/api/mobile_api_private_live.dart:13-137`

Ochilish va eventda token va read scope tekshiruvi. Ikki upgrade urinishi, eskirgan identity yangi akkauntni tozalamasligi uchun guard. Aniqlangan 401 da active va sessiya tozalanadi.

Test yoki chegara · test/private_live_ticket_test.dart:42,72,103,118

## M21

**V2 · `SavedAccount.buildId, normalizeBaseUrl, fromJson, SavedAccountSession`** · `lib/src/core/session/accounts/saved_account_store_declarations_part_01.dart:14-103`

Kalit normallangan origin, role va ref. Profil metadata, login qiymatlari va token alohida. Noto‘g‘ri id qabul qilinmaydi.

Test yoki chegara · test/saved_account_store_test.dart:248

## M22

**V2 · `AccountSwitchController::addAndSwitch, switchTo, logoutCurrent, _switchToUnlocked`** · `lib/src/core/session/accounts/account_switch_controller.dart:58-218`

Joriy id/ref/token bir xil bo‘lsa qaytadi. Boshqa target reauth natijasining canonical ID si solishtiriladi. Aktivlashtirish va rollback, logoutda faqat aktiv yozuv.

Test yoki chegara · test/account_switch_controller_test.dart:18,72,109,149,204,255,303

## M23

**V2 · `createRuntimeAccountSwitchController`** · `lib/src/core/session/accounts/account_switch_runtime.dart:7-30`

Runtime target credential bilan authenticateAccount qiladi. Push, logout va SecurityController hooklari ulanadi.

Test yoki chegara · test/mobile_api_saved_accounts_test_helpers_part_01.dart:45,97

## E47

**ERP · `ProductionMapService::notify_live, snapshot_revision, live_snapshot_shared_with_revision`** · `src/core/production_map/service_parts/resolve_canonical_apparatus.rs:175-203,318-358`

Process revision va epoch. Notify revisionni oshiradi. Bir xil revisionda snapshot qayta ishlatiladi, rebuild vaqtida o‘zgarsa qayta olinadi. Grantga teng emas.

Test yoki chegara · src/http/handlers/admin/production_maps/worker_snapshot.rs:332

## E48

**ERP · `worker_snapshot_shared_with_revision`** · `src/core/production_map/service_worker_snapshot.rs:56-94,145-193`

Normal apparatlar va tarix doirasi bo‘yicha umumiy domain snapshot, aniq revision bilan. Keyingi shaxsiy proyeksiya alohida.

Test yoki chegara · src/http/handlers/admin/production_maps/worker_snapshot.rs:353

## E49

**ERP · `snapshot_unchanged, scope_token, read_for_principal, read_detail`** · `src/http/handlers/admin/production_maps/worker_snapshot.rs:28-89,171-239,260-319`

Role, ref, sorted canonical assignment va show-all dan fingerprint. Bo‘sh assignment 403. Kursor va detailda scope hamda revision qayta tekshiriladi.

Test yoki chegara · src/http/handlers/admin/production_maps/worker_snapshot.rs:332,353 · tests/worker_queue_window/worker_list.rs:259

## E50

**ERP · `StateLiveHub::feed_for_protocol, project, snapshot_patch_for_protocol`** · `src/http/handlers/admin/production_maps/live_hub.rs:10-25,59-185,207-238`

Actor va protokol feedni ajratadi. Umumiy projection va patch shaxsiy overlaydan ajratiladi. 128 feed, 64 projection, 32 patch va 90 soniyalik idle retention.

Test yoki chegara · src/http/handlers/admin/production_maps/live_hub.rs:247,257,291,339

## E51

**ERP · `PreparedDelta::frame, LiveHistory::prune, recover`** · `src/http/handlers/admin/production_maps/live_feed.rs:12-15,68-138`

Delta zanjiri 64 yozuv, 256 KiB va 90 s bilan cheklanadi. Uzluksiz kursor zanjiri kerak.

Test yoki chegara · src/http/handlers/admin/production_maps/live_feed.rs:162,191,203,217

## E52

**ERP · `WindowRequest::key, PageLiveHub::subscribe, current`** · `src/http/handlers/admin/production_maps/page_live.rs:15-17,81-108,184-253`

Role, ref, view, apparat, target, search, length va variant bo‘yicha oyna. Client ID yoki token cache key emas. Tarixning vaqt va bayt chegarasi bor.

Test yoki chegara · src/http/handlers/admin/production_maps/live_feed.rs:203 · delta uchun qo‘shni test

## E53

**ERP · `SupplyTasksHub::feed, read_scope, read_window`** · `src/http/handlers/admin/production_maps/supply_tasks.rs:16-22,97-116,141-232,255-296`

Read_scope active, capability, rol, ref, tur, apparat, qidiruv, limit va assignmentni hisoblaydi. HTTP va live 64 tagacha feed ishlatadi.

Test yoki chegara · test/supply_tasks_warm_store_test.dart · V2 tomon

## M24

**V2 · `AppRuntimeReset.resetSessionScopedState`** · `lib/src/core/session/runtime/app_runtime_reset.dart:26-81`

Template, sequence, worker, inventory, qolip, sahifa, snapshot, chat media/RAM, overview, push store, notification, profil va order rasmi, global imageCache, ayrim legacy kalitlar. Barcha preferences o‘chirilmaydi.

Test yoki chegara · test/account_switch_controller_test.dart:149,303

## M25

**V2 · `runAccountOperation, upsertAuthenticated, sessionFor, updateProfile, remove`** · `lib/src/core/session/accounts/saved_account_store_SavedAccountStore_methods_01.dart:5-141,193-307`

Parallel account operatsiyasi busy xatosi qaytaradi. Metadata va secret rollbacklari bor. Profilning canonical id si tekshiriladi.

Test yoki chegara · test/saved_account_store_test.dart:248,297,331 · test/account_switch_controller_test.dart:204

## M26

**V2 · `ProductionQueueWarmRuntime._synchronize, didChangeAppLifecycleState, dispose`** · `lib/src/core/production/production_queue_warm_runtime.dart:33-125`

Revision listener va lifecycle: tayyorlov, supply, admin, worker, qolip doiralari. Enabled yoki scope almashtirilganda mos store configure yoki reset. Inactive vaqtinchalik deb qoldiriladi.

Test yoki chegara · test/production_queue_warm_runtime_test.dart

## M27

**V2 · `WorkerQueueWarmStore.start, claim, release, reset, _load, _connect`** · `lib/src/core/production/worker_queue_warm_store.dart:89-152,170-225,244-303,354-407`

Read scope, limit va search mos bo‘lishi kerak. Generation va socketGeneration eski ishni ushlaydi. 401/403 tarmog‘i bloklaydi, pause va restart alohida.

Test yoki chegara · test/worker_queue_warm_store_test.dart:84,133,252,267,311

## M28

**V2 · `currentProductionSequenceWarmScope, ProductionSequenceWarmStore.configure, preparePage`** · `lib/src/features/production/state/sequence_warm_store.dart:13-21,177-224,255-311,544-574`

Scope tarkibida endpoint, token, read scope va revision. Yangi scope yoki reset lease, page va stream generationni o‘zgartiradi.

Test yoki chegara · test/admin_sequence_warm_store_test.dart

## M29

**V2 · `PreparationOrdersWarmStore._synchronize, read, forget, reset`** · `lib/src/core/production/preparation_orders_warm_store.dart:20-31,51-85,159-208,308-339`

Read scope va snapshot generation egani belgilaydi. Search, material va micron kalit. Serial eski javoblarni ajratadi. Forget disk elementlarini ham olib tashlaydi.

Test yoki chegara · test/preparation_orders_warm_store_test.dart

## M30

**V2 · `SupplyTasksWarmStore._synchronize, prepare, read, invalidate, reset`** · `lib/src/core/production/supply_tasks_warm_store.dart:12-28,49-116,191-260`

Read scope, revision va token egasi. Kind, apparat, limit va search oynalari, avlod va bekor qilish alohida.

Test yoki chegara · test/supply_tasks_warm_store_test.dart

## M31

**V2 · `ProductionSnapshotStore.read, write, remove, clear`** · `lib/src/core/cache/production_snapshot_store.dart:16-77,84-242,267-289`

Scope va key hash, metadata, checksum, default 7 kun, hajm nazorati. Umumiy va per-key generation, serial I/O. Xato bo‘lgan clear qayta urinmaguncha o‘sha store o‘qilmaydi.

Test yoki chegara · test/production_snapshot_store_test.dart

## M32

**V2 · `FileProductionSnapshotBackend`** · `lib/src/core/cache/production_snapshot_store_native.dart:12-60,108-124`

Native qurilma fayllari. Remote permission o‘zgarishi bu fayllarni mustaqil o‘zgartirmaydi.

Test yoki chegara · test/production_snapshot_store_test.dart · platforma qurilmasi ishlatilmadi

## M33

**V2 · `WebProductionSnapshotBackend`** · `lib/src/core/cache/production_snapshot_store_web.dart:10-27,38-84`

Web SQLite IndexedDB ustida. Kalit yuqoridagi store dan keladi.

Test yoki chegara · test/production_snapshot_store_test.dart · brauzer ishlatilmadi

## M34

**V2 · `_restoreWorkerWarmQueue, _canonicalCacheKey, _canonicalCacheRuntimeScope, _restoreCanonicalQueueCacheOnce`** · `lib/src/features/production/presentation/orders/sync/snapshot_cache.dart:15-88,108-186`

RAM egasi read scope + revision + store generation. Disk egasi read scope, mode, limit, search. Qaytishda generation va scope nazorati.

Test yoki chegara · test/production_persistent_worker_cache_test.dart

## M35

**V2 · `_adminPageCacheScope, _restoreAdminPageCacheFromDisk`** · `lib/src/features/production/presentation/orders/sync/page_cache.dart:4-37,70-115`

RAM account, read scope va revision. Persistent read scope alohida. Diskdan javob kelganda runtime va persistent egalar yana solishtiriladi.

Test yoki chegara · test/admin_production_map_persistent_page_cache_test_part.dart

## M36

**V2 · `ProductionOrderPageCache.open, clear, invalidate, restore, flush`** · `lib/src/features/production/state/order_page_cache.dart:45-98,149-191,282-304,365-449`

Visit serial, RAM 5 daqiqa va disk 7 kun. Joriy sahifa saqlanishi keyingi tashrifdan avval tugamasligi mumkin. Serial va owner himoyasi bor.

Test yoki chegara · test/admin_order_page_cache_test.dart

## M37

**V2 · `_syncAdminWarmSession`** · `lib/src/features/production/presentation/orders/sync/warm_state.dart:17-38,72-108`

Admin warm read scope va warm scope farqlanadi. Yangi ma’lumot doirasida oynalar tozalanadi. Token/revision alohida lease almashadi.

Test yoki chegara · test/admin_production_map_warm_navigation_test_part.dart

## M38

**V2 · `ProductionDataRevision.notify`** · `lib/src/core/production/production_data_revision.dart:5-26`

Bir xil read scope va epoch uchun teng yoki past revision qaytarilmaydi. Bu grant versiyasi emas.

Test yoki chegara · test/worker_queue_warm_store_test.dart:206

## M39

**V2 · `MobileApi._mutationRequest, _httpClient`** · `lib/src/core/api/mobile_api.dart:312-340`

Zone bo‘yicha klient va in-flight snapshotlar, mutatsiyadan oldin ham keyin ham epoch oshadi. Bu boshqa qurilma yoki server o‘zgarishi signali emas.

Test yoki chegara · test/admin_production_map_queue_snapshot_test.dart

## M40

**V2 · `_loadProductionMapQueueSnapshot va reads.putIfAbsent`** · `lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart:4-45`

Key tarkibida endpoint, token, lokal epoch, apparatus, order, filter, cursor va wait bor. To‘liq joriy SessionProfile scope alohida qo‘shilmagan. fresh epochni siljitadi, whenComplete o‘chiradi.

Test yoki chegara · test/admin_production_map_queue_snapshot_test.dart

## M41

**V2 · `_QolipProductsCache, _qolipProductsScope`** · `lib/src/core/api/qolip/mobile_api_qolip_products_cache.dart:6-50,95-165`

Server, token, profil, revision va mutation epoch, in-flight generation. Scope o‘zgarsa fresh request yo‘li.

Test yoki chegara · test/qolip_products_cache_test.dart

## M42

**V2 · `InventoryViewStore._synchronizeScope, reset, _resetAuthorization`** · `lib/src/core/inventory/inventory_view_store.dart:22-52,124-185`

Read scope o‘zgarsa reset. Authorization xatosida yozuvlar tozalanadi va qayta yangilash xabari beriladi.

Test yoki chegara · test/inventory_view_store_test.dart

## M43

**V2 · `UserDirectoryCache.read, save, invalidate`** · `lib/src/features/directory/state/user_directory_cache.dart:5-48`

Global oxirgi snapshot read scope yoki revision mos kelmasa keyingi read da chiqariladi. Invalidate notify qiladi.

Test yoki chegara · test/user_directory_cache_test.dart

## M44

**V2 · `ItemCatalogCache.read, clear`** · `lib/src/features/catalog/state/item_catalog_cache.dart:3-24`

Oxirgi katalog snapshoti boshqa sessionRevision bilan qayta berilmaydi.

Test yoki chegara · test/item_catalog_cache_test.dart

## M45

**V2 · `CalculateOrderTemplateStore.captureScope, isCurrentScope`** · `lib/src/features/production/state/calculate_order_store.dart:37-81`

Read scope asosidagi shablonlar va amallar. Sessiya resetida M24 ham tozalaydi.

Test yoki chegara · Mavjud testlar ro‘yxati bo‘yicha alohida

## M46

**V2 · `ManagementOverviewStore.refreshSummary, refreshActivity, clear`** · `lib/src/features/management/state/management_overview_store.dart:5-89`

Singleton xotirasi reset qilinadi. await dan keyin identity yoki generation nazorati yo‘q, eski javob yana yozilishi mumkin.

Test yoki chegara · Aynan kech qaytish tasdiqlanmagan

## M47

**V2 · `QolipCatalogStore._synchronize, reset`** · `lib/src/core/api/qolip/mobile_api_qolip_catalog_store.dart:12-53,154-194,228-241`

Read scope va test rejimi, oynalar, detallar, qidiruv va generation. Write yoki reset kech kelgan ma’lumotni cheklaydi.

Test yoki chegara · test/qolip_products_cache_test.dart · qo‘shni

## M48

**V2 · `_AdminApparatusSettingsScreenState.initState`** · `lib/src/features/admin/presentation/admin_apparatus_settings_screen.dart:37-77`

Static cache bo‘lsa apparatus, collections, options va training belgisi darhol olinadi. Account solishtirilmaydi. Keyin fon so‘rovi ketadi.

Test yoki chegara · A → B shu ekran uchun alohida test tasdiqlanmadi

## M49

**V2 · `_load`** · `lib/src/features/admin/presentation/admin_apparatus_settings_screen__AdminApparatusSettingsScreenState_methods_01.dart:5-72`

Generation va mounted tekshiriladi. Refresh xatosida static cache mavjud bo‘lsa loading o‘chiriladi, avvalgi ma’lumot qoladi.

Test yoki chegara · M48 bilan birga

## M50

**V2 · `_AdminQueuePolicyPanelState.initState, _load`** · `lib/src/features/admin/presentation/admin_queue_policy_screen_widgets_part_01.dart:54-120,137-155`

Static policy va apparat ma’lumoti darhol o‘qiladi. Xatoda avvalgi data bo‘lsa qaytariladi. Serverga yozishda expectedRevision alohida.

Test yoki chegara · Akkaunt almashuvi sinovi topilmadi

## M51

**V2 · `_restoreCache, _resetCacheState, _storeCache`** · `lib/src/features/admin/presentation/admin_item_group_bulk_move_screen__AdminItemGroupBulkMoveTabState_methods_02.dart:6-56`

Static cache ichidan guruh va tovarlar, offset, hasMore olinadi. Tanlov tozalanadi, actor, endpoint yoki session kaliti yo‘q.

Test yoki chegara · Yangi akkaunt yo‘li alohida sinov talab qiladi

## M52

**V2 · `_loadInitial`** · `lib/src/features/admin/presentation/admin_item_group_bulk_move_screen__AdminItemGroupBulkMoveTabState_methods_01.dart:31-54`

Majburiy refresh yoki clearGroup bo‘lmasa restore true da top-up rejalashtiriladi va birinchi to‘liq so‘rovga o‘tilmaydi.

Test yoki chegara · M51 bilan birga

## M53

**V2 · `SequenceApparatusStore.loadSavedApparatusId, preferenceKey`** · `lib/src/features/production/state/sequence_apparatus_store.dart:6-82,91-120`

Apparat id va nom profil ref va default ga yoziladi. Profil kaliti bo‘sh bo‘lsa default o‘qiladi. Xatoda RAM qiymati qaytishi mumkin. Bu assignment hisoblanmaydi.

Test yoki chegara · test/admin_sequence_warm_store_test.dart · qo‘shni

## M54

**V2 · `DirectoryRoleStore.preferenceKey`** · `lib/src/features/directory/state/directory_role_store.dart:6-63`

Directory filteri ref va default bo‘yicha saqlanadi. Bu foydalanuvchining tayinlangan roli emas.

Test yoki chegara · test/user_directory_cache_test.dart · snapshot

## M55

**V2 · `AdminWarehouseFilterStore.loadSavedWarehouse, saveWarehouse, clearCache`** · `lib/src/features/admin/state/admin_warehouse_filter_store.dart:5-86`

Ref bo‘yicha oxirgi ombor, umumiy qiymat va xotira. Bu warehouse assignment bermaydi.

Test yoki chegara · Alohida logout testi tasdiqlanmadi

## M56

**V2 · `ApparatusFilterOrderStore.preferenceKey`** · `lib/src/features/production/data/apparatus_filter_order_store.dart:5-43`

Ref bo‘yicha filter tartibi. Mavjud ro‘yxat bilan birlashtiriladi, eski tartib apparatni yaratmaydi.

Test yoki chegara · Alohida logout testi tasdiqlanmadi

## M57

**V2 · `WorkerQueueLimitStore.load, save`** · `lib/src/core/production/worker_queue_limit_store.dart:3-21`

Account satri bo‘yicha tanlangan limit. Yo‘q yoki yaroqsiz bo‘lsa 10. Nol alohida limit.

Test yoki chegara · test/worker_queue_warm_store_test.dart:99

## M58

**V2 · `ActiveRezkaPaddonStore.scopeKey, load, save`** · `lib/src/core/production/active_rezka_paddon_store.dart:8-32`

Lokal key widgetga tegishli. Joriy paddon serverdan olinadi, eskirgan preferences tanlovga manba emas.

Test yoki chegara · test/active_rezka_paddon_test.dart:107,135,155

## M59

**V2 · `ApparatusTransferCommandStore.retain, acknowledge`** · `lib/src/core/api/admin/apparatus_transfer_command_store.dart:5-46`

Scope+order+from/to kaliti bo‘yicha yechilmagan buyruq. Aynan mos ack da olib tashlanadi.

Test yoki chegara · test/apparatus_transfer_retry_test.dart

## M60

**V2 · `requireSameScope, ApparatusTransferCommandStore.retain`** · `lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart:123-138,289-334`

Endpoint va read scope qayta tekshiriladi. Retry callbackda ham guard bor. 408, 429 va noaniq natija alohida.

Test yoki chegara · test/apparatus_transfer_retry_test.dart

## M61

**V2 · `MobileApiPreparation._preparationStorageKey, preparationPendingCommand`** · `lib/src/core/api/preparation/mobile_api_preparation.dart:6-38,188-211,282-354`

Master rol va grant bilan origin+ref. Saqlanmagan yoki javobi kelmagan requestId, tur va payloadga qaytish yo‘li. Worker yo‘lida scope boshqacha.

Test yoki chegara · test/preparation_snapshot_recovery_test.dart · snapshot

## M62

**V2 · `MobileApiMaterialPaddons._paddonStorageKey, _readPaddonCommand`** · `lib/src/core/api/preparation/mobile_api_material_paddons.dart:4-34,65-108,125-176,266-273`

T yoki M rol va read/write kodi, endpoint+rol+ref. Attach va inventory-attach alohida kalitlar.

Test yoki chegara · T va M o‘rtasida pending almashish tasdiqlanmadi

## M63

**V2 · `MobileApiRawMaterialSplit.rawSplitScope, rawSplitPending, rawSplitIssuePending`** · `lib/src/core/api/raw_material_split/mobile_api_raw_material_split.dart:6-96,138-176`

I yoki huquqli H. Pending va issue kaliti server va ref dan, role kiritilmagan. Bir xil ref ikki rolda bo‘lishi alohida shart.

Test yoki chegara · Aynan ikki rol uchun restart testi tasdiqlanmadi

## M64

**V2 · `_runRezkaAstatkaReport`** · `lib/src/features/production/presentation/orders/detail/read_only_sheet.dart:2919-2944,3010-3052`

Server, rol, ref, apparat, order bo‘yicha pending hisobot. Snapshot orqali requestResult tekshiriladi. Javob turiga qarab kalit o‘chadi.

Test yoki chegara · test/admin_production_map_rezka_astatka_safety_test_part.dart:135

## M65

**V2 · `_runIntegratedLaminationAstatka`** · `lib/src/features/production/presentation/orders/worker/layer_remainders.dart:5-46,162-190,278-289`

Lokal kalit actorRef, apparat, order va tur. Server/rol yoki grant versiyasi kalitda yo‘q. Ekrandagi contextCurrent esa read scope bilan tekshiradi.

Test yoki chegara · test/lamination_layer_remainder_sheet_test.dart

## M66

**V2 · `ReturnedPaintDraftStore.load, clear, returnedPaintWorkerDraftScope, returnedPaintBoyoqchiDraftScope`** · `lib/src/features/boyoqchi/state/returned_paint_draft_store.dart:99-125,176-221,271-282`

Rol turiga mos prefiks, ref va ish identifikatorlari. RAM va preferences, origin kalitga kirmaydi.

Test yoki chegara · test/returned_paint_draft_store_test.dart

## M67

**V2 · `PreparationCuttingWorkScreen, _accountKey, _warehouseKey`** · `lib/src/features/preparation/presentation/preparation_cutting_work_screen.dart:47-53,107-126,164-174,422-432`

Server, role va ref bilan warehouse va limit sozlamalari. Revision tinglovchi mavjud.

Test yoki chegara · test/preparation_cutting_work_screen_test.dart:28,92

## M68

**V2 · `_controlDraftKey`** · `lib/src/features/gscale/gscale_mobile_app.dart:84-91`

Operator uchun bitta doimiy qurilma kaliti. Profile yoki endpoint qo‘shilmaydi.

Test yoki chegara · Hisoblar o‘rtasidagi draft testi tasdiqlanmadi

## M69

**V2 · `loadOperatorControlDraft va draft yozuvi`** · `lib/src/features/gscale/gscale_mobile_app_helpers_part_11.dart:100-148,191-215`

Tovar, ombor, o‘lchov va printer maydonlari JSON bo‘lib local preferencesda saqlanadi. Printer va server uchun alohida oxirgi qiymatlar bor.

Test yoki chegara · M68 bilan birga

## M70

**V2 · `_loadControlDraftPreferences, _materialWarehouseUserKey`** · `lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_01.dart:125-198,222-227,252-265`

Material qabulidan boshqa yo‘lda yoki mos orderda oldingi draftdan tovar va miqdor qaytishi mumkin. Material ombori uchun alohida owner kaliti bor.

Test yoki chegara · A → B o‘tishi uchun bevosita test topilmadi

## M71

**V2 · `MaterialWarehousePreferences`** · `lib/src/features/gscale/material_receipt_defaults.dart:26-54`

Account userKey bo‘yicha material ombori tanlovi. Bu M68 global draftdan boshqa joy.

Test yoki chegara · M70 bilan birga

## M72

**V2 · `_warehouseFilterPreferenceKey, _restoreWarehouseFilterAndLoad`** · `lib/src/features/inventory/presentation/inventory_movements_screen__InventoryMovementsScreenState_methods_01.dart:6-33`

Ref yoki default uchun ombor filtri. Grant tekshiruvi filtrdan alohida.

Test yoki chegara · test/inventory_view_store_test.dart · qo‘shni

## M73

**V2 · `SessionBluetoothPrinter.remember, forget, resolveCached`** · `lib/src/core/printing/session_bluetooth_printer.dart:5-76`

Static printer xotirada. Address tekshiriladi. M24 resetida forget ko‘rinmaydi. Printer profili grant emas.

Test yoki chegara · test/session_bluetooth_printer_test.dart:29,45,53

## M74

**V2 · `OrderImageCache.load, clear`** · `lib/src/core/cache/order_image_cache.dart:12-109,159-169`

RAM va disk, generation, isCurrent. Immutable 1 kun, boshqa rasm 30 s, topilmagan rasm uchun qisqa salbiy natija.

Test yoki chegara · test/order_image_cache_test.dart

## M75

**V2 · `orderImageAccountScope, orderImageCacheScope, _orderImageCacheKey`** · `lib/src/core/api/admin/mobile_api_order_images.dart:4-13,46-89`

Origin, rol, ref, token va URI. isCurrent tekshiruvi account scope orqali.

Test yoki chegara · test/session_image_cache_test.dart

## M76

**V2 · `profileImageCacheKey`** · `lib/src/features/shared/data/profile_image_cache_key.dart:3-19`

Role va normallangan ref. Origin bu kalitda yo‘q.

Test yoki chegara · test/session_image_cache_test.dart

## M77

**V2 · `ProfileAvatarCache.getCached, refreshFromUrl, clearAll`** · `lib/src/features/shared/data/profile_avatar_cache.dart:13-35,54-92,108-119`

URL va joriy identity nazorati, yuklash xatosida maxsus profil so‘rovi. Clear oldingi profile va umumiy RAM ni qamraydi.

Test yoki chegara · test/session_image_cache_test.dart

## M78

**V2 · `ProfileCoverCache.getCached, clearForProfile, clearAll`** · `lib/src/features/shared/data/profile_cover_cache.dart:7-42`

Profil bo‘yicha xotira va revision. M24 da tozalanadi.

Test yoki chegara · test/session_image_cache_test.dart

## M79

**V2 · `SavedAccountStore.remove, _queuePendingSecretDeletion, _retryPendingSecretDeletions, _persistMetadata`** · `lib/src/core/session/accounts/saved_account_store_SavedAccountStore_methods_01.dart:278-325,346-422`

Faol metadata olib tashlanadi. Secret delete xato bo‘lsa keyingi urinish uchun belgilanadi. Belgini yozish ham xato bo‘lsa yetim sir qolishi mumkin. Bu yozuvning o‘zi sessiya tiklanishi degani emas.

Test yoki chegara · test/saved_account_store_test.dart:297,331

## M80

**V2 · `_showSessionEndPrompt`** · `lib/src/core/widgets/feedback/logout_prompt.dart:28-59`

Tasdiqdan so‘ng logoutCurrent tugashi kutiladi, navigator mounted bo‘lsa avvalgi stack olib tashlanadi. Exception qaytsa normal navigatsiya qatori ishlamaydi.

Test yoki chegara · test/account_switch_controller_test.dart:149,303

## M81

**V2 · `SecurityController.clearForLogout, _switchPinKey, _profileKey`** · `lib/src/core/security/state/security_controller.dart:44-73,103-121,281-295`

Chiqishda faol profil PIN, switch PIN va bio sozlamasi o‘chiriladi. Switch PIN kaliti endpointli ID, boshqa PIN va bio kalitlari role:ref. Lock holati alohida.

Test yoki chegara · test/security_controller_profile_pin_test.dart · test/app_entry_saved_accounts_test.dart:83,109

## M82

**V2 · `switchServerEndpoint, _sameServerAccount, _activateLoggedInEndpointUnlocked`** · `lib/src/core/api/server/mobile_api_server.dart:60-88,127-154,187-206,313-380`

Server almashtirishda kerakli profil identity si, forceReset va rollback yo‘li bor. Oddiy profile.update dan farq qiladi.

Test yoki chegara · test/mobile_api_saved_accounts_test_helpers_part_01.dart:272,336,379,427

## M83

**V2 · `ServerEndpointStore.load, setBaseUrl, clearOverride`** · `lib/src/core/network/server_endpoint_store.dart:41-58,102-133,157-190`

Server manzili va saqlangan ro‘yxat qurilmaga tegishli. Scope va saved account ID shu manzilga tayanadi.

Test yoki chegara · test/server_endpoint_store_test.dart

## M84

**V2 · `ChatStore._keyFor`** · `lib/src/features/chat/state/chat_store.dart:69-117`

Chatning lokal egasi role va ref bilan. Endpoint ushbu kalitda yo‘q.

Test yoki chegara · test/chat_draft_controller_test.dart · qo‘shni

## M85

**V2 · `ChatStore.startForCurrentSession, clearMemory, pauseRealtime`** · `lib/src/features/chat/state/chat_store_ChatStore_methods_01.dart:23-66,90-138`

Profile key, session va generation ishlatiladi. RAM va realtime tozalanishi diskdagi suhbatlar o‘chirilishiga teng emas.

Test yoki chegara · test/chat_draft_controller_test.dart · qo‘shni

## M86

**V2 · `ChatLocalStore, removePendingMessage`** · `lib/src/features/chat/data/chat_local_store_ChatLocalStore_methods_01.dart:12-38,70-119,160-225`

Local SQLite kalitida profile_key, suhbat va xabar ketma-ketligi. Pending xabar ham alohida ma’lumot.

Test yoki chegara · test/chat_pending_media_bubble_test.dart · UI

## M87

**V2 · `clearPendingMediaForProfile`** · `lib/src/features/chat/state/chat_store_media_ChatStoreMedia_methods_01.dart:164-183`

Reset oldingi profil uchun kutilayotgan media ma’lumotini tozalashga kiradi. Barcha chat jadvallarini tozalash bu chaqiriqning vazifasi emas.

Test yoki chegara · test/chat_pending_media_bubble_test.dart · UI

## M88

**V2 · `NotificationIdStore._userKey, addIds, clearAll`** · `lib/src/core/notifications/store/notification_id_store.dart:10-25,46-87`

Unread va hidden ID lar accessRole/ref bo‘yicha. clearAll barcha kalitni tozalaydi.

Test yoki chegara · test/clear_notifications_test.dart

## M89

**V2 · `NotificationRuntime._poll, _loadCanonicalRecords`** · `lib/src/core/notifications/runtime/notification_runtime.dart:43-90,156-179`

Tanlangan savdo va ombor rollarida role/ref bo‘yicha oxirgi notification snapshot. Faqat umumiy resetga tegishli qismi sanaldi.

Test yoki chegara · test/notification_history_test.dart

## M90

**V2 · `PushMessagingService.syncCurrentToken, unregisterCurrentToken`** · `lib/src/core/notifications/service/push_messaging_service.dart:134-166,222-244,330-371`

Push to‘g‘ri rol va ref bilan bog‘lanadi. Switch va logout urinishlari M22, M23 orqali. Haqiqiy yetkazish sinovga kirmadi.

Test yoki chegara · test/account_switch_controller_test.dart:18,149 · hook

## M91

**V2 · `SearchActivityStore._currentScope, _ensureLoaded`** · `lib/src/core/search/search_activity_store.dart:19-43,67-99,113-121`

Tovar tanlash statistikasi accessRole va kichik harfdagi ref bilan preferensiyada. Qidiruv tartibiga ta’sir qiladi.

Test yoki chegara · Account almashuvi to‘liq qoplanmagan

## M92

**V2 · `pickProgressPrinter`** · `lib/src/features/shared/presentation/progress_printer_picker.dart:8-49`

Yaroqli cached Bluetooth printer bo‘lsa, tanlov dialogigacha undan foydalaniladi.

Test yoki chegara · test/session_bluetooth_printer_test.dart:29,53

## M93

**V2 · `_productionMapLiveIdentity, _ProductionNotificationFeed`** · `lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart:4-89`

Production live identity endpoint, token, read scope. Notification consumerlar sust oqimdan chiqish va sharing tartibini ishlatadi.

Test yoki chegara · test/admin_notifications_stream_test.dart

## M94

**V2 · `Supply task HTTP oynasi`** · `lib/src/core/api/admin/mobile_api_supply_tasks.dart:441-491`

Active scope, endpoint, token, epoch va query bo‘yicha umumlashtiriladigan so‘rovlar. Xotira oynasidan alohida.

Test yoki chegara · test/supply_tasks_warm_store_test.dart

## M95

**V2 · `JsonCacheStore.readList, readMap, writeList, writeMap`** · `lib/src/core/cache/json_cache_store.dart:5-38`

Generic preferences kalitini caller beradi. M24 da customer va werka notification kalitlari alohida olib tashlanadi.

Test yoki chegara · test/clear_notifications_test.dart · qo‘shni

## M96

**V2 · `_workerQueuePreferenceAccount, _loadWorkerQueueLimit`** · `lib/src/features/production/presentation/orders/worker/queue_window.dart:4-16,42-68`

Limit sozlamasi server, asl rol va ref bilan olinadi. Awaitdan so‘ng mounted tekshiruvi bor.

Test yoki chegara · test/worker_queue_warm_store_test.dart:99 · saqlash

## M97

**V2 · `_ProductionOrdersScreenState, dispose`** · `lib/src/features/production/presentation/orders/production_orders_state.dart:3-50,182-194,307-342`

Tab, oldindan olingan detail va scope, admin oynalari, detail so‘rovlari, listenerlar State ichida. dispose store va stream hayotidan alohida.

Test yoki chegara · M19 dagi detail yo‘li

## M98

**V2 · `_ReadOnlyOrderDetailSheetState.dispose`** · `lib/src/features/production/presentation/orders/detail/read_only_sheet.dart:94-124,241-266`

Ochiq detail sheet alohida State saqlaydi. Widget dispose listenerlarni chiqaradi. Yangi permission o‘zi Navigator.pop emas.

Test yoki chegara · test/admin_production_map_rezka_astatka_safety_test_part.dart:135 · bitta amal

## M99

**V2 · `SessionBluetoothPrinter.forgetIfMatches`** · `lib/src/core/print_service.dart:53-78`

Chop etish xatosidan keyin mos printerni unutish chaqirig‘i bor. Hisob almashish hooki emas.

Test yoki chegara · test/session_bluetooth_printer_test.dart:53

## E54

**ERP · `JsonProfileStore, LmdbProfileStore`** · `src/store/profile_store.rs:21-91,196-233,262-288`

Profil sozlamalari map yoki LMDB, legacy lazy migration. Bunda grant hisoblanmaydi.

Test yoki chegara · src/store/profile_store.rs:306,329,361

## E55

**ERP · `ProfileIdentity::from_principal, vault_key`** · `src/core/profile/identity.rs:8-43`

Profil saqlash identity si principal role va ref dan normallanadi. Kalit login tokenidan olinmaydi.

Test yoki chegara · src/store/profile_store.rs:329 · legacy

## E56

**ERP · `move_token_to_key, delete, list`** · `src/store/push_token_store/json.rs:21-97`

JSON adapter xotira mapida push token avval boshqa ownerdan olib tashlanadi. Ro‘yxatning o‘chishi logout UI muvaffaqiyatidan mustaqil.

Test yoki chegara · src/core/push/service_tests.rs:8,20

## E57

**ERP · `push_token_key, move_token_to_key`** · `src/core/push/service.rs:35-76`

Push uchun role key va trim qilingan ref. Register ko‘chiradi, delete tegishli tokenni oladi.

Test yoki chegara · src/core/push/service_tests.rs:8,20

## E58

**ERP · `OrderImageCache::get_with_source`** · `src/core/order_image_cache.rs:1-25,55-128`

512 yozuv, 64 MiB, 900 s. Optional owner, image ID va thumbnail. Ruxsatni caller oldindan tekshirishi kerak.

Test yoki chegara · E59 yo‘lidagi grant almashuvi uchun alohida test tasdiqlanmadi

## E59

**ERP · `production_map_order_image_view`** · `src/http/handlers/admin/production_maps/order_image.rs:13-69`

Rasm uchun avval grant va R uchun order scope. Shundan keyin mapdan image_id va umumiy operator cache.

Test yoki chegara · E58 bilan birga

## M100

**V2 · `_onDetailSessionChanged`** · `lib/src/features/production/presentation/orders/detail/read_only_sheet.dart:300-335`

Read scope bir xil bo‘lsa qaytadi. Aks holda recovery va generationlar, control, material, skan va qolip state tozalanadi. Navigatorni yopish yo‘q.

Test yoki chegara · M19, M98. Alohida grant tahriri testi talab qilinadi

## M101

**V2 · `M3AsyncPickerSheet.clearMemoryCache, initState`** · `lib/src/core/widgets/pickers/async_picker_sheet.dart:37-48,124-145`

Statik mapdan restore true bo‘lsa birinchi reload chaqirilmaydi. dispose listener va controllerlarni chiqaradi.

Test yoki chegara · test/m3_async_picker_cache_test.dart:43,142

## M102

**V2 · `_restoreMemoryCache, _saveMemoryCacheResult`** · `lib/src/core/widgets/pickers/async_picker_actions.dart:27-66,97-140`

Cache key, T va bo‘sh natija shartlari. Foydalanuvchi yoki grantni solishtirmaydi. Cached elementlar va qidiruv holati olinadi.

Test yoki chegara · test/m3_async_picker_cache_test.dart:43,98,142

## M103

**V2 · `_apparatusFilterCacheSuffix`** · `lib/src/features/production/presentation/map_editor/node_layout.dart:170-190,250-269,314-328`

Apparat tanlash kalitlari all yoki rulon, kenglik va tavsiya bilan. Profil va endpoint qo‘shilmaydi.

Test yoki chegara · test/m3_async_picker_cache_test.dart:43 · picker darajasi

## M104

**V2 · `_ProductionJournalSync._rememberJournal, clearSummary, _syncJournal`** · `lib/src/features/preparation/presentation/preparation_production_sync.dart:7-24,71-131,144-190,225-248`

Filter bo‘yicha 8 oyna. Snapshot va checkpoint, delta yoki to‘liq o‘qish, lifecycle va tozalash.

Test yoki chegara · test/preparation_production_journal_test.dart:3539

## M105

**V2 · `_JournalState.currentAccount, initState, _sessionChanged`** · `lib/src/features/preparation/presentation/preparation_production_screen.dart:93-119,171-226,364-370`

Read scope almashsa invalid, epoch++, timer bekor, items va summary chiqariladi. Sahifani qayta ochish xabari. Poll uchun 15 s gate.

Test yoki chegara · test/preparation_production_journal_test.dart:3539 · qo‘shni

## M106

**V2 · `ChatDraftController._storageKey, dispose`** · `lib/src/features/chat/state/chat_draft_controller.dart:21-71,166-213`

Endpoint, account ID, suhbat bo‘yicha SHA kaliti. Pending write zanjiri va alohida versiya, yozish va o‘chirish shartlari.

Test yoki chegara · test/chat_draft_controller_test.dart:51,67,133,162,192

## M107

**V2 · `ChatDraftController yaratilishi`** · `lib/src/features/chat/presentation/chat_detail_screen.dart:87-96`

Endpoint va role:ref hamda conversationId. Chat SQLite egasidan farq qiladi.

Test yoki chegara · test/chat_draft_controller_test.dart:51

## M108

**V2 · `NativeIrohTransport._route, resetEndpoint`** · `lib/src/core/native_iroh_transport.dart:16-46,60-126,323-339,360-380`

Origin bilan Iroh ticket va endpoint, xotirada route, watchdog, stream. Bu server transporti, ERP live ticket yoki user session emas.

Test yoki chegara · Transport ticketi grantni yangilashi tasdiqlanmadi

## M109

**V2 · `_QolipProductsCatalog._load, _adoptCatalogWindow`** · `lib/src/features/qolip/presentation/qolip_products_catalog.dart:3-30,61-125`

Loaded containers, query va detail qiymatlari. _load generation va mounted bilan, rework javobi alohida revision bilan, scope natijaga yoziladi.

Test yoki chegara · test/qolip_products_cache_test.dart · API qismi

## M110

**V2 · `OrderImageThumbCache._forUrl`** · `lib/src/features/shared/presentation/widgets/order_image_thumb.dart:142-173`

URL bo‘yicha 128 provider, scope almashganda clear.

Test yoki chegara · test/order_image_cache_test.dart · image qatlami

## M111

**V2 · `_views`** · `lib/src/core/api/admin/mobile_api_admin_order_page.dart:23-42`

Expando satr obyekti bo‘yicha UI ko‘rinish saqlaydi. Yangi satrga yangi view.

Test yoki chegara · Alohida scope testi tasdiqlanmadi

## M112

**V2 · `TestModeController.isEnabled, setEnabled`** · `lib/src/core/test_mode/test_mode_controller.dart:3-18`

Qurilma darajasida test flag, default false. Bu haqiqiy server granti emas.

Test yoki chegara · test/admin_training_api_test.dart · alohida rejim

## E60

**ERP · `enforce_scope, allows`** · `src/http/router/mobile/sales.rs:13-46`

S uchun oddiy yo‘l va method ro‘yxati. Oldindan tasdiqlangan LiveSession keyingi bosqichga o‘tadi. Bu yerda sales.access ning yangi login talabi qayta qo‘yilmaydi.

Test yoki chegara · src/http/admin_route_tests/sales_permissions.rs:301 · umumiy chegara

## E61

**ERP · `token, authorize, require_push_role`** · `src/http/handlers/push.rs:15-57,67-91`

POST va DELETE oldidan PushTokenManage. Tokenni o‘chirish va loginni tozalash alohida.

Test yoki chegara · src/core/push/service_tests.rs:20 · owner

## E62

**ERP · `activity, customer_item_add, customer_item_remove`** · `src/http/handlers/admin/customers_mutations.rs:1-17,66-102`

Activity GET va customer item bo‘yicha kod filtrlari. Asosiy 619 yo‘l ichidan aniq production trigger topilmagan.

Test yoki chegara · Umumiy katalog nazorati

## E63

**ERP · `supplier_items, supplier_item_add, supplier_item_remove, supplier_code_regenerate`** · `src/http/handlers/admin/supplier_mutations.rs:43-53,67-79,88-116`

Supplier item va supplier code guardlari. Ushbu grantlar bo‘yicha mustaqil ishlab chiqarish actioni inventarda yo‘q.

Test yoki chegara · Umumiy katalog nazorati

## E64

**ERP · `authorize, require_supplier`** · `src/http/handlers/supplier/authz.rs:9-24`

SupplierAccess filtrining o‘rni. Asosiy actorlar uchun rol o‘zgarishi degani emas.

Test yoki chegara · Umumiy katalog nazorati

## E65

**ERP · `require_customer`** · `src/http/handlers/customer.rs:151-169`

CustomerAccess filtri. Customer principal orqali fallback boshqa mexanizm.

Test yoki chegara · Umumiy katalog nazorati

## E66

**ERP · `capability_catalog`** · `src/core/authz_catalog.rs:40-363`

52 kodning ro‘yxati. SupplierAvatarManage katalogda bor. Shu nomdagi literal MES handler sharti topilmadi.

Test yoki chegara · src/http/admin_route_tests/auth_roles.rs:60

## E67

**ERP · `principal_assigned_item_group_scope, item_group_scope, ensure_system_role_assignment_uses_native_principal`** · `src/core/admin/service/roles.rs:209-247,283-326`

Rol topshirig‘ida ota guruh saqlanadi. Server daraxtdan avlodlarni ham qo‘shadi. M system role uchun ayrim party ref lar rad.

Test yoki chegara · src/http/admin_route_tests/auth_roles.rs:199

## E68

**ERP · `raw_material_assignment_candidates`** · `src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs:264-287,329-384`

M uchun apparat va avlod guruh scope. Mos bo‘lmagan so‘ralgan apparat xato, scope tashqarisidagi tovar ro‘yxatdan o‘tkazib yuboriladi.

Test yoki chegara · src/http/admin_route_tests/paddon_cross_apparatus.rs:57 · qo‘shni scope

## E69

**ERP · `admin_role_assignment_limits_runtime_capabilities`** · `src/http/admin_route_tests/auth_roles.rs:382-464`

Avval assignment yoziladi, keyin shu profilga session beriladi. Bitta eski sessiya bilan oldin va keyin kuzatilmagan.

Test yoki chegara · src/http/admin_route_tests/auth_roles.rs:382

## M113

**V2 · `_AdminRolesScreenState._fetch, _load`** · `lib/src/features/admin/presentation/admin_roles_screen_widgets_part_01.dart:11-53,65-105`

Sakkiz Future. Bittasi rad bo‘lsa yangi _data yozilmaydi. Oldin data bo‘lsa serverDisconnectedRetry bildiradi, oldingi ro‘yxat qoladi.

Test yoki chegara · test/admin_roles_screen_test_helpers_part_01.dart:25

## M114

**V2 · `_openRoleEditor, _assignRole`** · `lib/src/features/admin/presentation/admin_roles_screen_widgets_part_01.dart:108-193`

Saved rol yoki assignment bilan _data lokal almashtiriladi. Faqat mounted tekshiriladi. Boshqa foydalanuvchi profilini bu ekran yangilamaydi.

Test yoki chegara · test/admin_roles_screen_test_helpers_part_01.dart:159

## M115

**V2 · `_save, _roleIdFromLabel`** · `lib/src/features/admin/presentation/admin_roles_screen_models_part_03.dart:6-29,48-54,101-111,437-444`

Tahrirda id saqlanadi. Yaratishda lower va ASCII normalizatsiyasi, bo‘sh chiqsa custom_role. Nom va kodlar to‘plami save uchun yetadi. Kolliziya tekshiruvi bu yo‘lda yo‘q.

Test yoki chegara · test/admin_roles_screen_test_helpers_part_01.dart:25,159

## M116

**V2 · `_allowsApparatus, _submit, _principals`** · `lib/src/features/admin/presentation/admin_roles_screen_models_part_03.dart:158-166,194-213,232-262,286-318`

A/Q/Y ID lariga alohida principal. Custom rol boshqalarda joriy principalni ishlatadi. Apparat qo‘llanmasa bo‘sh ro‘yxat. Guruh bu submitda kiritilmaydi. Ko‘rsatiladigan principal ro‘yxati chegaralangan.

Test yoki chegara · test/admin_roles_screen_test_helpers_part_01.dart:152,251

## M117

**V2 · `_roleNeedsApparatus`** · `lib/src/features/admin/presentation/admin_roles_screen_helpers_part_04.dart:24-45`

Tanlovda baseRole null mos kelishi mumkin. Apparatus majburiyati qr ga bog‘liq. qm o‘zi yetmaydi.

Test yoki chegara · test/admin_roles_screen_test_helpers_part_01.dart:159

## M118

**V2 · `roleForPrincipal, assignmentForPrincipal, upsertRole, upsertAssignment`** · `lib/src/features/admin/presentation/admin_roles_screen_models_part_03.dart:346-395`

Lokal rol almashtirish id bo‘yicha. Assignment lokal ro‘yxati esa bir refli barcha rollarni chiqaradi. A va customer lookup umumiy helper orqali.

Test yoki chegara · test/admin_roles_screen_test_helpers_part_01.dart:152 · bitta slot

## M119

**V2 · `assignmentForCustomerRef, customerPrincipalRole, buildAparatchiAssignment, buildMaterialSupplierAssignment`** · `lib/src/features/directory/logic/role_assignments.dart:3-74`

A va customer orasidan ro‘yxatdagi birinchisi. A builder system ID qo‘yadi. M builder oldingi paket va guruhni oladi.

Test yoki chegara · test/admin_aparatchi_assignment_test.dart:5

## M120

**V2 · `ApparatusAssignmentCard, adminUpsertRoleAssignment`** · `lib/src/features/directory/presentation/widgets/apparatus_assignment_card.dart:92-136`

Karta A uchun buildAparatchiAssignment va M uchun buildMaterialSupplierAssignment chaqiradi. Mavjud paketga ta’siri turlicha.

Test yoki chegara · test/admin_aparatchi_assignment_test.dart:5 · M

## M121

**V2 · `_loadWorkerRoleAssignments, _saveWorkerApparatus`** · `lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart:23-60,143-213`

Rezka yo‘lida selected va previous yuboriladi. Generic yo‘lda mavjud roleId va groups saqlanadi, topilmasa aparatchi.

Test yoki chegara · test/admin_aparatchi_assignment_test.dart:5 · boshqa helper

## M122

**V2 · `adminUpsertRole, adminRoleAssignments`** · `lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart:16-44`

Rol PUT toJson bilan. Production assignment GET authorized. TestMode alohida holat.

Test yoki chegara · test/admin_roles_screen_test_helpers_part_01.dart:159

## M123

**V2 · `adminUpsertRoleAssignment`** · `lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_02.dart:359-415`

Test rejimida role+ref bilan replace. Production PUT assignment.toJson. Retry callback _headers(requireToken()) bilan, caller scope checki bu closureda yo‘q.

Test yoki chegara · test/admin_roles_screen_test_helpers_part_01.dart:152,251

## M124

**V2 · `AdminRoleDefinition, AdminRoleAssignment`** · `lib/src/features/shared/models/app_models_declarations_part_06.dart:219-258,277-319`

Assignmentda apparat va guruh default bo‘sh. Rol ID va principal role turli maydonlar.

Test yoki chegara · test/admin_aparatchi_assignment_test.dart:5

## M125

**V2 · `adminUpdateMaterialTaminotchiItemGroups`** · `lib/src/core/api/admin/mobile_api_admin_suppliers_customers_MobileApiAdminSuppliersCustomers_methods_01.dart:236-294`

PUT item-groups 404 bo‘lsa generic assignment GET/PUT bilan mavjud roleId va apparatlarni saqlashga urinadi. 403 bu yo‘lga kirmaydi.

Test yoki chegara · test/mobile_api_auth_profile_test.dart:114

## M126

**V2 · `adminUpdateMaterialTaminotchiItemGroups caller`** · `lib/src/features/directory/presentation/party/party_actions.dart:293-356`

Tanlangan guruhlarni yuboradi, qaytgan guruhlarni tekshiradi. Custom grantni saqlaganini tekshirish boshqa shart.

Test yoki chegara · test/mobile_api_auth_profile_test.dart:114 · API

## M127

**V2 · `canManageQueue`** · `lib/src/features/production/presentation/orders/production_orders_state.dart:1396-1406`

Worker mode va isAssignedWatchApparatus bilan detail boshqaruvi uzatiladi. Bu hisobda qm sharti yo‘q.

Test yoki chegara · test/admin_queue_action_cursor_test.dart:32 · API

## M128

**V2 · `showStart, showPause, showMerge`** · `lib/src/features/production/presentation/orders/detail/read_only_helpers.dart:600-652`

Synchronized contract, canManageQueue va control.allows asosiy shartlar. Print va material alohida.

Test yoki chegara · test/admin_queue_action_cursor_test.dart:32 · API

## M129

**V2 · `_PaddonListScreenState._createPaddon`** · `lib/src/features/paddons/presentation/paddon_list_screen.dart:52-68,180-204,285-299`

Yaratish uchun _needsApparatus va busy shartlari. Oynada qm alohida shart sifatida qo‘yilmagan.

Test yoki chegara · test/aparatchi_paddons_test.dart:510

## E70

**ERP · `update_material_taminotchi_item_groups`** · `src/core/admin/service/mutations/material_taminotchilar.rs:96-122`

M apparatlarini oladi, role_id sifatida material_taminotchi va kiritilgan guruhlarni saqlaydi. Oldingi custom id olinmaydi.

Test yoki chegara · src/http/admin_route_tests/auth_roles.rs:222

## E71

**ERP · `material_taminotchi_item_groups`** · `src/http/handlers/admin/customers.rs:216-255`

AdminAccess, PUT, update va hydrate. Ushbu tarmoqda umumiy assignment handleridagi ikkala notify chaqirig‘i ko‘rinmaydi.

Test yoki chegara · src/http/admin_route_tests/auth_roles.rs:222

## E72

**ERP · `assign_worker`** · `src/http/handlers/admin/rezka_master.rs:225-309`

Aktiv Cut va worker lookup, kamida bitta eski va yangi Cut, previous tengligi. Chiqarilayotgan apparatda ochiq run bo‘lsa 409. Qolganlari, role_id va guruh saqlanadi. Inventory va production notify.

Test yoki chegara · src/http/admin_route_tests/rezka_master.rs:90

## E73

**ERP · `production_map_paddon_create`** · `src/http/handlers/admin/production_maps/paddons_parts/production_map_paddon_create.rs:1-42`

POST avval admin, production manage yoki qm. Operator uchun qo‘shimcha apparat talabi.

Test yoki chegara · src/http/admin_route_tests/active_paddon.rs:158

## E74

**ERP · `snapshot_order_action_control`** · `src/core/production_map/queue/service_parts/snapshot_order_action_control.rs:323-380`

Snapshotdagi control holat va queue shartlaridan. POST dagi alohida capability guardi bu ro‘yxat emas.

Test yoki chegara · tests/order_scan_bootstrap.rs:1382

## E75

**ERP · `user_list`** · `src/http/handlers/admin/suppliers.rs:3-46,128-169`

Umumiy foydalanuvchilar ro‘yxati supplier va customer read shartlariga boradi. Role read buni bermaydi.

Test yoki chegara · src/http/admin_route_tests/auth_roles.rs:60 · qo‘shni

## E76

**ERP · `system_role_definitions`** · `src/core/authz/queries.rs:28-87`

tayyorlov_masteri system ID. A alohida system role, base_role None, qr, qm va returned paint. A va customer ref bir-biriga to‘g‘ri kelishi mumkin.

Test yoki chegara · src/core/authz_tests.rs:32

## M130

**V2 · `_loadWorkerRoleAssignments, _load, _saveWorkerApparatus`** · `lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart:6-38,55-84,143-208`

Generic assignment GET xatosida notice va bo‘sh list. Qolgan so‘rovlar muvaffaqiyatli bo‘lsa list bo‘shligicha ekran ma’lumotiga kiradi. currentAssignment null bo‘lsa roleId aparatchi va bo‘sh groups yuboriladi.

Test yoki chegara · test/admin_worker_settings_screen_test_cases_resplit_part_01.dart:190 · oddiy saqlash

## M131

**V2 · `showApparatusAssignment, _saveWorkerApparatus caller`** · `lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_02.dart:185-235`

Tayyorlovdan boshqa rejimda mashina topshirig‘i ko‘rsatiladi. Worker ID bilan nullable assignment saqlashga uzatiladi.

Test yoki chegara · test/admin_worker_settings_screen_test_cases_resplit_part_01.dart:190

## M132

**V2 · `ApparatusAssignmentCard caller`** · `lib/src/features/directory/presentation/party/party_detail_screen.dart:284-296`

Customer management yoqilgan bo‘lsa party ref va isMaterialTaminotchi kartaga beriladi. Worker settingsdan boshqa kirish.

Test yoki chegara · test/admin_aparatchi_assignment_test.dart:5 · faqat M helper

## E77

**ERP · `validate_queue_action_request`** · `src/core/production_map/queue/support.rs:8-26`

Missing ID, canonical ID va assigned tekshiruvi. Bo‘sh assignment mutlaq ruxsat demaydi.

Test yoki chegara · tests/worker_queue_window/worker_list.rs:259 · read tomoni

## E78

**ERP · `apparatus_matches_assigned`** · `src/core/production_map/queue/apparatus_identity.rs:12-20`

Trim va canonical ID hamda ro‘yxatda aniq moslik. Ko‘rinadigan nom yoki oldingi ish egasi bu helperda istisno emas.

Test yoki chegara · src/core/authz_tests.rs:32 · assignment

## E79

**ERP · `load_active_order_run_sessions_for_worker`** · `src/db/postgres_production_map/order_query/helpers.rs:345-391`

Umumiy qidiruv active, paused, frozen, roll_detached, requeue istisnosi. Mashinalar filtri bo‘lsa faqat active va o‘sha apparatlar. Worker ref bilan birga phone alias ham. Limit 500.

Test yoki chegara · src/http/admin_route_tests/rezka_master.rs:364 · in-memory jufti

## E80

**ERP · `active_order_run_sessions_for_worker`** · `src/core/production_map/progress_session/runs.rs:113-150`

In-memory versiyada active-only machine filtri, ref to‘plami, requeued paused istisnosi. SQL dagi phone alias kengaytmasi bilan aynan bir xil emas.

Test yoki chegara · src/http/admin_route_tests/rezka_master.rs:364

## E81

**ERP · `rezka_master_changes_only_cut_worker_access_and_detects_stale_choices, reassignment_blocks_only_running_work_for_that_worker_on_removed_machines`** · `src/http/admin_route_tests/rezka_master.rs:171-219,247-337,364-475`

Oldin va keyin ro‘yxat, stale previous, print va groups saqlanishi. Boshqa xodim active yoki ayni worker paused, frozen, detached bo‘lsa olib tashlash va shu worker active rad alohida.

Test yoki chegara · src/http/admin_route_tests/rezka_master.rs:171,364

## E82

**ERP · `worker_detail_checks_assignment_actual_order_membership_and_returns_one_canonical_order`** · `tests/worker_queue_window/worker_list.rs:259-310`

Own GET, bog‘liq bo‘lmagan order, flag off va on. Cut holatida on uchun :301 da test 200 kutadi. E20/E49 shartlari 403. F3 avvalgi audit natijasi bu auditda server bilan qaytarilmadi.

Test yoki chegara · tests/worker_queue_window/worker_list.rs:259,301

## E83

**ERP · `set_worker_apparatus, admin_assign_team_worker`** · `src/http/handlers/preparation/apparatus_settings.rs:159-174,256-278`

WorkerApparatusUpdate majburiy enum. Master orqali apparat, admin orqali jamoa. I ning beareriga yangi AppSession yozadigan chaqiriq yo‘q.

Test yoki chegara · src/http/admin_route_tests/preparation_orders.rs:367 · worker setup

## E84

**ERP · `WorkerApparatus, set_worker_apparatus, assign_team_worker, lock_worker_membership`** · `src/db/postgres_preparation/workers.rs:23-40,104-154,296-351,397-417`

Preparation, large va small. Aktiv preparation_only worker, o‘z jamoasi va sozlamalar. In_progress yoki paused bichimga o‘zgartirish rad. Team almashsa apparatus saqlanmaydi, o‘sha teamda saqlanadi. GET membership credential ham tekshiradi.

Test yoki chegara · src/http/admin_route_tests/preparation_orders.rs:367

## E85

**ERP · `worker_team`** · `src/db/postgres_preparation/cutting_work.rs:625-668,881-893,986-1002,1112-1122`

Bichimdagi worker yo‘llari aktiv membership va apparatus preparation bo‘lishini so‘raydi. Oldingi ekran bu shartni almashtirmaydi.

Test yoki chegara · src/http/admin_route_tests/preparation_orders.rs:701

## E86

**ERP · `PreparationRezkaScope::load`** · `src/db/postgres_raw_material_split.rs:72-88`

large yoki small, master va configured_rezka. Tayyorlovga o‘tsa split scope rad.

Test yoki chegara · test/preparation_cutting_work_screen_test.dart:28 · V2

## E87

**ERP · `worker_apparatus, cutting_daily`** · `src/http/handlers/preparation/cutting_work.rs:305-312,319-341`

I alohida worker-apparatus GET. Joriy membership bo‘yicha o‘qiydi.

Test yoki chegara · test/preparation_cutting_work_screen_test.dart:28

## M133

**V2 · `workerWatchTabs, _initialWatchApparatusIndex, isAssignedWatchApparatus`** · `lib/src/features/production/logic/worker/apparatus_tabs.dart:22-78`

Birinchi mos ID oldinga, completed alohida tab. Trim qilingan ID tengligi. Kirish raw qiymati uchun canonical format alohida parserda.

Test yoki chegara · test/worker_order_rules_test.dart:33,56

## M134

**V2 · `_workerVisibleApparatusFor, _recreateWorkerTabController, _workerSelectedApparatus`** · `lib/src/features/production/presentation/orders/production_orders_state.dart:202-231,936-1011`

Show-all bo‘lmasa profil filtri. Uzunlik saqlansa controller o‘zgarmaydi. Boshqa uzunlikda index 0. Indeksdagi apparat qayta tekshiriladi, assigned bo‘lmasa null. R uchun orders tab grantga bog‘liq.

Test yoki chegara · test/admin_production_map_worker_tab_qr_test_part.dart:412

## M135

**V2 · `_refreshWorkerAssignments chaqiriqlari, _invalidateQueueSnapshotContract`** · `lib/src/features/production/presentation/orders/sync/live_state.dart:293-323,450-473,980-1039`

Live forbidden, HTTP 403 yoki scope resync da assignment GET yo‘llari bor. O‘zgarish aniqlanmasa retry yoki error. Oxirgi yaxshi ro‘yxatni RAM da qoldiradigan tarmoq mavjud.

Test yoki chegara · test/worker_queue_warm_store_test.dart:412 · store alohida

## M136

**V2 · `_discardCanonicalCacheOnError`** · `lib/src/features/production/presentation/orders/sync/snapshot_cache.dart:379-406`

401/403 va maxsus kodlarda owner mos bo‘lsa disk remove. _canonicalCacheAwaitingValidation true bo‘lgandagina ko‘rsatilgan restore listini shu yerda bo‘shatadi.

Test yoki chegara · test/worker_queue_warm_store_test.dart:412 · qo‘shni

## M137

**V2 · `_workerPreparedDetail, _workerPreparedDetailAuthority`** · `lib/src/features/production/presentation/orders/worker/queue_list.dart:27-87,107-120,228-244`

Awaitdan keyin scope, account, generation, yagona order, epoch va revision. Map limit 8. Keyingi foydalanishda identity talablari bor.

Test yoki chegara · test/admin_production_map_worker_completed_wip_test_part.dart:626 · yaqin

## M138

**V2 · `_PreparationWorkerWorkspaceState._assignment, build`** · `lib/src/features/preparation/presentation/preparation_worker_workspace.dart:12-60`

Bitta late Future. preparation → cutting, large yoki small → split. Bo‘sh yoki xato holatida tugma qayta GET. Ochiq muvaffaqiyatli workspace uchun assignment broadcasti topilmadi.

Test yoki chegara · test/preparation_cutting_work_screen_test.dart:28

## M139

**V2 · `_pickPreparationWorkerApparatus`** · `lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart:87-134`

Sozlangan bo‘lsa enum variantlari. null yoki o‘zgarmagan tanlov PUT yubormaydi. Saqlagandan so‘ng boshqaruvchi o‘z ro‘yxatini qayta oladi.

Test yoki chegara · test/preparation_cutting_work_screen_test.dart:28 · worker tomoni

## M140

**V2 · `PreparationWorkerApparatus`** · `lib/src/features/preparation/models/preparation_models.dart:3-18`

Uchta qiymat. Null qiymat alohida tanlov emas.

Test yoki chegara · test/preparation_cutting_work_screen_test.dart:28

## M141

**V2 · `preparationAssignWorkerApparatus, preparationWorkerApparatus`** · `lib/src/core/api/preparation/mobile_api_preparation.dart:117-145,188-221`

Master PUT va worker GET turli yo‘llar. Workerda read scope bilan so‘rov chegaralanadi.

Test yoki chegara · test/preparation_cutting_work_screen_test.dart:28

## M142

**V2 · `cutting/daily workspace fallback`** · `lib/src/core/api/preparation/mobile_api_preparation_cutting.dart:202-236`

Oldingi server javobida apparat va split yo‘q bo‘lsa worker-apparatus alohida olinadi. Oldingi scope bo‘lsa natijaga ruxsat berilmaydi.

Test yoki chegara · test/preparation_cutting_work_screen_test.dart:92

## E88

**ERP · `worker_detail_does_not_publish_authority_after_assignment_changes_during_read`** · `tests/worker_queue_window/worker_detail.rs:201-251`

Kutayotgan GET ichida A apparati almashtiriladi. 403 va maps yo‘qligi tekshiriladi. Qo‘shni test revision o‘zgarishini qayta o‘qiydi.

Test yoki chegara · tests/worker_queue_window/worker_detail.rs:201,228

## E89

**ERP · `queue_action_control_reauth_drops_presentation_after_assignment_change`** · `tests/order_scan_bootstrap.rs:1462-1480`

Start javobi tayyorlanayotganda assignment o‘zgarishi. 200 va in_progress saqlanishi, control_state null bo‘lishi kutiladi.

Test yoki chegara · tests/order_scan_bootstrap.rs:1462

## E90

**ERP · `queue_action_response_control`** · `src/http/handlers/admin/production_maps/queue_action_response_control.rs:1-48`

Commitdan keyingi ixtiyoriy presentation uchun alohida 1 s timeout, snapshot, current auth va scope tekshiruvi. Control yo‘qligi amal bajarilmaganini anglatmaydi.

Test yoki chegara · tests/order_scan_bootstrap.rs:1462

## E91

**ERP · `authorize_any_capability`** · `src/http/handlers/admin/system/auth.rs:3-29`

Birinchi mos workspace yoki real grant bilan principal qaytadi. Grant yetishmasa forbidden.

Test yoki chegara · src/http/admin_route_tests/rezka_master.rs:90

## E92

**ERP · `principal_has_admin_workspace_access, principal_has_capability_for_admin_workspace`** · `src/core/admin/service/roles.rs:89-111`

B + brigader.access workspace AdminAccess so‘rovida muqobil. E41 yo‘l cheklovi va E77 apparat talabi alohida.

Test yoki chegara · src/http/admin_route_tests/rezka_master.rs:90 · boshqa yopiq workspace

## E93

**ERP · `prepare_apparatus_queue_action_with_progress`** · `src/core/production_map/queue/execution.rs:15-37,154-179,217-287,382-401,460-483`

Assigned tekshiruvidan keyin intent, control, stage, capacity va progress. Requeue qayta Start uchun erkin emas. Paused Pechat bo‘yicha maxsus yopish output va metrikaga bog‘liq. Freeze finalization va issue uchun eski egasi tiklanadi.

Test yoki chegara · tests/resume_re_pause.rs:325,389,453

## E94

**ERP · `ApparatusQueueOrderState::is_active, next_queue_state`** · `src/core/production_map/queue/state.rs:47-54,118-153`

Pending/preflight dan Start. InProgress dan Pause, DetachRoll, Complete. Paused dan Resume. Progress status va queue state turli enum.

Test yoki chegara · tests/temporary_pause.rs:375,520

## E95

**ERP · `canonical_queue_action`** · `src/http/handlers/admin/production_maps/queue_action_rules.rs:1-28`

Worker Pause so‘rovi handoff va boshqa maqsadlar bo‘lmasa DetachRoll ko‘rinishiga o‘tishi mumkin.

Test yoki chegara · tests/resume_re_pause.rs:389 · bog‘liq

## E96

**ERP · `ensure_apparatus_execution_capacity`** · `src/core/production_map/capacity/service.rs:15-72`

Start/Resume oldidan bandlik, siyosat va aktiv ishlar tekshiriladi. Aktivlik password yoki bearerga ulanmagan.

Test yoki chegara · tests/temporary_pause.rs:520 · bog‘liq

## E97

**ERP · `put_order_run_session_tx`** · `src/db/postgres_production_map/progress/helpers.rs:82-160`

PostgreSQL da run session id bo‘yicha konflikt update qilinadi. Status va worker ham yoziladi. Credential yozuvi bunga kirmaydi.

Test yoki chegara · tests/resume_re_pause.rs:389,453

## E98

**ERP · `build_started_progress, output_progress_sources`** · `src/core/production_map/progress_session/service_progress_parts/build_started_progress.rs:66-145,165-188,220-242`

Start aktori worker sifatida, kirish batch ishlatilsa WIP session_id orqali bog‘lanadi. Avvalgi chiqish manbasi ham alohida.

Test yoki chegara · tests/cancel_start.rs:226,304

## E99

**ERP · `build_output_progress`** · `src/core/production_map/progress_session/service_progress_parts/build_output_progress.rs:2-29,180-215,312-343`

Oddiy output yozuvida actor joriy worker qiymatlarini beradi. Boshlagan xodim bilan majburiy tenglik sharti bu builderda yo‘q. Maxsus tarmoqlar bundan farq qiladi.

Test yoki chegara · tests/resume_re_pause.rs:389 · qo‘shni Resume

## E100

**ERP · `build_resumed_work_session`** · `src/core/production_map/progress_session/service_progress_parts/build_resumed_opening_lamination_input.rs:211-224,268-325`

Temporary marker alohida. Oddiy Resume uchun resumable chiqish yoki cheklangan reopen/transfer sharti. O‘sha run bo‘yicha worker joriy ijrochi bilan yangilanadi.

Test yoki chegara · tests/resume_re_pause.rs:389,453

## E101

**ERP · `build_resumed_progress`** · `src/core/production_map/progress_session/service_progress_parts/build_resumed_progress.rs:46-79,186-204,252-301`

Handoff, WIP va maxsus yo‘llarda stage, input va holat tekshiriladi. Operator almashishi o‘zi yetarli emas.

Test yoki chegara · tests/resume_re_pause.rs:325,389

## E102

**ERP · `build_laminatsiya_worker_transition, build_opening_wip_laminatsiya_worker_transition`** · `src/core/production_map/progress_session/service_progress_parts/build_laminatsiya_worker_transition.rs:12-24,106-131,216-226`

Laminatsiya va opening WIP maxsus progress tarmoqlari. Umumiy output holati universal qoida bo‘la olmaydi.

Test yoki chegara · tests/resume_re_pause.rs:584,686 · qo‘shni yo‘l

## E103

**ERP · `control, valid_actor, suspension_write, resume`** · `src/core/production_map/temporary_pause.rs:18-43,111-125,131-205,249-274`

A yoki R, aniq assignment va amaldagi control. Vaqtincha to‘xtatishda egasi saqlanadi, davom ettirishda o‘zgaradi. Held input uchun session/apparat mosligi talab qilinadi.

Test yoki chegara · tests/temporary_pause.rs:375,520,640

## E104

**ERP · `attach_checkpoint, checkpoint, restore`** · `src/core/production_map/re_pause.rs:39-58,82-112,126-157`

Resumerni role/ref, fingerprint va resume id bilan tekshiradi. Oldingi paused yoki roll_detached va payload tiklanadi. Worker maydonlari session.clone orqali Resume qilganniki.

Test yoki chegara · tests/resume_re_pause.rs:325,389,453,584,686

## E105

**ERP · `re_pause`** · `src/db/postgres_production_map/re_pause.rs:53-89`

DB yo‘lida ham actor cheklangan. Avvalgi event bo‘lsa order, apparat, actor role va ref mos bo‘lishi kerak.

Test yoki chegara · tests/resume_re_pause.rs:389,453

## E106

**ERP · `control, cancel_started_work`** · `src/core/production_map/cancel_start.rs:27-43,66-90`

Cancel Start uchun control va A yoki R actor, apparatga joriy kirish, order va session shartlari bor.

Test yoki chegara · tests/cancel_start.rs:226,304

## E107

**ERP · `before_start_tx`** · `src/db/postgres_production_map/cancel_start/checkpoint.rs:127-161`

Checkpoint uchun oddiy yangi start, A actor va o‘zgarmagan boshlang‘ich omillar kerak. R uchun bu yerda olinmaydi.

Test yoki chegara · tests/cancel_start.rs:226,304 · A

## E108

**ERP · `execute`** · `src/db/postgres_production_map/cancel_start.rs:174-235,315-342`

Rollbackda ayni session, actor ref, token, checkpoint va asosiy yozuvlar tekshiriladi. Loginni almashtirish rollback emas.

Test yoki chegara · tests/cancel_start.rs:226,304

## E109

**ERP · `before_claim_tx, project`** · `src/db/postgres_production_map/scanned_wip.rs:62-86,397-478`

Qaytarish asosi A claim yo‘lida olinadi. Ref va saqlangan session, claim, inputdagi o‘zgarish va ish yozuvlari hisobga olinadi. R o‘sha asosni yarata olmaydi.

Test yoki chegara · tests/cancel_start/scanned_wip.rs:5,184,268,362

## E110

**ERP · `validate_scanned_wip_scope, scanned_wip_inputs`** · `src/core/production_map/scanned_wip.rs:58-84`

Apparat scope va order bosqichi skan tarixi uchun ham tekshiriladi.

Test yoki chegara · tests/cancel_start/scanned_wip.rs:5,184

## E111

**ERP · `apply_raw_material_stock_transitions_for_event_tx`** · `src/db/postgres_production_map/materials/stock.rs:29-109`

Barcode va orderga bog‘liq InUse, Consumed va completion harakatlari progressdan keladi. Login yoki revoke bu transitionlardan biri emas.

Test yoki chegara · tests/cancel_start.rs:226 · boshqa qaytarish

## E112

**ERP · `raw_material_assignments, require_tayyorlov_order_scope`** · `src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs:105-165`

Biriktirilgan xomashyoni DELETE qilish raw_material.assign va T bo‘lsa uning order doirasini tekshiradi. Bu skan WIP qaytarishdan alohida.

Test yoki chegara · PM X229 · endpointni jadval bilan tekshiring

## E113

**ERP · `raw_material_unlink_stock_guard`** · `src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_intake_candidates.rs:297-325`

M uchun ombor, guruh va apparat scope, ombor holati available, on_paddon yoki bo‘shligi tekshiriladi.

Test yoki chegara · PM X229 · joriy login almashuvi testi topilmadi

## E114

**ERP · `production_map_cancel_start`** · `src/http/handlers/admin/production_maps/cancel_start.rs:12-34`

A yoki R, qm va assignment bilan maxsus Cancel Start shartlariga o‘tiladi.

Test yoki chegara · tests/cancel_start.rs:226,304

## E115

**ERP · `production_map_temporary_pause`** · `src/http/handlers/admin/production_maps/temporary_pause.rs:12-34`

A yoki R, qm va assignment bilan vaqtincha pause yo‘li.

Test yoki chegara · tests/temporary_pause.rs:375,520,640

## E116

**ERP · `production_map_re_pause`** · `src/http/handlers/admin/production_maps/re_pause.rs:11-31`

A yoki R, qm va assignment bilan Resume bekor qilish yo‘li.

Test yoki chegara · tests/resume_re_pause.rs:389,453

## E117

**ERP · `production_map_scanned_wips, production_map_return_scanned_wip`** · `src/http/handlers/admin/production_maps/scanned_wip.rs:12-57`

Skan ro‘yxati va qaytarish alohida guardlarda. A yoki R, read va manage farqlanadi.

Test yoki chegara · tests/cancel_start/scanned_wip.rs:5,184

## M143

**V2 · `_workerCancelStartControl`** · `lib/src/features/production/presentation/orders/worker/cancel_start.dart:5-79`

Worker mode, control, egasi, grant, apparat va sinxron snapshot shartlari takroran tekshiriladi.

Test yoki chegara · test/admin_production_map_cancel_start_test_part.dart:55

## M144

**V2 · `_eligibleWorkerTemporaryPause, _runWorkerTemporaryPause`** · `lib/src/features/production/presentation/orders/worker/temporary_pause.dart:3-67`

Operator, qm va joriy apparat hamda control kerak. Eski run egasi bilan tenglik sharti yo‘q.

Test yoki chegara · test/admin_production_map_temporary_pause_test_part.dart:221,232,288

## M145

**V2 · `_workerRePauseControl, _runWorkerRePause`** · `lib/src/features/production/presentation/orders/worker/re_pause.dart:5-68`

Consistent in_progress, control va belongsTo. Bu helperda qm alohida tekshirilmaydi. Javobdan keyin mounted va scope mos bo‘lsa control tozalanib snapshot so‘raladi.

Test yoki chegara · test/admin_production_map_re_pause_test_part.dart:287,297,314

## M146

**V2 · `AdminResumePauseControl.belongsTo, adminRePauseResumedWork`** · `lib/src/core/api/admin/mobile_api_re_pause.dart:30-72`

A/R role + ref, retry oldida read scope, test mode va sintaksis filtrlari bor. POST da autentifikatsiya joriy tokendan.

Test yoki chegara · test/admin_production_map_re_pause_test_part.dart:287,297,314

## M147

**V2 · `_canReadScannedWips, adminReturnScannedWip chaqiruvi`** · `lib/src/features/production/presentation/orders/wip/scanned_wip.dart:15-30,88-104,142-169`

Laminatsiya yoki Cut, operator, qr va assignment tarix uchun. Manage va canReturn qaytarish uchun alohida.

Test yoki chegara · test/admin_production_map_cancel_start_test_part.dart:55 · boshqa rollback

## M148

**V2 · `_unlinkMaterialAssignment`** · `lib/src/features/production/presentation/orders/detail/read_only_sheet.dart:1313-1348`

Unlink uchun foydalanuvchi tasdig‘i va mounted tekshiriladi. Serverda xomashyo sharti alohida.

Test yoki chegara · PM X230 · transitionga bevosita test topilmadi

## M149

**V2 · `_workerRePauseControl chaqiruvchi long-press menyu`** · `lib/src/features/production/presentation/orders/production_orders_state.dart:2319-2368,2455-2473`

Worker long press displayda rePause != null hisoblanadi va tanlov yuboriladi. Serverdagi qm guardi saqlanadi.

Test yoki chegara · test/admin_production_map_re_pause_test_part.dart:287,297,314

## M150

**V2 · `showAccountSwitcherSheet`** · `lib/src/features/auth/presentation/account_switcher_launcher.dart:12-54`

Faqat hozirgi endpoint akkauntlari. Muvaffaqiyatli switchdan so‘ng sheet mounted bo‘lsa pop va root homeRoute ga toza stack. Add alohida route.

Test yoki chegara · test/app_shell_profile_switch_test.dart:21,72

## M151

**V2 · `_hasSavedAccounts, build`** · `lib/src/features/auth/presentation/app_entry_screen.dart:92-135`

Rootda tanlov shu endpoint bilan filtrlanadi. Switch PIN va controllerdan keyin mounted bo‘lsa toza homeRoute. Add orqali login.

Test yoki chegara · test/app_entry_saved_accounts_test.dart:83,109

## M152

**V2 · `_select, _verifyAndSwitch, _switch, _accountSubtitle`** · `lib/src/features/auth/presentation/account_switcher_sheet.dart:52-113,171-194,295-340,375-393`

Tanlashda aktiv ID va busy bloklanadi. PIN faqat tanlangan profil uchun yoqilgan bo‘lsa. Xatoda accountSwitchFailed. A subtitle saqlangan apparatus label va qoldiq sonini ko‘rsatishi mumkin.

Test yoki chegara · test/account_switcher_sheet_test.dart:12,51,82

## M153

**V2 · `_runExclusive, _runBestEffort, _runSessionBestEffort`** · `lib/src/core/session/accounts/account_switch_controller.dart:220-247`

Store busy himoyasi. Push, server logout, local security hook xatosi controllerda yutilishi mumkin. Bu local logoutni to‘xtatmaslik niyatiga mos.

Test yoki chegara · test/account_switch_controller_test.dart:149,204,303

## M154

**V2 · `remove`** · `lib/src/core/session/accounts/saved_account_store_SavedAccountStore_methods_01.dart:278-323`

Metadata yozish xatosida eski marker va akkaunt qaytariladi, lekin tiklanuvchi secret o‘chirishga urinish baribir bor. Ikki amal ham xato bo‘lsa incomplete qaytadi.

Test yoki chegara · test/saved_account_store_test.dart:297,383

## M155

**V2 · `_stopWorkerLiveStream, stream subscription`** · `lib/src/features/production/presentation/orders/sync/live_state.dart:218-239,327-339,500-513`

Stream to‘xtatishda reconnect timer, request va listener umrini ajratadi. Subscription cancellation await qilinmaydi.

Test yoki chegara · test/production_snapshot_store_test.dart:301 · diskdagi alohida generation

## M156

**V2 · `_canonicalCacheEnabled, _flushCanonicalCache`** · `lib/src/features/production/presentation/orders/sync/snapshot_cache.dart:104-121,139-150,289-339`

Dispose va lifecycle save avtomatik emas. Enabled, owner, validation, epoch, pending va identity shartlari bor. Worker scope bo‘sh bo‘lmasligi kerak.

Test yoki chegara · test/production_snapshot_store_test.dart:266,286,301

## M157

**V2 · `SessionBluetoothPrinter`** · `lib/src/core/printing/session_bluetooth_printer.dart:5-32`

Kommentariy keyingi kirishda qayta tanlashni kutadi. Static maydon app process bilan saqlanadi. logoutda forget chaqiruvi topilmadi.

Test yoki chegara · M73 va M92 · ikki login testi topilmadi

## M158

**V2 · `_performStoredAccountReauthentication`** · `lib/src/core/api/mobile_api.dart:556-601`

Faol akkauntni Future ishlaganida o‘qiydi. Muvaffaqiyatdan keyin upsert makeActive va setSession. M22 dagi refreshedId tengligi bu branchda yo‘q. Credential yo‘q yoki xato bo‘lsa clearActive va clear.

Test yoki chegara · test/mobile_api_saved_accounts_test_helpers_part_01.dart:141,182,234,427

## M159

**V2 · `SessionProfile.accessRole, hasWorkspaceAccess`** · `lib/src/features/shared/models/app_models_declarations_part_06.dart:98-163`

Workspace grantlari va rolga qarab accessRole tanlanadi. Faqat queue grantlari null berishi mumkin. setSession avtomatik reset kaliti shu qiymat yoki custom hamda ref, SavedAccount ID asl role bilan.

Test yoki chegara · test/route_access_test.dart:32,53

## M160

**V2 · `ErpnextStockMobileApp.build, MaterialApp.builder`** · `lib/src/app/app.dart:39-45,60-64,79-117`

Tarmoq, chat, inventory, production warm, notification va lock route childni o‘rab turadi. Ular bitta worker ekraniga bog‘liq emas.

Test yoki chegara · test/production_queue_warm_runtime_test.dart:206,221,295 · alohida wrapper

## M161

**V2 · `NetworkRequirementRuntime._checkBackend, _showOfflineMessage`** · `lib/src/core/network/network_requirement_runtime.dart:21-88`

Birinchi frame va resume, isLoggedIn bo‘lsa healthz. Transport warmup va GET uchun 3 s dan timeout. Xatoda o‘z kontekstidan dialog chaqiradi. Health bearer yoki grantni tekshirmaydi.

Test yoki chegara · Navigator konteksti alohida sinov talab qiladi

## M162

**V2 · `showNetworkRequiredDialog`** · `lib/src/core/network/network_required_dialog.dart:6-17,32-60`

Internet kerak dialogi barrierDismissible va Yopish. Navigator mos bo‘lsa dismissible. Action uchun doimiy authorization barrier emas.

Test yoki chegara · Tarmoqqa ulanmasdan widget tekshiruvi alohida

## M163

**V2 · `SecurityController.didChangeAppLifecycleState`** · `lib/src/core/security/state/security_controller.dart:215-255`

Loaded va autentifikatsiya band emas. Inactive, paused, hidden da PIN bo‘lsa shield. Resumeda suspend branch yoki avvalgi background va PIN bo‘lsa lock. Token expiry tekshiruvi emas.

Test yoki chegara · test/security_controller_profile_pin_test.dart:12,77,103,144

## M164

**V2 · `AppLockGate.build`** · `lib/src/core/security/gate/app_lock_gate.dart:28-72`

Avvalgi child stackda qoladi. Locked bo‘lsa IgnorePointer va overlay, privacy shield alohida. ERPga so‘rov bu yerda emas.

Test yoki chegara · test/security_controller_profile_pin_test.dart:77 · logic

## M165

**V2 · `_ProductionOrdersScreenState.didChangeAppLifecycleState`** · `lib/src/features/production/presentation/orders/production_orders_state.dart:344-384`

Resumed bo‘lmasa queue cache flush shartli. Admin boshqa holatda live stop. Worker faqat paused, hidden, detached da stop, resume da _resumeWorkerLive.

Test yoki chegara · test/admin_production_map_worker_recovery_test_part.dart:15,163,204

## M166

**V2 · `_ProfileScreenState.initState, didChangeAppLifecycleState`** · `lib/src/features/shared/presentation/profile_screen.dart:86-111,241-246`

Birinchi builddan keyin cached avatar. Resumeda mounted bo‘lsa profilni so‘raydi. OnRefresh ham shu yo‘l.

Test yoki chegara · test/mobile_api_auth_profile_test.dart:55 · API

## M167

**V2 · `_refreshProfile`** · `lib/src/features/shared/presentation/profile_screen__ProfileScreenState_methods_01.dart:19-41`

Oddiy profile GET, avatar, keyin mounted va displayName qayta yoziladi. Bu yerda apparatus-only parametr yo‘q.

Test yoki chegara · test/app_session_saved_account_test.dart:48 · metadata

## M168

**V2 · `_MaterialTaminotchiHomeScreenState._refreshProfile`** · `lib/src/features/material_taminotchi/presentation/material_taminotchi_home_screen_widgets_part_01.dart:131-146,275-285`

OnRefresh oddiy profil so‘raydi. Xato bo‘lganda ham mounted bo‘lsa rebuild. Bu lifecycle avtomatik refresh emas.

Test yoki chegara · test/mobile_api_auth_profile_test.dart:55 · API

## M169

**V2 · `initState, _refreshProfileScope, _restoreLastPrintDevice`** · `lib/src/features/gscale/presentation/gscale_mode_screen.dart:158-187`

GScale kirim rejimida init bilan to‘liq profil va alohida qurilma restore. Xatoda eski model bilan davom etish izohlangan. Session Bluetooth ham o‘qiladi.

Test yoki chegara · M70 · kirishda profil almashuvi testi topilmadi

## M170

**V2 · `InventoryLiveRuntime._synchronize, didChangeAppLifecycleState`** · `lib/src/core/inventory/inventory_live_runtime.dart:24-58`

Inventory grant yoki T + preparation.access. Revision va foreground bo‘yicha configure yoki reset. Profilni o‘zi yuklamaydi.

Test yoki chegara · test/production_queue_warm_runtime_test.dart:221 · boshqa runtime

## M171

**V2 · `didChangeAppLifecycleState`** · `lib/src/features/preparation/presentation/preparation_cutting_work_screen.dart:229-237`

Resumed va _current bo‘lsa live.start va refresh. Aks holda live.stop. Worker-apparatus birinchi Future qiymatini yangilash bilan bir xil emas.

Test yoki chegara · test/preparation_cutting_work_screen_test.dart:28,92

## M172

**V2 · `didChangeAppLifecycleState, dispose`** · `lib/src/features/preparation/presentation/preparation_work_map_screen.dart:109-125`

Joriy bo‘lsa resumeda live va refresh, qolgan holatlarda stop.

Test yoki chegara · test/preparation_snapshot_recovery_test.dart:36,72

## M173

**V2 · `_sessionChanged, didChangeAppLifecycleState`** · `lib/src/features/production/presentation/orders/preparation/preparation_list.dart:211-249`

Scope almashganda sahifani qayta ochish talabi. Resume reload, hidden, paused, detached da stop.

Test yoki chegara · test/preparation_snapshot_recovery_test.dart:36 · yaqin

## M174

**V2 · `PreparationFormulaLibraryStore.attach, detach, _sessionChanged, _reset, _startLive, _stopLive`** · `lib/src/features/preparation/state/preparation_formula_library_store.dart:14-111,278-328,345-379`

Read scope bo‘yicha kolleksiya, per-product, pending va cursor. Inactive ham visible. Oxirgi ekran ketsa stream to‘xtaydi. Scope o‘zgarsa generation oshib ro‘yxatlar chiqariladi.

Test yoki chegara · test/preparation_formula_library_test.dart:43,141

## M175

**V2 · `_QolipHomeScreenState`** · `lib/src/features/qolip/presentation/qolip_home_screen_models_resplit_part_01.dart:6-22,40-81`

Q roliga preserveHome. Revision va storage listener, route qaytganda hamda active resume da quiet refresh. Blok tartibi doimiy global kalit.

Test yoki chegara · test/qolip_home_location_revision_test.dart:18,70

## M176

**V2 · `_handleHomeSessionChange`** · `lib/src/features/qolip/presentation/qolip_home_screen_refresh.dart:12-41,67-99`

Role yoki scope almashganda pending, indeks, lokatsiyalar, qidiruv va tanlovlar tozalanadi. Q bo‘lsa qayta load.

Test yoki chegara · test/qolip_home_location_revision_test.dart:70 · refresh

## M177

**V2 · `_applySavedBlockOrder, _saveBlockOrder, _blockKey`** · `lib/src/features/qolip/presentation/qolip_home_screen__QolipHomeScreenState_methods_01.dart:89-118`

Tartib normallangan blok nomlari ro‘yxati. Yangi javobdan mos bloklarni joylaydi. Eski blok ma’lumotining o‘zini preferencesdan yasamaydi.

Test yoki chegara · test/qolip_home_location_revision_test.dart:18

## M178

**V2 · `QolipStorageWatch._seed, _watch, _stop, _waitQolipStorageRevision`** · `lib/src/core/api/qolip/mobile_api_qolip_storage_watch.dart:3-43,55-141`

Shared HTTP wait. Scope, abort identity, iste’molchi va login guard. Revision almashsa invalidateStorage, 401/403/404 qolsa null, abort bilan stop. Boshqa xatoda 3 s kutish.

Test yoki chegara · test/qolip_home_location_revision_test.dart:70 · UI

## M179

**V2 · `main, buildAppRoot`** · `lib/main.dart:49-70`

Normal build DevicePreview disabled va ErpnextStockMobileApp. App ichida yana MaterialAppdan yuqorida navigator qo‘shadigan production wrapper bu funksiyada ko‘rinmadi.

Test yoki chegara · Network kontekstini izolyatsiyada tekshirish kerak

## M180

**V2 · `MobileApi._get, _post, _put, _sendAuthorized`** · `lib/src/core/api/mobile_api.dart:313-336,363-434,453-486,506-518`

Oddiy so‘rovlar uchun default 10 s. Tanlangan GET retryTransient=true bo‘lsa resilientApiRead. Mutationlar epochni o‘zgartiradi. 401 retry boshqa qatlam.

Test yoki chegara · test/mobile_api_read_reliability_test.dart:42,75,107

## M181

**V2 · `isTransientApiReadFailure, resilientApiRead`** · `lib/src/core/network/resilient_api_read.dart:6-79`

Tanlangan GET ikkita urinishgacha, default 10 s urinish va 15 s umumiy limit. Timeoutda abort signali. ClientException tasnifi, HTML va 502/503/504. 401/403 bu transport retry emas.

Test yoki chegara · test/mobile_api_read_reliability_test.dart:42,55,75

## M182

**V2 · `ResilientIrohRoute.send`** · `lib/src/core/network/resilient_iroh_route.dart:92-98,254-301`

Native yo‘lda yozuv yuborilmaganligi aniq bo‘lsa HTTPga o‘tish mumkin. HTTP dan nativega noma’lum yozuv qaytarilmaydi. GET/HEAD va qo‘shimcha retry mustaqil.

Test yoki chegara · test/resilient_iroh_route_test.dart:170,207,233,279

## M183

**V2 · `_locked, _reload, _submit`** · `lib/src/features/preparation/presentation/preparation_screen.dart:87-110,122-153,189-218,348-380`

Pending buyruq mavjud bo‘lsa oddiy submitni cheklaydi. Oldingi payload bilan qayta urinish uchun tugma bor. Reload mutatsiyani o‘zi yubormaydi.

Test yoki chegara · test/preparation_snapshot_recovery_test.dart:36,72 · read

## M184

**V2 · `_load, _submit`** · `lib/src/features/preparation/presentation/preparation_order_consumption.dart:45-82,131-149,203-225`

Pending consumptions va ayni order bo‘lsa replay tugmasi. Yangi orderga avtomatik tatbiq etmaydi.

Test yoki chegara · Oldingi actor, yangi rol va pending uchun bevosita test topilmadi

## M185

**V2 · `_load, _submit`** · `lib/src/features/preparation/presentation/material_paddon_receipt_dialog.dart:114-127,196-244,547-562`

T yoki M contextdagi pending ma’lumot tiklanadi. Mavjud payload uchun retry foydalanuvchi amaliga bog‘liq.

Test yoki chegara · Paddon uchun logout bilan end-to-end test topilmadi

## M186

**V2 · `_pendingAttachment, _save`** · `lib/src/features/preparation/presentation/preparation_production_paddon_picker.dart:115-118,163-191,349-399,595-606`

Inventory attach va tayyorlov attach boshqa storage key. Xatoda pending qayta o‘qiladi. Retry uchun oldingi payload muhim.

Test yoki chegara · test/preparation_production_journal_test.dart:1216 · yaqin

## M187

**V2 · `rawSplitPending va rawSplitIssuePending chaqiruvlari, _save, _saveIssue`** · `lib/src/features/raw_material_split/presentation/raw_material_split_screen.dart:108-137,283-316,335-362,624-645`

Saved buyruq va muammo alohida, UI replay tugmalari mavjud.

Test yoki chegara · test/raw_material_split_test.dart:189,926,951,971,981

## M188

**V2 · `_submitPreparationCommand`** · `lib/src/core/api/preparation/mobile_api_preparation.dart:278-357`

Pending muvaffaqiyatli saqlanmaguncha POST yo‘q. Eski payload farq qilsa rad. Send, 401 retry va oxirida key check. Natija yoki aniq domain 4xx kodlarida remove, auth yoki noaniq javobda saqlanishi mumkin.

Test yoki chegara · test/preparation_snapshot_recovery_test.dart:36 · adjacent

## M189

**V2 · `_paddonAttachmentKey, _inventoryPaddonAttachmentKey, _paddonIssueKey`** · `lib/src/core/api/preparation/mobile_api_material_paddons.dart:82-133,294-331,341-377`

Attachment, inventory, issue va labels uchun suffixlar va guardlar turli. Ayrim yo‘llar umumiy submitni chaqiradi.

Test yoki chegara · test/preparation_production_journal_test.dart:1216 · tanlov

## M190

**V2 · `_runRezkaAstatkaReport`** · `lib/src/features/production/presentation/orders/detail/read_only_sheet.dart:2924-2980,3013-3050`

Snapshot requestResult bo‘lsa pending o‘chadi. Aks holda eski request tasdiq bilan. POST xatosida 409 queue_action_not_allowed maxsus tozalaydi. 403 saqlaydi.

Test yoki chegara · test/admin_production_map_rezka_astatka_safety_test_part.dart:135,252

## M191

**V2 · `_runIntegratedLaminationAstatka`** · `lib/src/features/production/presentation/orders/worker/layer_remainders.dart:17-76,162-190,275-289`

GET natijasi yoki oldingi request bilan dialog. atomicPostSubmitted va contextCurrent bo‘lsa POSTdagi 400,403,404,409,422 uchun draft olib tashlanadi. Reconciliation GET xatosi boshqa.

Test yoki chegara · test/lamination_layer_remainder_sheet_test.dart

## E118

**ERP · `authorize, split`** · `src/http/handlers/raw_material_split.rs:20-40,50-56,104-141`

Session kerak. H uchun raw_material.split. I uchun principal active, store alohida preparation scope qo‘llaydi. Oddiy forbidden va raw_split_scope boshqa javoblar.

Test yoki chegara · test/raw_material_split_test.dart:981 · V2 mock

## E119

**ERP · `PostgresRawMaterialSplitStore::split`** · `src/db/postgres_raw_material_split.rs:278-311`

Oldingi receipt qidiruvi owner_ref, owner_role va request_id bo‘yicha. Mos request_json bo‘lsa oldingi response qaytadi. Yangi I scope tekshiruvi bu lookupdan keyin. Issue bo‘yicha I cheklovi oldin.

Test yoki chegara · test/raw_material_split_test.dart:926,971 · V2, PostgreSQL bajarilmadi

## E120

**ERP · `authorize, require_preparation_access, snapshot, receipt, consumption`** · `src/http/handlers/preparation.rs:55-77,259-272,366-378,441-451`

T va preparation.access keyingi murojaatda. Snapshot yoki commanddan oldin actor tekshiriladi.

Test yoki chegara · test/preparation_snapshot_recovery_test.dart:72 · V2

## E121

**ERP · `paddon_actor, inventory_material_scope, receive_raw_material_paddon`** · `src/http/handlers/preparation/paddons.rs:9-82,133-162,201-225`

T uchun preparation.access. M uchun o‘qish va yozishda GscaleCatalogRead va GscalePrint farqli. Inventoryda qo‘shimcha shart bor.

Test yoki chegara · test/preparation_production_journal_test.dart:1216 · V2

## E122

**ERP · `production_map_apparatus_transfer`** · `src/http/handlers/admin/production_maps/move_run.rs:30-71`

Transfer uchun workspace yoki production manage va joriy principal. Mobil pending kaliti huquq bermaydi.

Test yoki chegara · test/apparatus_transfer_retry_test.dart:52,72,94 · V2 mock

## E123

**ERP · `production_map_laminatsiya_astatka, production_map_rezka_astatka`** · `src/http/handlers/admin/production_maps/astatka.rs:193-248,340-405`

Workspace yoki production manage yoki queue manage, non-admin uchun tegishli apparat shartlari. Rezka snapshot va write oldidan joriy assignmentga qaraydi.

Test yoki chegara · test/admin_production_map_rezka_astatka_safety_test_part.dart:135 · V2

## E124

**ERP · `record_rezka_astatka, rezka_astatka_snapshot`** · `src/core/production_map/astatka/service.rs:119-171,265-290`

Joriy grant va apparat guardidan o‘tgandan keyin actor hamda request_id bo‘yicha oldingi natija qidiriladi. Order va apparat mosligi ham muhim.

Test yoki chegara · test/admin_production_map_rezka_astatka_safety_test_part.dart:252 · V2

## M192

**V2 · `_canRetryWorkerRead, _workerReadErrorText, _invalidateQueueSnapshotContract`** · `lib/src/features/production/presentation/orders/sync/live_state.dart:53-62,242-258,272-324,981-1017`

401,403, unauthorized, forbidden va noto‘g‘ri contract worker retry ni to‘xtatadi. Forbidden va assignment GET haqiqatan o‘zgarsa yangi start. Retryable da reconnecting xabari.

Test yoki chegara · test/admin_production_map_worker_recovery_test_part.dart:248,272,328
