# Qabul mezoni va hisoblash

## Birliklar va manbalar

Hisob birligi tarixiy [CR yozuvi](../cross-role-matrix/matrix.csv). Bir xil xodim, boshqa xodim, teskari tartib va uchinchi ishtirokchi alohida. Bitta parametrli funksiya bir nechta IDga tegishli bo‘lishi mumkin. Har ID yakuniy hisobda bir marta turadi. Filtrlar [boshlang‘ich CSV](coverage-before.csv) dagi qiymatlardan qayta hisoblandi. 10 ta qo‘llanmaydigan yozuv kuzatish uchun saqlandi va barcha ssenariy maxrajlaridan chiqarildi.

1. Kutilgan natija, kod, avvalgi test, amalda kuzatilgan natija, qamrov, talab manbasi, dalil va ochiq savol alohida o‘qiladi. [Qaror jadvali](scenarios/validation.csv) bu ustunlarni [asl inventar](../cross-role-matrix/matrix.csv) bilan birga saqlaydi.
2. SUPPORTED uchun mustaqil yozma qoida, avvalgi aniq assert yoki tasdiqlangan invariant zarur. Yaqin test o‘z doirasidagina dalil. Birinchi marta testdan yashil javob chiqishi talabni tasdiqlamaydi. Kod va talab orasida tafovut bo‘lsa, dalillar va rad sababi tekshiriladi. Noma’lum biznes qarori ochiq qoladi.
3. Qabuldan oldin shu amalning ruxsatli, rad etiladigan va o‘zgarmas qo‘shni holati tanlanadi. Bir o‘zgaruvchini ajratish uchun ayni obyekt va ruxsatli nazorat ishlatiladi. Yaroqli token, rol, shaxs va uskuna tekshiruvlari alohida. Manba holati saqlanib, rad ortidan qayta o‘qiladi.
4. SQL talabiga xotiradagi ombor javobi yetmaydi. Router testi, real domen va saqlash bo‘yicha testlar farqlanadi. Flutter sinovlaridagi mocklar so‘rov, ko‘rinish, akkaunt va xato bilan ishlashni tasdiqlaydi. Ular serverga yozilgan natijani isbotlamaydi.

## Nima qoplangan deb hisoblandi

- **DIRECT** ayni CR ning kuzatiladigan qarorini mustaqil tekshiradi. **LAYER** uning ayrim shartlarini yoki alohida mobil majburiyatini tekshiradi. **NEARBY** eski o‘xshash holat bo‘lib, undan ijro tasdig‘i olinmaydi. **CONFLICT** avvalgi ziddiyat.
- Tarixiy COVERED saqlandi. Yangi COVERED faqat qayta asoslangan talab va ayni qaror uchun o‘tgan bevosita test borligida beriladi. Qo‘shimcha SQL testi bajarilmasa POSTGRES natijasi doim NOT_EXECUTED. Faqat PostgreSQL hal qiladigan vaziyat shu sinov bajarilmaguncha COVERED darajasiga o‘tmaydi.
- [Yakuniy CSV](coverage-after.csv) dagi `status` ish holati, `coverage_after` test qamrovi, `runtime_status` ijro dalili. Bitta qisman tasdiq LAYER_ONLY. VERIFIED uchun bevosita testning nomi va muvaffaqiyatli ijrosi kerak. VERIFIED bitta biznes qaroriga tegishli. Qurilmadan bazagacha uzluksiz jonli sinov o‘tkazilmadi.
- Tarixiy 191 ta kuzatuv ichida F3 funksiyasida yiqilishgacha bo‘lgan ikki assert va yiqilgan assert ham bor. Hozir o‘tgan test funksiyasi talab qilinganda avvalgi 188 ta CR qoladi. OBSERVED dastlabki kuzatuvlarni, PASSING_DIRECT faqat o‘tgan testlardagi bevosita tekshiruvni sanaydi. Ikkisi ham [hisob jadvalida](coverage/metrics.csv).
- Jismoniy test soni Rust uchun binar va test nomi, Dart uchun to‘plam fayli va ishga tushgan test nomi bilan ajratiladi. Parametrli Dart testi har alohida nom bilan, Rust sikli bitta test sifatida qayd etiladi. Qayta ijro va mutatsiyalar oddiy muvaffaqiyatli sinovlar soniga qo‘shilmaydi.

## Maxrajlar

[Hisoblash skripti](scripts/metrics.py) TRANSITION va OWNERSHIP uchun amallarni sanab beradi. U operatsiyalar sinfini o‘lchaydi. CROSS_ROLE guruhida yo‘l kamida ikki xil rolni, SAME_ROLE_OTHER_EMPLOYEE guruhida esa ayni roldagi kamida ikki refni o‘z ichiga oladi. ALLOWED, DENIED va CONDITIONAL faqat dastlabki talab turini bildiradi. UNKNOWN ularga qo‘shilmaydi. ROLE_PATH uchun [tarixiy normallashtirilgan yo‘llar](../cross-role-matrix/role-pairs/paths.csv) olindi. Tanlangan guruh ichida shu yo‘lga tegishli hamma IDlar qoplangandagina yo‘l bir marta sanaladi.

ALL barcha tegishli holatlar, AUDIT_KNOWN dastlab talab ma’lum deb belgilanganlar, TARGET saralashga berilgan 938 ta holat, REVALIDATED shu tanlovdagi qayta asoslanganlar, NEW_TESTS yangi kodda tilga olingan holatlar. P0 va P1 to‘liq inventardan olinadi. TARGET_P0 va TARGET_P1 faqat saralanadigan bo‘shliqlardan olinadi. ERP va V2 qatlamlari bir IDda birga uchrashi mumkin. Ularning natijalari qo‘shilmaydi.

[Mutatsiya hisobi](coverage/mutation-scores.csv) rejadagi CR bo‘yicha guruhlangan. Hisob `100 × KILLED / (KILLED + SURVIVED)`. Maxraj 0 bo‘lganda foiz bo‘sh. `before` eski tanlovni, `new` faqat yangi tanlovni, `after` ikkala tanlovning birgalikdagi aniqlashini ko‘rsatadi. Compile xatosi, timeout va ishga tushmagan test hech qachon KILLED emas. Natija faqat tanlangan mutatsiyalar uchun amal qiladi.

## Mutant va ssenariy bog‘lanishi

`scenario-test-map.csv` ichida `test_file` test yozilgan faylni, `execution_target` esa test ishlagan binar yoki uni ulagan Flutter faylini bildiradi. `mutant_run` shu test funksiyasining tegishli mutatsiyadagi natijasini ko‘rsatadi. `FAILED` bu yerda o‘zgartirilgan kod ishlatilganda assert yiqilganini bildiradi. Parametrli Rust siklida birinchi xato keyingi qatorlarni to‘xtatishi mumkin. Shu sababli bitta funksiyadagi yiqilishni uning hamma CRlari xatoni alohida aniqladi deb talqin qilib bo‘lmaydi.

`mutation_status` aynan shu CR bo‘yicha rejalashtirilgan mutatsiyalarning to‘plam natijasi. Testlar jadvalida repo bo‘yicha ham filtrlanadi. `NOT_TARGETED` bu holatga tegishli aniq mutatsiya tanlanmaganini bildiradi. [Butun tanlov](coverage/mutation-test-sets.csv) eski va yangi nazoratlarni, [diagnostika](mutation-testing/evidence.jsonl) yiqilish sababini beradi. Mutatsiyalarning buzilgan koddagi sinovlari umumiy bajarilgan testlar soniga kiritilmaydi.
