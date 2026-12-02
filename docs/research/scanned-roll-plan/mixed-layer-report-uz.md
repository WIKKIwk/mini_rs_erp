# Bir bosqichda bitta qatlam uchun bir nechta rulon

2026-12-02. Mini RS ERP va Accord Mobile V2. Sinov buyurtmasining birinchi qatlami PET 12 µm, boshlang‘ich rejasi 15 500 m edi. PET 18 µm va OPP 12 µm alohida sinovlarda shu qatlamga ruxsat etilgan muqobil xomashyo sifatida berildi.

## Reja qanday o‘zgardi

| Bitta «Start»da berilgan rulonlar | Eski ERP saqlagan reja | Tuzatilgan ERP saqlagan reja |
|---|---|---|
| PET 12 va PET 18 | PET 18, 10 500 m | PET 12, 15 500 m |
| PET 12 va OPP 12 | OPP 12, 23 500 m | PET 12, 15 500 m |
| O‘sha juftliklar teskari yuborilganda | Sinov bazasida yuqoridagi natijalar takrorlandi | Har ikki juftlikda PET 12, 15 500 m |

Eski kod mos kelgan har bir rulondan keyin qatlamning reja variantini almashtirardi. PostgreSQL qatorlarni qaysi tartibda qaytarishi natijaga ta’sir qilardi. Sinovda har bir aralash «Start» reja tahrir raqamini 0 dan 1 ga oshirdi va bitta tahrir yozuvini yaratdi. Tuzatilgan kod skanlarni avval qatlam bo‘yicha yig‘adi. Ikki xil tasdiqlangan variant bitta qatlamga tushsa, shu qatlamning amaldagi rejasi saqlanadi. Sinov buyurtmasida tahrir raqami 0 va reja tahrirlari soni 0 bo‘lib qoldi.

Bitta qatlam uchun bir xil material va qalinlikdagi bir nechta rulon bitta tanlov beradi. Faqat PET 18 mos kelib, amaldagi reja PET 12 bo‘lsa, ERP oldingidek PET 18 ni tanlashi mumkin. Boshqa qatlam uchun tanlov aniq bo‘lsa, ERP o‘sha qatlamni alohida yangilaydi. Tasdiqlanmagan materialga reja varianti qo‘shilmaydi.

## Operator va sarf hisoboti

1. Operator buyurtmaga biriktirilgan rulonlarni skan qilib, «Start»ni bosadi. Yangi V2 bir qatlamga ikki xil mos variant kelganida **Qatlam bo‘yicha rulon sarfi** oynasini ochadi. Oynani buyurtma kartasidan ham ochish mumkin.
2. Operator uskunaga qo‘ygan rulonni barkodi orqali tanlaydi va uskuna hisoblagichining boshlang‘ich ko‘rsatkichini kiritadi.
3. Rulon almashtirilganda operator keyingi rulonni tanlaydi va o‘sha paytdagi hisoblagichni kiritadi. ERP bitta tranzaksiyada oldingi sarfni yakunlab, keyingi rulon hisobini boshlaydi. Buyurtma va bosqich ochiq qoladi.
4. Oxirgi rulonda **Rulon sarfini yakunlash** bosilib, yakuniy hisoblagich kiritiladi. Ochilgan sarf yozuvi qolsa, ERP sessiyani yakunlashda oxirgi ko‘rsatkichni so‘raydi. Uskuna hisoblagichi rulonlar orasida nolga qaytariladigan bo‘lsa, resetdan avval oldingi rulonni yakunlab, keyingisini yangi ko‘rsatkich bilan ochish mumkin.

| Bosma, 1-qatlam | Boshlanish | Yakun | Hisobotdagi sarf |
|---|---:|---:|---:|
| Rulon A, PET 12 µm | 0 m | 6 000 m | 6 000 m |
| Rulon B, OPP 12 µm | 6 000 m | 10 000 m | 4 000 m |
| **Qatlam bo‘yicha jami** | | | **10 000 m** |

