# Mobile V2 qaror zanjiri

Fayl yo‘llari Mobile V2 ildiziga nisbatan. [139 nomlangan route](routes.csv) uchun haqiqiy router case va ochiq paketlar, [912 sintetik profil](../decision-tables/route-profiles.csv) uchun home va ochiq manzillar alohida saqlangan. `all` va yakka kodli profillar birinchi jadvalga qo‘shilmagan. Ular login filtridan mustaqil Dart sinovlari.

1. `lib/src/core/api/auth/mobile_api_auth_profile.dart:126–142` login javobining yuqori darajadagi `capabilities` va assignment maydonlarini profilga qo‘shadi. `:262–288,334–347` yangilashda list bo‘lmasa bo‘sh ro‘yxat tanlaydi. `lib/src/core/session/state/app_session.dart:34–41,221–247,288` token, profil va ref bilan holatni belgilaydi.
2. `lib/src/features/shared/models/app_models_declarations_part_06.dart:33–62,80–95` SessionProfile.fromJson ro‘yxatni satrga cast qiladi, `contains` aynan mos kodni talab qiladi. `hasAnyCapability` OR. `hasWorkspaceAccess`, `isCapabilityOnlyProfile` va `accessRole` (:97–165) home va original role o‘rniga qo‘yilmaydi. `lib/src/core/session/state/app_session.dart:44–151` home birinchi mos tarmoq, `canUseAdminComponents` admin yoki haqiqiy brigader + kod.
3. `lib/src/app/app_router_AppRouter_resplit_class.dart:11` → `lib/src/app/access/route_access.dart:7–122` → `lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart:4–14` rad etsa `_CapabilityDeniedScreen`. Nomlangan route bilan ichki sheet, drawer va bevosita Navigator.push yo‘llari farqlanadi. Parametr kerak bo‘lsa ruxsatning o‘zi yetmaydi. Faqat apparatusPaddons yo‘lida query ajratiladi.
4. `RouteAccess.allows` tayyorlov ishchisida :25–35 maxsus ro‘yxatdan darhol qaytadi, boshqa rollarda shu ikki worker sahifasi yopiq. Login, profil, PIN, chat istisnolaridan keyin login tekshiriladi. :54–83 kunlik chiqindi, qabul, metalayzer, material paddonlari va inventory. :84–93 rezka master va brigader uchun kod AND yopiq ro‘yxat. :94–115 tayyorlov, savdo, qolip transfer, sozlama va split chegarasi. :116–120 `routeCapabilities` OR, topilmasa deny. Ro‘yxatlar `lib/src/app/access/role_routes.dart:3–86` va `lib/src/app/access/route_capabilities.dart:3–248`.
5. `test/route_access_test.dart:17,32,53`, `test/app_route_capability_test.dart:79,96,155,170,209`, `test/brigader_role_test.dart:77,116` va `test/rezka_master_role_test.dart:20` route tekshiradi. Tugma va HTTP rad javobi har bir amal bo‘yicha alohida.

### Lokal JSON chegaralari

```text
{} => aparatchi / queue=false
{capabilities: null} => aparatchi / queue=false
{capabilities: []} => aparatchi / queue=false
{capabilities: [pm.unknown]} => aparatchi / queue=false
{capabilities: [apparatus.queue.read ]} => aparatchi / queue=false
{capabilities: [null]} => _TypeError
{capabilities: bad} => _TypeError
{role: unknown} => FormatException
{assigned_apparatus: [title]} => FormatException
{role: omborchi} => werka / queue=false
```

Bu natijalar `SessionProfile.fromJson` ga berilgan sintetik qiymatlar. Haqiqiy ERP payloadni buzib yuboradi degan xulosa chiqarilmaydi. Keshlangan eski rollar va offline sessiyalar bu audit doirasiga kirmaydi.

## Menyu va ekran reyestri

[Ekranlar](screens.csv) · [Navigatsiya havolalari](navigation.csv) · [UI va API](call-sites.csv) · [Rollar](../permissions/aliases.md)

83 ta nomlangan route konteksti 66 ta bevosita ekran sinfiga boradi. Yana 19 ta ichki sinf bilan 85 ta ekran tekshirildi. Bir xil sinf turli parametrlar bilan ochilganda bir marta sanaldi. Menyu qobig‘i, vaqtinchalik dialog, sheet va fallback alohida ekran sifatida qo‘shilmadi.

