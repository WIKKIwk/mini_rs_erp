# Resume va Re-pause

[Qabul shartnomasi](../../resume-re-pause.md) va [oldingi dalillar](../../cross-role-matrix/decision-tables/resume-re-pause.md). Eski tajribadagi uchta misolda ikkita har xil ref ishlatilgan. Bu yerda o‘z ishiga qaytish ham tekshiriladi. Eski patch qo‘llanmaydi.

## Testdan avval belgilangan qarorlar

A va R uchun Cut apparatida olti yo‘l. Avvalgi ijrochi bilan Resume ijrochisi boshqa bo‘lishi mumkin. Faol sessiya yangi ijrochida qoladi. Dastlabki ishlab chiqaruvchi, QR, miqdor va ishlatilayotgan material o‘zgarmaydi. Faqat oxirgi oddiy Resume ijrochisi o‘z tokeni bilan asl pauza holatiga qaytara oladi. Qaytishda nol miqdorli tarix saqlanadi, keyingi Resume mumkin.

- CR-RESUME-001…018. Avvalgi xodimni har safar beramiz. Mos biriktirish va holat bilan ijobiy nazorat hamda boshqa apparat yoki tugallangan ish bilan salbiy nazorat.
- CR-REPAUSE-001…026. Olti Cut juftligi, Bosma chegarasi, oldingi xodim, uchinchi xodim va aynan bir xil ref bilan boshqa rol.
- CR-REPAUSE-027…044. Keyingi ish yoki material, oldin ishlatilmagan eski token, biriktirish yo‘qolishi. Noto‘g‘ri sessiya yoki order alohida.
- CR-REPAUSE-045…051. Bajarilgan kvitansiyani tan olish joriy sessiyani qaytarmaydi. Bitta kvitansiya va keyingi harakatni saqlash PostgreSQL darajasida.
- CR-REPAUSE-052…063. Brigader va admin boshqa operator nomidan yozmaydi. HTTP cheklovi va xizmat darajasi alohida.
- Qo‘shni chegara. Vaqtinchalik pauza, materialni qayta olish va smena topshirishda oddiy token bo‘lmaydi. Eskirgan yoki yo‘qolgan mobil javob tufayli yozuv avtomatik qaytarilmaydi.

## Amalni qanday tekshirdik

[Xotiradagi test ombori](../../../src/core/production_map/tests/cross_role/mod.rs) mavjud `MemoryProductionMapStore`ga chaqiriqlarni uzatadi. Oddiy ombor atomik qayta pauzani e’lon qilmaydi. Faqat test adapteri `supports_resume_pause`ni yoqadi. Resume avtomatik checkpoint yaratishi uchun haqiqiy queue service ishlaydi. Bekor qilishda haqiqiy `re_pause::cancellation_write` sessiya va jurnalni tayyorlaydi. Adapter yozuvni xotira omboriga uzatadi va nazorat uchun nusxalaydi. Bazadagi lock, eng so‘nggi hodisani topish, receipt takrori yoki triggerlarni taqlid qilmaydi.

[Rust domen va router testlari](../../../src/core/production_map/tests/cross_role/resume.rs) biriktirish radini omborga yetib bormagan chaqiriq orqali, begona ijrochi radini haqiqiy domen chaqirig‘i orqali ajratadi. Bir token boshqa operator uchun rad etilganda egasining keyingi chaqirig‘i hali ham o‘tadi. Manba ruloni boshqa bosma xodimida qoladi. Qaytarilgan sessiyada pauza sababi, kirim QR va hisobot tiklanadi. Cut revision 7 → 8 → 9. Re-pause hodisasi ayni sessiyaga va zero outputga tegishli. Ikkinchi Resume alohida ID oladi.

[PostgreSQL testlari](../../../tests/resume_re_pause/cross_role.rs) haqiqiy bosma chiqishini Cutga ulaydi. Saqlangan sessiyalar, queue, queue hodisalari, ishlab chiqarish tarixi, barcha batch maydonlari va material hodisalari bevosita SQL bilan qiyoslanadi. Bekor qilingan token takrorlansa avvalgi receipt tan olinishi, keyingi Resume saqlanishi va begona order bilan kvitansiya qaytarilmasligi tekshiriladi. Yangi material hodisasi avvalgi checkpointni bekor qiladi. Bu qism [bajarilmagan](../blocked/README.md).

[Flutter API testlari](../../../../accord_mobile_v2/test/cross_role/resume_test.dart) va [Cut menyusi](../../../../accord_mobile_v2/test/admin_production_map_cross_role_test_part.dart) joriy profil, oldingi grant, ayni ref bilan boshqa rol, token chegarasi va account switchni ajratadi. Mobilda oldingi operatorni UI o‘ylab topmaydi. Snapshot faqat server bergan rol, ref va joriy tokenni beradi.

```sh
accord-ssd erp cargo test --offline --locked --features verification --lib -- '::cross_role::resume::' --test-threads=1
accord-ssd erp cargo test --offline --locked --features verification --test resume_re_pause -- --list
accord-ssd v2 flutter test --no-pub test/cross_role/resume_test.dart test/admin_production_map_test_screen_test.dart --name 'CR-REPAUSE-'
```

## Mobil mutatsiyalar

Eski 13 ta API nazorati V03 va V04 ni o‘tkazdi. Birinchisi 512 belgidan uzun IDni javobdan qabul qiladi. Ikkinchisi aynan 512 belgili haqiqiy IDni mahalliy rad etadi. CR-REPAUSE-035 va 036 har ikkisini ham aniqladi. V07 da 15 ta oldingi widget nazorati o‘tdi. Rolni e’tiborsiz qoldirish oqibatida boshqa rolda ayni ref uchun `worker-re-pause` tugmasi paydo bo‘ldi. CR-REPAUSE-025 da ikkala yo‘nalish ham yiqildi. V01, V02, V05, V06 va V08 ni ikkala tanlov ham aniqladi. Qayta tiklanganda API 13 + 10 va widget 15 + 8 testdan o‘tdi. Dastlabki V06 diagnostikasida null assertion bor edi. Yangi tekshiruvda yo‘qolgan vakolat haqida aniq xabar berish uchun null holatini avval tekshirib, barcha 6 ta API mutatsiyasini boshidan qayta bajardik.

## Asosiy savol

**Ha.** [R01 tajribasi](../mutation-testing/R01.md) faqat Rezka master → Aparatchi holatida yangi tokenni olib tashladi. Aynan CR-REPAUSE-004 va CR-RESUME-004 bilan belgilangan qatorda yangi test yiqildi. Oldingi yo‘nalish va o‘sha roldagi boshqa xodim nazoratlari undan avval o‘tdi. O‘zgarish bekor qilingach 274/274 Rust testi qayta o‘tdi.