PET 18 bilan bajarilgan ikkinchi sinovda B ruloni satriga **PET 18 µm, 4 000 m** yozildi. Har bir qatlamning jami alohida hisoblanadi. Admin va brigadir yopilgan buyurtmaning apparat bo‘yicha tarixidan ham yozuvlarni ko‘rishi mumkin.

![V2 hisoboti, sinov ma’lumotlari](mixed-layer-mobile.png)

Rasm V2 ning haqiqiy hisobot oynasini Flutter sinovida namunaviy ma’lumotlar bilan render qilish orqali olindi. Metraj operator kiritgan hisoblagich ko‘rsatkichlaridan olinadi. Yangi jurnal ombordagi kilogramm sarfi, qoldiq qaytarish va tayyor mahsulot chiqarish yozuvlaridan alohida yuritiladi. Operator oynani hisobot boshlamasdan yopishi mumkin. Bunday ishda jurnal bo‘sh qoladi. Eski V2 klientlarida ham ERP rejani himoya qiladi, metraj yozish uchun yangilangan klient kerak. Avvalgi buyurtmalarning haqiqiy metraji bu o‘zgarish bilan orqaga to‘ldirilmaydi.

## Benchmark

Har bir katak beshta juft yugurishning medianasi. p95 — o‘lchovlarning 95 foizi ichiga sig‘adigan vaqt.

| Bitta «Start»dagi skanlar | p50 oldin → keyin | p95 oldin → keyin | p95 qisqarishi |
|---|---:|---:|---:|
| PET 12, PET 18 | 658 → 137 µs | 868 → 198 µs | 77,2% |
| PET 18, PET 12 | 673 → 134 µs | 982 → 217 µs | 77,9% |
| PET 12, OPP 12 | 744 → 135 µs | 1 075 → 186 µs | 82,7% |
| OPP 12, PET 12 | 653 → 134 µs | 844 → 195 µs | 76,9% |

Vaqt muvaffaqiyatli «Start»dan keyin ERPning reja tekshiruvi funksiyasiga kirishdan u javob qaytargunigacha o‘lchandi. Aralash skanda keraksiz reja, xarita va audit yozuvlari tushib qolgani uchun shu qism tezlashdi. Planshet, tarmoq, «Start»ning asosiy tranzaksiyasi va operatorning hisoblagich kiritish vaqti bu raqamlarga kirmaydi.

Rust release build va alohida PostgreSQL 18.4 serveri ishlatildi. Har juftlikda ikki binar bir xil tayyor bazaning alohida nusxalarida ishladi. Ikkala nusxada ham 217 migratsiya qo‘llangan. Binarlarni ishga tushirish tartibi juftliklar orasida almashtirildi. Har holatga 8 ta qizdirish va 80 ta o‘lchov, jami **3 200 ta o‘lchangan chaqiruv**. Har chaqiruv oldidan sinov rejasi, tahrir raqami va audit bir xil boshlang‘ich qiymatga qaytarildi. Bu tayyorlash, natijani o‘qish va hisobot chiqarish vaqtga kiritilmadi. Har yugurish oxiridagi material, mikron, metraj, tahrir raqami va audit soni tekshirildi. [Barcha 40 ta natija qatori](mixed-layer-comparison.csv)

## Tekshiruv

