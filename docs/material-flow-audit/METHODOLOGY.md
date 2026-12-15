# Audit usuli

**Kuzatuv birligi** — bitta materialning kaliti, shu kalitga tegishli miqdor va birlik, egasi, jismoniy joyi, holati, vaqt va tasdiqlovchi yozuv. Ishchi navbatdagi qator, sessiya, saqlangan rulon va yorliq alohida solishtiriladi. Auditdagi MF raqamlari ishlab chiqarish ID lari o‘rnida ishlatilmaydi.

**Dalil tartibi** — model, HTTP kirishlari va chaqiruvchilar, xizmat, saqlagich, PostgreSQL so‘rovi va amaldagi migratsiya zanjiri. V2 uchun ekran, yuborilgan so‘rov va javobdan tiklanadigan qiymat qaraladi. Avvalgi auditlar qidiruvga yordam beradi. Yozuv ustuni, JSON maydoni, sarfga ishora va sonli ajratma farqlanadi. Bir xil order, vaqt, xodim yoki apparat o‘zi materiallarni tenglashtirmaydi.

**Tekshiruvdan oldingi mezonlar**

| Boshlang‘ich shart | Musbat misol | Rad yoki ajratuvchi qo‘shni misol | O‘zgarishsiz qolishi tekshiriladi |
|---|---|---|---|
| Eski sarf va keyin qo‘shilgan rulon | Yangi rulon ishlatilmagani ko‘rsatilgan | Oldingi rulon tarixi noaniq | Avvalgi sarf, output va boshqa claim |
| Bitta tegilmagan Start | Mos actor va checkpoint | Begona ref, boshqa rol, eski token yoki keyingi mahsulot | QR, rezerv, navbat va oldingi egasi |
| Bo‘lish yoki qo‘shish | Haqiqiy birlik va saqlangan manba | Me’yordan tashqari son yoki takror | Manba va bolalarning alohida qoldig‘i |
| Qabul yoki correction | Joriy holat va mos kutilma | Qabul qilingan, sarflangan yoki eskirgan kirish | Avvalgi hodisalar, taglik va bog‘liq stock |

**Muhit.** CodeGraph `freshness.py check` birinchi ko‘rikda ERP `src` 1318/1323, `crates` 32/32, `tests` 76/83, V2 `lib` 1405/1405 va `test` 639/642 ni mos deb topdi. Ikkalasi ham `CHECK`. Boshqa kataloglarga yozmaslik uchun indeksni qayta yozuvchi sync ishlatilmadi. ERP grafik qidiruvi `RawMaterialAssignment` va uning chaqiruvchilarini ko‘rsatdi. Mobil grafik transporti uzilgach mavjud indeks o‘qish rejimida tekshirildi. `adminScannedWips`, `adminReturnScannedWip` va `adminOpeningWipCandidates` joylari diskdagi kod va chaqiruvchilar bilan solishtirildi. Eskirgan indeksdan yo‘l mavjud emas degan xulosa chiqarilmadi.

**Chegara.** Savdo va omborning faqat material ishlab chiqarishga kiradigan yoki undan chiqadigan qismi olindi. Xizmatlar ochilmaydi. Yangi baza yaratilmaydi. Saqlagichni o‘qish, o‘tgan mustaqil ERP yoki Flutter sinovi, izolyatsiyalangan model hamda ishlatilmagan SQL alohida belgilanadi. Manbalar uchun [ish holati](PROGRESS.md) dagi SHA amal qiladi. Testlarga keyin qo‘shilgan ishlar bo‘yicha alohida natija berilmasa ular o‘tdi deb olinmaydi.
