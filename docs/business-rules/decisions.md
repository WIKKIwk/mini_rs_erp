# Qaror jadvallari

[Indeks](INDEX.md) · [Holatdan izlash](states.md) · [Rol juftliklari](cross-role.md) · [Xavflar](risks.md) · [Tafovutlar](inconsistencies.md)

Har jadval bitta tanlovni ajratadi. Ko‘rsatilmagan umumiy shartlar mos deb olinadi. “Davom” keyingi tekshiruvga o‘tish, “rad” ayni qarordan yozishga ruxsat yo‘qligi. Tashqi chop, alohida HTTP amali yoki avvalgi commitga ta’sirini oxirgi jadvaldan ko‘ring. To‘liq kod va bajarilgan sinov qoida kartasida.

## D-01

### Navbat va apparat

| Siyosat | Uskuna | Nomzod | Qaror | Dalil |
|---|---|---|---|---|
| Har ikkisi | Boshqa ish `in_progress` yoki faol rang sinovi | Yangi Start yoki boshqa kartaning Resume amali | Bandlik to‘sadi. UI sahifasidagi eng yuqori satr yetarli dalil bermaydi. | [BR-QUEUE-002](rules/queue.md#br-queue-002) · [BR-RUN-002](rules/run.md#br-run-002) · [BR-SYNC-001](rules/sync.md#br-sync-001) |
| `strict_sequence` | Bo‘sh | Birinchi tugallanmagan ish paused | Tayyor bo‘lsa Resume. Pastdagi pending kuta turadi. | [BR-QUEUE-002](rules/queue.md#br-queue-002) · [BR-PAUSE-002](rules/pause.md#br-pause-002) |
| `strict_sequence` | Bo‘sh | Paused ish tartibda pastga surilgan | Endi birinchi turgan ishning tayyorligi baholanadi. Eski ish resursi bandligicha qolishi mumkin. | [BR-QUEUE-004](rules/queue.md#br-queue-004) · [BR-PAUSE-003](rules/pause.md#br-pause-003) · [BR-PAUSE-004](rules/pause.md#br-pause-004) |
| `free_pick` | Bo‘sh | Mos pending yoki paused | Boshlash yoki davom ettirishning boshqa shartlariga o‘tiladi. | [BR-QUEUE-002](rules/queue.md#br-queue-002) · [BR-RUN-001](rules/run.md#br-run-001) |
| Har ikkisi | Boshqa uskuna, eski epoch yoki resolve bo‘lmagan ID | Nom ko‘rinadi | Kanonik ID, tayinlov va yangilikdan o‘tmaydi. | [BR-MACHINE-001](rules/machine.md#br-machine-001) · [BR-RUN-001](rules/run.md#br-run-001) · [BR-SYNC-002](rules/sync.md#br-sync-002) |
| Har ikkisi | Vaqt bandligi yoki tanaffus | Start | Apparat profili va downtime tekshiruvi bor. Vaqt rezervatsiyasi o‘zi ishga tushirmaydi. | [BR-QUEUE-006](rules/queue.md#br-queue-006) · [BR-QUEUE-007](rules/queue.md#br-queue-007) · [BR-QUEUE-008](rules/queue.md#br-queue-008) |
| Har ikkisi | V2 da birinchi ko‘rinadigan karta | Delete | Serverda boshlang‘ich apparat, muqobil va tarix muhim. Demo tafovuti [C-10](inconsistencies.md#c-10). | [BR-MAP-017](rules/map.md#br-map-017) |

## D-02

### Start yoki Resume uchun resurslar

| Holat | Qo‘shimcha tekshiruv | Yo‘l | Karta |
|---|---|---|---|
| Oldingi stage yo‘q | Canonical talab va assignment | Material talabini hal qilish. Faqat alias yoki title bilan apparat tanlanmaydi. | [BR-MACHINE-001](rules/machine.md#br-machine-001) · [BR-MATERIAL-001](rules/material.md#br-material-001) |
| Oldingi stage bor | Aniq successor, mos order, Waiting, yetarli lineage | Ishlab chiqarish batchini claim qilish. Begona, allaqachon band yoki noaniq marshrut rad. | [BR-WIP-001](rules/wip.md#br-wip-001) · [BR-QR-001](rules/qr.md#br-qr-001) · [BR-RUN-001](rules/run.md#br-run-001) |
| Tasdiqlangan Opening WIP | Birinchi apparat yoki source va target bog‘lanishi | Mos opening olinadi. Shu kirimni bekor qilish ishlatilmagan satrgagina tegishli. | [BR-WIP-002](rules/wip.md#br-wip-002) · [BR-WIP-003](rules/wip.md#br-wip-003) · [BR-WIP-004](rules/wip.md#br-wip-004) |
| Staged material | StateAll yoki RequirementGroups, mos barcode | Kerakli guruhlar bajarilishi tekshiriladi. Ixtiyoriy guruhda ham biriktirilgan rulon skani talab qilinishi mumkin. | [BR-MATERIAL-001](rules/material.md#br-material-001) · [BR-MATERIAL-004](rules/material.md#br-material-004) |
| `material_barcodes` massivida qiymat bor | Yakka barcode ham yuborilgan | Ro‘yxat ustun. Hatto elementlar trimdan keyin bo‘sh qolsa ham. Vergul, tartib va dublikat uchun [`E29 misoli`:213](../../src/http/handlers/admin/production_maps/queue_action_tests.rs#L213). | [BR-MATERIAL-001](rules/material.md#br-material-001) · [BR-TRAIN-004](rules/train.md#br-train-004) |
| Rulon eni | Bosma −10…+30, laminatsiya −10…+40 mm | Ichkarida compatible. Kichikda width_mismatch, kattada needs_cutting, yaroqsizda dimensions_missing. | [BR-MATERIAL-003](rules/material.md#br-material-003) · [BR-SPLIT-001](rules/split.md#br-split-001) |
| Keng rulon va tayyorlov masteri | POST, candidate-orders | Bog‘lashdagi istisno ijro va intake uchun ishlamaydi. | [BR-MATERIAL-003](rules/material.md#br-material-003) · [BR-MATERIAL-005](rules/material.md#br-material-005) |
| Birliklar aralash | stockUom mavjud, in_use yoki consumed shu orderda | Qabul va sarf har birlikda alohida. Begona bandlik nol. | [BR-MATERIAL-010](rules/material.md#br-material-010) |
| Band taglik | on_paddon va mos order | ERP uzishi mumkin, ayrim ekranlar amalni yashiradi yoki bloklaydi. | [BR-MATERIAL-011](rules/material.md#br-material-011) · [C-13](inconsistencies.md#c-13) |
| Qolip talab qilinadi | To‘liq bitta muqobil va kerakli extension yoki mos avtomatik tasdiq | Aralash variant, band kod va eskirgan fingerprint rad. Skanni avtomatik tasdiq bilan birga bermang. | [BR-QOLIP-001](rules/qolip.md#br-qolip-001) · [BR-QOLIP-002](rules/qolip.md#br-qolip-002) |
| Avvalgi qolip fizik qaytarilgan | Bir xil tarixiy set ko‘rinadi | Qayta olish zarurligi alohida. Faqat tarixiy ID yetmaydi. | [BR-QOLIP-003](rules/qolip.md#br-qolip-003) · [BR-QOLIP-005](rules/qolip.md#br-qolip-005) |
| Faol ishga keyin material keldi | Haqiqiy tayinlov, staged, available, band emas | In_progress yoki paused uchun alohida intake. Bu boshlangan eski holatni o‘zgartirib, qaytarish nazoratini yo‘qotishi mumkin. | [BR-MATERIAL-005](rules/material.md#br-material-005) · [BR-CANCEL-003](rules/cancel.md#br-cancel-003) · [BR-PAUSE-005](rules/pause.md#br-pause-005) |

## D-03

### Qaysi pauza amali tanlanadi

[`from_request`:45](../../src/http/handlers/admin/production_maps/queue_action_command.rs#L45) → [`canonical_queue_action`:1](../../src/http/handlers/admin/production_maps/queue_action_rules.rs#L1) → [`queue_action_intent`:33](../../src/core/production_map/queue/execution_parts/queue_action_intent.rs#L33). Quyidagi birinchi oltita qator HTTP normallashtirish va keyingi validatsiyani ajratadi. [E28](test-runs.md#e28) hamda [`HTTP natijasi`:87](../../src/http/admin_route_tests/queue_progress/basic.rs#L87) bilan solishtiring.

| So‘rov | Qo‘shimcha shart | Qaror va o‘zgarmaydigan qism | Karta |
|---|---|---|---|
| `pause` | Operator, freeze ID bo‘sh, smena va muammo yo‘q | DetachRoll. Navbat paused, batch roll_detached. Oddiy hisobot talabi davom etadi. | [BR-PAUSE-001](rules/pause.md#br-pause-001) · [BR-PAUSE-008](rules/pause.md#br-pause-008) |
| `pause` | Admin, olib tashlash yo‘q | Pause turi qoladi. Tayinlov va boshqa ruxsatlar mustaqil. | [BR-ACCESS-002](rules/access.md#br-access-002) · [BR-PAUSE-001](rules/pause.md#br-pause-001) |
| `pause` | Faqat worker_handoff | Pause saqlanadi. Laminatsiyada rulon uskunada qolishi mumkin. | [BR-PAUSE-008](rules/pause.md#br-pause-008) · [BR-HISTORY-011](rules/history.md#br-history-011) |
| `pause` | Olib tashlash va smena birga | Rad. Ikkala natijani bitta harakat bilan saqlamaydi. | [`from_request`:100](../../src/http/handlers/admin/production_maps/queue_action_command.rs#L100) · [BR-PAUSE-008](rules/pause.md#br-pause-008) |
| `pause` | freeze_with_issue | Freeze ga normallanadi. Operator va izoh talab qilinadi. Freeze request yoki handoff bilan aralashmaydi. | [BR-RUN-004](rules/run.md#br-run-004) |
| `pause` | Amaldagi freeze_request_id, olib tashlash yo‘q | Avval Pause. Control mos kelganda queue Freeze, output bo‘lsa xavfsiz to‘xtash qoidasi amal qiladi. Eski ID rad. | [BR-MAP-003](rules/map.md#br-map-003) · [BR-MAP-004](rules/map.md#br-map-004) · [BR-PAUSE-001](rules/pause.md#br-pause-001) |
| Maxsus `temporary-pause` | Session va token mos, o‘lchovsiz | Natija yaratmay turib input va qisman kadrni saqlaydi. | [BR-PAUSE-003](rules/pause.md#br-pause-003) · [BR-PAUSE-007](rules/pause.md#br-pause-007) |
| Maxsus `re-pause` | Oddiy Resume nazorat nuqtasi, yangi ish yo‘q | Oldingi holatni qaytaradi. Ayni actor talab qilinadi. | [BR-PAUSE-005](rules/pause.md#br-pause-005) · [BR-PAUSE-006](rules/pause.md#br-pause-006) · [Juftliklar](cross-role.md) |
| Maxsus `cancel-start` | Tegilmagan Start, oldingi bosqich talab qilinadi | Sessiya, claim va resurslar bo‘yicha qaytarish tekshiriladi. | [BR-CANCEL-001](rules/cancel.md#br-cancel-001) · [BR-CANCEL-002](rules/cancel.md#br-cancel-002) · [BR-CANCEL-003](rules/cancel.md#br-cancel-003) |

## D-04

### Rulonni qaytarish yoki Startni bekor qilish

| Tarix | Joriy holat | Hukm | Karta |
|---|---|---|---|
| Master o‘zi boshlagan yangi Rezka | Bitta Waiting WIP va boshqa talablar mos | Start qo‘llov belgisi bor. PostgreSQL nazorat nuqtasi va yangi skan nusxasini yaratmaydi. UI uchun Cancel Start tokeni yo‘q. | [C-12](inconsistencies.md#c-12) · [BR-CANCEL-001](rules/cancel.md#br-cancel-001) · [BR-CANCEL-004](rules/cancel.md#br-cancel-004) |
| Nazorat nuqtasi yo‘q eski Start | Keyinchalik tuzilgan ma’lumot to‘liq ko‘rinadi | Oddiy Cancel Start rad. Taxminiy eski holat tiklanmaydi. | [BR-CANCEL-001](rules/cancel.md#br-cancel-001) |
| Faqat yorliq dublikati yoki bobina flagi o‘zgargan | Boshqa nazoratlar mos | Xarita solishtiruvidan o‘tadi. Hozirgi flagni orqaga yozmaydi. | [BR-CANCEL-002](rules/cancel.md#br-cancel-002) · [BR-MACHINE-003](rules/machine.md#br-machine-003) |
| Mos selective overlay | Asl node va bog‘lanishlar talabga mos | Cheklangan istisno. Asl node tahriri yoki boshqa nomoslik rad. | [BR-CANCEL-002](rules/cancel.md#br-cancel-002) · [BR-MAP-002](rules/map.md#br-map-002) · [BR-WIP-001](rules/wip.md#br-wip-001) |
| Keyin kirim, hisobot, resurs yoki jadval o‘zgardi | Bir satr yoki hodisa nomos | Qaytarish to‘xtaydi. To‘liq tiklashga tegishli transaction qisman saqlanmasligi tekshiriladi. | [BR-CANCEL-003](rules/cancel.md#br-cancel-003) |
| Oldingi mahsulotda manbalar bo‘sh | Merge ishtirokchisi sarfi noaniq | Unknown. Qaytarish tokeni berilmaydi. | [BR-CANCEL-004](rules/cancel.md#br-cancel-004) · [BR-CANCEL-005](rules/cancel.md#br-cancel-005) |
| Natija ilgari ishlab chiqarilgan | Keyin qo‘shilgan tanlangan rulon unused | Shu rulonni qaytarish mumkin. Eski outputga tegilmaydi. | [BR-CANCEL-005](rules/cancel.md#br-cancel-005) · [BR-RUN-005](rules/run.md#br-run-005) |
| Oxirgi unused rulon | Butun sessiya ham bekor qilinadi | To‘liq tekshiruvdan keyin Start yopilishi mumkin. Boshqa claim qolsa shu tarmoqqa o‘tmaydi. | [BR-CANCEL-006](rules/cancel.md#br-cancel-006) |
| Eski bekor qilish takrori | Receipt actor va kalitlari mos, yangi sessiya mavjud | Oldingi amalni tan oladi. Yangi claim saqlanadi. | [BR-CANCEL-001](rules/cancel.md#br-cancel-001) · [BR-PAUSE-006](rules/pause.md#br-pause-006) |

## D-05

### Yakunlash va qayta ochish

| Vaziyat | Kutiladigan yo‘l | Nima o‘zgarmaydi | Karta |
|---|---|---|---|
| Rezka ishlamoqda, bitta kadr saqlanadi | Indeks, cycle va oldingi slotlar tekshiriladi. Issue, Peremotka va sog‘lom kadr ajraladi. | Boshqa saqlangan slotlar qayta yaratilmaydi. | [BR-REZKA-001](rules/rezka.md#br-rezka-001) · [BR-REZKA-002](rules/rezka.md#br-rezka-002) |
| Rulon tugadi, ish davom etmoqda | RollComplete → yangi natija va in_progress. | Lokal natija butun stage yakunini majburlamaydi. | [BR-RUN-006](rules/run.md#br-run-006) · [BR-REZKA-004](rules/rezka.md#br-rezka-004) |
| Bosma Complete | Bo‘yoq natijasi yoki report, chiqindi, kg va metr. | Yetishmagan majburiy qiymat yashirincha 0 deb to‘ldirilmaydi. | [BR-CALC-005](rules/calc.md#br-calc-005) · [BR-PAINT-001](rules/paint.md#br-paint-001) |
| Laminatsiya, qolgan WIP yoki oldingi stage ochiq | Qisman yakun tarmog‘ida kg va metr. To‘liq hisobotda qoldiq va chiqindi ham tekshiriladi. | Ochiq resurs va qo‘shni sessiya tarixi saqlanadi. | [BR-RUN-007](rules/run.md#br-run-007) · [BR-WIP-006](rules/wip.md#br-wip-006) · [BR-MAP-012](rules/map.md#br-map-012) |
| Bosma paused, rulon yechilgan, `complete_without_output` | Saqlangan ID va yakuniy chiqindi, bo‘yoq kg yoki hisobot. | Faqat hisob. Yangi miqdor kiritish ham, o‘sha yopishni qaytarish ham rad. | [BR-CLOSE-007](rules/close.md#br-close-007) |
| Rezkada ramka ham, miqdor ham yo‘q, freeze istisnosi yo‘q | Izohga qaramay `rezka_progress_metrics_required`. | Boshqaruvchiga so‘rov yaratilmaydi. | [BR-CLOSE-005](rules/close.md#br-close-005) |
| Oddiy Complete uchun izoh bor, RequestCompletion shartlari mos | Izohli so‘rov, so‘ng boshqaruvchi qarori. | So‘rov paytida sintetik batch yaratilmaydi. | [BR-CLOSE-005](rules/close.md#br-close-005) · [BR-CLOSE-006](rules/close.md#br-close-006) |
| Bosma yakuni qayta ochiladi | Batch ID berilmaydi. Preview va so‘rovchi bog‘lanadi. | Oldingi output saqlanadi. | [BR-CLOSE-001](rules/close.md#br-close-001) · [BR-CLOSE-002](rules/close.md#br-close-002) |
| Rezka yoki laminatsiya qayta ochiladi | Aniq output kerak. Rezkada bog‘liq natijalar, laminatsiyada occurrence va input alohida. | Keyingi jarayon olgan laminatsiya outputi o‘zi bilan qaytarilmaydi. | [BR-CLOSE-002](rules/close.md#br-close-002) · [BR-CLOSE-003](rules/close.md#br-close-003) |
| Davom yaratilgan, hali ishlanmagan | Mos actor va token bilan Reclose. Yangi output bo‘lsa rad. | Faqat report sifatidagi astatka yangi mahsulotga tenglashtirilmaydi. | [BR-CLOSE-004](rules/close.md#br-close-004) · [BR-REZKA-005](rules/rezka.md#br-rezka-005) |
| Hamma amaldagi stage tugagan | To‘liq protokol va eski ma’lumot alohida hisoblanadi. | Foydalanilmagan muqobilning o‘zi yakunga to‘siq bo‘lib qolmaydi. | [BR-MAP-012](rules/map.md#br-map-012) · [BR-HISTORY-012](rules/history.md#br-history-012) |

## D-06

### Nol, bo‘sh maydon va hisoblash

Quyidagi sonlar hisoblagichning tegishli shartini alohida ko‘rsatadigan misollar. Boshqa majburiy qiymatlar mos. Har satrning butun HTTP so‘rovi bajarilgan deb qaralmaydi.

| Kirish | Amaldagi qaror | Solishtiriladigan qoida |
|---|---|---|
| Gross 20, bobina 2 | Oddiy netto 18. Saqlangan include_bobina_in_net true bo‘lsa 20. | [BR-CALC-001](rules/calc.md#br-calc-001) · [BR-MACHINE-003](rules/machine.md#br-machine-003) · [BR-PADDON-009](rules/paddon.md#br-paddon-009) |
| Gross 20, bobina 20 yoki 21 | Oddiy hisobda teng bo‘lsa aniq nol, ortiq bo‘lsa noma’lum. Bitta yetishmagan rulonni 0 kg deb jamlamang. | [BR-CALC-001](rules/calc.md#br-calc-001) · [BR-HISTORY-002](rules/history.md#br-history-002) · [BR-PADDON-009](rules/paddon.md#br-paddon-009) |
| Jurnal hodisasi 0, print 10, receipt 12 | History netto 0. Hodisa null bo‘lsa 10, print ham bo‘sh bo‘lsa 12. | [`COALESCE`:30](../../src/db/postgres_preparation/production_journal.sql#L30) · [BR-HISTORY-006](rules/history.md#br-history-006) |
| Kg 100, width_mm 1000, total_gsm 50 | Net 2000 m. Chiqindi 0% bo‘lsa reja 2000 m. Berilmasa 5% va yuqoriga 500 m qadam bilan 2500 m. 100% rad. | [BR-CALC-002](rules/calc.md#br-calc-002) · [BR-PLAN-005](rules/plan.md#br-plan-005) |
| Rezka reference 100, actual 90 yoki 110 | Chegarada ogohlantirish yo‘q. 110.01 da bor. Bo‘sh, nol, manfiy va cheksiz qiymat uchun ushbu funksiyada ogohlantirish yo‘q, forma alohida tekshiradi. | [BR-REZKA-003](rules/rezka.md#br-rezka-003) · [BR-QR-003](rules/qr.md#br-qr-003) |
| Gross yoki diameter oldin kiritilgan | Qiymatni omission yoki null bilan yo‘qotish rad. Oldingi tarasiz final kadrda legacy istisno bor. | [BR-QR-003](rules/qr.md#br-qr-003) · [E28](test-runs.md#e28) |
| Retsept 100 kg, qo‘shimcha 10%, shneklar 60/40 | V2 hisobida 10 kg alohida va 90 kg asosdan 54 hamda 36 kg. Qo‘shimcha 100% bo‘la olmaydi. | [BR-FORMULA-005](rules/formula.md#br-formula-005) · [BR-FORMULA-007](rules/formula.md#br-formula-007) |
| Tayyorlov sarfi 60% va 60% | Har qator alohida tekshiriladi. Umumiy 100% talabi shu validatorda ko‘rinmadi. Qolgan shartlar, stock va egani qayta tekshiring. | [BR-PREP-014](rules/prep.md#br-prep-014) · [Ochiq savol](open-questions.md#q-06) |
| 10 kg Mix, astatka 0 | 7 kg bo‘yoq va 3 kg spirt. Lak ikki sof hisobda qatnashmaydi. Manfiy yakun rad. | [BR-PAINT-002](rules/paint.md#br-paint-002) |
| Oddiy splitda waste 0, manba va bola og‘irligi teng | Oddiy yo‘lda ijobiy waste talabi bor. Muammo tarixi bilan tasdiqlash shartlari boshqa. | [BR-SPLIT-002](rules/split.md#br-split-002) · [BR-SPLIT-004](rules/split.md#br-split-004) |
| Chiqindi qabulida gross tara bilan teng | Net 0 chegarasi qabul hisobida mumkin. Tolerance, izoh va expected_kg alohida. Hisobotdan yangi musbat chiqindi yaratish boshqa shart. | [BR-WASTE-005](rules/waste.md#br-waste-005) · [BR-WASTE-008](rules/waste.md#br-waste-008) |
| Oraliq Rezka va yakuniy Rezka | Isbotlangan oraliqda ayrim kategoriya berilmasa nol. Final yoki noma’lum eski holatda uchala kategoriya kerak. Alohida astatka va Complete validatsiyasi farq qiladi. | [BR-REZKA-004](rules/rezka.md#br-rezka-004) · [BR-REZKA-005](rules/rezka.md#br-rezka-005) |

## D-07

### So‘rov yuborildi, javob kelmadi

| Chegara | Bir xil takror | Boshqa mazmun yoki parallel amal | Karta |
|---|---|---|---|
| Queue event | Aynan mos eventni store qayta tanishi mumkin. HTTP dan yangi ID hosil bo‘lishi mumkin. | Stage, action, policy, actor yoki payload farqi rad. | [BR-RUN-008](rules/run.md#br-run-008) · [BR-SYNC-006](rules/sync.md#br-sync-006) |
| Navbatni siljitish | Mos kalit va body oldingi javobga qaytadi. | Keyingi surishni qaytarib yubormaydi. Butun ro‘yxatni yozishdagi kafolat alohida. | [BR-QUEUE-004](rules/queue.md#br-queue-004) · [BR-QUEUE-005](rules/queue.md#br-queue-005) |
| Temporary Pause | V2 yozishni o‘zi takrorlamaydi. Serverdagi receiptni joriy holat bilan solishtiring. | Server yoki profil almashsa kechikkan javob eskirgan. | [BR-PAUSE-003](rules/pause.md#br-pause-003) · [BR-PAUSE-007](rules/pause.md#br-pause-007) |
| Tayyorlov | Pending kalit saqlanadi. Mos egada avvalgi response_json qaytarilishi mumkin. | O‘zgargan body bilan conflict. Takroriy live xabar alohida. | [BR-PREP-015](rules/prep.md#br-prep-015) · [BR-SYNC-009](rules/sync.md#br-sync-009) |
| Bichim | Egaga va commandga mos takrorda joriy job qaytishi mumkin. | Recorded_rolls taqqoslanmasligi va birinchi ishchi shartini tekshiring. | [BR-CUT-004](rules/cut.md#br-cut-004) · [BR-CUT-006](rules/cut.md#br-cut-006) |
| Xomashyo split | Server rol, ref va kalitni solishtiradi. | V2 saqlangan kalitida rol yo‘q. O‘zgargan o‘lchov yoki boshqa tana serverda rad. | [BR-SPLIT-005](rules/split.md#br-split-005) |
| Bosma astatka | Kalit bo‘lsa role, ref, order, apparat va request_id olinadi. | Kalitsiz qayta topshirish yangi hisobot bo‘lishi mumkin. | [BR-HISTORY-009](rules/history.md#br-history-009) |
| Laminatsiya oddiy yoki smena | Oddiy hisobot vaqt bilan ID oladi. Smena kaliti recorded_by_ref va request_id. | Bir xil ref bo‘lsa rol bu kalitda ajratilmaydi. | [BR-HISTORY-010](rules/history.md#br-history-010) · [BR-HISTORY-011](rules/history.md#br-history-011) |
| Rezka astatka | Mos request_id va qiymatlar bilan avvalgi natija. | O‘zgargan mazmun uchun TestMode va server farqli. | [BR-REZKA-006](rules/rezka.md#br-rezka-006) · [C-07](inconsistencies.md#c-07) |
| Paddon yoki bitta WIP kirimi | Paddonda ombor va batchlar, universal yakka yo‘lda token va mos receipt tekshiriladi. | Eski finished-goods va universal yo‘lni aralashtirmang. | [BR-PADDON-010](rules/paddon.md#br-paddon-010) · [BR-PADDON-011](rules/paddon.md#br-paddon-011) · [C-08](inconsistencies.md#c-08) |
| Faol qurilma joyi | PATCH natijasi noaniq bo‘lsa qayta GET bilan solishtiriladi. | Ikkinchi foydalanuvchining joyi eski revision bilan bosilmaydi. | [BR-MACHINE-011](rules/machine.md#br-machine-011) |
| Socket uzildi | Scope, epoch va cursor mos bo‘lsa delta, tarix uzilgan bo‘lsa to‘liq o‘qish. | Boshqa profilga eski sahifa qo‘shilmaydi. | [BR-SYNC-003](rules/sync.md#br-sync-003) · [BR-SYNC-004](rules/sync.md#br-sync-004) · [BR-SYNC-005](rules/sync.md#br-sync-005) · [BR-SYNC-013](rules/sync.md#br-sync-013) |

## D-08

### Qisman muvaffaqiyatni ajratish

| Holat | Oldin saqlangan bo‘lishi mumkin | Tekshiriladigan chegara |
|---|---|---|
| Inventarda ikkinchi barkod uzilmadi | Birinchi DELETE muvaffaqiyatli bo‘lishi mumkin, yakuniy mahalliy tanlov hali yangilanmagan | [BR-MATERIAL-011](rules/material.md#br-material-011) · [C-13](inconsistencies.md#c-13) |
| Queue javobidan keyingi holatni o‘qish yoki chop ishlamadi | Ish, QR va jadval | [BR-RUN-007](rules/run.md#br-run-007) · [BR-QR-004](rules/qr.md#br-qr-004) · [BR-SYNC-006](rules/sync.md#br-sync-006) |
| Buyurtma hamda andozani birga saqlashda xato | Muqobil store yo‘lida birinchi yozuv, kompensatsiya ham xato berishi mumkin | [BR-MAP-006](rules/map.md#br-map-006) · [BR-PLAN-002](rules/plan.md#br-plan-002) · [C-02](inconsistencies.md#c-02) |
| RPS bir nechta nusxadan keyin xato berdi | Oldingi EPC, yuborilgan receipt va fizik nusxa | [BR-BATCH-004](rules/batch.md#br-batch-004) · [BR-BATCH-005](rules/batch.md#br-batch-005) · [BR-BATCH-007](rules/batch.md#br-batch-007) |
| Paddon yopildi, keyingisi yaratilmay qoldi | Qulf, tozalangan tanlov va eski QR | [BR-PADDON-006](rules/paddon.md#br-paddon-006) · [BR-PADDON-007](rules/paddon.md#br-paddon-007) |
| O‘quv natijasi yozilmadi | Oldingi bo‘yoq so‘rovi alohida saqlangan bo‘lishi mumkin | [BR-TRAIN-005](rules/train.md#br-train-005) · [BR-PAINT-001](rules/paint.md#br-paint-001) |
| Mijoz ochildi, mahsulot yoki order keyin rad | Mustaqil mijoz identifikatori | [BR-CATALOG-009](rules/catalog.md#br-catalog-009) · [BR-CATALOG-002](rules/catalog.md#br-catalog-002) · [BR-MAP-006](rules/map.md#br-map-006) |
| V2 hisobdan chiqdi, serverga ulanmadi | Mahalliy sessiya o‘chgan, serverdagi token muddati mustaqil | [BR-ACCESS-015](rules/access.md#br-access-015) · [BR-ACCESS-016](rules/access.md#br-access-016) |