- **ERP bo‘yicha 55 ta tekshiruv o‘tdi.** Formulalar, bitta variantni tanlash, xomashyoni qabul qilish va sarflash, skanli «Start», vaqtinchalik pauza va laminatsiya qoldig‘i bilan bog‘liq aynan bir xil 40 ta test eski va yangi kodda o‘tdi. Regressiya testida eski kod PET 12 + PET 18 misolida yiqildi, tuzatilgan kod ikkala skan tartibi, ikki xil material, takroriy variant va mustaqil ikkinchi qatlam bo‘yicha o‘tdi.
- Haqiqiy HTTP router va PostgreSQL sinovida ikkala juftlik uchun 6 000 + 4 000 metr saqlandi. Bir xil almashtirish so‘rovi parallel ravishda ikki marta keldi va yozuv takrorlanmadi. Eskirgan tahrir raqami, boshqa apparat, noto‘g‘ri qatlam va orqaga ketgan faol hisoblagich rad etildi. Ochilgan rulon bilan sessiyani yakunlash bloklandi. Yakuniy ko‘rsatkichdan so‘ng sessiya yopildi va admin tarixni o‘qidi. Yangi sessiyada hisoblagich mustaqil boshlandi.
- Mavjud «Start»ni bekor qilish va WIPni qaytarishga doir 12 ta integratsiya testi hamda laminatsiyada qoldiq vazni, takroriy so‘rov va qayta ishlatiladigan rulonlar bo‘yicha bitta PostgreSQL testi o‘tdi.
- Alohida nazorat benchmarkida har bir holat uchun 200 ta chaqiruv bajarildi. Bosqichda natija bor, muqobil qatlam yo‘q yoki barkod noma’lum bo‘lsa, ikkala versiyada ham katalogni o‘qish soni **0**. Joriy variant mos kelgan va yagona variant o‘zgargan holatlarning har birida ikkala versiyada ham **200**. Yagona PET va OPP uchun saqlangan reja hamda audit manbasi ham mos keldi.
- **V2 bo‘yicha 98 ta test o‘tdi.** Mobil commitning alohida toza nusxasida 85 ta jurnal, skaner, ombor API va navbat testi hamda operator kartasining 13 ta testi bajarildi. Flutter widget sinovlari tarmoq javoblari uchun test ma’lumotlaridan foydalandi. Yangi mobil API, jurnal ekrani va uning test fayli statik tahlildan o‘tdi.
- Ishlab chiqarishdagi apparat hisoblagichi yoki fizik planshet bilan sinov o‘tkazilmadi. Ishlayotgan zavod bazasi sinovda ishlatilmadi.

**Kod commitlari.** ERP reja tuzatishi `d2966ac9`, ERP jurnal va integratsiya testi `37445dda`, Accord Mobile V2 `1559170c`.

## Qayta tekshirish

- ERP uchun `cargo test --locked --lib mixed_scans_preserve_the_layer_plan_and_resolve_other_layers`. Alohida PostgreSQL serveri manzilini `MINI_ERP_TEST_ADMIN_DATABASE_URL` bilan belgilab, `cargo test --locked --lib mixed_roll_journal_postgres -- --ignored` ishlatiladi. HTTP sinovi vaqtincha bazani o‘zi yaratadi.
- Mobil uchun `flutter test test/layer_roll_journal_test.dart`. Bu sinovlar ikkala material juftligida tanlash, almashtirish va yakuniy hisobotni, shuningdek alohida qatlamlar yoki bir xil variantlar kelganda odatiy ekranni tekshiradi.
- Vaqtni qayta o‘lchash uchun boshlang‘ich ERP manbasi `5762d697` va tuzatilgan manbada ushbu versiyadagi `examples/scanned_roll_plan_bench.rs` misolini alohida release build sifatida yig‘ish kerak. Har bir binar uchun alohida Cargo target katalogidan foydalaniladi. [Sinov bazasini tayyorlash](README.md) tartibidagi `prepare` buyrug‘idan keyin har bir yugurishga bitta tayyor bazadan yangi nusxa olinadi. `SCAN_PLAN_BENCH_URL` shu nusxaga qaraganda `scanned_roll_plan_bench mixed` to‘rtta holatning saqlangan natijasini va vaqtini chiqaradi.

O‘zgarishlar Samsung SSD’dagi lokal `main` tarmoqlarida. Ishlayotgan ERP va zavod bazasiga reliz yoki migratsiya qo‘llanmagan. Ishlatish uchun ERP binari, 0217-migratsiya va yangi V2 klienti kerak.
