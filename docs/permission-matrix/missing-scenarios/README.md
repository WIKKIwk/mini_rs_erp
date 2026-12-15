# Yetishmayotgan testlar

Kod nusxalari · ERP `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` · Mobile V2 `ed74dd5c68f6323dffef7c03e2caa32de1453fa9`.

[Barcha amal yo‘llari bo‘yicha spetsifikatsiya](scenarios.csv) · [Qoplama](../test-coverage/README.md) · [Standart matritsa](../permission-matrix.csv)

Quyidagi 53 ta ssenariy koddagi farqlarni tekshiradi. Har bir sinovda bir xil sintetik principal, assigned qiymatlar, bir xil obyekt va boshlang‘ich holat ishlatiladi. Tugma borligi, enabled holati, HTTP yuborilishi, middleware, handler va yozilgan natija alohida kuzatiladi. Rad holatida yozuv yoki qoldiq o‘zgarmasligi tekshiriladi. Kelishilmagan biznes siyosatini testda oldindan ruxsat deb belgilamang.

## PM-001

[PM-001](../inconsistencies/README.md#pm-001) · Tizimdagi tayyorlov masteri ID si custom rol sifatida ham saqlanadi · [X004](../end-to-end/02.md#x004)

- **Given** — Rol yozishga haqli admin. ID tayyorlov_masteri, nom va production.map.read mavjud.
- **When** — Custom paket yaratish amali tekshiriladi. `PUT /v1/mobile/admin/roles`.
- **Then** — Saqlash va qayta o‘qish bitta ID ni bir xil talqin qilsin. rezka_master rezerv holati va oddiy unikal ID saqlanishi yonma-yon tekshirilsin.

## PM-002

[PM-002](../inconsistencies/README.md#pm-002) · Rol ekranini ochish va sakkiz manbani yuklash turli grantlarga bog‘liq · [X569](../end-to-end/32.md#x569)

- **Given** — A yoki D ga faqat role.capability.read berilgan, yangi profil, bo‘sh ekran.
- **When** — Rol oynasi uchun umumiy sozlama amali tekshiriladi. `GET /v1/mobile/admin/settings`.
- **Then** — Bitta rr bilan ekran va har bir mustaqil javobni qayd eting. rr + sr + pr + cr + cat bilan yuklanishni, cr olib tashlanganda user list rad etilishini alohida tekshiring.

## PM-003

[PM-003](../inconsistencies/README.md#pm-003) · Rolni saqlash va biriktirish uchun manage yetishmasligi · [X004](../end-to-end/02.md#x004)

- **Given** — D ga rr + sr + pr + cr + cat berilgan, rw yo‘q. Paket formasi haqiqiy va birinchi yuklash tugagan.
- **When** — Custom paket yaratish amali tekshiriladi. `PUT /v1/mobile/admin/roles`.
- **Then** — O‘qish muvaffaqiyatli, manage yo‘q holatda o‘zgarish saqlanmasin. UI va PUT qarori birga tekshirilsin. rw qo‘shilganida mos target o‘tsin, B uchun rezerv target rad etilsin.

## PM-004

[PM-004](../inconsistencies/README.md#pm-004) · Sales umumiy order oynasida hujjat raqami so‘raladi · [X090](../end-to-end/05.md#x090)

- **Given** — Sales Manager, zakaz- prefiksli oddiy order va long press menyusi. Faqat ishlab chiqarish bilan umumiy yo‘l.
- **When** — Hujjat raqami va revisionni olish amali tekshiriladi. `GET /v1/mobile/admin/production-maps/order-document-number`.
- **Then** — S da raqam GET va PUT rad etilishini, umumiy order-edit o‘tishini va UI rad javobini qanday berishini bitta fixture bilan qamrang. B va D nazorat bo‘lsin.

## PM-005

[PM-005](../inconsistencies/README.md#pm-005) · Apparat sozlamalarida admin.access ning o‘zi yetmaydi · [X033](../end-to-end/04.md#x033)

- **Given** — Faqat admin.access li profil. Uskuna sozlamasi ochildi.
- **When** — Mashina turlari va mavjud parametrlar amali tekshiriladi. `GET /v1/mobile/admin/apparatus/options`.
- **Then** — adm bilan katalog va options natijalarini ajrating. adm + read bilan o‘qish, adm + pm bilan haqiqiy revision tahririni tekshiring.

## PM-006

[PM-006](../inconsistencies/README.md#pm-006) · Xarita muharriri, katalog va tahrir tekshiruvi teng emas · [X073](../end-to-end/05.md#x073)

- **Given** — Bir profilda map.edit va sr, ikkinchisida map.read va cat. Umumiy home orqali ochish bilan orderdan kirish ajratiladi.
- **When** — Tahrir uchun revision va qulflangan tugunlar amali tekshiriladi. `GET /v1/mobile/admin/production-maps`.
- **Then** — Read-only, edit-only va read + edit + cat to‘plamlarida editor, katalog va PUT ni farqlang. Sales mustaqil yangi map yarata olmasin.

## PM-007

[PM-007](../inconsistencies/README.md#pm-007) · Order tahririda route dan oldingi GET · [X087](../end-to-end/05.md#x087)

- **Given** — Order read va katalogi bor, edit yo‘q profil. Yoki faqat production.order.edit va tegishli order.
- **When** — Order tahrir manbasi amali tekshiriladi. `GET /v1/mobile/admin/production-maps/order-edit`.
- **Then** — read + cat, edit va read + cat + edit bilan bir xil ochiq orderni solishtiring. Eski revision bilan qayta yozish yopiq qolsin.

## PM-008

[PM-008](../inconsistencies/README.md#pm-008) · Faqat navbatni o‘qiy oladigan apparatchida ish tugmalari · [X126](../end-to-end/07.md#x126)

- **Given** — A, faqat apparatus.queue.read, biriktirilgan faol uskuna va sinxron, Start berilgan birinchi order.
- **When** — Start amali tekshiriladi. `POST /v1/mobile/admin/production-maps/queue-action`.
- **Then** — qr bilan haqli o‘qish va yozishga radni juft tekshiring. qr + qm bilan shu assigned Start o‘tsin. Begona uskuna, stale contract, tayyor bo‘lmagan stage hamon rad etilsin.

## PM-009

[PM-009](../inconsistencies/README.md#pm-009) · Re-pause, Reopen preview va Reclose uchun checkpoint grant o‘rnini bosmaydi · [X143](../end-to-end/08.md#x143)

- **Given** — A, qr bor va qm yo‘q, aynan shu aktorga mos checkpoint yoki tugallangan batch mavjud deb oling.
- **When** — Re-pause · Resume amalini qaytarish amali tekshiriladi. `POST /v1/mobile/admin/production-maps/re-pause`.
- **Then** — Bir xil checkpointda A va boshqa ref, keyin boshqa rolni qo‘ying. Barcha nazorat amallarida qm yo‘q bo‘lsa yozuv bo‘lmasin. Preview rad bo‘lsa tasdiq yuborilmasin.

## PM-010

[PM-010](../inconsistencies/README.md#pm-010) · Apparat ID formati uchun ikkita chegara farqi · [X020](../end-to-end/03.md#x020)

- **Given** — A profili, so‘ralgan va assigned ID bir xil. Sintetik apparatus:catalog:a+2 hamda apparatus:catalog:қолип.
- **When** — Aparatchi mashinalarini almashtirish amali tekshiriladi. `PUT /v1/mobile/admin/role-assignments`.
- **Then** — Ikkala qiymatni, normal ID va o‘xshash begona ID ni serializer, assignment va queue validatorida birga tekshiring.

## PM-011

[PM-011](../inconsistencies/README.md#pm-011) · Read-only order sahifasida boshqaruv menyusi · [X117](../end-to-end/06.md#x117)

- **Given** — D yoki B custom paketida read va cat bor, adm yoki pm yo‘q. B da br saqlansa aw istisnosini hisobga oling.
- **When** — Butun order · freeze amali tekshiriladi. `POST /v1/mobile/admin/production-maps/order-control`.
- **Then** — D uchun read + cat va keyin pm qo‘shib bir xil faol orderda tekshiring. S da boshqaruv yashirin, o‘qish ochiq qolishi kerak. B da aw istisnosini alohida o‘lchang.

## PM-012

[PM-012](../inconsistencies/README.md#pm-012) · Rezka masterda skan qilingan WIP egasini aniqlash · [X150](../end-to-end/08.md#x150)

- **Given** — R, assigned Cut, ishlatilmagan input va shu ref bilan yaratilgan yangi yoki eski bog‘lanish.
- **When** — Skan qilingan WIPni qaytarish amali tekshiriladi. `POST /v1/mobile/admin/production-maps/scanned-wips/return`.
- **Then** — R uchun yangi claim va legacy resursni alohida bajaring. Har ikkala holatda begona ref, sarflangan input va ikkinchi qaytarish bloklansin.

## PM-013

[PM-013](../inconsistencies/README.md#pm-013) · Chatdagi safe stop navbatdagi freeze dan torroq · [X138](../end-to-end/07.md#x138)

- **Given** — Faol freeze request, target role va uskuna mos. A hamda R, asl va o‘rinbosar ref.
- **When** — Freeze · chat kartasidan to‘xtash amali tekshiriladi. `POST /v1/mobile/admin/production-maps/queue-action`.
- **Then** — Target bir xil, ref boshqa holatni queue hamda chatdan solishtiring. Boshqa role yoki apparatga ruxsat berilmasin.

## PM-014

[PM-014](../inconsistencies/README.md#pm-014) · WIP tarixidan qayta chop etishda egaga talab kuchliroq · [X174](../end-to-end/09.md#x174)

- **Given** — A, qr va qm, biriktirilgan uskuna, boshqa ishchi yaratgan WIP. O‘z WIPi yonma-yon.
- **When** — Ishchi tarixi · o‘z WIP yorlig‘i amali tekshiriladi. `POST /v1/mobile/admin/production-maps/progress-qr/reprint`.
- **Then** — A→A, o‘zga A va R uchun bir xil batchni tarix va boshqaruv oynasida solishtiring. Oddiy ko‘rish chop huquqi deb olinmasin.

## PM-015

[PM-015](../inconsistencies/README.md#pm-015) · Opening WIP delete uchun qo‘shimcha admin talabi · [X155](../end-to-end/09.md#x155)

- **Given** — pm bilan kirgan, adm va br bo‘lmagan foydalanuvchi, foydalanilmagan boshlang‘ich qoldiq.
- **When** — Boshlang‘ich WIPni o‘chirish amali tekshiriladi. `DELETE /v1/mobile/admin/production-maps/opening-wip`.
- **Then** — pm bilan o‘qish va yaratish saqlansin. Delete aw yo‘q bo‘lsa o‘zgarish qilmasin. aw borligida ham ishlatilgan qoldiq o‘chirilmasin.

## PM-016

[PM-016](../inconsistencies/README.md#pm-016) · WIP producer tarixida uskuna doirasi · [X162](../end-to-end/09.md#x162)

- **Given** — Bir orderda A ga faqat keyingi node biriktirilgan. Producer node boshqaniki.
- **When** — Tugallangan ish · producer apparat bo‘yicha smenalar amali tekshiriladi. `GET /v1/mobile/admin/production-maps/wip-batches`.
- **Then** — Assigned producer, faqat boshqa node, butunlay begona order va global read bilan natija tarkibini solishtiring.

## PM-017

[PM-017](../inconsistencies/README.md#pm-017) · Kunlik WIP tuzatish read kodi bilan ham mumkin · [X173](../end-to-end/09.md#x173)

- **Given** — A, faqat qr, o‘zi ishlab chiqargan va hali kutayotgan batch.
- **When** — Kunlik jurnal · WIP vazn, uzunlik, tara va chiqindini tuzatish amali tekshiriladi. `POST /v1/mobile/admin/production-maps/progress-qr/correct`.
- **Then** — O‘z waiting batchiga qr bilan natijani qayd eting. Boshqa ishchi, ishlatilgan batch va boshqa rol uchun yozuv o‘zgarmasin. Kutilgan read-only siyosatini aniqlang.

## PM-018

[PM-018](../inconsistencies/README.md#pm-018) · Material biriktirish GET va barcode lookup doiralari farqli · [X225](../end-to-end/12.md#x225)

- **Given** — A, assigned X, qr va qm. Y apparati yoki boshqa order bo‘yicha obyekt doirasi ko‘rib chiqiladi.
- **When** — Order materiallari va joylashuvlar amali tekshiriladi. `GET /v1/mobile/admin/raw-material-assignments`.
- **Then** — Assigned va begona orderni ikkala o‘qish turida taqqoslang. Ruxsatli natija to‘plami aniq belgilanmaguncha keng ko‘rishni tasdiqlangan talab deb olmang.

## PM-019

[PM-019](../inconsistencies/README.md#pm-019) · Read-only apparatchida paddon yaratish va tarkib amallari · [X245](../end-to-end/13.md#x245)

- **Given** — A, faqat qr, bitta faol assigned Cut. List yuklangan yoki o‘ziga ko‘rinadigan ochiq paddon bor.
- **When** — Yangi paddon yaratish amali tekshiriladi. `POST /v1/mobile/admin/production-maps/paddons/create`.
- **Then** — qr bilan ro‘yxat ochilsin, o‘zgarish bo‘lmasin. qm qo‘shilganda to‘g‘ri Cutdagi bo‘sh paddon yaratilishi mumkin. Qulflangan yoki qabul qilinganiga tarkib qo‘shilmasin.

## PM-020

[PM-020](../inconsistencies/README.md#pm-020) · Paddon delete tugmasi br kodini roldan alohida qabul qiladi · [X246](../end-to-end/13.md#x246)

- **Given** — A custom qr + brigader.access, lekin qm, pm, adm yo‘q. O‘z ochiq paddoni.
- **When** — Paddon o‘chirish amali tekshiriladi. `POST /v1/mobile/admin/production-maps/paddons/delete`.
- **Then** — A + br ga admin ekvivalentligi berilmasin. B + br va A + qm uchun o‘zaro tegishli yo‘llar saqlansin. Receipt bor paddon alohida rad etilsin.

## PM-021

[PM-021](../inconsistencies/README.md#pm-021) · R va boshqa yaratuvchining paddoni o‘rtasida ko‘chirish · [X252](../end-to-end/13.md#x252)

- **Given** — R, biriktirilgan Cut, ko‘rinadigan ikki paddon, free movement o‘chiq. Birini boshqa xodim yaratgan.
- **When** — Paddonlar orasida WIP ko‘chirish amali tekshiriladi. `POST /v1/mobile/admin/production-maps/paddons/items/transfer`.
- **Then** — A va R uchun creator, boshqa creator va erkin ko‘chirish holatlarida ikkala ID ni bir xil saqlab qarorlarni solishtiring. Begona Cut va yopiq target rad etilsin.

## PM-022

[PM-022](../inconsistencies/README.md#pm-022) · Transferda chat oluvchisi va ombor vakili mezoni · [X302](../end-to-end/16.md#x302)

- **Given** — Transfer requested. Target omboriga ikki vakil biriktirilgan, bittasi xabarning aniq oluvchisi.
- **When** — Transfer · approve amali tekshiriladi. `POST /v1/mobile/admin/inventory/transfers/{id}/{action}`.
- **Then** — Bir xil omborning ikkinchi vakili, chat targeti, requester va begona xodim uchun approve, reject, dispatch, receive, cancel ni alohida o‘lchang. Oldingi statusga qaytib yozish bo‘lmasin.

## PM-023

[PM-023](../inconsistencies/README.md#pm-023) · Ombor sahifasining OR sharti summary va yozuvlarga yetmaydi · [X314](../end-to-end/16.md#x314)

- **Given** — D da faqat catalog.item_group.read bor. T standart paketda raw bor, lekin cat yo‘q. M va L maxsus tarmoqlar.
- **When** — Ombor xulosalari amali tekshiriladi. `GET /v1/mobile/admin/warehouses/summary`.
- **Then** — D + cg da route va birinchi GET natijasini juftlang. cat qo‘shilganda summary o‘tsin. M va L natijasi o‘z omboriga cheklansin. Yozish shartlari mustaqil tekshirilsin.

## PM-024

[PM-024](../inconsistencies/README.md#pm-024) · Chiqindi ombori switchi faqat haqiqiy admin uchun · [X319](../end-to-end/16.md#x319)

- **Given** — B standart paket va D, bir xil yaroqli ombor nomi.
- **When** — Chiqindi omborini yaratish amali tekshiriladi. `POST /v1/mobile/admin/warehouses`.
- **Then** — D da chiqindi turini tanlash, B da yashirilishi va oddiy ombor yaratish alohida tekshirilsin. Yaratish va keyingi ko‘rish siyosati uchun B qarori qayd etilsin.

## PM-025

[PM-025](../inconsistencies/README.md#pm-025) · Tayyorlov ishchisi bichim live uchun ticket ololmaydi · [X378](../end-to-end/19.md#x378)

- **Given** — I, faol jamoa, yangi sintetik sessiya, bichim navbati. Widget odatiy private live oqimini ishlatadi.
- **When** — Bichim live ulanishi uchun ticket amali tekshiriladi. `POST /v1/mobile/auth/live-ticket`.
- **Then** — V2 ketma-ketligida ticket natijasi, keyin ayni cutting/live ochilishi yoki radini bitta testda bog‘lang. Boshqa live mavzusi, begona jamoa va oddiy queue GET ni regressiya sifatida tekshiring.

## PM-026

[PM-026](../inconsistencies/README.md#pm-026) · Brigader master kartasida mas’ul materiallarni yuklay olmaydi · [X347](../end-to-end/17.md#x347)

- **Given** — B, katalogdan tayyorlov masteri kartasi tanlangan. Worker va ombor ma’lumoti mavjud.
- **When** — Masterga mas’ul materiallar amali tekshiriladi. `GET /v1/mobile/admin/preparation/responsibilities`.
- **Then** — B da boshqa xodim kartasi yuklanishi va T kartasida alohida javobni tekshiring. D da T mas’uliyatlarini olish, ruxsatsiz yozuvni rad etish saqlansin.

## PM-027

[PM-027](../inconsistencies/README.md#pm-027) · Bichimni muzlatishdagi occupied cheklovi · [X381](../end-to-end/19.md#x381)

- **Given** — T, o‘z jamoasining active bichimi, mos revision. Bir holatda occupied va eski formulasiz ish, boshqasida formula bor.
- **When** — Master bichimi · freeze amali tekshiriladi. `POST /v1/mobile/preparation/cutting/work-map/{id}/control`.
- **Then** — Bo‘sh active, band formulali va band eski bichimni alohida tekshiring. Stale revision yozmasin. Kutilgan state konflikti 403 sifatida tasniflanmasin.

## PM-028

[PM-028](../inconsistencies/README.md#pm-028) · Bo‘yoqchi workspace, qaytimlarni o‘qish va yakunlash · [X428](../end-to-end/22.md#x428)

- **Given** — Y custom faqat boyoqchi.access bilan kiradi. To‘liq paketga returned_paint.request.read ham kiradi.
- **When** — Bo‘yoq qaytimi ro‘yxati amali tekshiriladi. `GET /v1/mobile/returned-paint/requests`.
- **Then** — Y + paint bilan login, list va xatoni tekshiring. getpaint qo‘shilganda ro‘yxat va waiting amalini, begona rasm hamda allaqachon yakunlangan requestni alohida sinang.

## PM-029

[PM-029](../inconsistencies/README.md#pm-029) · Kunlik chiqindi uchun Flutter va ERP testlari bir-biriga zid · [X453](../end-to-end/25.md#x453)

- **Given** — I, real profilga mos bo‘sh capabilities va jamoa. T va A + qr nazorat rollari.
- **When** — Kunlik chiqindi yoki astatka amali tekshiriladi. `GET /v1/mobile/waste/daily`.
- **Then** — Bitta qaror tasdiqlangach, bo‘sh grantli I uchun drawer, GET va V2 natijasi aynan shu qarorga mos kelsin. A da o‘z kg, T da joriy 403 va boshqa ishchining natijalari yopiq qolishini tekshiring.

## PM-030

[PM-030](../inconsistencies/README.md#pm-030) · Tarozi route ochilishi RPS va oddiy kirimga teng emas · [X441](../end-to-end/23.md#x441)

- **Given** — Faqat gscale.catalog.read yoki gscale.print bilan dashboard ochilgan. T uchun qo‘shimcha prep mavjud.
- **When** — Batch holati amali tekshiriladi. `GET /v1/mobile/rps/batch/state`.
- **Then** — scale-only, print-only va rps-only holatlarida katalog va state so‘rovlarini ajrating. T da assigned ombor, mos kg, tare va boshqa owner batchi tekshirilsin.

## PM-031

[PM-031](../inconsistencies/README.md#pm-031) · Ishlab chiqarish QR lookup va ombor doirasi · [X452](../end-to-end/24.md#x452)

- **Given** — Ishlab chiqarish bilan tutash stock entry QR. L va boshqa faol principal, bir xil barcode yoki EPC.
- **When** — Stock entry bo‘yicha umumiy QR qidirish amali tekshiriladi. `GET /v1/mobile/stock-entry/lookup`.
- **Then** — Bir ombor va boshqa ombordagi nazorat yozuvlari uchun kerakli natija tarkibini tasdiqlang. ID shakli xato bo‘lsa ham, ruxsatli rol bo‘lmasa ham kutilgan qarorni alohida tekshiring.

## PM-032

[PM-032](../inconsistencies/README.md#pm-032) · Rezka master chiqindi qutisi oynasiga kiradi, GET rad etiladi · [X456](../end-to-end/25.md#x456)

- **Given** — R, rezka.master.access va queue.read/manage bor. Cut faol, biriktirilgan, tanlangan tab orderlar tabi emas.
- **When** — Operator apparatidagi joriy quti amali tekshiriladi. `GET /v1/mobile/waste/bins/active`.
- **Then** — R bilan faol Cutda tugma va GET natijasini juftlang. A + qr uchun o‘qish, A + qm bilan tegishli yozish va assigned bo‘lmagan targetga rad alohida qolsin.

## PM-033

[PM-033](../inconsistencies/README.md#pm-033) · Read-only operatorning chiqindi qutisi yozuvlari · [X462](../end-to-end/25.md#x462)

- **Given** — A + qr, assigned va mos bo‘sh quti. qm yo‘q. Yoki A + qm bo‘lib qr yo‘q.
- **When** — Qutini apparatga qo‘yish amali tekshiriladi. `POST /v1/mobile/waste/bins/assign`.
- **Then** — qr, qm va ikkalasida bir xil quti bilan read va write natijasini yozing. Begona apparat, noto‘g‘ri tara yoki takroriy cycle rad etilsin.

## PM-034

[PM-034](../inconsistencies/README.md#pm-034) · Order tafsilotidagi qolip QR ni brigader qayta chopa olmaydi · [X534](../end-to-end/29.md#x534)

- **Given** — B, ochiq ishlab chiqarish orderi, biriktirilgan qolip va yaroqli printer tanlovi. M va S taqqoslanadi.
- **When** — Orderga ulangan qolip QR ni qayta chiqarish amali tekshiriladi. `POST /v1/mobile/qolip/code-qr/print`.
- **Then** — B da GET natijasi, QR menyusi va POST ni bitta holatda tekshiring. Q haqiqiy qolip bilan, M uchun aniq rad hamda S da yashirin tugma qayta tekshirilsin.

## PM-035

[PM-035](../inconsistencies/README.md#pm-035) · Bo‘sh qolip paddoni uchun qulf va arxiv · [X510](../end-to-end/28.md#x510)

- **Given** — Q, o‘z blokida unlocked, archive bo‘lmagan bo‘sh paddon va to‘g‘ri revision.
- **When** — Paddon · qulflash amali tekshiriladi. `POST /v1/mobile/qolip/paddons/action`.
- **Then** — Bo‘sh va bitta qolipli paddonlarda javobni taqqoslang. Conflict holatidagi tarkib o‘zgarmasin, boshqa ombor uchun rad alohida sinov bo‘lsin.

## PM-036

[PM-036](../inconsistencies/README.md#pm-036) · Qolip katalogida material ta’minotchining maxsus print taqiqi · [X533](../end-to-end/29.md#x533)

- **Given** — M ga custom qolip.manage ham berilgan. Katalogdagi mavjud spec va printer tanlangan deb oling.
- **When** — Qolip yorlig‘ini katalogdan chop etish amali tekshiriladi. `POST /v1/mobile/qolip/code-qr/print`.
- **Then** — M + mold bilan katalog, order tafsiloti va POST ni solishtiring. Q va vakolatli admin yo‘li saqlansin. Boshqa ombordagi kod rad etilsin.

## PM-037

[PM-037](../inconsistencies/README.md#pm-037) · M guruhini tahrirlash custom paketni almashtirishi mumkin · [X551](../end-to-end/30.md#x551)

- **Given** — M native refga custom rol, apparat va kamida bir guruh berilgan. Haqli admin faqat material guruhini o‘zgartiradi.
- **When** — Material guruhlarini almashtirish amali tekshiriladi. `PUT /v1/mobile/admin/material-taminotchilar/item-groups`.
- **Then** — Guruh o‘zgarishidan avvalgi va keyingi roleId, apparat hamda 52 kodni taqqoslang. O‘zgarish faqat explicit rol tanlashda kerakmi, qarorni alohida tasdiqlang. Oddiy M va bo‘sh guruh nazorat bo‘lsin.

## PM-038

[PM-038](../inconsistencies/README.md#pm-038) · M kartasidagi telefon, kod, guruh va ombor uchun bitta UI sharti yetmaydi · [X550](../end-to-end/30.md#x550)

- **Given** — Katalogda M yozuvi. D custom adm + cr bilan kirgan, cw yoki cc yo‘q. Ombor bo‘limi alohida.
- **When** — Material xodimi telefonini yangilash amali tekshiriladi. `PUT /v1/mobile/admin/material-taminotchilar/phone`.
- **Then** — cr bilan o‘qish, cw bilan telefon, cc bilan kodni alohida tekshiring. Har bir kodni bittadan olib tashlang. Boshqa shaxsga guruh yoki ombor yozilmasin.

## PM-039

[PM-039](../inconsistencies/README.md#pm-039) · Bir nechta mahsulotli orderda Combo uchun alohida create · [X554](../end-to-end/31.md#x554)

- **Given** — Yangi ko‘p komponentli order, mijoz va mahsulot o‘qilishi mumkin. new yoki pm bor, create yo‘q.
- **When** — Ko‘p mahsulotli order uchun Combo yaratish yoki yangilash amali tekshiriladi. `POST /v1/mobile/admin/combos`.
- **Then** — Bitta va ikki mahsulotni ayni grantlar bilan taqqoslang. create yo‘qligida combo yaratilmasin, mavjud combo tanlash va oddiy order yo‘li mustaqil tekshirilsin.

## PM-040

[PM-040](../inconsistencies/README.md#pm-040) · Katalogda yaratish tugmasi va hisoblagichdagi picker bir xil tekshirmaydi · [X556](../end-to-end/31.md#x556)

- **Given** — cat va cg bor, create yo‘q. Yana bir profilda faqat create bor. M system va S finished goods alohida.
- **When** — Ishlab chiqarish uchun mahsulot yaratish amali tekshiriladi. `POST /v1/mobile/admin/items`.
- **Then** — Ikkala joydan picker va saqlashni tekshiring. bulk, cat, create kodlarini mustaqil almashtiring. M GScale items va S tayyor mahsulot chegarasi o‘zgarmasin.

## PM-041

[PM-041](../inconsistencies/README.md#pm-041) · Muqova almashtirishda brigader va admin.access turlicha · [X563](../end-to-end/31.md#x563)

- **Given** — B, adminItemDetail ochiq, haqiqiy mahsulot, test rejimi o‘chiq, kichik rasm.
- **When** — Mahsulot muqovasini yangilash amali tekshiriladi. `PUT /v1/mobile/admin/items/image`.
- **Then** — B va D da cover UI hamda server qarorini, 6 MiB chegarasi va oddiy katalog ko‘rishni alohida tekshiring. B ga umumiy admin kodi berilmasin.

## PM-042

[PM-042](../inconsistencies/README.md#pm-042) · Settings read bilan saqlash taklifi · [X571](../end-to-end/32.md#x571)

- **Given** — D yoki A profilida faqat admin.settings.read. Sozlamalar yuklangan, formadagi qiymat o‘zgargan.
- **When** — Standart ombor va birlikni saqlash amali tekshiriladi. `PUT /v1/mobile/admin/settings`.
- **Then** — sr bilan read saqlansin, yozuv o‘zgarmasin. sr + sw bilan tegishli yozuv saqlansin. sw-only profilning route va PUT qarorlari alohida yozilsin.

## PM-043

[PM-043](../inconsistencies/README.md#pm-043) · Standart bo‘yoqchida apparat nomlari manbasi rad etiladi · [X577](../end-to-end/22.md#x577)

- **Given** — Standart Y, boyoqchi.access va returned_paint.request.read. Nomga muhtoj qaytim mavjud.
- **When** — Bo‘yoqchi qaytimida apparat nomini ko‘rsatish amali tekshiriladi. `GET /v1/mobile/admin/apparatus`.
- **Then** — Y fixtureda ikki GET natijasini ajrating. Ruxsatsiz to‘liq katalog ma’lumotini bermasdan kerakli nom yoki kelishilgan fallback ko‘rsatilishini tekshiring.

## PM-044

[PM-044](../inconsistencies/README.md#pm-044) · Rezka master uchun live delta uzilishidagi replay · [X105](../end-to-end/06.md#x105)

- **Given** — R, worker delta oqimi. Bir xil epoch, known revision bor va 200 dan kichik revision oralig‘i tushib qolgan.
- **When** — Navbat voqealarini qayta o‘qish amali tekshiriladi. `GET /v1/mobile/admin/production-maps/replay`.
- **Then** — R uchun uzluksiz, bitta bo‘shliq va 200 lik chegarani taqqoslang. Rad holatida snapshotdan tiklanish va begona apparat ma’lumotini olmaslik tekshirilsin.

## PM-045

[PM-045](../inconsistencies/README.md#pm-045) · Biriktirilgan apparatni almashtirishda A paketining taqdiri sahifaga bog‘liq · [X598](../end-to-end/30.md#x598)

- **Given** — Native A ga custom paket va kamida bitta apparat berilgan. Katalogdagi ayni ref va worker ekranidan apparat tanlanadi.
- **When** — Aparatchi kartasidan apparatlarni saqlash amali tekshiriladi. `PUT /v1/mobile/admin/role-assignments`.
- **Then** — A custom dagi 52 kodni ikkala tahrirdan oldin va keyin taqqoslang. Faqat apparatni almashtirish rolni almashtirishga rozilikmi, aniqlang. Assignment yo‘q yangi A nazorat holati bo‘lsin.

## PM-046

[PM-046](../inconsistencies/README.md#pm-046) · Xodim katalogida pr yoki cr route va serverdagi ikkala kod talabi · [X544](../end-to-end/30.md#x544)

- **Given** — pr yoki cr dan faqat bittasi mavjud, S emas. Directory ichida ishlab chiqarish xodim turini tanlash mumkin deb oling.
- **When** — Ishlab chiqarish xodimlari katalogi amali tekshiriladi. `GET /v1/mobile/admin/users/list`.
- **Then** — pr, cr, pr + cr va aw + rr bilan tegishli tur so‘rovlarini yozing. S ga faqat mijoz filtri va ishlab chiqarish turi uchun rad saqlansin.

## PM-047

[PM-047](../inconsistencies/README.md#pm-047) · Worker detail ichida ishni boshqarish va material amali turlicha · [X207](../end-to-end/11.md#x207)

- **Given** — A faqat qr bilan assigned Printda. Alohida R assigned Cutda, B shared worker yo‘lida.
- **When** — Xodim foydalanishi mumkin bo‘lgan rulonlar amali tekshiriladi. `GET /v1/mobile/worker-material-use`.
- **Then** — Bir xil grantlar bilan scanRequired, material assignment on yoki off hamda intakeAllowed holatlarini solishtiring. Cutga tegishli bo‘lmagan material intake ko‘rsatilmasin. Mavjud A + qm yo‘li saqlansin.

## PM-048

[PM-048](../inconsistencies/README.md#pm-048) · Umumiy WIP va tarix menyularida yopiq role ro‘yxatlari · [X159](../end-to-end/09.md#x159)

- **Given** — Assigned Cutli R uchun opening WIP QR, S uchun bosqich tafsiloti, laminatsiya uchun alohida tarix tugmasi.
- **When** — Opening WIP QR pasporti amali tekshiriladi. `POST /v1/mobile/admin/production-maps/opening-wip/qr/report`.
- **Then** — Bir xil ko‘rinadigan batchni oddiy progress QR va opening QR sifatida ajrating. Cutdan laminatsiya tarixiga kirishni faqat haqiqiy navigatsiya bo‘lsa ijobiy deb oling.

## PM-049

[PM-049](../inconsistencies/README.md#pm-049) · Q va R da universal material lookup hamda assignment yo‘li · [X220](../end-to-end/12.md#x220)

- **Given** — Q inventory ga inv bilan, R progress skanerga rez bilan kiradi. Buyurtma yoki barcode real formatda.
- **When** — Barcode bo‘yicha xomashyo, order va assignment amali tekshiriladi. `GET /v1/mobile/admin/raw-material-assignments/lookup`.
- **Then** — Faqat inv bilan inventarni o‘qish saqlansin. QR turlari, order turi, assigned Cut va Q uchun faqat qolip bo‘lgan kontekstlar alohida yuborilsin. Yozish huquqi taxmin qilinmasin.

## PM-050

[PM-050](../inconsistencies/README.md#pm-050) · Yordamchi apparat so‘rovi ochiladigan route dan kengroq grant kutadi · [X578](../end-to-end/04.md#x578)

- **Given** — fl-only factory locations, rule-only raw rules va qm-only worker alohida sintetik profil. Nomlangan sahifa shartli ravishda ochilgan.
- **When** — Factory locations uchun mashinalar amali tekshiriladi. `GET /v1/mobile/admin/apparatus`.
- **Then** — Har bir holatni cat yoki qr qo‘shishdan oldin va keyin tekshiring. Factory, xomashyo qoidalari, paddon va jurnal natijalarini bir-biridan ajrating. Assigned bo‘lmagan apparatda ishga ruxsat berilmasin.

## PM-051

[PM-051](../inconsistencies/README.md#pm-051) · Yangi tayyorlov sarfi ekraniga faol kirish tasdiqlanmagan · [X427](../end-to-end/21.md#x427)

- **Given** — T va prep, mos mas’uliyat, assigned ombor, buyurtma released. Bir holatda yangi sarf, ikkinchisida mavjud pending command.
- **When** — Orderga tayyorlov sarfi · birinchi yuborish amali tekshiriladi. `POST /v1/mobile/preparation/consumptions`.
- **Then** — Sarfni menyudan boshlash talabi va haqiqiy kirish nuqtasini tasdiqlang. Bir xil request takrori ikki yechim yozmasin. Boshqa owner, eskirgan kg va yopiq order rad etilsin.

## PM-052

[PM-052](../inconsistencies/README.md#pm-052) · Raw assignment sahifasida M va boshqa rollarning dastlabki GET shartlari turlicha · [X215](../end-to-end/12.md#x215)

- **Given** — D ga faqat raw_material.assign berilgan, home orqali RawMaterialSettingsScreen ochiladi. M + raw bilan solishtiring.
- **When** — Apparat uchun material talablarini ko‘rish amali tekshiriladi. `GET /v1/mobile/admin/raw-material-rules`.
- **Then** — D + raw, D + raw + rule + cg, M + raw va bo‘sh guruhli M uchun birinchi uch so‘rovni va ochilgan tabni tekshiring. Assignment yozish huquqi rules yozish huquqiga aylanmasin.

## PM-053

[PM-053](../inconsistencies/README.md#pm-053) · Paddon javobida ikkita boshqaruv belgisi yo‘q bo‘lsa natija turlicha · [X243](../end-to-end/13.md#x243)

- **Given** — Ochiq paddon. can_manage_items va can_unlock navbat bilan yo‘q, null, false yoki true. Yopiq paddon nazorat.
- **When** — Paddon detail va mavjud WIP amali tekshiriladi. `GET /v1/mobile/admin/production-maps/paddons/detail`.
- **Then** — Hozirgi ERP detail javobida ikkala boolean majburiyligini tekshiring. Legacy javobda maydon kelmasa ochiq paddondagi tahrir tugmasi qanday ishlashi kerakligini kelishib oling. Aniq false va locked holatlari yozishga o‘tmasin.
