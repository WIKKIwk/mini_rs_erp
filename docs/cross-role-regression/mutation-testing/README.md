# Mutatsiyalarni tekshirish

[Har bir natija](../mutation-results.csv) alohida holat. [Birinchi yiqilish va test nomlari](evidence.jsonl), [kesimlar bo‘yicha ball](../coverage/mutation-scores.csv). Nazorat tanlovlari tegishli avvalgi testlar va yangi testlardan iborat. F3, boshqa yo‘nalishdagi va alohida server talab qiladigan testlar omon qolgan eski tanlovga qo‘shilmaydi.

## Qayta bajarish

`cargo-mutants` o‘rnatilmagan. [Lokal skript](../scripts/mutate.py) Python standart kutubxonasi, mavjud Rust va Flutter bilan ishlaydi. Uni tanlangan repoda ishga tushirish kerak. `--output` uchun checkoutdan tashqarida bo‘sh katalog tanlanadi. Natijalarda replika yo‘li va diagnostika bo‘lishi mumkin. Asl manba sifatida faqat kerakli src, lib, testlar, manifestlar, paket konfiguratsiyasi hamda fixturelar olinadi. `.env` va `.git` yangi nusxaga kiritilmaydi. Chaqiriladigan test jarayonlaridan `DATABASE_URL` kalitlari olib tashlanadi.

ERP papkasida

```sh
R=docs/cross-role-regression
accord-ssd erp python3 "$R/scripts/mutate.py" "$R/mutation-testing/reverse-erp.json" --output ../.tools/flutter-tmp/reverse-check
```

V2 papkasida

```sh
R=../mini_rs_erp/docs/cross-role-regression
accord-ssd v2 python3 "$R/scripts/mutate.py" "$R/mutation-testing/resume-menu.json" --output ../.tools/flutter-tmp/menu-check
```

Boshqa JSON fayllari uchun ham tegishli repo tanlanadi. Skript bir martalik nusxa yaratadi. Auditda bir repo uchun bitta alohida nusxa qayta ishlatildi. Katta Cargo kutubxonasini har safar noldan yig‘maslik uchun uning build fayllari saqlandi. Mutatsiyadan avval nusxadagi faylning hash qiymati haqiqiy repoga mos bo‘lishi, almashtiriladigan fragment aynan bir marta uchrashi va o‘zgartiriladigan fayl mustaqil bo‘lishi shart.

## Tajriba mezonlari

1. Asl holatdagi ikkala tanlov ham bo‘sh bo‘lmasligi, to‘liq o‘tishi va bir-biriga kirmasligi kerak.
2. **isolated** usulida bittagina almashtirish mavjud. **schema** usulida turli ifodalar vaqtinchalik Rust binariga jamlanadi. Hech biri yoqilmagan qo‘shimcha nazoratdan keyin har bir alohida jarayonda faqat bir ID `MES_TEST_MUTANT` bilan faollashadi. `schema` bo‘limi haqiqiy almashtirishlarni ko‘rsatadi.
3. Bir xil nomli testlar ikkala holatda bajariladi. Sinov yiqilganda rejadagi sabab va amaldagi xato solishtiriladi. Noto‘g‘ri sabab `INVALID`. Birorta ham bajarilmagan tanlov KILLED bo‘lmaydi. `SURVIVED` shu tanlov mutantni o‘tkazganini bildiradi.
4. Manba qayta tiklanadi. Hash, qayta kompilyatsiya, test nomlari va ikki yashil natija tekshiriladi. `after` ikki tanlovning birgalikdagi bahosi. Qaytish tekshirilmasdan natija yakunlanmaydi.
5. `before`, `new` va `after` uchun alohida `KILLED / (KILLED + SURVIVED)` hisoblanadi. Qolgan toifalar alohida ko‘rsatiladi. Bu maqsadli xatolar to‘plamini o‘lchaydi. Barcha kelajak o‘zgarishlarni oldindan kafolatlamaydi.
