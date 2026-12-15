# Obyekt, egasi va ishlab chiqarish holati

Kod nusxalari · ERP `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` · Mobile V2 `ed74dd5c68f6323dffef7c03e2caa32de1453fa9`.

[98 ta chegara holati](objects.csv) · [280 ta lokal hisob](actors.csv) · [Paddon javoblari](fallbacks.csv) · [Queue](queue-state.csv) · [Assignment](assignment.csv) · [Rollar va formulalar](../permissions/aliases.md)

## Izolyatsiyalangan predikatlar

Har bir qator guruhi 14 rol × ikki kirish × ikki kirishdan iborat. Sintetik subyektning ref qiymati `owner`, boshqa xodimniki `other`. 280 ta solishtirishdan 46 tasida shart o‘tdi, 234 tasida o‘tmadi. Ikkala ustun mos. Bu natija faqat quyidagi kod qismlariga tegishli. Ayniqsa X257 da Dart ERP javobidagi tayyor flagni o‘qiydi. Boshqa ruxsat, assignment, DB, JSON yoki tarmoq bosqichlari bu hisob bilan tekshirilmaydi.

| Amal | Ajratilgan qism | Ochiq | Yopiq |
| --- | --- | --- | --- |
| [X142](../end-to-end/08.md#x142) | valid_actor ↔ operator, isAssignedWatchApparatus va tryFromJson | 2 | 54 |
| [X143](../end-to-end/08.md#x143) | restore ichidagi actor filtri ↔ belongsTo | 2 | 54 |
| [X148](../end-to-end/08.md#x148) | operator va reclose actor filtri ↔ belongsTo | 2 | 54 |
| [X213](../end-to-end/11.md#x213) | can_decide va raw ↔ _canDecide | 5 | 51 |
| [X257](../end-to-end/13.md#x257) | paddon_unlock_actor_allowed natijasini V2 o‘qishi | 35 | 21 |

1. X142 da bitta canonical Cut ID yoki bo‘sh assignment, 64 yoki 63 belgili sinov qiymati. `src/core/production_map/temporary_pause.rs:131–148 valid_actor`. `lib/src/core/api/admin/mobile_api_temporary_pause.dart:3–26 AdminTemporaryPauseControl.tryFromJson`, `lib/src/features/production/logic/worker/apparatus_tabs.dart:71 isAssignedWatchApparatus` va rol sharti birga hisoblandi. Haqiqiy sessiya ishlatilmadi.
2. X143 va X148 da saqlangan rol A yoki R, ref o‘ziga yoki boshqaga tegishli. `src/core/production_map/re_pause.rs:126–140 restore` va `src/db/postgres_production_map/reactivation/reclose.rs:58–66` ichidagi role/ref ifodalari ajratildi. Reclose uchun operator cheklovi `src/core/production_map/reactivation.rs:98–112`. Dart `lib/src/core/api/admin/mobile_api_re_pause.dart:13–34` va `lib/src/core/api/admin/mobile_api_reactivation_reclose.dart:18–48` dagi parser va belongsTo ishlatildi. Qolgan checkpoint qiymatlari doim mos, local read scope o‘zgarmagan.
3. X213 da mover_ref mosligi va raw kodi bor yoki yo‘qligi. `src/db/postgres_production_map/material_link_requests.rs:67–78 LinkRequest.can_decide`, `src/http/handlers/admin/production_maps/material_link_requests.rs:254–266` dagi qo‘shimcha raw talabi va `lib/src/features/material_link/presentation/material_link_request_card.dart:28–35 _canDecide`. Sintetik bevosita huquq ishlatildi. Rol paketining real chegarasi [matritsada](../permission-matrix.csv). B va D da mover_ref cheklovi yo‘q, M da mos bo‘lishi kerak.
4. X257 da qulflagan ref mos yoki boshqa, erkin ko‘chirish yoqilgan yoki o‘chiq. `src/core/production_map/paddon/types.rs:94–103 paddon_unlock_actor_allowed` natijasi `lib/src/core/api/admin/mobile_api_paddons.dart:66–124 AdminPaddonSnapshot.fromJson` ga berildi. Test obyektlarida qolgan paddon maydonlari stublar. Erkin ko‘chirish ko‘p rollarda bu ichki predikatni o‘tkazadi. Tashqi guard, lock holati, ko‘rinish, receipt va `src/http/handlers/admin/production_maps/paddon_print_lock.rs:16–41 can_unlock_snapshot` qoladi.

### Paddonda yo‘q va bo‘sh qiymat

| isLocked | Ikkala maydon kirishi | canManageItems | canUnlock |
| --- | --- | --- | --- |
| false | missing | true | false |
| false | null | true | false |
| false | false | false | false |
| false | true | true | true |
| true | missing | false | false |
| true | null | false | false |
| true | false | false | false |
| true | true | false | true |

Qulflangan paddondagi `can_unlock` bilan qulflanmagandagi `can_manage_items` boshqa-boshqa flaglar. Jadvalda ularning ikkalasiga bir xil qiymat qo‘yildi. Eksperimentdagi barcha javoblarni ERP hosil qilishi tasdiqlanmagan. [PM-053](../inconsistencies/README.md#pm-053) da haqiqiy javob va chegaradagi fallback ajratilgan.

## Koddan tanlangan misollar

Quyida 98 ta holat 32 modul va 88 xil X amalini qamraydi. Har bir X havolasida API, handler, DB yoki service, test va PM dalili bor. Jadvaldagi rol kontekstni anglatadi. Maxsus ko‘rsatilgan custom grantlar standart paketni almashtiradi. «Nomuvofiq» degan joyda yuqoridagi bir xil predikat emas, to‘liqroq UI va server zanjiri qiyoslangan. Jadval manba tahlili bo‘lib, HTTP yoki SQL sinovi sifatida hisoblanmadi. Chegaralar barcha kombinatsiyalarga ko‘paytirilmadi.

### 02 · Rol va ruxsatni boshqarish

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-001 | [X006](../end-to-end/02.md#x006) B | B uchun rezervdagi admin target, rr va br bor | adminRoles bevosita yopiq. Boshqa ishchi oynasidan yuborilgan target ham tekshiriladi | Rezerv yoki admin target rad, ruxsatli quyi paket alohida | Rol chegarasi |
| OBJ-002 | [X006](../end-to-end/02.md#x006) D | M tizim paketi, guruhlar bo‘sh | Tanlov va rol ma’lumotlari borligi yetarli emas | MissingAssignedItemGroups. Custom M uchun aynan shu system-ID sharti ishlamaydi | Paket sharti |

### 03 · Xodimlar, jamoalar va uskuna biriktirish

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-003 | [X015](../end-to-end/03.md#x015) D | Ishchiga faol ish yoki qolip bog‘langan | O‘chirish tasdig‘i berilgan deb olinadi | Bloklovchi bog‘lanish bo‘lsa rad. Boshqa aloqalar uchun confirm_connections | Bog‘liqlik |
| OBJ-004 | [X032](../end-to-end/03.md#x032) R | Mavjud Cut ro‘yxati o‘zgargan, eski tanlov yuborildi | Tanlov bo‘sh bo‘lmasa yuborish mumkin | Previous mos kelishi kerak. Boshqa uskunalar va paket saqlanadi | Parallel o‘zgarish |
| OBJ-005 | [X032](../end-to-end/03.md#x032) R | Olib tashlanayotgan Cut da ochiq ish bor | Tanlovni almashtirish mumkin | Ochiq ish sabab scope qisqarmaydi | Faol ish |

### 04 · Mashinalar, guruhlar va ishlab chiqarish sozlamalari

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-006 | [X043](../end-to-end/04.md#x043) D | Mashina revisioni eskirgan yoki retire sababi bo‘sh | Yaroqli editor holati qaralgan | Revision va retire sababi tekshiriladi | Mashina holati |

### 05 · Production Map, hisob va buyurtma

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-007 | [X072](../end-to-end/05.md#x072) R | Orderda Cut bosqichi yo‘q | Umumiy boshqaruv menyusi boshqa. Worker konteksti ajratiladi | Mavjud order va Cut darajasi kerak | Stage |
| OBJ-008 | [X075](../end-to-end/05.md#x075) D | Tahrirdagi xarita revisioni eskirgan | Tahrirlash oynasi avval ochilgan | expected_revision berilgan bo‘lsa CAS rad qiladi | Parallel o‘zgarish |
| OBJ-009 | [X090](../end-to-end/05.md#x090) S | zakaz prefiksli order, tahrir kodi mavjud | Long press hujjat GET chaqiradi, xato null ga aylanadi | Sales middleware ro‘yxatida endpoint yo‘q | Nomuvofiq |

### 06 · Navbat, joy almashtirish, nazorat va yakunlash so‘rovlari

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-010 | [X103](../end-to-end/06.md#x103) D | strictSequence o‘chiq yoki qidiruv filtri bor | Reorder boshqaruvi yopiq | To‘g‘ridan-to‘g‘ri so‘rovda sequence va revision alohida tekshiriladi | Menyu sharti |
| OBJ-011 | [X123](../end-to-end/06.md#x123) D | Order boshlangan yoki WIP mavjud | O‘chirish konteksti yaroqsiz | Boshlangan, bog‘langan ishni oddiy delete bilan yopmaydi | Holat |

### 07 · Start, Pause, Resume, Merge, Finish va muzlatish

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-012 | [X126](../end-to-end/07.md#x126) A | Biriktirilgan ID aynan mos, pending, start_ready, oldingi stage va material tayyor | Sinxron snapshot start ga ruxsat beradi | qm va qolgan capacity shartlari bilan ish boshlanishi mumkin | Ijobiy |
| OBJ-013 | [X126](../end-to-end/07.md#x126) A | Boshqa uskuna yoki bo‘sh assignment, qm bor | isAssignedWatchApparatus o‘tmaydi | validate_queue_action_request assignmentni qabul qilmaydi | Biriktirilmagan |
| OBJ-014 | [X126](../end-to-end/07.md#x126) A | Custom faqat qr, assigned va to‘liq pending control | Yaroqli allowed_actions bilan bosish mumkin | work bajarilmaydi | Nomuvofiq |
| OBJ-015 | [X129](../end-to-end/07.md#x129) A | Paused, queue_actionable, order frozen | Active talabi bajarilmaydi | Resume live policyda yo‘q | Holat |
| OBJ-016 | [X130](../end-to-end/07.md#x130) A | Pending, requeued_session va pending_actionable | Resume ko‘rinishi uchun sinxron detail shart | Oddiy Start o‘rniga Resume | Istisno |
| OBJ-017 | [X131](../end-to-end/07.md#x131) R | Faol mos Cut, merge_ready yo‘q | Merge ro‘yxatda yo‘q | Birlashtirish taklif etilmaydi | Merge |
| OBJ-018 | [X133](../end-to-end/07.md#x133) A | Allaqachon completed | Standart complete takroran berilmaydi | Yangi completion o‘tmaydi. Eski request takrori alohida | Holat |
| OBJ-019 | [X137](../end-to-end/07.md#x137) A | Target rol mos, boshqa ref, shu apparatga biriktirilgan o‘rinbosar | Pending so‘rov va mos worker konteksti kerak | Mos apparat va sessiyada shu rolli o‘rinbosar mumkin | O‘rinbosar |

### 08 · Cancel Start, Temporary Pause, Re-pause, Reopen, Reclose va WIP qaytarish

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-020 | [X141](../end-to-end/08.md#x141) A | Faol sessiya, lekin cancelStart.workerRef boshqa xodimniki | Qaytarish berilmaydi | Token va worker_ref mos emas. Takroriy receipt uchun rol ham tekshiriladi | Egalik |
| OBJ-021 | [X142](../end-to-end/08.md#x142) A | To‘g‘ri sessiya va assigned, token uzunligi 63 | tryFromJson yaroqsiz | valid_actor false. 64 hex nazorat | Format |
| OBJ-022 | [X143](../end-to-end/08.md#x143) R | Checkpoint boshqa operatorniki yoki actor roli A ga o‘zgargan | belongsTo false | restore bir xil role, ref va oxirgi resume_id talab qiladi | Egalik |
| OBJ-023 | [X145](../end-to-end/08.md#x145) A | Completed print, downstream band yoki preview token eskirgan | Preview rad javobida tasdiq yo‘q. Keyin eskirgan token yuborilishi mumkin | Target va preview qayta tekshiriladi, yozish rad | Reopen |
| OBJ-024 | [X148](../end-to-end/08.md#x148) A | Qayta ochgan xodim mos, ammo shundan so‘ng yangi ish bor | Joriy checkpoint bo‘lmasa tugma yo‘q | Actor mosligi yolg‘iz yetmaydi, yangi faoliyat rad qiladi | Reclose |
| OBJ-025 | [X150](../end-to-end/08.md#x150) R | Skan qilingan WIP boshqa claim refga tegishli yoki sarflangan | canReturn ga qaraydi | Shaxsiy claim, aktiv sessiya va sarflanmagan input tekshiriladi | Egalik |

### 09 · WIP, opening WIP, QR, kunlik tarix va output

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-026 | [X168](../end-to-end/09.md#x168) R | Skan qilingan order yoki apparatus validation natijasidan farq qiladi | Mos juftliksiz davom etmaydi | Order, assigned Cut va kutilayotgan stage tekshiriladi | QR |
| OBJ-027 | [X173](../end-to-end/09.md#x173) A | O‘z waiting batchi, revision mos, faqat qr | Shaxsiy tarixda tuzatish shartlari ko‘riladi | work OR qr o‘tadi. Metrik invariant va ownership saqlanadi | Talab ochiq |
| OBJ-028 | [X173](../end-to-end/09.md#x173) A | Boshqa egaga tegishli, o‘z tarixida ham yo‘q | Shaxsiy tarixda tegishli kontekst yo‘q | Egalik tasdiqlanmaydi | Egalik |
| OBJ-029 | [X174](../end-to-end/09.md#x174) A | Boshqa ishchining WIP yorlig‘i | Shaxsiy tarix workerRef ni tekshiradi | A uchun endpointdagi rol tarmog‘i kengroq. Shu batchga real kirish ochiq qolgan | Talab ochiq |

### 10 · Bosma preflight, qolip, astatka va qatlam jurnali

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-030 | [X183](../end-to-end/10.md#x183) A | Print hold passed, ammo ishlab chiqarish allaqachon boshlangan | Active va joriy revision talabiga qaraydi | Boshlangan ishda preflight qayta ochilmaydi | Holat |
| OBJ-031 | [X198](../end-to-end/10.md#x198) A | Layer boshqaga tegishli faol run yoki faqat tarix | canMount yoki allowWrite false | Faol egasi, layer, sessiya va revision mos emas | Egalik |

### 11 · Material yetkazish, bevosita sarflash va biriktirish so‘rovlari

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-032 | [X206](../end-to-end/11.md#x206) A | Yetkazib beruvchi endi joriy nomzod emas | Eski ro‘yxatdan tanlangan bo‘lishi mumkin | POST nomzod role va ref ni yana tekshiradi | Yetkazish |
| OBJ-033 | [X208](../end-to-end/11.md#x208) A | Materialni ishchi biriktirishi sozlamada o‘chiq | GET enabled=false. Tasdiqlash yo‘q | POST rad, qm o‘zi yetmaydi | Sozlama |
| OBJ-034 | [X211](../end-to-end/11.md#x211) A | Boshqa requester_ref, pending | O‘z so‘rovlari ro‘yxatida amal yo‘q | cancel actor roli va requester_ref ni tekshiradi | Egalik |
| OBJ-035 | [X213](../end-to-end/11.md#x213) M | raw bor, mover_ref boshqa M ga tegishli | _canDecide false | LinkRequest.can_decide false | Egalik |
| OBJ-036 | [X213](../end-to-end/11.md#x213) M | raw va mos mover_ref, pending, lekin barcode takrorlangan | Tanlov va pending qayta tekshiriladi | validate_selection takrorni rad etadi | Tanlov |

### 12 · Xomashyo qoidalari, buyurtmaga biriktirish, stock va qayta chop etish

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-037 | [X220](../end-to-end/12.md#x220) A | Mavjud stock, ammo mos apparat assignmenti yo‘q | QR o‘qilishi mumkin | Lookupda assignment va biriktirilgan apparat kerak. X225 o‘qish varianti boshqa | Talab ochiq |
| OBJ-038 | [X226](../end-to-end/12.md#x226) M | Uskuna mos, guruh yoki ombor tashqarisidagi rulon | Nomzodlar va tanlov filtri | Assigned apparat, guruh, ombor va stock qayta tekshiriladi | Guruh |
| OBJ-039 | [X229](../end-to-end/12.md#x229) M | Buyurtma boshlangan yoki rulon sarflangan | Ajratish holatda cheklangan | Bandlik va sarf tekshiruvi olib tashlashga yo‘l bermaydi | Bekor qilish |

### 13 · Paddon, rulonlar, chop, qulf va omborga topshirish

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-040 | [X243](../end-to-end/13.md#x243) A | Qulflanmagan, can_manage_items yo‘q va can_unlock yo‘q | canManageItems true, canUnlock false | Hozirgi detail ikkala flagni jo‘natadi. Yo‘q maydon uchun real ERP varianti aniqlanmadi | Talab ochiq |
| OBJ-041 | [X252](../end-to-end/13.md#x252) A | Boshqa creator, free_movement o‘chiq, ikkala paddon ochiq | Transfer shartlari o‘tmaydi | Ikki creator ham mos bo‘lishi kerak. R uchun shu shart alohida baholanadi | Egalik |
| OBJ-042 | [X257](../end-to-end/13.md#x257) A | Qulflovchi xodim boshqa, free_movement o‘chiq | can_unlock false bo‘lsa tugma bloklanadi | Actor tekshiruvi false. R, B va D istisnolarida scope saqlanadi | Egalik |
| OBJ-043 | [X264](../end-to-end/13.md#x264) L | Tayyor output uchun boshqa omborga qabul | Eligible preview va mos ombor kerak | Werka roli va tegishli assigned ombor ikkalasi kerak | Ombor |

### 14 · Ta’minot topshiriqlari, metalayzer va xomashyo kesish

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-044 | [X272](../end-to-end/14.md#x272) Z | Berilmagan ombordagi material | Avval material mosligi va tanlov | Warehouse va stock eligibility sharti bajarilmaydi | Ombor |
| OBJ-045 | [X279](../end-to-end/14.md#x279) I | Mos Rezka ishchisi, boshqa master sxemasi yoki widthlar mos emas | Guided tanlov va tasdiq | O‘z masteri, guidance va aniq kengliklar talab qilinadi | Jamoa |
| OBJ-046 | [X282](../end-to-end/14.md#x282) H | Tarixdan birov yaratgan bola rulonini qayta chop etish | Tarixga kirish yakka o‘zi yetmaydi | Splitning actor va ref qiymati aynan mos bo‘lishi kerak | Egalik |

### 15 · Xomashyo paddoni va rulon izohlari

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-047 | [X288](../end-to-end/15.md#x288) M | inv, scale va pack bor, lekin item_groups bo‘sh | Joylash tugmasi va tanlangan rulon mahalliy shartga bog‘liq | Guruh bo‘sh bo‘lsa yoki stock tashqarida bo‘lsa rad | Guruh |
| OBJ-048 | [X292](../end-to-end/15.md#x292) M | print va scale bor, inv yo‘q | Paddon ko‘rinishi mumkin, omborga harakat alohida | Stock ko‘chirishda inv ham kerak | Qo‘shma grant |

### 16 · Ishlab chiqarish omborlari, harakat va transferlar

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-049 | [X302](../end-to-end/16.md#x302) M | Boshqa xodimga yuborilgan transfer, shu target omboriga vakolat bor | Chat kartasi rol va ref bo‘yicha yopiq | Warehouse vakolati va requested holati asosiy shart. Boshqa UI yo‘li alohida | Talab ochiq |
| OBJ-050 | [X308](../end-to-end/16.md#x308) M | Target to‘g‘ri, lekin in_transit emas | Chatda qabul amali yopiq | Holat mos emas | Holat |
| OBJ-051 | [X310](../end-to-end/16.md#x310) M | Source egasi, ammo dispatch allaqachon bajarilgan | Bekor qilish requested yoki approved da | Mazkur cancel tarmog‘i yopiq | Bekor qilish |
| OBJ-052 | [X319](../end-to-end/16.md#x319) B | pm va br bor, chiqindi ombori belgisi | Faqat D uchun switch | pm va aw kengroq. Ro‘yxatdagi waste ko‘rinishi yana rolga qaraydi | UI istisnosi |

### 17 · Tayyorlov jamoasi, apparat va mas’uliyat

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-053 | [X341](../end-to-end/17.md#x341) T | Boshqa jamoa ishchisi yoki o‘z jamoasida faol bichim | Tanlov mavjuddek ko‘rinsa ham eski ma’lumot bo‘lishi mumkin | Membership va faol ish qayta tekshiriladi | Jamoa |
| OBJ-054 | [X344](../end-to-end/17.md#x344) I | Faol ishchi, amaldagi apparat null | Biriktirilmagan holati va qayta yuklash | Bo‘sh javob berilishi mumkin. Ishni boshlash huquqi berilmaydi | Biriktirilmagan |
| OBJ-055 | [X347](../end-to-end/17.md#x347) B | Tayyorlov masterining yaroqli kartasi | _reload mas’ul materiallar uchun GET qiladi | Haqiqiy adm talab qilinadi. br unga tenglashtirilmagan | Nomuvofiq |

### 18 · Tayyorlov output jurnali va skaner eslatmasi

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-056 | [X361](../end-to-end/18.md#x361) T | Boshqa master batchi yoki eskirgan revision | Joriy batchga qarab tahrir | Owner lock va revision tekshiruvi yozishni to‘xtatadi | Egalik |
| OBJ-057 | [X363](../end-to-end/18.md#x363) A | Rulon bor, A da faol Cut assignment yo‘q | So‘rov yuboriladi, null note ko‘rsatilmaydi | Viewer RezkaWorker ga o‘tmaydi. Matn null | Ma’lumot filtri |
| OBJ-058 | [X363](../end-to-end/18.md#x363) Z | Skan to‘g‘ri va material topilgan | Helper API gacha null qaytaradi | metal bilan viewer mavjud, lekin note matni baribir null | UI istisnosi |

### 19 · Tayyorlov buyurtmalari, bichim va jonli navbat

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-059 | [X371](../end-to-end/19.md#x371) I | Navbat boshidagi pending ish, faol membership, formula tayyor | workerId null va isAllowed bo‘lsa start | O‘z jamoasi, apparati, active va revision bilan mumkin | Ijobiy |
| OBJ-060 | [X376](../end-to-end/19.md#x376) I | Boshqa ishchi band qilgan in_progress ish | Ish egasi sharti bajarilmagan | Boshqa owner rad | Egalik |
| OBJ-061 | [X381](../end-to-end/19.md#x381) T | O‘z jamoasidagi active, occupied, formula yo‘q | Freeze tanlovi ko‘rinishi mumkin | Band mashinada formula tekshiruvi bor. Bo‘sh holatda frozen boshqa variant | Holat |
| OBJ-062 | [X390](../end-to-end/19.md#x390) T | Tahrir paytida ish boshlanib ketgan | Eski canEdit saqlangan bo‘lishi mumkin | Pending, active va revision qiymatlari qayta tekshiriladi | Parallel o‘zgarish |

### 20 · Formula, retsept, seriyo va ulushlar

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-063 | [X406](../end-to-end/20.md#x406) T | Boshqa masterga tegishli nomi bir xil retsept | Tanlangan retsept owner va variantiga qaraydi | Saqlangan variantning owner va identifikatorlari aynan mos bo‘lishi kerak | Egalik |
| OBJ-064 | [X410](../end-to-end/20.md#x410) T | Mas’uliyatdan tashqaridagi order materiali | Retsept satrlarini tekshiradi | Material mas’uliyati va bog‘langan variant tekshiriladi | Guruh |

### 21 · Tayyorlov xomashyosi, kirim, bekor qilish va sarf

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-065 | [X418](../end-to-end/21.md#x418) T | O‘z seriyosi, lekin ishlatilmoqda | Tanlangan seriyo va tasdiq | Foydalanilayotgan seriyoni o‘chirish rad | Bog‘liqlik |
| OBJ-066 | [X426](../end-to-end/21.md#x426) T | Kirim egasi mos, miqdor o‘zgargan yoki rezerv paydo bo‘lgan | can_reverse false da tugma yopiq | Miqdor, assigned warehouse va rezervlar tekshiriladi, reversalda alohida yozuv | Rollback |
| OBJ-067 | [X426](../end-to-end/21.md#x426) T | Bekor qilinmagan, o‘z qoldig‘i, sabab 0 yoki 501 belgi | Sabab kiritish kerak | 1–500 tashqarisida rad, takroriy reversalga ham cheklov | Chegara |
| OBJ-068 | [X427](../end-to-end/21.md#x427) T | Sarf birinchi marta yuborilishi kerak | Screen va test bor, dastlabki navigatsiya tasdiqlanmagan | released yoki in_progress, mas’uliyat, qoldiq va expected_order_kg kerak | Talab ochiq |
| OBJ-069 | [X619](../end-to-end/21.md#x619) T | Faqat shu master pending buyrug‘i, expected_order_kg eskirgan | Retry yo‘li bor | Order og‘irligi bilan mos kelmasa rad. Takroriy yozish alohida | Takrorlash |

### 22 · Qaytarilgan bo‘yoq va Bo‘yoqchi

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-070 | [X430](../end-to-end/22.md#x430) Y | Read bor, waiting_for_boyoqchi_input tugagan | Kutayotgan so‘rov tahrirlanadi | Holat o‘tgach qayta yakunlanmaydi | Holat |
| OBJ-071 | [X432](../end-to-end/22.md#x432) A | Boshqa owner yoki oldin requestga biriktirilgan rasm | Draftni tozalash boshqa variant | Mos owner_ref va ishlatilmagan rasm kerak | Egalik |

### 23 · GScale, RPS, tara va yorliq

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-072 | [X444](../end-to-end/23.md#x444) M | Boshqa xodimning aktiv RPS batchi | Joriy batch talab qilinadi | BatchOwner role va ref bilan mos bo‘lishi kerak | Egalik |
| OBJ-073 | [X445](../end-to-end/23.md#x445) M | Aktiv o‘z batchi, o‘lchov yaroqsiz yoki nusxa soni nol | Vazn va tara tayyor bo‘lishi kerak | Mos batch, yaroqli o‘lchov va musbat nusxa soni kerak | Vazn |

### 24 · Rezka repack, split va umumiy stock QR

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-074 | [X451](../end-to-end/24.md#x451) D | Lokal chop tugagan, bitta bosiladigan output EPC si yo‘q | Yakunlashda EPC yuboriladi | Bosiladigan har bir EPC va summa tekshiriladi. Scrap alohida | QR |
| OBJ-075 | [X452](../end-to-end/24.md#x452) L | Berilmagan ombordagi stock identifikatori | Werka lookup konteksti | Lookup portiga principal va ombor ro‘yxati uzatilishi ko‘rinmadi. Qaytadigan ma’lumot doirasi ochiq | Talab ochiq |

### 25 · Chiqindi, astatka, tara va qabul

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-076 | [X453](../end-to-end/25.md#x453) I | Faol ishchi va o‘z sanasi, grantlar bo‘sh | Drawer orqali GET bor | Middleware rad, metr hisobiga yetmaydi | Nomuvofiq |
| OBJ-077 | [X456](../end-to-end/25.md#x456) R | Assigned faol Cut, workerMode | Faol quti GET yuboriladi | Rezka yo‘l ro‘yxati rad etadi | Nomuvofiq |
| OBJ-078 | [X467](../end-to-end/25.md#x467) W | O‘z ombori, gross va tara mos, kutilgan vazndan ortiq farq | Ochiq siklda checked_expected_kg talab qilinadi | Toleransdan tashqari farq uchun izoh kerak | Vazn |
| OBJ-079 | [X468](../end-to-end/25.md#x468) W | Sikl yaroqli, ombor boshqa receiverga tegishli | Ruxsatli ombor tanlovi | Assigned warehouse majburiy, takroriy receipt aktori tekshiriladi | Ombor |
| OBJ-080 | [X470](../end-to-end/25.md#x470) W | Sikl received emas yoki ombor hali belgilanmagan | Bo‘shatish yopiq | Receipt va assigned ombor tekshiriladi | Holat |

### 26 · Qolip katalogi, order, spetsifikatsiya va axborot

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-081 | [X477](../end-to-end/26.md#x477) Q | Boshqa ombor mahsuloti yoki revision eskirgan | Katalogdagi ko‘rinish va joriy kontekst | Ko‘rinadigan mahsulot, scope va revision shart | Ombor |

### 27 · Qolip to‘plamlari, mahsulot transferi va qayta ishlash

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-082 | [X493](../end-to-end/27.md#x493) Q | 100 tadan ko‘p yoki targetga allaqachon bog‘langan kod | 1–100 available kod bilan tanlov | Source, target, ombor egasi va bandlik tekshiriladi | Chegara |

### 28 · Qolip paddoni, arxiv va tekshiruv

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-083 | [X510](../end-to-end/28.md#x510) Q | Ochiq, bo‘sh paddon | Qulflash tanlovi ko‘rinishi mumkin | Tarkib bo‘sh bo‘lsa rad. Bu ruxsatning alohida kodi emas | Holat |
| OBJ-084 | [X513](../end-to-end/28.md#x513) Q | Paddondagi bitta qolip band | Arxivlash tanlovi chiqishi mumkin | Tarkib va bandlik tekshiruvi o‘tmaydi | Holat |
| OBJ-085 | [X515](../end-to-end/28.md#x515) Q | Mavjud, arxivlanmagan, bo‘sh paddon, revision mos | Yangi detail va tasdiq bilan o‘chirish | Bo‘shlik, revision va vakolat mos bo‘lsa mumkin | Ijobiy |

### 29 · Qolip bloklari, uya QR, ko‘chirish va ishchiga berish

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-086 | [X524](../end-to-end/29.md#x524) Q | Blokda ochiq checkout yoki location bor | Tanlangan blok va tasdiq | Bog‘langan yozuv borida oddiy delete o‘tmaydi | Bog‘liqlik |
| OBJ-087 | [X534](../end-to-end/29.md#x534) B | Orderga ulangan QR, br va mos ombor | Reprint callback bor | Brigader yo‘l ro‘yxati yopiq | Nomuvofiq |
| OBJ-088 | [X540](../end-to-end/29.md#x540) Q | Checkout boshqa blokda yoki yopilgan | Preview va tasdiq kerak | Faol checkout, egaga tegishli kod, ombor va joy shart | Egalik |

### 30 · Ishlab chiqarish xodimini yaratish, guruh berish va rol oynasi

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-089 | [X551](../end-to-end/30.md#x551) D | M custom roli va apparati bor. Maxsus endpoint muvaffaqiyatli | Guruhlar yuboriladi | Amaldagi apparat saqlanadi, role_id material_taminotchi bo‘ladi | Talab ochiq |
| OBJ-090 | [X551](../end-to-end/30.md#x551) D | Xuddi shu M uchun maxsus endpoint 404 qaytardi | GET assignment, PUT, keyin GET detail. Oldingi roleId saqlanadi | Fallback har qadamda rr, write va cr talab qiladi | Muqobil yo‘l |
| OBJ-091 | [X551](../end-to-end/30.md#x551) D | Maxsus endpoint 403 qaytardi | 404 fallback ishlamaydi | Rad javobidan so‘ng assignment PUT yuborilmaydi | Salbiy nazorat |
| OBJ-092 | [X598](../end-to-end/30.md#x598) D | A da custom rol bor, apparat tanlovi o‘zgardi | Karta system aparatchi yuboradi, X020 mavjud rolni qoldirishi mumkin | PUT kelgan role_id ni qo‘llaydi. Ikki UI dan keyingi samarali kodlar farqlanishi mumkin | Talab ochiq |

### 31 · Ishlab chiqarish katalogi, mahsulot guruhi va Combo

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-093 | [X554](../end-to-end/31.md#x554) S | Ko‘p mahsulot, order.create bor, item.create yo‘q | Combo identity kerak bo‘lsa alohida so‘rov qo‘shiladi | Birinchi koddan tashqari create talab etiladi | Qo‘shma grant |
| OBJ-094 | [X555](../end-to-end/31.md#x555) M | Guruh doirasidan tashqaridagi mahsulot | Catalog so‘rovi va qidiruv konteksti | M uchun scale va assigned guruhlar bilan filter | Guruh |

### 32 · Umumiy sozlamalar va orderlarni tiklash chegarasi

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-095 | [X571](../end-to-end/32.md#x571) D | Custom settings read bor, manage yo‘q | GET dan keyin save taklifi mumkin | PUT manage da to‘xtaydi | Nomuvofiq |
| OBJ-096 | [X572](../end-to-end/32.md#x572) D | Tasdiqsiz yoki tasdiqlangan backup yo‘q | Dialog va onReset precondition | Boshqa himoya shartlari ham zarur. Faqat manba o‘qildi | Himoya |

### 33 · Login va profil orqali grantlarni yetkazish

| ID | X va rol | Boshlang‘ich holat | Mobile V2 | Mini RS ERP | Qaror omili |
| --- | --- | --- | --- | --- | --- |
| OBJ-097 | [X573](../end-to-end/33.md#x573) R | Custom qm bor, rez yo‘q | Kirish formasi ishlashi mumkin, profil ochilmaydi | Yangi login uchun rezka.master.access kerak | Login |
| OBJ-098 | [X574](../end-to-end/33.md#x574) I | Faol tayyorlov ishchisi, capability bo‘sh | Profil va maxsus queue manzili ishlaydi | I uchun principal_capability_codes bo‘sh, worker endpointlari rolga qaraydi | Istisno |
