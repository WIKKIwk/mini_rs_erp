# Yangilanish va bekor qilish chegaralari

ERP `3419a1200b57a00a8890892e59042d25c9753c58` · V2 `23d3404308e5d666e50a5a6733ccb436229fb366`. [Manbalar](../decision-tables/evidence.md) · [Indeks](../INDEX.md)

[Hodisalar matritsasi](../invalidation-matrix.csv) · [Kalitlar](../cache-inventory.csv)

| Birinchi tegishli mexanizm | Soni | Nimani bildiradi |
| --- | ---: | --- |
| R | 31 | Reset, delete, aniq revoke yoki tegishli yozuvni almashtirish |
| K | 26 | Boshqa scope, revision yoki generation eski yozuvni chetlab o‘tadi |
| T | 5 | Vaqt, sig‘im yoki replay chegarasi |
| L | 25 | Faqat ayrim yo‘llarda clear, lifecycle tugashi, qo‘shimcha tekshiruv yoki ack |
| N | 5 | Tegishli identity uchun alohida invalidatsiya topilmadi. Yangi yuklash yoki ilovani o‘chirish hisobga olinmadi |

**87/92** da kamida bir mexanizm bor. K yoki T diskdagi barcha nusxani o‘chirgan degani emas. **14/92 GAP** aniq bo‘shliq, shu jumladan 11 tasida mexanizm cheklangan. **37/92 COND** uchun ikkinchi jarayon, saqlash xatosi, bir xil ref, alohida retention talabi yoki boshqa qo‘shimcha shart kerak. **41/92 OK** tekshirilgan tor vazifasi doirasida. Har bir qatlamda ERP 3/3/12, V2 11/34/29 tartibida GAP/COND/OK. Grant tahririda printer yoki filter qiymati saqlanishi avtomatik xato deb olinmadi. Bitta topilma bir nechta keshni qamrashi mumkin.

| Hodisa | Koddagi natija |
| --- | --- |
| Custom PUT | Shu instance map yangilanadi. Inventory signali bor. Yuklangan boshqa instance uchun fayl watch yo‘q. Save xatosidan keyin RAM va disk tengligini taxmin qilib bo‘lmaydi. [E14](../decision-tables/evidence.md#e14) [E19](../decision-tables/evidence.md#e19) |
| Apparatus PUT | Joriy actor lookup va production notify bor. Boshqa xodimning AppSession qiymatini bevosita yozmaydi. [E18](../decision-tables/evidence.md#e18) [E19](../decision-tables/evidence.md#e19) [E20](../decision-tables/evidence.md#e20) [M18](../decision-tables/evidence.md#m18) |
| UI refresh | `revision` o‘zgarishi login yoki profil yozilishi bilan keladi. Bir xil apparat to‘plamida maxsus GET natijasi yozilmasa grant eskicha qoladi. [M03](../decision-tables/evidence.md#m03) [M05](../decision-tables/evidence.md#m05) [M07](../decision-tables/evidence.md#m07) [M18](../decision-tables/evidence.md#m18) [M26](../decision-tables/evidence.md#m26) |
| Logout | Avvalgi profilga va barcha runtimega tegishli resetlar turlicha. Ayrim awaitlar xato bo‘lsa keyingi qadamga yetib bormasligi mumkin. [M03](../decision-tables/evidence.md#m03) [M24](../decision-tables/evidence.md#m24) [M79](../decision-tables/evidence.md#m79) [M80](../decision-tables/evidence.md#m80) |
| Qayta ulanish | Yangi handshake, eski cursorni tekshirish va REST boshqa-boshqa ish. Transport konfiguratsiyasi saqlanishi user ticketi saqlanishini anglatmaydi. [E39](../decision-tables/evidence.md#e39) [E42](../decision-tables/evidence.md#e42) [E49](../decision-tables/evidence.md#e49) [E51](../decision-tables/evidence.md#e51) [M20](../decision-tables/evidence.md#m20) [M108](../decision-tables/evidence.md#m108) |

`−` yoki `-` ustunda mustaqil identifikator aniqlanmaganini bildiradi. Keshning saqlanishi, boshqa foydalanuvchiga ko‘rinishi va yozuv amalga oshishi uchta alohida dalil bilan baholandi.