| Kontekst | Qaror | Manba |
| --- | --- | --- |
| Admin, B, S | ManagementHomeAccess.showsAction tekshiruvidan o‘tgan sahifalar. S uchun mahsulot, foydalanuvchi, kontragent va map editor bosh menyuda yashirin. Summary pr bilan. Yaratish menyusi o‘zining RouteAccess filtrini ishlatadi. | `lib/src/features/management/logic/management_home_access.dart:15–22` • `lib/src/features/management/logic/sales_manager/home_actions.dart:3–9` • `lib/src/features/management/presentation/widgets/home_menu.dart:60–181` • `lib/src/features/management/presentation/widgets/management_navigation_drawer.dart:48–205` • `lib/src/features/management/presentation/widgets/management_create_menu.dart:12–48` • `lib/src/features/admin/presentation/admin_create_hub_screen.dart:23–53` • `lib/src/features/management/presentation/management_home_screen.dart:34–66` |
| A va R | R uchun ishchi va qo‘shimcha sozlamalar. Kunlik ish uchun operator va kamida bitta canonical assigned ID. Chiqindi va inventory uchun canOpen. Paddon bo‘limlari katalog hamda assignmentdan. | `lib/src/features/aparatchi/presentation/widgets/aparatchi_navigation_drawer.dart:165–245` |
| T va I | PreparationWorkerDock faqat queue va profil. PreparationWorkerDrawer barcha enum qiymatlarini, shu jumladan daily va dailyWaste ni chiqaradi. Ishchi va master uchun alohida o‘tishlar. | `lib/src/features/preparation/presentation/preparation_navigation.dart:14–24,31–81,342–376` • `lib/src/features/preparation/presentation/preparation_worker_workspace.dart:31` |
| H | Split va tarix bir xil grant kontekstida. I uchun tarix alohida istisno. | `lib/src/features/raw_material_split/presentation/raw_material_split_navigation.dart:13–14,63–93` • `lib/src/app/access/route_access.dart:25–35,110–115` |
| M | Kirim, material biriktirish va ombor tugmalari route bo‘yicha. QR yoki biriktirishda guruh bo‘sh bo‘lsa xabar bilan to‘xtaydi. Inventory ichidagi paddon tabida scale, qo‘shishda print, skan qilishda scale talab qilinadi. | `lib/src/features/material_taminotchi/presentation/material_taminotchi_home_screen_widgets_part_01.dart:175–225,248` • `lib/src/features/material_taminotchi/presentation/material_taminotchi_home_screen_declarations_part_02.dart:101–121` • `lib/src/features/material_taminotchi/presentation/widgets/material_taminotchi_navigation_drawer.dart:30–66` • `lib/src/features/inventory/presentation/inventory_movements_screen.dart:126–149,263,301–305` • `lib/src/features/preparation/presentation/preparation_production_screen.dart:650–670` |
| Q, Z, W, Y | Ish joyiga xos drawer va tablar. Q mahsulot transferi maxsus rolga bog‘langan. Z va W yopiq ro‘yxat bilan ishlaydi. Bo‘yoqchida ochilgan ekran so‘rov uchun getpaint bermaydi. | `lib/src/features/qolip/presentation/widgets/qolip_navigation_drawer.dart:28–113` • `lib/src/features/metalayzer/presentation/metalayzer_navigation.dart:69–82` • `lib/src/features/waste/presentation/waste_navigation.dart:68–75` • `lib/src/features/boyoqchi/presentation/widgets/boyoqchi_navigation_drawer.dart:29–35` • `lib/src/app/access/route_access.dart:58–72,101–104` |
| Kalkulyator | Navigator orqali ichki sahifa ham ochiladi. Bosh menyudagi o‘tishni yopish shu tugmani avtomatik yashirmaydi. | `lib/src/features/production/presentation/calculator/calculation_actions.dart:15–84` |

`navigation.csv` fayli AppRoutes ga bog‘langan feature satrlarini ham beradi. Belgilangan sahifa yoki orqaga qaytish havolasi yangi kirish yo‘lini isbotlamaydi. Quyidagi kalitlar uchun feature ichida to‘g‘ridan-to‘g‘ri konstanta topilmadi — adminApparatusCreate, adminApparatusGroups, adminQueuePolicies, adminRawMaterialRules, materialPaddons, preparationTransferHistory. Bularni bir xil klassdagi tab va muqobil o‘tish manbasi bilan tekshirish kerak.

`call-sites.csv` dagi qo‘shimcha havolalar funksiya nomi bo‘yicha nomzod. Bitta yordamchi ko‘p sahifada ishlatiladi. Aniq qaror uchun moduldagi callback, UI sharti, endpoint va testni birga ko‘ring. 385 ta foydalanuvchi amali va 200 ta avtomatik so‘rov yo‘li topildi. 34 ta yo‘lda faol UI tasdiqlanmadi. Bu oxirgi guruhda backendni V2 radiga tenglashtirmadik.

## API manbasini o‘qish

[Chaqiriq nuqtalari](call-sites.csv) da API funksiyasi nomi turgan satr ko‘rsatilgan. Qavsdagi `manzil` aynan shu funksiya ichida to‘liq HTTP yo‘li yozilgan qo‘shimcha satrni bildiradi. Qavs bo‘lmasa yo‘l fragment, yordamchi, parametr yoki delegatsiya orqali tuzilishi mumkin. [UI tasdiqlanmagan variantlar](unconfirmed.csv) da ayni GET, POST, PUT, PATCH yoki DELETE yoxud ichki buyruq uchun kirish nuqtasi topilmagan. Bir xil yordamchi boshqa buyruqda ishlashi mumkin.
