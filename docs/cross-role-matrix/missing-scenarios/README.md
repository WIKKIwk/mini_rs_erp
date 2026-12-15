# Yetishmayotgan ssenariylar

[Indeks](../INDEX.md) · [Belgilar va mezonlar](../README.md) · [Qamrov](../test-coverage/README.md) · [Juftliklar](../role-pairs/README.md)

**2215 ta Given / When / Then**. Har biri matritsadagi mavjud CR identifikatoriga bog‘langan. 1259 tasida mos sinov topilmadi, 953 tasi qisman, 2 tasida ziddiyat va 1 tasida qamrov ochiq. Qo‘llanmaydigan holatlar kiritilmadi. Biznes talabi ochiq bo‘lsa ko‘rsatilgan kod natijasini kuzating va mahsulot egasidan qaror oling. Tekshirilmagan xatti-harakatni avtomatik qabul mezoni qilmang.

## Birinchi navbat

| Sinov | Nima yo‘q yoki farqli | Ssenariy |
|---|---|---|
| R1 → A1 va R1 → R2 | Oddiy Cut Resume va Re-pause, eski muallifni tiklamaslik | [CR-REPAUSE-004](../operations/01-sessiya.md#cr-repause-004) · [CR-REPAUSE-006](../operations/01-sessiya.md#cr-repause-006) |
| A1 → R1 → A1 va R1 → A1 → R1 | Oldingi xodim yangi egaga berilgan resume_id bilan qaytadi | [CR-REPAUSE-010](../operations/01-sessiya.md#cr-repause-010) · [CR-REPAUSE-011](../operations/01-sessiya.md#cr-repause-011) |
| R1 → R1 | Yangi Cut Start checkpointi va skan receiptini alohida tekshirish | [CR-CANCEL-006](../operations/01-sessiya.md#cr-cancel-006) · [CR-RETURN-009](../operations/01-sessiya.md#cr-return-009) |
| A1 → R1 → A1 | Sessiya va jismoniy claim egaligi ajraladi | [CR-RETURN-011](../operations/01-sessiya.md#cr-return-011) |
| A1 → D1 → R1 | Freeze requestga javob beruvchining roli boshqa | [CR-FREEZE-010](../operations/02-bosqich.md#cr-freeze-010) |
| D/G → R | Opening WIP nomzodi va QR fallback | [CR-OPENING-003](../operations/04-wip.md#cr-opening-003) · [CR-OPENING-004](../operations/04-wip.md#cr-opening-004) |
| I1 → I2 | Bir jobni davom ettirish bilan yangi guided bosqichni ajrating | [CR-CUTPAUSE-002](../operations/05-tayyorlov-va-bichim.md#cr-cutpause-002) · [CR-GUIDED-002](../operations/07-rulon-kesish.md#cr-guided-002) |
| T → I | HTTP yangilanishi bilan jonli ticketni ajrating | [CR-LIVE-001](../operations/16-jonli-navbat.md#cr-live-001) |
| A1 → R1 → W1 | Muhr, preview va receive mustaqil bo‘lsin | [CR-PALIN-003](../operations/12-paddon.md#cr-palin-003) |
| T1 → T2 yoki P → T | Boshqa warehouse dagi bo‘sh va band assignmentni ajrating | [CR-UNLINK-021](../operations/08-material-topshirish.md#cr-unlink-021) · [CR-UNLINK-022](../operations/08-material-topshirish.md#cr-unlink-022) |

## Fayllar

| Test dizayni | Jami | P0 | P1 | P2 | Ochiq talab |
|---|---|---|---|---|---|
| [Sessiya](01-sessiya.md) | 258 | 243 | 15 | 0 | 78 |
| [Bosqich](02-bosqich.md) | 129 | 111 | 18 | 0 | 94 |
| [Reja](03-reja.md) | 159 | 70 | 89 | 0 | 102 |
| [Wip](04-wip.md) | 179 | 84 | 95 | 0 | 93 |
| [Tayyorlov va bichim](05-tayyorlov-va-bichim.md) | 65 | 44 | 21 | 0 | 32 |
| [Tayyorlov materiali](06-tayyorlov-materiali.md) | 69 | 28 | 41 | 0 | 47 |
| [Rulon kesish](07-rulon-kesish.md) | 37 | 25 | 12 | 0 | 9 |
| [Material topshirish](08-material-topshirish.md) | 159 | 143 | 16 | 0 | 101 |
| [Partiya va metallash](09-partiya-va-metallash.md) | 73 | 55 | 18 | 0 | 20 |
| [Boyoq va chiqindi](10-boyoq-va-chiqindi.md) | 175 | 121 | 54 | 0 | 119 |
| [Qolip](11-qolip.md) | 90 | 47 | 43 | 0 | 32 |
| [Paddon](12-paddon.md) | 275 | 152 | 123 | 0 | 153 |
| [Hisobot](13-hisobot.md) | 83 | 25 | 58 | 0 | 67 |
| [Inventar](14-inventar.md) | 285 | 152 | 133 | 0 | 227 |
| [Qarorlar](15-qarorlar.md) | 91 | 42 | 49 | 0 | 41 |
| [Jonli navbat](16-jonli-navbat.md) | 67 | 32 | 35 | 0 | 54 |
| [Oquv](17-oquv.md) | 21 | 0 | 21 | 0 | 8 |

## Sinov usuli

1. Har bir IDga alohida boshlang‘ich nusxa. Profil va ref, canonical apparat yoki team, owner va scope ni saqlang. Obyektning faqat shu holatga ta’sir qiladigan maydonlarini tanlang.
2. Eski va yangi profilni alohida o‘qing. Yozishni UI holatidan olingan aniq body va token bilan bajaring. Yo‘l UI da ko‘rinmasa to‘g‘ridan-to‘g‘ri handler tekshiruvini alohida belgilang.
3. Ruxsat bo‘lsa yangi transactiondan keyin boshqa reader bilan qayta o‘qing. Audit, oldingi muallif, yangi ijrochi, idempotency va keyingi ruxsatni tekshiring.
4. Rad bo‘lsa qarordan oldingi holatga nisbatan yangi operatsion event, stock, batch, sarf, rezerv yoki egalik o‘zgarishi yo‘qligini tekshiring. Oldingi muvaffaqiyatli qadamlar saqlanadi. Xato javob commitdan keyin kelishi mumkin bo‘lgan holatlarni EVENT bo‘limidan ajrating.
5. CONDITIONAL uchun ijobiy va bitta omili buzilgan salbiy nusxa bilan juft sinov. UNKNOWN uchun kerakli biznes qarorini hal qilmaguncha aniq ruxsat yoki taqiq bilan assert yozmang.
