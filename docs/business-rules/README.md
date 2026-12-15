# Accord MES biznes qoidalari

[Amalni topish](INDEX.md) · [Test qamrovi](TESTS.md) · [Ziddiyatlar](inconsistencies.md) · [Xavflar](risks.md) · [Ish holati](PROGRESS.md) · [Yakuniy tekshiruv](PROGRESS.md#yakuniy-tekshiruv) · [Yangilash](#yangilash)

**2026-12-15.** Katalog ishlab chiqarish dasturining kuzatilgan xulqini qayd etadi. Bir qarorni o‘zgartirishdan oldin shu qarorni beruvchi kodni, uni chaqiradigan boshqa yo‘llarni, teskari amalni va saqlanishi kerak bo‘lgan tarixni topishga xizmat qiladi. Amaldagi xulq biznes egasi tasdiqlagan talab bo‘lmasligi mumkin.

## Tez boshlash

1. [INDEX](INDEX.md) dan rol, amal, holat, URL, jadval, fayl, test yoki BR raqami bilan boshlang. [Rollar](roles.md) orqali profil, tayinlov va tizimdagi huquqni ajrating.
2. `rules/` dagi bitta kartani oching. **Iz** havolasi o‘sha ID uchun `trace/` dagi ijrochi almashuvi, qaytarish, takroriy va parallel urinishlar hamda kirish nuqtalariga, **Testlar va yetishmagan ssenariy** esa `coverage/` dagi nomlangan sinovlar va ochiq holatga olib boradi.
3. [Qaror jadvallari](decisions.md), [holat o‘tishlari](states.md) va [ijrochi almashuvi](cross-role.md) orqali eng yaqin teskari, boshqa rolga tegishli va rad etiladigan misollarni toping. [Ta’sir xaritasi](dependencies.md) dan ikkala yo‘nalishni kuzating.
4. [Ziddiyat](inconsistencies.md) yoki [ochiq savol](open-questions.md) bo‘lsa, ta’sirlangan xulqni taxmin bilan bir xil holatga keltirmang. Test nomi, assertion va tekshirilgan saqlagichni qayta o‘qing.

Masalan, xodim almashganda **Re-pause** uchun [BR-PAUSE-005](rules/pause.md#br-pause-005) · [BR-PAUSE-006](rules/pause.md#br-pause-006) dan [juftliklarga](cross-role.md#juftliklar), so‘ng [ochiq sinovga](coverage/pause.md#br-pause-006) o‘ting. Oddiy Resume, vaqtinchalik pauza va Startni qaytarishda [BR-PAUSE-002](rules/pause.md#br-pause-002) · [BR-PAUSE-003](rules/pause.md#br-pause-003) · [BR-CANCEL-001](rules/cancel.md#br-cancel-001) shartlari boshqa. Natijasiz yakunlashda izohli so‘rov, boshqaruvchi qarori va allaqachon yechilgan rulon hisobi [BR-CLOSE-005](rules/close.md#br-close-005) · [BR-CLOSE-006](rules/close.md#br-close-006) · [BR-CLOSE-007](rules/close.md#br-close-007) bo‘yicha ajratilgan.

## Qamrov

| Ko‘rsatkich | Natija | Hisob birligi |
|---|---|---|
| Asosiy inventar | 29 modul, 16 rol | 284 ta nomlangan amal, 284 ta yagona BR kartasi |
| Dalil | 201 VERIFIED, 70 IMPLEMENTED, 13 CONFLICT | Har kartada bitta asosiy status |
| Testdagi bo‘shliq | 276 qisman, 4 faqat ijobiy, 3 bevosita testsiz | 1 funksiyaning sonli chegaralari to‘liq. Barcha 284 kartada ochiq holat bor |
| Kirishlar | 79 navigatsiya konteksti, 447 usul va yo‘l jufti | 341 alohida HTTP yo‘li, 418 juftlikda V2 tashqi chaqiruvchi yoki callback |
| Manbalar | 1046 manba, 414 test fayli | 174 PostgreSQL jadvali yoki ko‘rinishi |
| Tanlangan ERP sinovlari | 1336 o‘tdi, 3 takror yiqildi, 12 ignored | 5 ta test targeti E0063 bilan kompilyatsiyada to‘xtadi |
| Tanlangan V2 sinovlari | 3291 o‘tdi | 244 kirish fayli, takror natijalar chiqarildi |

Modul bu yerda biznes sohasiga ko‘ra guruh. Nomlangan amal — alohida kirish sharti yoki natijasi bor qaror. Bitta kartada shu qarorning rol, holat, istisno va takroriy urinishlari birlashtirildi. Masalan, bitta `queue-action` URL manzili bir necha qarorni ishga tushiradi. Amal, HTTP usuli, funksiya, test va SQL yozuvi sanog‘i o‘zaro almashtirilmaydi.

- [16 ta rol](roles.md) dan 12 tasi asosiy doirada. `sales_manager` va `werka` (`omborchi`) faqat ishlab chiqarishga bevosita tutash joylarda o‘rganildi. `customer` va `supplier` uchun identifikatsiya va umumiy kirish chegaralari hisobga olindi. Savdo va omborning qolgan ishlari mustaqil audit qilinmadi.
- [V2 yo‘llari](navigation.md) → [HTTP va chaqiruvchilar](HTTP.md) → [ERP qarori va mijoz tekshiruvi](layers.md) → [SQL, qulf va cheklovlar](database.md). Manba bo‘yicha [teskari indeks](SOURCES.md) va [test nomlari](TEST-INDEX.md) mavjud.
- [Avvalgi tadqiqot](study.md) dagi 24 ta masala joriy manbalarga qayta bog‘landi. Eski patch, vaqtinchalik fixture yoki tadqiqotdagi ball bu auditning bajarilgan testi sifatida sanalmadi.
- [Qamrov matritsasi](TESTS.md) eng kamida bitta ochiq ssenariyni har bir karta uchun beradi. Bular yozilgan yoki bajarilgan yangi testlar emas. Ustuvorlik bo‘yicha [eng xavfli holatlar](risks.md) va [20 ta savol](open-questions.md) ajratildi.

## Dalilni talqin qilish

| Status | Mazmuni |
|---|---|
| VERIFIED | Joriy kod va **Tayanch** deb ko‘rsatilgan, amalda o‘tgan test bir xil xulqni ko‘rsatdi. Faqat shu testning sharti va qatlami tasdiqlanadi. |
| IMPLEMENTED | Kod topildi. Asosiy tarmoqni tekshiradigan testning o‘tgan natijasi yo‘q. Qo‘shni yordamchi sinov o‘tgan bo‘lishi mumkin. |
| CONFLICT | Kirish yo‘llari, qatlam yoki bajarilgan test orasida farq bor. Qolgan dalillar saqlanadi. Karta hisobida shu status ustun. |
| DOCUMENTED | Hujjatda bor, implementatsiyasi yoki moslik kafolati tasdiqlanmagan. [Alohida da’volar](open-questions.md#hujjatda-qolgan-davolar) ro‘yxatida. |
| UNKNOWN | Javob uchun dalil yoki biznes qarori yetarli emas. Tegishli joyda savol, sinov sharti yoki tekshiruv chegarasi sifatida berildi. |

`coverage/` dagi **Tayanch natijasi** o‘tgan testning aniq kuzatuvini va uni tekshirgan satrlarni ko‘rsatadi. Test nomi bilan assertion farq qilsa, kutilgan qiymatga qarang. Masalan, [BR-PLAN-001](rules/plan.md#br-plan-001) · [BR-PLAN-002](rules/plan.md#br-plan-002) sinov nomida `without_kg` bo‘lsa ham `kg` maydonida 999 qaytishi tekshiriladi.

So‘nggi ikki status mustaqil topilgan amallar soniga qo‘shilmagan. `Ishtirokchilar` ustunida tashabbuskor, ma’lumot egasi, keyingi ijrochi yoki cheklov qo‘yilgan rol ham uchraydi. Kirish uchun router, huquq, assignment, obyekt egasi va holat shartlarini birga tekshiring. `ERP + V2` kamida bitta shart ikki tomonda tekshirilishini bildiradi. SQL havolasi funksiyada bor imkoniyatni ko‘rsatadi. Transactiondan oldin yoki keyin alohida yozilgan jurnal, bildirishnoma, printer va mijoz keshi asosiy yozuvdan mustaqil muvaffaqiyatsiz bo‘lishi mumkin.

## Manba va takrorlash

| Repozitoriy | Kartalarga tegishli oxirgi tekshirilgan kod |
|---|---|
| `mini_rs_erp` | `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` |
| `accord_mobile_v2` | `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` |

ERP va V2 yonma-yon joylashgan SSD ish papkasiga nisbiy havolalar ishlatilgan. ERP kodiga havola shu repoda, mobil kod va [tajriba fayllari](study.md) uchun tegishli qo‘shni papka kerak. `#L` dan keyingi raqam tekshirilgan satr. Markdown manbasi uchun xom fayl satrini oching. Git tarixida har bir repo ichida quyidagicha solishtiriladi.

```sh
# mini_rs_erp
git show 7f4bea35:src/core/production_map/queue/execution.rs | nl -ba | sed -n '163,183p'
git diff 7f4bea35 -- src crates tests migrations/postgres
```

```sh
# accord_mobile_v2
git show ed74dd5c:lib/src/app/access/route_access.dart | nl -ba | sed -n '11,35p'
git diff ed74dd5c -- lib test
```

1. Rustdagi `PrincipalRole`, vakolatlar, router, apparat va jarayon ta’riflari Flutterdagi `UserRole`, `AppRoutes` va `RouteAccess` bilan taqqoslandi. Oldingi repo hujjatlari va [V2 komponentlari](../../../accord_mobile_v2/docs/reusable_components.md) yo‘l topish uchun ishlatildi.
2. CodeGraph ishlatilishidan oldin indeksdagi fayl xeshlari manba bilan solishtirildi. ERP asosiy kodida moslik bor edi. V2 indeksida yetishmagan va eskirgan bog‘lanishlar bo‘lgani uchun grafik faqat izlashga yordam berdi. Har ikki repoda `rg`, funksiya ta’rifi, chaqiruvchi, so‘rov, javob va sinovdagi assertionlar asos qilib olindi. Qo‘shimcha testlar qo‘shilishidan oldingi `freshness.py check` paytida V2 ning `lib` va `test` qismi, ERP ning `src`, `crates` va `tests` qismi mos edi. ERP butun indeksida boshqa auditlarning yordamchi fayllarida farq qoldi.
3. Amallar obyekt egasi, dastlabki holat, istisno, bekor qilish, tarix va yon ta’sir bo‘yicha ajratildi. Qaror jadvallari va holat o‘tishlari orqali bir nomli, turlicha natija beradigan tarmoqlar solishtirildi. [Xarita](dependencies.md) umumiy ma’lumot, qo‘shni amal va teskari yo‘nalishlarni ham ko‘rsatadi.
4. [Sinovlar qaydi](test-runs.md) mavjud testlarni bajarish, takrorlarni ajratish, yiqilish va kompilyatsiya to‘siqlarini beradi. Qaror hali noma’lum bo‘lsa, Given / When / Then ichida natijani aniqlaydigan kuzatuvlar yozilgan. Biror filtr manbada topilmagani haqiqiy serverda ruxsat borligini isbotlamaydi.

## Qo‘shimcha dalillar

Asosiy tekshiruvdan keyin boshqa mualliflar qo‘shgan [Rezka sinovlari](cross-role.md#juftliklar) ham bajarildi. [E31](test-runs.md#e31) materialning avvalgi kodiga, [E32](test-runs.md#e32) ERP `3f3fbdfdc6290ef715a619cab74e1bfe2f7fcc09`, [V14](test-runs.md#v14) V2 `d7e8ed9b9e7c83670487f9f161f01420ddbbc6a5` dagi testlarga tegishli. [E33](test-runs.md#e33) da ERP ning shu tayanchiga qo‘shimcha [resume.rs](../../src/core/production_map/tests/cross_role/resume.rs) ichidagi ikkinchi Resume egasi ham tekshirildi. Bajarilgan fayl SHA-256 bo‘yicha keyin saqlangan ERP `ac1689cb74899bd814617d0b328bd69bd34f5c16` nusxasiga aynan mos. Bu bo‘limdagi holat [BR-PAUSE-002](rules/pause.md#br-pause-002), [BR-PAUSE-005](rules/pause.md#br-pause-005) va [BR-PAUSE-006](rules/pause.md#br-pause-006) uchun qo‘shimcha test versiyasini belgilaydi.

Hisobga kiritilgan so‘nggi test versiyalari ERP `ac1689cb` va V2 `d7e8ed9b`. Tekshiruv vaqtida Start, Cancel Start va Pause bo‘yicha ham boshqa mualliflarning tugallanmagan testlari bor edi. Ular bo‘yicha yangi natija sanalmadi. Ishchi nusxada siljigan satrlar, jumladan `tests/cancel_start.rs`, `tests/temporary_pause.rs` va `tests/resume_re_pause/cross_role.rs` ichidagi havolalar yakuniy ko‘rik vaqtidagi matnga moslangan. Eski commitni ochganda test nomi yoki funksiya bo‘yicha qidiring. Yangi testdagi xulqni faqat amalda o‘tgan qatlam uchun hisoblang.

## Chegaralar

- PostgreSQL migratsiyalari va tranzaksiya kodi o‘qildi. Ishlayotgan sxema, haqiqiy yozuvlar, izolyatsiya darajasidagi poyga, lock kutish va qayta tiklash amalda sinalmadi. Ishchi bazaga yozilmadi. Alohida PostgreSQL talab qiluvchi, server yoki qurilma talab qiluvchi testlar bajarilgan deb olinmadi.
- Haqiqiy Flutter qurilmasidan ERP va bazaga borib qaytadigan to‘liq oqim, eski release versiyalari, uzilgan tarmoq, printer, tarozi, skaner, Telegram, tashqi jadval va ombor adapterining jonli natijasi tekshirilmagan. [V2 bog‘lanishi ochiq qolgan 29 usul](layers.md#mijoz-yolining-chegaralari) alohida ko‘rsatilgan.
- [13 tafovut](inconsistencies.md) va sinovlardagi xatolar saqlab qolindi. Hech qanday biznes xulqi, test, sxema yoki konfiguratsiya o‘zgartirilmadi.

## Yangilash

1. Tegishli ikkala repo holatini, commit va lokal farqlarni tekshiring. [ERP ko‘rsatmasi](../../AGENTS.md) va [V2 ko‘rsatmasi](../../../accord_mobile_v2/AGENTS.md) bo‘yicha CodeGraph yangiligini tekshirib, muhim yo‘lni kod va test bilan solishtiring.
2. [INDEX](INDEX.md) yoki `rg -n -F 'BR-PAUSE-006' docs/business-rules/` orqali kartani toping. [Bog‘liqliklar](dependencies.md) dan oldingi va keyingi amallar, rollararo va bir uskuna ichidagi chegaralarni tanlang. Oldingi xulqni, kutilayotgan o‘zgarishni va saqlanadigan istisnoni alohida yozing.
3. Aynan shu maqsad o‘zgarsa ID saqlanadi. Yangi mustaqil qarorga moduldagi oxirgi raqamdan keyingi bo‘sh raqamni bering. Olib tashlangan qoida ID sini qayta ishlatmang. Tarixiy kartada amal qilgan oxirgi commit, voris yoki o‘chirish sababini qoldiring. Joyi o‘zgarsa eski havoladan yangi manzilga yo‘l qoldiring.
4. Birlamchi matn `rules/<modul>.md` da qoladi. Aloqador `trace/`, `coverage/`, [rol](roles.md), [holat](states.md), [qaror](decisions.md), [API](HTTP.md), [DB](database.md) va [qatlam](layers.md) ko‘rsatkichlarini tegishli joyida yangilang. Manba va testning fayli, symbol, satri, usuli, bo‘limi va teskari havolasini tekshiring.
5. Ruxsatli, eng yaqin rad etiladigan va o‘zgarmasligi kerak bo‘lgan qo‘shni misolni belgilang. Qayta yuborish, parallel buyruq va boshqa ijrochi tegishli bo‘lsa ularni ham tekshiring. [Buyruqlar](test-runs.md) ga haqiqiy natija, sana, commit va bajarilmagan sinov sababini yozing. `ignored`, nol test, faqat kompilyatsiya yoki boshqa qatlamdagi sinovni tayanch sifatida ko‘rsatmang.
6. Qayta tekshirilgan kartada ikki repo commitini yangilang. Modulning faqat bir qismi o‘zgarsa yangi SHA ni tegishli kartaga yozing, qolganlari uchun modul sarlavhasidagi qiymat saqlanadi. Konflikt hal bo‘lsa eski farq, qaror va uni tasdiqlagan misolni saqlang.
7. [PROGRESS](PROGRESS.md), [INDEX](INDEX.md) va [matritsa](TESTS.md) sonlarini qayta hisoblang. Har ID uchun bitta karta, bitta iz va bitta qamrov bo‘limi, yagona status, haqiqiy fayl hamda satrga ochiladigan barcha havolalarni tekshiring. `git diff --check` bilan yakunlang. Katalogdagi Markdown fayllari bevosita tahrirlanadi.
