# Tekshiruv jurnali

ERP 7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb · V2 ed74dd5c68f6323dffef7c03e2caa32de1453fa9 · 2026-12-15

| Bosqich | Tekshirilgan qism va dalil |
| --- | --- |
| 01. ERP va V2 inventari | 16 principal, 15 system paket, 52 capability, 139 nomlangan route. Katalog, login, profil, maxsus ro‘yxatlar va 912 Dart profili tekshirildi. |
| 02. Rol va ruxsatni boshqarish | 9 amal yo‘li, 6 HTTP usul va manzil juftligi. Katalog, paket, assignment va brigaderning alohida yozish sharti. |
| 03. Xodimlar, jamoalar va uskuna biriktirish | 25 amal yo‘li, 23 HTTP usul va manzil juftligi. Admin, brigader, tayyorlov va rezka tarmoqlari bir xil ekran ichida ajratildi. |
| 04. Mashinalar, guruhlar va ishlab chiqarish sozlamalari | 35 amal yo‘li, 29 HTTP usul va manzil juftligi. Ro‘yxat, parametrlar, tahrir, navbat siyosati, quvvat, reja va yorliq alohida. |
| 05. Production Map, hisob va buyurtma | 34 amal yo‘li, 28 HTTP usul va manzil juftligi. Order, xarita, shablon va rasm bo‘yicha o‘qish, yaratish, tahrir va o‘chirish ajratildi. |
| 06. Navbat, joy almashtirish, nazorat va yakunlash so‘rovlari | 32 amal yo‘li, 17 HTTP usul va manzil juftligi. Worker snapshot, admin detail, live, qayta tartiblash va order/stage holatlari alohida qarorlar. |
| 07. Start, Pause, Resume, Merge, Finish va muzlatish | 15 amal yo‘li, 2 HTTP usul va manzil juftligi. Ishchi tugmalari server yuborgan allowed_actions, assignment va mos snapshotdan foydalanadi. Queue write vakolati POST da yana tekshiriladi. |
| 08. Cancel Start, Temporary Pause, Re-pause, Reopen, Reclose va WIP qaytarish | 10 amal yo‘li, 8 HTTP usul va manzil juftligi. Bekor qilish, qayta ochish va qaytarish uchun actor, session, nazorat tokeni va oldingi ish cheklovlari farq qiladi. |
| 09. WIP, opening WIP, QR, kunlik tarix va output | 31 amal yo‘li, 16 HTTP usul va manzil juftligi. Shaxsiy tarix, producer bo‘yicha smena tarixi, jamoa hisoboti, korrigirovka va reprint mustaqil tekshirildi. |
| 10. Bosma preflight, qolip, astatka va qatlam jurnali | 24 amal yo‘li, 13 HTTP usul va manzil juftligi. Bosma sinovi, natija, qolip tasdig‘i, smena qoldig‘i, qatlam vaznlari va hisoblagich amallari ajratildi. |
| 11. Material yetkazish, bevosita sarflash va biriktirish so‘rovlari | 13 amal yo‘li, 9 HTTP usul va manzil juftligi. Materialni olish, qo‘llash, bog‘lashni so‘rash, tasdiqlash va bekor qilish bir xil huquq emas. |
| 12. Xomashyo qoidalari, buyurtmaga biriktirish, stock va qayta chop etish | 26 amal yo‘li, 21 HTTP usul va manzil juftligi. Supplier va tayyorlov doiralari, assignment, unlink, ombor qoldig‘i va yorliq huquqlari ajratildi. |
| 13. Paddon, rulonlar, chop, qulf va omborga topshirish | 30 amal yo‘li, 24 HTTP usul va manzil juftligi. Paddon ko‘rinishi, ichidagilar, egasi, faol tanlov, chop, tasdiq, qulfni ochish va omborga qabul qilish farqlanadi. |
| 14. Ta’minot topshiriqlari, metalayzer va xomashyo kesish | 18 amal yo‘li, 10 HTTP usul va manzil juftligi. Bo‘limga maxsus rol, ombor va apparat kesimi hamda erkin va yo‘riqnoma bilan kesish ajratildi. |
| 15. Xomashyo paddoni va rulon izohlari | 10 amal yo‘li, 8 HTTP usul va manzil juftligi. Material ta’minotchisi va tayyorlov masterida qabul, joylash, izoh, chiqarish va chop qilish huquqlari alohida. |
| 16. Ishlab chiqarish omborlari, harakat va transferlar | 40 amal yo‘li, 23 HTTP usul va manzil juftligi. Faqat material, uskuna, tayyorlov va output bilan bog‘liq ombor hamda transfer huquqlari hisobga olindi. |
| 17. Tayyorlov jamoasi, apparat va mas’uliyat | 27 amal yo‘li, 19 HTTP usul va manzil juftligi. Masterda rol va preparation.access birga talab qilinadi. Faqat ishchining o‘zi o‘ziga tegishli apparatni oladi. Xomashyo oilasini masterga berish alohida AdminAccess tekshiruvidan o‘tadi. |
| 18. Tayyorlov output jurnali va skaner eslatmasi | 14 amal yo‘li, 11 HTTP usul va manzil juftligi. Outputni yozish masterga, QR orqali eslatmani ochish viewer turi va auditoriyaga bog‘langan. 200 javobda null eslatma ham mumkin. |
| 19. Tayyorlov buyurtmalari, bichim va jonli navbat | 28 amal yo‘li, 19 HTTP usul va manzil juftligi. Ishchining jamoa navbatini o‘qishi bilan boshqa ishchining ishini davom ettirishi turli qarorlar. Jonli ulanish uchun oldingi POST ham alohida tekshirildi. |
| 20. Formula, retsept, seriyo va ulushlar | 23 amal yo‘li, 21 HTTP usul va manzil juftligi. Master o‘z kutubxonasi, buyurtma variantlari va material oilalari bilan ishlaydi. Saqlangan variantlar yo‘li va buyurtma yo‘li alohida. |
| 21. Tayyorlov xomashyosi, kirim, bekor qilish va sarf | 14 amal yo‘li, 13 HTTP usul va manzil juftligi. Xomashyo egasi, ombor biriktirilishi, transfer holati va buyurtma materialiga mas’ullik endpoint grantidan keyin tekshiriladi. |
| 22. Qaytarilgan bo‘yoq va Bo‘yoqchi | 8 amal yo‘li, 7 HTTP usul va manzil juftligi. Alohida create hamda rasm yuklash returned_paint.request.create bilan. Bosma hisoboti queue orqali tayyorlanadi. Read kodi waiting holatidagi yozuvni yakunlashga ham ishlatiladi. |
| 23. GScale, RPS, tara va yorliq | 13 amal yo‘li, 12 HTTP usul va manzil juftligi. GScale route uch koddan biriga ochiladi. Katalog, batch va sodda kirim alohida guardlarga ega. Batch yozuvlari role va ref orqali ajratilgan. |
| 24. Rezka repack, split va umumiy stock QR | 5 amal yo‘li, 5 HTTP usul va manzil juftligi. RezkaMasterAccess va RezkaSplitManage turli huquqlar. Qayta qadoqlashda rezka.split.manage tekshiriladi. Stock lookup uchun alohida grant handlerda ko‘rinmadi. |
| 25. Chiqindi, astatka, tara va qabul | 18 amal yo‘li, 15 HTTP usul va manzil juftligi. Kunlik chiqindi va quti operatsiyalari alohida. Operatorning o‘z navbati, qabulchining boshqaruvi va adminning kuzatishi bir xil grant emas. |
| 26. Qolip katalogi, order, spetsifikatsiya va axborot | 15 amal yo‘li, 13 HTTP usul va manzil juftligi. QolipManage yoki admin workspace serverga yetadi. Mobil Qolip sahifalari qolip.manage kutadi. Order ichida M ga istisno bor, kod chop etish istisnoga kirmaydi. |
| 27. Qolip to‘plamlari, mahsulot transferi va qayta ishlash | 12 amal yo‘li, 10 HTTP usul va manzil juftligi. Mahsulotlar o‘rtasidagi transferga aynan Qolipchi kerak. To‘plam, qayta ishlash va metrajda umumiy grantdan keyin ombor va bandlik qayta tekshiriladi. |
| 28. Qolip paddoni, arxiv va tekshiruv | 23 amal yo‘li, 14 HTTP usul va manzil juftligi. Paddon operatsiyasida warehouse, request_id, ko‘rilgan revision, holat va tarkib tekshiriladi. Inventar tekshiruvi ham revisionni o‘zgartiradi. |
| 29. Qolip bloklari, uya QR, ko‘chirish va ishchiga berish | 20 amal yo‘li, 17 HTTP usul va manzil juftligi. Blok va kod egaligi alohida. Qabul qiluvchi ishchi ID, joriy checkout va qaytarish mumkinligi grantdan keyin tekshiriladi. |
| 30. Ishlab chiqarish xodimini yaratish, guruh berish va rol oynasi | 19 amal yo‘li, 16 HTTP usul va manzil juftligi. Paket tanlashga xizmat qiladigan kataloglar, material ta’minotchi va aparatchi onboarding tekshirildi. Guruhni tahrirlash M ning role_id qiymatini ham belgilaydi. |
| 31. Ishlab chiqarish katalogi, mahsulot guruhi va Combo | 22 amal yo‘li, 17 HTTP usul va manzil juftligi. Tayyor mahsulot, xomashyo va hisoblagichga kiruvchi tarkib uchun alohida read, create, bulk va admin darvozalar tekshirildi. Sales uchun faqat tegishli tayyor mahsulot guruhlari. |
| 32. Umumiy sozlamalar va orderlarni tiklash chegarasi | 4 amal yo‘li, 3 HTTP usul va manzil juftligi. Admin sozlamasini o‘qish va yozish turli grantlar. Orderlarni ommaviy tozalash uchun handler va himoya shartlari faqat koddan tekshirildi. |
| 33. Login va profil orqali grantlarni yetkazish | 2 amal yo‘li, 2 HTTP usul va manzil juftligi. Yangi login, capability va assignment snapshotini profilga olib o‘tish. Avvalgi sessiyalar, refresh siyosati, logout va offline muammolari tekshiruvga qo‘shilmadi. |
| 34. O‘zaro tekshiruv | 7651 ta asosiy qator. 1990551 ta lokal kombinatsiya. 318676 ta takrorlanmagan profilning Dart guardlari qayta ishlatildi. |
| 35. Topilmalar | 53 ta yagona PM yozuvi, A–M taqqoslash, tegishli funksiyalar, testlar, ustuvorlik va biznes savollari. |
| 36. Test qoplamasi | 102 ta qoida oilasi. 433 ERP va 425 V2 test joyi. 2903 ta amal–o‘lchov uchun Given / When / Then. |
| 37. Yagona matritsa | 7651 standart rol–amal, 619 amal yo‘li, 85 faol ekran sinfi, 429 HTTP usul–manzil juftligi. Markdown va CSV taqqoslandi. |
| 38. Nazorat va takrorlarni chiqarish | 405503 katalog nazorati. 1244883 ta yangi logindan o‘tadigan lokal maska, 745332 ta takrorsiz samarali rol–amal–grant. 1 152 queue ro‘yxati, 36 apparat ID juftligi. |
| 39. Obyekt chegaralari | 98 tanlangan holat, 280 ta lokal predicate va 8 ta paddon fallbacki. 403 bilan 404, o‘zga xodim, mos bo‘lmagan apparat va parallel o‘zgarishlar ajratildi. |
| 40. Yakuniy tekshiruv | 48 ta Markdown va 31 ta CSV. CSV fayllaridagi 76 948 qatorning ustunlari, 4 214 ta ichki havola va 1 214 ta manba fayli tekshirildi. Har bir manba tegishli commit tarkibida. 7 651 ta standart qaror va 1 990 551 ta lokal kombinatsiya natijasi qayta sanaldi. 53 ta PM identifikatori yagona. Xato topilmadi. |
