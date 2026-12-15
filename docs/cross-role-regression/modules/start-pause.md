# Start, Cancel Start va Pause

## Qabul mezonlari

- CR-START-005…010. Bitta ishlayotgan Cut sessiyasini A yoki R qayta boshlay olmaydi. Olti yo‘lda original xodim, ayni roldagi boshqa xodim va teskari rol ajratiladi. Yana bir guard shu xatoni yashirmasligi uchun [domen o‘tishi](../../../src/core/production_map/queue/state.rs) va [HTTP so‘rov](../../../src/http/admin_route_tests/queue_progress/cross_role.rs) tekshiriladi.
- CR-START-011…014, 017…020. Admin va brigader reja yaratadi. Eski login bilan bekor qilingan canonical apparatga Start va Cut masterining Bosmaga urinishi turli sabab bilan rad etiladi. Oldingi ish tugab, yangi ish tayyor turganda reja mualliflari oddiy Start uchun avtomatik biriktirish olmaydi. [Uskuna talabi](../../temporary-order-pause.md) va [master doirasi](../../../src/http/admin_route_tests/rezka_master.rs).
- CR-START-016. [Strict priority](../../../tests/temporary_pause/cross_role.rs) bo‘yicha birinchi pauzadagi ish ikkinchisiga yo‘l bermaydi. Faqat navbat o‘zgartirilgach ikkinchi ish alohida sessiyada boshlanadi.
- CR-PAUSE-001, 002, 007. [Avvalgi HTTP qoidasi](../../../src/http/handlers/admin/production_maps/queue_action_tests.rs) va [Cut misoli](../../../src/http/admin_route_tests/queue_progress/rezka.rs) asosida oddiy pause va vaqtincha yechish farqlanadi. Ishchi so‘rovi, serverning DetachRoll hodisasi va kadrlar alohida tekshiriladi. Birinchi sinovda asinxron drayver navbati 0/4 ekanida tekshirilgan. Bu printerdan shu zahoti natija kutgan fixture xatosi. Test offline transportda tayyorlangan to‘rtta yorliqning QRlarini kadrlar bilan bittama-bitta solishtiradi. Drayverga chiqish bo‘lmasligi ham tekshiriladi. Flutter HTTP transporti mock qilinadi.
- CR-CANCEL-003…005, 010, 011. [Bekor qilish huquqi](../../cancel-start.md) boshlagan kishiga bog‘liq, keyingi progress bu huquqni tugatadi. [PostgreSQL testlari](../../../tests/cancel_start/cross_role.rs) haqiqiy ikkita xodimni almashtirib, navbat, sessiya, material, action va progress satrlarini taqqoslaydi. Testlar uchun yangi order va alohida vaqtinchalik baza talab qilinadi.

## Chegara

Masterda checkpoint bo‘lmasa, radni faqat begona ref bilan izohlab bo‘lmaydi. CR-CANCEL-004 va 005 da aynan shu cheklov saqlandi. V2 da to‘g‘ri formatdagi boshqa xodim tokeni bilan yozuvgacha bo‘lgan chegarani mustaqil tekshirish mumkin. CR-CANCEL-011 da widget server radiga munosabatni tekshiradi. SQL rollback, qayta berilgan token va haqiqiy boshqa xodim progressi uchun PostgreSQL zarur.

[Eski nazoratni qaytarish](../../../src/core/production_map/tests/cross_role/cancel.rs) qo‘shimcha domen sinovidir. Saqlangan o‘lchovli pauza va haqiqiy oddiy Resume yordamida A → A2 → A hamda A → R → A yo‘llari o‘tiladi. Nazoratni yaratish uchun test ma’lumoti beriladi. Sessiya va xodim bir xil bo‘lib qaytsa ham o‘zgargan tarixda eski tokenni ko‘rsatmasligi talab qilinadi. SQL sinovida birinchi ijrochi o‘lchangan DetachRoll qiladi. Shu tariqa vaqtinchalik pauzadan keyingi ish egasi haqidagi [Q1](../../cross-role-matrix/open-questions/README.md#q1) ochiq qoladi.

## Biriktirish bo‘yicha qayta sinov

Birinchi S02 va S03 urinishida 33 ta eski nazorat ham, beshta yangi test ham o‘tdi. HTTP javobi va biznes holati radni ko‘rsatgan bo‘lsa ham, ichki `validate_queue_action_request` da zaiflashgan cheklovni ushbu tanlov ajratmagan. [Sinovlar tarixi](../mutation-testing/attempts.csv) saqlandi. [Navbat chegarasida](../../../src/core/production_map/tests/cross_role/start.rs) faqat Bosmaga biriktirilgan va hech narsaga biriktirilmagan ikkita doira uchun mustaqil rad, aynan Cut qo‘shilganda ruxsat tekshirildi. Bu test rolni ajratmaydi. Asosiy rol dalili HTTP sinovida. Kengaytirilgan eski tanlovga `queue_state::apparatus::tests` ham kiradi.

Kengaytirilgan tanlovda S01…S07 ning barchasi aniqlandi. S02 avvalgi canonical ID sinovida ham yiqildi. S03 uchun eski 37 ta nazorat o‘tdi va yangi test CR-START-017 da ichki tekshiruvning bo‘sh doiraga ruxsat berayotganini ko‘rsatdi. Bu farqni S02 uchun yangi qamrov deb hisoblamaymiz. T10 ham shu binarda tekshirildi. Mutatsiyalarsiz, parametrlar o‘chirilganda va tiklangach 37 eski va 7 yangi sinov o‘tdi.
