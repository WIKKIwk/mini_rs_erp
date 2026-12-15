# Kirish va qayta autentifikatsiya

ERP `3419a1200b57a00a8890892e59042d25c9753c58` · V2 `23d3404308e5d666e50a5a6733ccb436229fb366`. [Manbalar](../decision-tables/evidence.md) · [Indeks](../INDEX.md)

Ishchi uchun ikki vaqtni farqlash zarur. Login paytida kod orqali principal tanlanadi. Keyingi operatsiyada server shu principal bilan joriy huquq va obyekt chegarasini tekshiradi. Mobil profilning eski nusxasi ikkinchi qarorni belgilamaydi.

## ERP

| Bosqich | Holat va saqlash | Dalil |
| --- | --- | --- |
| Login | `POST /v1/mobile/auth/login`. Raqam normalizatsiyasi, bir raqam bo‘yicha navbat va cheklov. Built-in admin, keyin kod bo‘yicha tegishli xodim turi. | [E01](../decision-tables/evidence.md#e01) [E03](../decision-tables/evidence.md#e03) [E08](../decision-tables/evidence.md#e08) |
| Kimlik | System user uchun role+telefon, worker va party uchun o‘z lookup yo‘li. Tayyorlov ishchisi uchun maxsus manba. Holat, verifier va ref tekshiriladi. | [E02](../decision-tables/evidence.md#e02) [E09](../decision-tables/evidence.md#e09) |
| Rolga bog‘liq kirish | Qolipchi, bo‘yoqchi, tayyorlov masteri, homashyo rezkachi, sales, brigader, rezka master, metalayzer va chiqindi qabulchida asosiy kod yetishmasa yangi kirish to‘xtaydi. Aparatchida bunday majburiy queue kodi yo‘q. | [E04](../decision-tables/evidence.md#e04) |
| Profil va token | Qabul qilinadigan principal, sessiya, grantlar va assignmentlar alohida. Tayyorlov ishchisi credential o‘zgargan bo‘lishiga qarshi ikkinchi tekshiruvdan o‘tadi. | [E04](../decision-tables/evidence.md#e04) [E07](../decision-tables/evidence.md#e07) |
| Qayta o‘qish | `/v1/mobile/me` principal qaytaradi. `/v1/mobile/profile` GET esa grantlar, apparatlar, guruhlar va omborlar bilan to‘liq nusxa beradi. Ikkalasi sessiya vaqtini yangilashi mumkin. | [E05](../decision-tables/evidence.md#e05) [E06](../decision-tables/evidence.md#e06) |
| Chiqish | `POST /v1/mobile/auth/logout` bitta bearer sessiyasini o‘chiradi. Ishchi ishlab chiqarishni tugatganiga dalil bermaydi. | [E05](../decision-tables/evidence.md#e05) [M12](../decision-tables/evidence.md#m12) |

## V2

1. `main` endpointni, saqlangan akkauntlarni va lokal sessiyani yuklaydi. `isLoggedIn` shu vaqtda faqat token va ref borligini bildiradi. `AppEntryScreen` profilni ikki soniyagacha kutadi. Xatodan so‘ng qolgan sessiya bilan o‘tish mumkin. [M01](../decision-tables/evidence.md#m01) [M02](../decision-tables/evidence.md#m02) [M09](../decision-tables/evidence.md#m09) [M11](../decision-tables/evidence.md#m11)
2. Login bilan akkaunt qo‘shish boshqa yo‘llardir. `authenticateAccount` o‘zi global holatni almashtirmaydi. Aktivlashtirishga kelganda metadata, maxfiy yozuv, xotira va navigatsiya alohida o‘zgaradi. [M04](../decision-tables/evidence.md#m04) [M15](../decision-tables/evidence.md#m15)
3. Android va iOS sir saqlash kanali alohida. Qolgan platformalarda SharedPreferences ishlatiladi. Profilning o‘zi serializatsiya qilinadi. Lokal PIN server ruxsatini qayta hisoblamaydi. [M06](../decision-tables/evidence.md#m06) [M09](../decision-tables/evidence.md#m09) [M10](../decision-tables/evidence.md#m10) [M13](../decision-tables/evidence.md#m13) [M14](../decision-tables/evidence.md#m14)
4. `_sendAuthorized` va streamed varianti birinchi 401 da umumiy qayta autentifikatsiya Future ini kutadi. Saqlangan faol akkaunt bilan yangi login muvaffaqiyatli bo‘lsa callback yana bir marta bajariladi. 403 uchun bu yo‘l yo‘q. Barcha HTTP chaqiruvlar bu wrapper orqali o‘tadi deb bo‘lmaydi. [M08](../decision-tables/evidence.md#m08)
5. Aktiv akkaunt, sir yoki credential topilmasa saqlangan akkauntlar oqimi aktiv belgini va sessiyani tozalaydi. Tashqi operatsiya bandligi yoki storage xatosida yo‘l farq qiladi. Legacy yo‘lida credential yo‘q bo‘lsa false qaytadi. Logoutdagi tarmoq xatosi serverda token o‘chganini tasdiqlamaydi. [M08](../decision-tables/evidence.md#m08) [M12](../decision-tables/evidence.md#m12)

## Izlanib, alohida mexanizm sifatida topilmaganlar

Auth, session, admin va mobil API/session kodida refresh token almashuvi, permission version bilan invalidatsiya, principalni yangidan tanlaydigan majburiy har-so‘rov login yoki huquq uchun serverdan keladigan yagona revision topilmadi. `AppSession.revision` lokal o‘zgarish hisoblagichi. Live oqim revisionlari ma’lumot oqimiga tegishli. Ticket va credential qayta ishlatilishini [sessiyalar](../sessions/README.md) bo‘limi ajratadi.
