# Topilmalar va dalillar

Kod nusxalari · ERP `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` · Mobile V2 `ed74dd5c68f6323dffef7c03e2caa32de1453fa9`.

ID bitta sabab yoki qaror farqini bildiradi. Bitta sabab bir nechta rol yoki tugmaga ta’sir qilishi mumkin. Sonini matritsa qatorlariga qo‘shmang. **Haqiqiy nuqson** deganda kod yoki qarama-qarshi test bilan ko‘rsatilgan ichki zidlik tushuniladi. Uning yechimi har doim ham qo‘shimcha huquq berish emas. Yangi production holati kuzatilgani, ma’lumot ochilgani yoki yozuv o‘zgargani haqida da’vo yo‘q.

P1 — ishchi oqimi, vakolat chegarasi yoki paketga ta’sirini avval ko‘rib chiqish kerak. P2 — alohida amal, istisno, konfiguratsiya yoki tiklanadigan xato. P3 — ko‘rsatish yoki tor validatsiya chegarasi. Ishonch koddagi dalilga tegishli. Biznes niyati va tarqalish chastotasi mustaqil. Har bir test manbasi o‘sha nuqsonni to‘liq qamramasligi mumkin.

[CSV](findings.csv) · [Matritsa](../permission-matrix.csv) · [Ochilgan savollar](../open-questions/README.md) · [Qisqartmalar](../permissions/aliases.md)

## A–M bo‘yicha tekshiruv

| Kod | Tekshirilgan farq | Dalil |
| --- | --- | --- |
| A | V2 dan so‘rov mumkin, ERP rad etadi | [PM-002](../inconsistencies/README.md#pm-002), [PM-003](../inconsistencies/README.md#pm-003), [PM-004](../inconsistencies/README.md#pm-004), [PM-005](../inconsistencies/README.md#pm-005), [PM-006](../inconsistencies/README.md#pm-006), [PM-007](../inconsistencies/README.md#pm-007), [PM-008](../inconsistencies/README.md#pm-008), [PM-009](../inconsistencies/README.md#pm-009), [PM-011](../inconsistencies/README.md#pm-011), [PM-015](../inconsistencies/README.md#pm-015), [PM-019](../inconsistencies/README.md#pm-019), [PM-020](../inconsistencies/README.md#pm-020), [PM-023](../inconsistencies/README.md#pm-023), [PM-025](../inconsistencies/README.md#pm-025), [PM-026](../inconsistencies/README.md#pm-026), [PM-028](../inconsistencies/README.md#pm-028), [PM-029](../inconsistencies/README.md#pm-029), [PM-030](../inconsistencies/README.md#pm-030), [PM-032](../inconsistencies/README.md#pm-032), [PM-033](../inconsistencies/README.md#pm-033), [PM-034](../inconsistencies/README.md#pm-034), [PM-036](../inconsistencies/README.md#pm-036), [PM-038](../inconsistencies/README.md#pm-038), [PM-039](../inconsistencies/README.md#pm-039), [PM-040](../inconsistencies/README.md#pm-040), [PM-042](../inconsistencies/README.md#pm-042), [PM-043](../inconsistencies/README.md#pm-043), [PM-044](../inconsistencies/README.md#pm-044), [PM-046](../inconsistencies/README.md#pm-046), [PM-047](../inconsistencies/README.md#pm-047), [PM-048](../inconsistencies/README.md#pm-048), [PM-049](../inconsistencies/README.md#pm-049), [PM-050](../inconsistencies/README.md#pm-050), [PM-052](../inconsistencies/README.md#pm-052) |
| B | V2 yo‘li yopiq, ERP guardi ochiq | [PM-013](../inconsistencies/README.md#pm-013), [PM-014](../inconsistencies/README.md#pm-014), [PM-016](../inconsistencies/README.md#pm-016), [PM-018](../inconsistencies/README.md#pm-018), [PM-021](../inconsistencies/README.md#pm-021), [PM-022](../inconsistencies/README.md#pm-022), [PM-024](../inconsistencies/README.md#pm-024), [PM-031](../inconsistencies/README.md#pm-031), [PM-041](../inconsistencies/README.md#pm-041), [PM-051](../inconsistencies/README.md#pm-051) |
| C | Tugma yoki amal ko‘rinadi, natija bloklanadi | [PM-002](../inconsistencies/README.md#pm-002), [PM-003](../inconsistencies/README.md#pm-003), [PM-004](../inconsistencies/README.md#pm-004), [PM-005](../inconsistencies/README.md#pm-005), [PM-006](../inconsistencies/README.md#pm-006), [PM-007](../inconsistencies/README.md#pm-007), [PM-008](../inconsistencies/README.md#pm-008), [PM-009](../inconsistencies/README.md#pm-009), [PM-011](../inconsistencies/README.md#pm-011), [PM-015](../inconsistencies/README.md#pm-015), [PM-019](../inconsistencies/README.md#pm-019), [PM-020](../inconsistencies/README.md#pm-020), [PM-023](../inconsistencies/README.md#pm-023), [PM-025](../inconsistencies/README.md#pm-025), [PM-026](../inconsistencies/README.md#pm-026), [PM-027](../inconsistencies/README.md#pm-027), [PM-028](../inconsistencies/README.md#pm-028), [PM-029](../inconsistencies/README.md#pm-029), [PM-030](../inconsistencies/README.md#pm-030), [PM-032](../inconsistencies/README.md#pm-032), [PM-033](../inconsistencies/README.md#pm-033), [PM-034](../inconsistencies/README.md#pm-034), [PM-035](../inconsistencies/README.md#pm-035), [PM-036](../inconsistencies/README.md#pm-036), [PM-038](../inconsistencies/README.md#pm-038), [PM-039](../inconsistencies/README.md#pm-039), [PM-040](../inconsistencies/README.md#pm-040), [PM-042](../inconsistencies/README.md#pm-042), [PM-046](../inconsistencies/README.md#pm-046), [PM-047](../inconsistencies/README.md#pm-047), [PM-048](../inconsistencies/README.md#pm-048), [PM-050](../inconsistencies/README.md#pm-050), [PM-052](../inconsistencies/README.md#pm-052), [PM-053](../inconsistencies/README.md#pm-053) |
| D | Amal yashirin, endpoint shart bilan ochiq | [PM-013](../inconsistencies/README.md#pm-013), [PM-014](../inconsistencies/README.md#pm-014), [PM-021](../inconsistencies/README.md#pm-021), [PM-022](../inconsistencies/README.md#pm-022), [PM-024](../inconsistencies/README.md#pm-024), [PM-031](../inconsistencies/README.md#pm-031), [PM-034](../inconsistencies/README.md#pm-034), [PM-041](../inconsistencies/README.md#pm-041), [PM-051](../inconsistencies/README.md#pm-051) |
| E | Permission identifikatorlari farqi | [PM-019](../inconsistencies/README.md#pm-019), [PM-023](../inconsistencies/README.md#pm-023), [PM-028](../inconsistencies/README.md#pm-028), [PM-030](../inconsistencies/README.md#pm-030), [PM-039](../inconsistencies/README.md#pm-039), [PM-052](../inconsistencies/README.md#pm-052) |
| F | Rol va capability turlicha qo‘llanadi | [PM-004](../inconsistencies/README.md#pm-004), [PM-011](../inconsistencies/README.md#pm-011), [PM-012](../inconsistencies/README.md#pm-012), [PM-013](../inconsistencies/README.md#pm-013), [PM-020](../inconsistencies/README.md#pm-020), [PM-021](../inconsistencies/README.md#pm-021), [PM-022](../inconsistencies/README.md#pm-022), [PM-023](../inconsistencies/README.md#pm-023), [PM-024](../inconsistencies/README.md#pm-024), [PM-025](../inconsistencies/README.md#pm-025), [PM-026](../inconsistencies/README.md#pm-026), [PM-029](../inconsistencies/README.md#pm-029), [PM-031](../inconsistencies/README.md#pm-031), [PM-032](../inconsistencies/README.md#pm-032), [PM-034](../inconsistencies/README.md#pm-034), [PM-036](../inconsistencies/README.md#pm-036), [PM-038](../inconsistencies/README.md#pm-038), [PM-041](../inconsistencies/README.md#pm-041), [PM-043](../inconsistencies/README.md#pm-043), [PM-044](../inconsistencies/README.md#pm-044), [PM-047](../inconsistencies/README.md#pm-047), [PM-048](../inconsistencies/README.md#pm-048), [PM-049](../inconsistencies/README.md#pm-049), [PM-052](../inconsistencies/README.md#pm-052) |
| G | AND, OR yoki ketma-ket guard tafovuti | [PM-002](../inconsistencies/README.md#pm-002), [PM-003](../inconsistencies/README.md#pm-003), [PM-005](../inconsistencies/README.md#pm-005), [PM-006](../inconsistencies/README.md#pm-006), [PM-008](../inconsistencies/README.md#pm-008), [PM-015](../inconsistencies/README.md#pm-015), [PM-017](../inconsistencies/README.md#pm-017), [PM-019](../inconsistencies/README.md#pm-019), [PM-020](../inconsistencies/README.md#pm-020), [PM-023](../inconsistencies/README.md#pm-023), [PM-026](../inconsistencies/README.md#pm-026), [PM-028](../inconsistencies/README.md#pm-028), [PM-030](../inconsistencies/README.md#pm-030), [PM-033](../inconsistencies/README.md#pm-033), [PM-038](../inconsistencies/README.md#pm-038), [PM-039](../inconsistencies/README.md#pm-039), [PM-040](../inconsistencies/README.md#pm-040), [PM-042](../inconsistencies/README.md#pm-042), [PM-046](../inconsistencies/README.md#pm-046), [PM-047](../inconsistencies/README.md#pm-047), [PM-049](../inconsistencies/README.md#pm-049), [PM-050](../inconsistencies/README.md#pm-050), [PM-052](../inconsistencies/README.md#pm-052) |
| H | Kod yetishmaganda qaror | [PM-002](../inconsistencies/README.md#pm-002), [PM-003](../inconsistencies/README.md#pm-003), [PM-005](../inconsistencies/README.md#pm-005), [PM-006](../inconsistencies/README.md#pm-006), [PM-008](../inconsistencies/README.md#pm-008), [PM-010](../inconsistencies/README.md#pm-010), [PM-023](../inconsistencies/README.md#pm-023), [PM-025](../inconsistencies/README.md#pm-025), [PM-028](../inconsistencies/README.md#pm-028), [PM-029](../inconsistencies/README.md#pm-029), [PM-030](../inconsistencies/README.md#pm-030), [PM-033](../inconsistencies/README.md#pm-033), [PM-040](../inconsistencies/README.md#pm-040), [PM-042](../inconsistencies/README.md#pm-042), [PM-043](../inconsistencies/README.md#pm-043), [PM-044](../inconsistencies/README.md#pm-044), [PM-046](../inconsistencies/README.md#pm-046), [PM-050](../inconsistencies/README.md#pm-050), [PM-052](../inconsistencies/README.md#pm-052), [PM-053](../inconsistencies/README.md#pm-053) |
| I | Kombinatsiyaga bog‘liq natija | [PM-001](../inconsistencies/README.md#pm-001), [PM-002](../inconsistencies/README.md#pm-002), [PM-003](../inconsistencies/README.md#pm-003), [PM-005](../inconsistencies/README.md#pm-005), [PM-006](../inconsistencies/README.md#pm-006), [PM-007](../inconsistencies/README.md#pm-007), [PM-008](../inconsistencies/README.md#pm-008), [PM-009](../inconsistencies/README.md#pm-009), [PM-011](../inconsistencies/README.md#pm-011), [PM-015](../inconsistencies/README.md#pm-015), [PM-017](../inconsistencies/README.md#pm-017), [PM-019](../inconsistencies/README.md#pm-019), [PM-023](../inconsistencies/README.md#pm-023), [PM-028](../inconsistencies/README.md#pm-028), [PM-030](../inconsistencies/README.md#pm-030), [PM-033](../inconsistencies/README.md#pm-033), [PM-037](../inconsistencies/README.md#pm-037), [PM-038](../inconsistencies/README.md#pm-038), [PM-039](../inconsistencies/README.md#pm-039), [PM-040](../inconsistencies/README.md#pm-040), [PM-042](../inconsistencies/README.md#pm-042), [PM-045](../inconsistencies/README.md#pm-045), [PM-046](../inconsistencies/README.md#pm-046), [PM-047](../inconsistencies/README.md#pm-047), [PM-050](../inconsistencies/README.md#pm-050), [PM-052](../inconsistencies/README.md#pm-052), [PM-053](../inconsistencies/README.md#pm-053) |
| J | Custom paket va asosiy rol | [PM-001](../inconsistencies/README.md#pm-001), [PM-002](../inconsistencies/README.md#pm-002), [PM-003](../inconsistencies/README.md#pm-003), [PM-005](../inconsistencies/README.md#pm-005), [PM-006](../inconsistencies/README.md#pm-006), [PM-008](../inconsistencies/README.md#pm-008), [PM-011](../inconsistencies/README.md#pm-011), [PM-020](../inconsistencies/README.md#pm-020), [PM-023](../inconsistencies/README.md#pm-023), [PM-028](../inconsistencies/README.md#pm-028), [PM-036](../inconsistencies/README.md#pm-036), [PM-037](../inconsistencies/README.md#pm-037), [PM-038](../inconsistencies/README.md#pm-038), [PM-040](../inconsistencies/README.md#pm-040), [PM-045](../inconsistencies/README.md#pm-045), [PM-050](../inconsistencies/README.md#pm-050), [PM-052](../inconsistencies/README.md#pm-052) |
| K | Egalik, assignment, obyekt yoki state | [PM-008](../inconsistencies/README.md#pm-008), [PM-009](../inconsistencies/README.md#pm-009), [PM-010](../inconsistencies/README.md#pm-010), [PM-012](../inconsistencies/README.md#pm-012), [PM-013](../inconsistencies/README.md#pm-013), [PM-014](../inconsistencies/README.md#pm-014), [PM-016](../inconsistencies/README.md#pm-016), [PM-017](../inconsistencies/README.md#pm-017), [PM-018](../inconsistencies/README.md#pm-018), [PM-019](../inconsistencies/README.md#pm-019), [PM-021](../inconsistencies/README.md#pm-021), [PM-022](../inconsistencies/README.md#pm-022), [PM-024](../inconsistencies/README.md#pm-024), [PM-027](../inconsistencies/README.md#pm-027), [PM-031](../inconsistencies/README.md#pm-031), [PM-032](../inconsistencies/README.md#pm-032), [PM-033](../inconsistencies/README.md#pm-033), [PM-035](../inconsistencies/README.md#pm-035), [PM-047](../inconsistencies/README.md#pm-047), [PM-048](../inconsistencies/README.md#pm-048), [PM-049](../inconsistencies/README.md#pm-049), [PM-053](../inconsistencies/README.md#pm-053) |
| L | Turli UI, bir xil biznes amal | [PM-003](../inconsistencies/README.md#pm-003), [PM-004](../inconsistencies/README.md#pm-004), [PM-006](../inconsistencies/README.md#pm-006), [PM-007](../inconsistencies/README.md#pm-007), [PM-009](../inconsistencies/README.md#pm-009), [PM-011](../inconsistencies/README.md#pm-011), [PM-013](../inconsistencies/README.md#pm-013), [PM-014](../inconsistencies/README.md#pm-014), [PM-016](../inconsistencies/README.md#pm-016), [PM-022](../inconsistencies/README.md#pm-022), [PM-034](../inconsistencies/README.md#pm-034), [PM-036](../inconsistencies/README.md#pm-036), [PM-037](../inconsistencies/README.md#pm-037), [PM-040](../inconsistencies/README.md#pm-040), [PM-045](../inconsistencies/README.md#pm-045), [PM-047](../inconsistencies/README.md#pm-047), [PM-048](../inconsistencies/README.md#pm-048), [PM-049](../inconsistencies/README.md#pm-049), [PM-050](../inconsistencies/README.md#pm-050), [PM-051](../inconsistencies/README.md#pm-051), [PM-052](../inconsistencies/README.md#pm-052) |
| M | Turli endpoint yoki qatlam, bir xil amal | [PM-012](../inconsistencies/README.md#pm-012), [PM-017](../inconsistencies/README.md#pm-017), [PM-018](../inconsistencies/README.md#pm-018), [PM-025](../inconsistencies/README.md#pm-025), [PM-028](../inconsistencies/README.md#pm-028), [PM-034](../inconsistencies/README.md#pm-034), [PM-037](../inconsistencies/README.md#pm-037) |

E uchun [literal manbalar](../permission-inventory.csv) va [qo‘shimcha tekshiruv](../permissions/aliases.md) bor. Masalan, read va manage ikkalasi ham katalogda mavjud. Ulardan birini tekshirmaslik avtomatik ravishda imlo xatosi hisoblanmaydi.

### Tasdiqlangan nuqson (17)

| ID | Ustuvorlik | Turi | Holat | Ishonch | Tayanch |
| --- | --- | --- | --- | --- | --- |
| [PM-001](../inconsistencies/README.md#pm-001) | P1 | Tasdiqlangan nuqson | Tizimdagi tayyorlov masteri ID si custom rol sifatida ham saqlanadi | Yuqori | [X004](../end-to-end/02.md#x004) |
| [PM-002](../inconsistencies/README.md#pm-002) | P1 | Tasdiqlangan nuqson | Rol ekranini ochish va sakkiz manbani yuklash turli grantlarga bog‘liq | Yuqori | [X569](../end-to-end/32.md#x569) |
| [PM-003](../inconsistencies/README.md#pm-003) | P1 | Tasdiqlangan nuqson | Rolni saqlash va biriktirish uchun manage yetishmasligi | Yuqori | [X004](../end-to-end/02.md#x004) |
| [PM-004](../inconsistencies/README.md#pm-004) | P2 | Tasdiqlangan nuqson | Sales umumiy order oynasida hujjat raqami so‘raladi | Yuqori | [X090](../end-to-end/05.md#x090) |
| [PM-005](../inconsistencies/README.md#pm-005) | P2 | Tasdiqlangan nuqson | Apparat sozlamalarida admin.access ning o‘zi yetmaydi | Yuqori | [X033](../end-to-end/04.md#x033) |
| [PM-008](../inconsistencies/README.md#pm-008) | P1 | Tasdiqlangan nuqson | Faqat navbatni o‘qiy oladigan apparatchida ish tugmalari | Yuqori | [X126](../end-to-end/07.md#x126) |
| [PM-019](../inconsistencies/README.md#pm-019) | P1 | Tasdiqlangan nuqson | Read-only apparatchida paddon yaratish va tarkib amallari | Yuqori | [X245](../end-to-end/13.md#x245) |
| [PM-023](../inconsistencies/README.md#pm-023) | P2 | Tasdiqlangan nuqson | Ombor sahifasining OR sharti summary va yozuvlarga yetmaydi | Yuqori | [X314](../end-to-end/16.md#x314) |
| [PM-025](../inconsistencies/README.md#pm-025) | P1 | Tasdiqlangan nuqson | Tayyorlov ishchisi bichim live uchun ticket ololmaydi | Yuqori | [X378](../end-to-end/19.md#x378) |
| [PM-026](../inconsistencies/README.md#pm-026) | P1 | Tasdiqlangan nuqson | Brigader master kartasida mas’ul materiallarni yuklay olmaydi | Yuqori | [X347](../end-to-end/17.md#x347) |
| [PM-028](../inconsistencies/README.md#pm-028) | P2 | Tasdiqlangan nuqson | Bo‘yoqchi workspace, qaytimlarni o‘qish va yakunlash | Yuqori | [X428](../end-to-end/22.md#x428) |
| [PM-029](../inconsistencies/README.md#pm-029) | P1 | Tasdiqlangan nuqson | Kunlik chiqindi uchun Flutter va ERP testlari bir-biriga zid | Yuqori | [X453](../end-to-end/25.md#x453) |
| [PM-032](../inconsistencies/README.md#pm-032) | P1 | Tasdiqlangan nuqson | Rezka master chiqindi qutisi oynasiga kiradi, GET rad etiladi | Yuqori | [X456](../end-to-end/25.md#x456) |
| [PM-034](../inconsistencies/README.md#pm-034) | P2 | Tasdiqlangan nuqson | Order tafsilotidagi qolip QR ni brigader qayta chopa olmaydi | Yuqori | [X534](../end-to-end/29.md#x534) |
| [PM-042](../inconsistencies/README.md#pm-042) | P2 | Tasdiqlangan nuqson | Settings read bilan saqlash taklifi | Yuqori | [X571](../end-to-end/32.md#x571) |
| [PM-043](../inconsistencies/README.md#pm-043) | P3 | Tasdiqlangan nuqson | Standart bo‘yoqchida apparat nomlari manbasi rad etiladi | Yuqori | [X577](../end-to-end/22.md#x577) |
| [PM-052](../inconsistencies/README.md#pm-052) | P2 | Tasdiqlangan nuqson | Raw assignment sahifasida M va boshqa rollarning dastlabki GET shartlari turlicha | Yuqori | [X215](../end-to-end/12.md#x215) |

### Ehtimoliy muammo (20)

| ID | Ustuvorlik | Turi | Holat | Ishonch | Tayanch |
| --- | --- | --- | --- | --- | --- |
| [PM-006](../inconsistencies/README.md#pm-006) | P2 | Ehtimoliy muammo | Xarita muharriri, katalog va tahrir tekshiruvi teng emas | Yuqori | [X073](../end-to-end/05.md#x073) |
| [PM-007](../inconsistencies/README.md#pm-007) | P2 | Ehtimoliy muammo | Order tahririda route dan oldingi GET | Yuqori | [X087](../end-to-end/05.md#x087) |
| [PM-009](../inconsistencies/README.md#pm-009) | P2 | Ehtimoliy muammo | Re-pause, Reopen preview va Reclose uchun checkpoint grant o‘rnini bosmaydi | O‘rta | [X143](../end-to-end/08.md#x143) |
| [PM-010](../inconsistencies/README.md#pm-010) | P3 | Ehtimoliy muammo | Apparat ID formati uchun ikkita chegara farqi | Yuqori | [X020](../end-to-end/03.md#x020) |
| [PM-011](../inconsistencies/README.md#pm-011) | P1 | Ehtimoliy muammo | Read-only order sahifasida boshqaruv menyusi | O‘rta | [X117](../end-to-end/06.md#x117) |
| [PM-015](../inconsistencies/README.md#pm-015) | P2 | Ehtimoliy muammo | Opening WIP delete uchun qo‘shimcha admin talabi | Yuqori | [X155](../end-to-end/09.md#x155) |
| [PM-020](../inconsistencies/README.md#pm-020) | P2 | Ehtimoliy muammo | Paddon delete tugmasi br kodini roldan alohida qabul qiladi | Yuqori | [X246](../end-to-end/13.md#x246) |
| [PM-030](../inconsistencies/README.md#pm-030) | P2 | Ehtimoliy muammo | Tarozi route ochilishi RPS va oddiy kirimga teng emas | Yuqori | [X441](../end-to-end/23.md#x441) |
| [PM-033](../inconsistencies/README.md#pm-033) | P2 | Ehtimoliy muammo | Read-only operatorning chiqindi qutisi yozuvlari | Yuqori | [X462](../end-to-end/25.md#x462) |
| [PM-036](../inconsistencies/README.md#pm-036) | P2 | Ehtimoliy muammo | Qolip katalogida material ta’minotchining maxsus print taqiqi | O‘rta | [X533](../end-to-end/29.md#x533) |
| [PM-037](../inconsistencies/README.md#pm-037) | P1 | Ehtimoliy muammo | M guruhini tahrirlash custom paketni almashtirishi mumkin | Yuqori | [X551](../end-to-end/30.md#x551) |
| [PM-038](../inconsistencies/README.md#pm-038) | P2 | Ehtimoliy muammo | M kartasidagi telefon, kod, guruh va ombor uchun bitta UI sharti yetmaydi | Yuqori | [X550](../end-to-end/30.md#x550) |
| [PM-039](../inconsistencies/README.md#pm-039) | P2 | Ehtimoliy muammo | Bir nechta mahsulotli orderda Combo uchun alohida create | Yuqori | [X554](../end-to-end/31.md#x554) |
| [PM-040](../inconsistencies/README.md#pm-040) | P2 | Ehtimoliy muammo | Katalogda yaratish tugmasi va hisoblagichdagi picker bir xil tekshirmaydi | Yuqori | [X556](../end-to-end/31.md#x556) |
| [PM-044](../inconsistencies/README.md#pm-044) | P2 | Ehtimoliy muammo | Rezka master uchun live delta uzilishidagi replay | O‘rta | [X105](../end-to-end/06.md#x105) |
| [PM-045](../inconsistencies/README.md#pm-045) | P1 | Ehtimoliy muammo | Biriktirilgan apparatni almashtirishda A paketining taqdiri sahifaga bog‘liq | Yuqori | [X598](../end-to-end/30.md#x598) |
| [PM-046](../inconsistencies/README.md#pm-046) | P2 | Ehtimoliy muammo | Xodim katalogida pr yoki cr route va serverdagi ikkala kod talabi | Yuqori | [X544](../end-to-end/30.md#x544) |
| [PM-047](../inconsistencies/README.md#pm-047) | P2 | Ehtimoliy muammo | Worker detail ichida ishni boshqarish va material amali turlicha | O‘rta | [X207](../end-to-end/11.md#x207) |
| [PM-048](../inconsistencies/README.md#pm-048) | P2 | Ehtimoliy muammo | Umumiy WIP va tarix menyularida yopiq role ro‘yxatlari | O‘rta | [X159](../end-to-end/09.md#x159) |
| [PM-050](../inconsistencies/README.md#pm-050) | P2 | Ehtimoliy muammo | Yordamchi apparat so‘rovi ochiladigan route dan kengroq grant kutadi | Yuqori | [X578](../end-to-end/04.md#x578) |

### Biznes talabi ochiq (13)

| ID | Ustuvorlik | Turi | Holat | Ishonch | Tayanch |
| --- | --- | --- | --- | --- | --- |
| [PM-012](../inconsistencies/README.md#pm-012) | P2 | Biznes talabi ochiq | Rezka masterda skan qilingan WIP egasini aniqlash | O‘rta | [X150](../end-to-end/08.md#x150) |
| [PM-013](../inconsistencies/README.md#pm-013) | P2 | Biznes talabi ochiq | Chatdagi safe stop navbatdagi freeze dan torroq | O‘rta | [X138](../end-to-end/07.md#x138) |
| [PM-014](../inconsistencies/README.md#pm-014) | P2 | Biznes talabi ochiq | WIP tarixidan qayta chop etishda egaga talab kuchliroq | Yuqori | [X174](../end-to-end/09.md#x174) |
| [PM-016](../inconsistencies/README.md#pm-016) | P2 | Biznes talabi ochiq | WIP producer tarixida uskuna doirasi | O‘rta | [X162](../end-to-end/09.md#x162) |
| [PM-017](../inconsistencies/README.md#pm-017) | P1 | Biznes talabi ochiq | Kunlik WIP tuzatish read kodi bilan ham mumkin | Yuqori | [X173](../end-to-end/09.md#x173) |
| [PM-018](../inconsistencies/README.md#pm-018) | P1 | Biznes talabi ochiq | Material biriktirish GET va barcode lookup doiralari farqli | Yuqori | [X225](../end-to-end/12.md#x225) |
| [PM-021](../inconsistencies/README.md#pm-021) | P1 | Biznes talabi ochiq | R va boshqa yaratuvchining paddoni o‘rtasida ko‘chirish | O‘rta | [X252](../end-to-end/13.md#x252) |
| [PM-022](../inconsistencies/README.md#pm-022) | P2 | Biznes talabi ochiq | Transferda chat oluvchisi va ombor vakili mezoni | O‘rta | [X302](../end-to-end/16.md#x302) |
| [PM-031](../inconsistencies/README.md#pm-031) | P1 | Biznes talabi ochiq | Ishlab chiqarish QR lookup va ombor doirasi | Yuqori | [X452](../end-to-end/24.md#x452) |
| [PM-041](../inconsistencies/README.md#pm-041) | P2 | Biznes talabi ochiq | Muqova almashtirishda brigader va admin.access turlicha | Yuqori | [X563](../end-to-end/31.md#x563) |
| [PM-049](../inconsistencies/README.md#pm-049) | P2 | Biznes talabi ochiq | Q va R da universal material lookup hamda assignment yo‘li | O‘rta | [X220](../end-to-end/12.md#x220) |
| [PM-051](../inconsistencies/README.md#pm-051) | P2 | Biznes talabi ochiq | Yangi tayyorlov sarfi ekraniga faol kirish tasdiqlanmagan | O‘rta | [X427](../end-to-end/21.md#x427) |
| [PM-053](../inconsistencies/README.md#pm-053) | P3 | Biznes talabi ochiq | Paddon javobida ikkita boshqaruv belgisi yo‘q bo‘lsa natija turlicha | Yuqori | [X243](../end-to-end/13.md#x243) |

### UI yoki holat cheklovi (3)

| ID | Ustuvorlik | Turi | Holat | Ishonch | Tayanch |
| --- | --- | --- | --- | --- | --- |
| [PM-024](../inconsistencies/README.md#pm-024) | P2 | UI yoki holat cheklovi | Chiqindi ombori switchi faqat haqiqiy admin uchun | Yuqori | [X319](../end-to-end/16.md#x319) |
| [PM-027](../inconsistencies/README.md#pm-027) | P3 | UI yoki holat cheklovi | Bichimni muzlatishdagi occupied cheklovi | Yuqori | [X381](../end-to-end/19.md#x381) |
| [PM-035](../inconsistencies/README.md#pm-035) | P3 | UI yoki holat cheklovi | Bo‘sh qolip paddoni uchun qulf va arxiv | Yuqori | [X510](../end-to-end/28.md#x510) |

## PM-001

### Tizimdagi tayyorlov masteri ID si custom rol sifatida ham saqlanadi

**P1 · Tasdiqlangan nuqson · Yuqori ishonch · I, J**

**Sharoit**  
Rol yozishga haqli admin. ID tayyorlov_masteri, nom va production.map.read mavjud.

**Dalil**  
normalize_custom_role bu ID ni qabul qildi. system_role_definitions shu kalitni band qilgan. upsert yozuvni qaytaradi, all_role_definitions esa custom nusxani yashiradi. Ko‘rinmas paket hosil bo‘lishi isbotlangan, tizim rolini egallash isbotlanmagan. tayyorlov_ishchisi ro‘yxatda tizim paketi emas.

**Qaror zanjiri**  
[X004](../end-to-end/02.md#x004) · [X005](../end-to-end/02.md#x005)  
`PUT /v1/mobile/admin/roles`  
ERP `src/http/handlers/admin/system/roles.rs:15 admin::roles`  
V2 `lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart:16 adminUpsertRole`  
UI `lib/src/features/admin/presentation/admin_roles_screen_widgets_part_01.dart:124`  
Qo‘shimcha manbalar · `src/core/authz/normalize.rs:12–23,126–145 system_role_ids` · `src/core/authz/queries.rs:28–51 system_role_definitions` · `src/core/admin/service/roles.rs:21–39,49–60` · `src/store/role_store.rs:52–65`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`rolecat` · Admin va supplier katalog, takroriy kod va eski system ID filtri. Flutterda route hamda CRUD alohida. [Testlar ro‘yxati](../test-coverage/README.md#rolecat)
- ERP · `src/http/admin_route_tests/auth_roles.rs:103` admin_roles_can_list_system_roles_and_save_custom_packages · `src/http/admin_route_tests/auth_roles.rs:60` admin_capabilities_returns_role_builder_catalog
- V2 · `test/admin_roles_screen_test_helpers_part_01.dart:159` admin role screen edits an existing custom role · `test/app_route_capability_test.dart:79` admin role route only opens with role capability

**Kutilgan tekshiruv**  
Saqlash va qayta o‘qish bitta ID ni bir xil talqin qilsin. rezka_master rezerv holati va oddiy unikal ID saqlanishi yonma-yon tekshirilsin. [Given / When / Then](../missing-scenarios/README.md#pm-001).

## PM-002

### Rol ekranini ochish va sakkiz manbani yuklash turli grantlarga bog‘liq

**P1 · Tasdiqlangan nuqson · Yuqori ishonch · A, C, G, H, I, J**

**Sharoit**  
A yoki D ga faqat role.capability.read berilgan, yangi profil, bo‘sh ekran.

**Dalil**  
Route va dastlabki uchta o‘qish ochiq. _fetch ichidagi settings, ikki katalog, mashina va homashyo_rezkachi user list ham Future.wait da. User list supplier va customer read kodlarining ikkalasini kutadi. Ulardan bittasi rad bo‘lsa birinchi yuklash yakunlanmaydi.

**Qaror zanjiri**  
[X001](../end-to-end/02.md#x001) · [X002](../end-to-end/02.md#x002) · [X003](../end-to-end/02.md#x003) · [X004](../end-to-end/02.md#x004) · [X005](../end-to-end/02.md#x005) · [X541](../end-to-end/30.md#x541) · [X542](../end-to-end/30.md#x542) · [X543](../end-to-end/30.md#x543) · [X569](../end-to-end/32.md#x569) · [X576](../end-to-end/02.md#x576)  
`GET /v1/mobile/admin/settings`  
ERP `src/http/handlers/admin/suppliers.rs:3 admin::settings`  
V2 `lib/src/core/api/admin/mobile_api_admin_settings_monitor_declarations_part_02.dart:9 adminSettings`  
UI `lib/src/features/admin/presentation/admin_roles_screen_widgets_part_01.dart:36`  
Qo‘shimcha manbalar · `lib/src/features/admin/presentation/admin_roles_screen_widgets_part_01.dart:31–65,69–94 _fetch, _load` · `src/http/handlers/admin/suppliers.rs:3–46,128–169 user_list` · `src/http/handlers/admin/system/apparatus.rs:193–211`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`cfg` · Yaqin rol va route testlari. Faqat settings.read bo‘lganda Save ni turli tomonda tekshiruvchi test topilmadi. Settings read va write JSON testi ham bor. [Testlar ro‘yxati](../test-coverage/README.md#cfg)
- ERP · `src/http/admin_route_tests/auth_roles.rs:60` admin_capabilities_returns_role_builder_catalog · `src/http/admin_route_tests/brigader_permissions.rs:147` brigader_cannot_escalate_its_fixed_role_or_enter_unlisted_admin_pages
- V2 · `test/admin_roles_screen_test_helpers_part_01.dart:25` admin role screen loads roles and saves a custom role · `test/mobile_json_endpoints_test.dart:111` read and write settings retain typed responses and do not swallow bad JSON

**Kutilgan tekshiruv**  
Bitta rr bilan ekran va har bir mustaqil javobni qayd eting. rr + sr + pr + cr + cat bilan yuklanishni, cr olib tashlanganda user list rad etilishini alohida tekshiring. [Given / When / Then](../missing-scenarios/README.md#pm-002).

## PM-003

### Rolni saqlash va biriktirish uchun manage yetishmasligi

**P1 · Tasdiqlangan nuqson · Yuqori ishonch · A, C, G, H, I, J, L**

**Sharoit**  
D ga rr + sr + pr + cr + cat berilgan, rw yo‘q. Paket formasi haqiqiy va birinchi yuklash tugagan.

**Dalil**  
canSave nom va tanlangan huquqlarga tayanadi. _save va _assignRole yozuv yuboradi, ikkala PUT ham oddiy principal uchun role.capability.manage so‘raydi. Brigaderning xodim formasidagi istisnosi alohida.

**Qaror zanjiri**  
[X004](../end-to-end/02.md#x004) · [X005](../end-to-end/02.md#x005) · [X006](../end-to-end/02.md#x006) · [X007](../end-to-end/02.md#x007) · [X008](../end-to-end/02.md#x008) · [X019](../end-to-end/03.md#x019) · [X020](../end-to-end/03.md#x020) · [X597](../end-to-end/30.md#x597) · [X598](../end-to-end/30.md#x598) · [X599](../end-to-end/30.md#x599)  
`PUT /v1/mobile/admin/roles`  
ERP `src/http/handlers/admin/system/roles.rs:15 admin::roles`  
V2 `lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_01.dart:16 adminUpsertRole`  
UI `lib/src/features/admin/presentation/admin_roles_screen_widgets_part_01.dart:124`  
Qo‘shimcha manbalar · `lib/src/features/admin/presentation/admin_roles_screen_models_part_03.dart:28–52,101–111,184–237 canSave, _save` · `lib/src/features/admin/presentation/admin_roles_screen_widgets_part_01.dart:108–190 _assignRole` · `src/http/handlers/admin/system/roles.rs:43–53,59–132`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`rolecat` · Admin va supplier katalog, takroriy kod va eski system ID filtri. Flutterda route hamda CRUD alohida. [Testlar ro‘yxati](../test-coverage/README.md#rolecat)
- ERP · `src/http/admin_route_tests/auth_roles.rs:103` admin_roles_can_list_system_roles_and_save_custom_packages · `src/http/admin_route_tests/auth_roles.rs:60` admin_capabilities_returns_role_builder_catalog
- V2 · `test/admin_roles_screen_test_helpers_part_01.dart:159` admin role screen edits an existing custom role · `test/app_route_capability_test.dart:79` admin role route only opens with role capability

**Kutilgan tekshiruv**  
O‘qish muvaffaqiyatli, manage yo‘q holatda o‘zgarish saqlanmasin. UI va PUT qarori birga tekshirilsin. rw qo‘shilganida mos target o‘tsin, B uchun rezerv target rad etilsin. [Given / When / Then](../missing-scenarios/README.md#pm-003).

## PM-004

### Sales umumiy order oynasida hujjat raqami so‘raladi

**P2 · Tasdiqlangan nuqson · Yuqori ishonch · A, C, F, L**

**Sharoit**  
Sales Manager, zakaz- prefiksli oddiy order va long press menyusi. Faqat ishlab chiqarish bilan umumiy yo‘l.

**Dalil**  
Hujjat raqami bandi sales uchun chiqishdan avval qo‘shilgan. edit kodi mavjud. GET sales allowlistda yo‘q, xatodan keyin null qaytadi. Qayta bosish yana GET qiladi. PUT muvaffaqiyatiga dalil yo‘q.

**Qaror zanjiri**  
[X090](../end-to-end/05.md#x090) · [X091](../end-to-end/05.md#x091)  
`GET /v1/mobile/admin/production-maps/order-document-number`  
ERP `src/http/handlers/admin/production_maps_order_edit.rs:30 admin::production_maps::production_map_order_document_number`  
V2 `lib/src/core/api/admin/mobile_api_opened_order_edit.dart:23 adminOrderDocumentNumber`  
UI `lib/src/features/production/presentation/orders/production_orders_state.dart:2587,2675`  
Qo‘shimcha manbalar · `lib/src/features/production/presentation/orders/production_orders_state.dart:767,863–883,2587,2631–2678,2787–2819` · `lib/src/features/production/presentation/orders/module_pages.dart:321,355,1015` · `src/http/router/mobile/sales.rs:37–130 allows`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`doc` · Yaqin order-edit testlari alohida order-document-number yo‘lining sales holatini isbotlamaydi. Oddiy order raqami va bekor qilish sinovi bor, S va haqiqiy middleware jufti topilmadi. [Testlar ro‘yxati](../test-coverage/README.md#doc)
- ERP · `src/http/admin_route_tests/sales_permissions.rs:4` sales_creates_orders_edits_maps_and_reads_complete_work_map_without_queue_mutations · `src/http/admin_route_tests/order_edit.rs:142` order_edit_route_authorization_stale_form_and_existing_order_update
- V2 · `test/admin_production_map_test_screen_test_cases_resplit_part_06.dart:166` opened order can skip, add and edit its document number · `test/admin_production_map_test_screen_test_cases_resplit_part_06.dart:5` production map order flow confirms automatic order number

**Kutilgan tekshiruv**  
S da raqam GET va PUT rad etilishini, umumiy order-edit o‘tishini va UI rad javobini qanday berishini bitta fixture bilan qamrang. B va D nazorat bo‘lsin. [Given / When / Then](../missing-scenarios/README.md#pm-004).

## PM-005

### Apparat sozlamalarida admin.access ning o‘zi yetmaydi

**P2 · Tasdiqlangan nuqson · Yuqori ishonch · A, C, G, H, I, J**

**Sharoit**  
Faqat admin.access li profil. Uskuna sozlamasi ochildi.

**Dalil**  
Katalog uchun authorize_apparatus yetarli. Options dastlabki OR dan keyin map.read yoki map.manage ni talab qiladi. _load ushbu natijani kutadi. Factory Map patch uchun yana alohida pm kerak.

**Qaror zanjiri**  
[X033](../end-to-end/04.md#x033) · [X034](../end-to-end/04.md#x034) · [X045](../end-to-end/04.md#x045)  
`GET /v1/mobile/admin/apparatus/options`  
ERP `src/http/handlers/admin/system/apparatus.rs:7 admin::apparatus_options`  
V2 `lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_02.dart:173 (manzil 181) adminApparatusMasterOptions`  
UI `lib/src/features/admin/presentation/admin_apparatus_settings_screen__AdminApparatusSettingsScreenState_methods_01.dart:27`  
Qo‘shimcha manbalar · `src/http/handlers/admin/system/apparatus.rs:7–35,193–211 apparatus_options` · `lib/src/features/admin/presentation/admin_apparatus_settings_screen__AdminApparatusSettingsScreenState_methods_01.dart:21–54 _load`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`mach` · Queue reader ko‘radi, yarata olmaydi. Model ID, revision va projection testlari. [Testlar ro‘yxati](../test-coverage/README.md#mach)
- ERP · `src/http/admin_route_tests/apparatus_aasx.rs:14` authenticated_canonical_apparatus_routes_commit_only_through_postgres_service · `src/http/admin_route_tests/warehouses_groups.rs:194` admin_apparatus_options_and_metadata_validation_are_enforced
- V2 · `test/admin_apparatus_master_data_test_cases_resplit_part_01.dart:5` apparatus master options expose canonical picker values · `test/admin_apparatus_master_data_test_cases_resplit_part_01.dart:17` apparatus settings shows canonical derived groups

**Kutilgan tekshiruv**  
adm bilan katalog va options natijalarini ajrating. adm + read bilan o‘qish, adm + pm bilan haqiqiy revision tahririni tekshiring. [Given / When / Then](../missing-scenarios/README.md#pm-005).

## PM-006

### Xarita muharriri, katalog va tahrir tekshiruvi teng emas

**P2 · Ehtimoliy muammo · Yuqori ishonch · A, C, G, H, I, J, L**

**Sharoit**  
Bir profilda map.edit va sr, ikkinchisida map.read va cat. Umumiy home orqali ochish bilan orderdan kirish ajratiladi.

**Dalil**  
Route edit ni qabul qiladi. GET yoki PUT da avval keng o‘qish sharti, so‘ng edit sharti bor. Editning o‘zi keng o‘qish emas. Apparat katalogi ham alohida. Read-only long press yo‘li avval edit manbasiga murojaat qilishi mumkin. Aniq menyu va argumentga bog‘liq.

**Qaror zanjiri**  
[X073](../end-to-end/05.md#x073) · [X074](../end-to-end/05.md#x074) · [X075](../end-to-end/05.md#x075) · [X579](../end-to-end/05.md#x579)  
`GET /v1/mobile/admin/production-maps`  
ERP `src/http/handlers/admin/production_maps_parts/part_01.rs:193 admin::production_maps`  
V2 `lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_01.dart:107 (manzil 124) adminProductionMap`  
UI `lib/src/features/production/presentation/orders/production_orders_state.dart:2527`  
Qo‘shimcha manbalar · `lib/src/features/production/presentation/map_editor/map_definition.dart:22–44 _loadCanonicalApparatusCatalog` · `lib/src/features/production/presentation/orders/production_orders_state.dart:2527–2545` · `src/app.rs:144–177`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`map` · Read-only queue, manage yoki admin, sales mavjud xarita, o‘zgarmas order raqami. Bitta map.edit bo‘yicha to‘liq oqim yo‘q. [Testlar ro‘yxati](../test-coverage/README.md#map)
- ERP · `src/http/admin_route_tests/run_capabilities.rs:76` apparatus_queue_read_capability_can_only_read_production_maps · `src/http/admin_route_tests/run_capabilities.rs:4` production_map_manage_capability_can_save_maps
- V2 · `test/app_route_capability_test.dart:96` production map route opens with production map capability · `test/app_route_capability_test.dart:155` production map route stays open for admin access

**Kutilgan tekshiruv**  
Read-only, edit-only va read + edit + cat to‘plamlarida editor, katalog va PUT ni farqlang. Sales mustaqil yangi map yarata olmasin. [Given / When / Then](../missing-scenarios/README.md#pm-006).

## PM-007

### Order tahririda route dan oldingi GET

**P2 · Ehtimoliy muammo · Yuqori ishonch · A, C, I, L**

**Sharoit**  
Order read va katalogi bor, edit yo‘q profil. Yoki faqat production.order.edit va tegishli order.

**Dalil**  
Order oynasidan manba GET bevosita Navigator.push dan avval keladi. U aw, pm yoki order.edit kutadi. Kalkulyatorga ruxsat adminProductionMapOrders o‘qish huquqini bermaydi. Backend revision va ochiq order shartlari saqlanadi.

**Qaror zanjiri**  
[X073](../end-to-end/05.md#x073) · [X087](../end-to-end/05.md#x087)  
`GET /v1/mobile/admin/production-maps/order-edit`  
ERP `src/http/handlers/admin/production_maps_order_edit.rs:112 admin::production_map_order_edit`  
V2 `lib/src/core/api/admin/mobile_api_opened_order_edit.dart:206 (manzil 216) adminOpenedOrderEditSource`  
UI `lib/src/features/production/presentation/orders/production_orders_state.dart:2889`  
Qo‘shimcha manbalar · `lib/src/features/production/presentation/orders/production_orders_state.dart:2889–2935 adminOpenedOrderEditSource` · `src/db/postgres_mini_order.rs:508 order_edit_source`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`edit` · Stale form va material cheklovi, sales/brigader. Widget xato dialogi 403 kontraktini to‘liq tekshirmaydi. [Testlar ro‘yxati](../test-coverage/README.md#edit)
- ERP · `src/http/admin_route_tests/order_edit.rs:152` brigader_order_edit_preserves_stale_form_and_material_guards · `src/http/admin_route_tests/order_edit.rs:68` order_summary_reads_saved_calculation_when_editing_is_blocked
- V2 · `test/opened_order_edit_api_test.dart:137` edit preserves a business reason for HTTP $status · `test/opened_order_edit_api_test.dart:44` opened order edit uses dedicated authenticated endpoint and exact snapshot

**Kutilgan tekshiruv**  
read + cat, edit va read + cat + edit bilan bir xil ochiq orderni solishtiring. Eski revision bilan qayta yozish yopiq qolsin. [Given / When / Then](../missing-scenarios/README.md#pm-007).

## PM-008

### Faqat navbatni o‘qiy oladigan apparatchida ish tugmalari

**P1 · Tasdiqlangan nuqson · Yuqori ishonch · A, C, G, H, I, J, K**

**Sharoit**  
A, faqat apparatus.queue.read, biriktirilgan faol uskuna va sinxron, Start berilgan birinchi order.

**Dalil**  
canManageQueue workerMode va isAssignedWatchApparatus dan hosil bo‘ladi. Snapshotdagi allowed_actions holat bo‘yicha, ushbu joyda qm qo‘shilmaydi. POST aw, pm yoki qm talab qiladi. Start misoli ishonchli. Qolgan harakatlarda natija faqat o‘sha action uchun yaroqli holatda amal qiladi.

**Qaror zanjiri**  
[X126](../end-to-end/07.md#x126) · [X127](../end-to-end/07.md#x127) · [X128](../end-to-end/07.md#x128) · [X129](../end-to-end/07.md#x129) · [X130](../end-to-end/07.md#x130) · [X131](../end-to-end/07.md#x131) · [X132](../end-to-end/07.md#x132) · [X133](../end-to-end/07.md#x133) · [X134](../end-to-end/07.md#x134) · [X135](../end-to-end/07.md#x135) · [X136](../end-to-end/07.md#x136) · [X137](../end-to-end/07.md#x137)  
`POST /v1/mobile/admin/production-maps/queue-action`  
ERP `src/http/handlers/admin/production_maps/queue_actions.rs:63 admin::production_map_queue_action`  
V2 `lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart:5 (manzil 77) _adminApparatusQueueActionResultBackend`  
UI `lib/src/features/production/presentation/orders/queue_helpers.dart:117`  
Qo‘shimcha manbalar · `lib/src/features/production/presentation/orders/production_orders_state.dart:1396–1404 canManageQueue` · `lib/src/features/production/presentation/orders/detail/read_only_helpers.dart:600–652` · `src/core/production_map/queue/service_parts/snapshot_order_action_control.rs:323–380` · `src/http/handlers/admin/production_maps/queue_actions.rs:63–99,155–159`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`queue` · Policy va ID testlari izolyatsiyada. Read-only POST cheklovi uchun qo‘shni backend test. Widgetda faqat read berilgan biriktirilgan operatorning barcha tugmalari tekshirilmagan. [Testlar ro‘yxati](../test-coverage/README.md#queue)
- ERP · `tests/order_scan_bootstrap.rs:1382` queue_action_ack_cursor_covers_committed_state_and_rejected_replay_does_not_write · `src/core/production_map/queue/policy.rs:118` standard_controls_follow_execution_transition_order
- V2 · `test/admin_queue_action_cursor_test.dart:32` queue ACK optional cursor $cursor preserves committed payload · `test/admin_queue_action_cursor_test.dart:75` queue ACK opt-in control tolerates legacy/malformed presentation: ${entry.$1}

**Kutilgan tekshiruv**  
qr bilan haqli o‘qish va yozishga radni juft tekshiring. qr + qm bilan shu assigned Start o‘tsin. Begona uskuna, stale contract, tayyor bo‘lmagan stage hamon rad etilsin. [Given / When / Then](../missing-scenarios/README.md#pm-008).

## PM-009

### Re-pause, Reopen preview va Reclose uchun checkpoint grant o‘rnini bosmaydi

**P2 · Ehtimoliy muammo · O‘rta ishonch · A, C, I, K, L**

**Sharoit**  
A, qr bor va qm yo‘q, aynan shu aktorga mos checkpoint yoki tugallangan batch mavjud deb oling.

**Dalil**  
Cancel Start va Temporary Pause qm ni aniq tekshiradi. Re-pause va Reclose boshqaruvi ko‘proq belongsTo, sessiya va holatga tayanadi. Reopen tasdiqlashdan oldin preview kerak. ERP operator va manage so‘raydi. Read-only profilga mos tarix yetib kelishi alohida savol.

**Qaror zanjiri**  
[X143](../end-to-end/08.md#x143) · [X144](../end-to-end/08.md#x144) · [X146](../end-to-end/08.md#x146) · [X148](../end-to-end/08.md#x148)  
`POST /v1/mobile/admin/production-maps/re-pause`  
ERP `src/http/handlers/admin/production_maps/re_pause.rs:11 admin::production_map_re_pause`  
V2 `lib/src/core/api/admin/mobile_api_re_pause.dart:38 (manzil 53) adminRePauseResumedWork`  
UI `lib/src/features/production/presentation/orders/worker/re_pause.dart:40`  
Qo‘shimcha manbalar · `lib/src/features/production/presentation/orders/worker/re_pause.dart:9–40 _workerRePauseControl` · `lib/src/features/production/presentation/orders/worker/reactivation_reclose.dart:3–44` · `lib/src/features/production/presentation/orders/worker/cancel_start.dart:14–23` · `lib/src/features/production/presentation/orders/worker/temporary_pause.dart:12–22` · `src/core/production_map/re_pause.rs:39–136`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`rePause` · Davom ettirgan actor, wrong owner, chiqim poygasi. A → A va A → R mavjud. R → A hamda R → R alohida tasdiqlanmagan. [Testlar ro‘yxati](../test-coverage/README.md#repause)
- ERP · `tests/resume_re_pause.rs:686` re_pause_http_authorizes_worker_and_rejects_client_metrics · `tests/resume_re_pause.rs:325` re_pause_preserves_outputs_retries_and_repeated_resumes
- V2 · `test/resume_re_pause_api_test.dart:122` re-pause rejects training and test-mode mutations locally · `test/resume_re_pause_api_test.dart:57` re-pause decodes the Rezka master and matches both role and ref

**Kutilgan tekshiruv**  
Bir xil checkpointda A va boshqa ref, keyin boshqa rolni qo‘ying. Barcha nazorat amallarida qm yo‘q bo‘lsa yozuv bo‘lmasin. Preview rad bo‘lsa tasdiq yuborilmasin. [Given / When / Then](../missing-scenarios/README.md#pm-009).

## PM-010

### Apparat ID formati uchun ikkita chegara farqi

**P3 · Ehtimoliy muammo · Yuqori ishonch · H, K**

**Sharoit**  
A profili, so‘ralgan va assigned ID bir xil. Sintetik apparatus:catalog:a+2 hamda apparatus:catalog:қолип.

**Dalil**  
36 tekshiruvdan ikkisida SessionProfile parseri va isAssignedWatchApparatus qabul qildi, Rust canonical validatori rad etdi. Oddiy role_assignment yozuvi bu ID larni o‘tkazmaydi. Ishlayotgan bazada bunday obyekt borligiga dalil yo‘q.

**Qaror zanjiri**  
[X020](../end-to-end/03.md#x020) · [X032](../end-to-end/03.md#x032)  
`PUT /v1/mobile/admin/role-assignments`  
ERP `src/http/handlers/admin/system/roles.rs:59 admin::role_assignments`  
V2 `lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_02.dart:359 (manzil 401) adminUpsertRoleAssignment`  
UI `lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart:196`  
Qo‘shimcha manbalar · `src/core/authz/normalize.rs:147–178 normalize_assigned_apparatus` · `lib/src/features/shared/models/app_models_declarations_part_06.dart:33–62 SessionProfile.fromJson` · `decision-tables/assignment.csv`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`rolemap` · Assignment custom role, login va brigader subset. V2 rol saqlash mock. Bir xil end-to-end fixture ko‘rsatilmagan. [Testlar ro‘yxati](../test-coverage/README.md#rolemap)
- ERP · `src/http/admin_route_tests/auth_roles.rs:199` admin_rejects_material_system_role_on_customer_directory_ref · `src/http/admin_route_tests/auth_roles.rs:382` admin_role_assignment_limits_runtime_capabilities
- V2 · `test/admin_roles_screen_test_helpers_part_01.dart:106` admin role assignments save selected user role · `test/admin_roles_screen_test_helpers_part_01.dart:216` admin role assignments save selected system user role

**Kutilgan tekshiruv**  
Ikkala qiymatni, normal ID va o‘xshash begona ID ni serializer, assignment va queue validatorida birga tekshiring. [Given / When / Then](../missing-scenarios/README.md#pm-010).

## PM-011

### Read-only order sahifasida boshqaruv menyusi

**P1 · Ehtimoliy muammo · O‘rta ishonch · A, C, F, I, J, L**

**Sharoit**  
D yoki B custom paketida read va cat bor, adm yoki pm yo‘q. B da br saqlansa aw istisnosini hisobga oling.

**Dalil**  
!sales va !readOnly kabi lokal shartlar qwrite bilan teng emas. Freeze, reordering, delete va early close handlerlarida yozish huquqi bor. Menyu tarmog‘i, stage va oldingi ma’lumotlar qaysi tugma bosilishini belgilaydi.

**Qaror zanjiri**  
[X101](../end-to-end/06.md#x101) · [X102](../end-to-end/06.md#x102) · [X103](../end-to-end/06.md#x103) · [X113](../end-to-end/06.md#x113) · [X114](../end-to-end/06.md#x114) · [X117](../end-to-end/06.md#x117) · [X118](../end-to-end/06.md#x118) · [X119](../end-to-end/06.md#x119) · [X120](../end-to-end/06.md#x120) · [X121](../end-to-end/06.md#x121) · [X122](../end-to-end/06.md#x122) · [X123](../end-to-end/06.md#x123) · [X124](../end-to-end/06.md#x124)  
`POST /v1/mobile/admin/production-maps/order-control`  
ERP `src/http/handlers/admin/production_maps/order_control.rs:19 admin::production_map_order_control`  
V2 `lib/src/core/api/admin/mobile_api_admin_queue_state_models_part_02.dart:129 (manzil 168) adminProductionMapOrderControl`  
UI `lib/src/features/production/presentation/orders/production_orders_state.dart:2993`  
Qo‘shimcha manbalar · `lib/src/features/production/presentation/orders/production_orders_state.dart:2631–2680,2787–2819,2993` · `src/http/router/mobile/sales.rs:72–129`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`control` · Order/stage izolyatsiyasi va chat kartasi. Read-only custom tasdig‘i yo‘q. [Testlar ro‘yxati](../test-coverage/README.md#control)
- ERP · `tests/scoped_freeze.rs:262` worker_issue_freezes_only_its_stage_and_ten_healthy_rolls_remain_usable · `tests/scoped_freeze.rs:520` global_freeze_accepts_multiple_running_stages_and_requires_each_safe_stop
- V2 · `test/admin_order_early_close_test.dart:63` early close API sends only order action and comment: $state · `test/admin_order_early_close_test.dart:23` early close card requires comment and returns trimmed reason

**Kutilgan tekshiruv**  
D uchun read + cat va keyin pm qo‘shib bir xil faol orderda tekshiring. S da boshqaruv yashirin, o‘qish ochiq qolishi kerak. B da aw istisnosini alohida o‘lchang. [Given / When / Then](../missing-scenarios/README.md#pm-011).

## PM-012

### Rezka masterda skan qilingan WIP egasini aniqlash

**P2 · Biznes talabi ochiq · O‘rta ishonch · F, K, M**

**Sharoit**  
R, assigned Cut, ishlatilmagan input va shu ref bilan yaratilgan yangi yoki eski bog‘lanish.

**Dalil**  
before_claim_tx dagi birlamchi claim yo‘li A ga ajratilgan. Eski bog‘lanishni cancel-start resursidan tiklash yo‘li bor. canReturn bilan return POST ham tekshiriladi. Barcha R qaytarishlari yopiq degan dalil yo‘q.

**Qaror zanjiri**  
[X150](../end-to-end/08.md#x150)  
`POST /v1/mobile/admin/production-maps/scanned-wips/return`  
ERP `src/http/handlers/admin/production_maps/scanned_wip.rs:41 admin::production_maps::production_map_return_scanned_wip`  
V2 `lib/src/core/api/admin/mobile_api_scanned_wip.dart:112 (manzil 142) adminReturnScannedWip`  
UI `lib/src/features/production/presentation/orders/wip/scanned_wip.dart:89–90,147–167,311–314`  
Qo‘shimcha manbalar · `src/db/postgres_production_map/scanned_wip.rs:62–92,177–210,251–286,366–465 before_claim_tx` · `lib/src/features/production/presentation/orders/wip/scanned_wip.dart:89–90,147–167,311–314`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`scanned` · Ishlatilgan, boshqa xodim, stale, double return. R uchun legacy claim va checkpoint alohida kerak. [Testlar ro‘yxati](../test-coverage/README.md#scanned)
- ERP · `tests/cancel_start/scanned_wip.rs:5` scanned_wip_opening_input_returns_original_qr_quantity_and_intake · `tests/cancel_start/scanned_wip.rs:54` scanned_wip_ambiguous_legacy_output_cannot_release_a_merge_contributor
- V2 · `test/admin_production_map_scanned_wip_test_part.dart:81` scanned WIP pending read cannot display another account\ · `test/admin_production_map_scanned_wip_test_part.dart:192` scanned WIP read failure retries independently of the order sheet

**Kutilgan tekshiruv**  
R uchun yangi claim va legacy resursni alohida bajaring. Har ikkala holatda begona ref, sarflangan input va ikkinchi qaytarish bloklansin. [Given / When / Then](../missing-scenarios/README.md#pm-012).

## PM-013

### Chatdagi safe stop navbatdagi freeze dan torroq

**P2 · Biznes talabi ochiq · O‘rta ishonch · B, D, F, K, L**

**Sharoit**  
Faol freeze request, target role va uskuna mos. A hamda R, asl va o‘rinbosar ref.

**Dalil**  
_canSafelyStop A ga qaraydi. Navbat orqali operator va mos sessiya tekshiriladi, shu roldagi o‘rinbosar uchun ham yo‘l bor. R ga xabar yetkazilishi va chat amali kerakligi isbotlanmagan.

**Qaror zanjiri**  
[X138](../end-to-end/07.md#x138)  
`POST /v1/mobile/admin/production-maps/queue-action`  
ERP `src/http/handlers/admin/production_maps/queue_actions.rs:63 admin::production_map_queue_action`  
V2 `lib/src/core/api/admin/mobile_api_admin_queue_action_result_backend.dart:5 (manzil 77) _adminApparatusQueueActionResultBackend`  
UI `lib/src/features/chat/presentation/widgets/chat_order_freeze_request_card.dart:60–97`  
Qo‘shimcha manbalar · `lib/src/features/chat/presentation/widgets/chat_order_freeze_request_card.dart:60–97 _canSafelyStop` · `src/http/handlers/admin/production_maps/queue_action_plan.rs:16–110`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`control` · Order/stage izolyatsiyasi va chat kartasi. Read-only custom tasdig‘i yo‘q. [Testlar ro‘yxati](../test-coverage/README.md#control)
- ERP · `tests/scoped_freeze.rs:262` worker_issue_freezes_only_its_stage_and_ten_healthy_rolls_remain_usable · `tests/scoped_freeze.rs:520` global_freeze_accepts_multiple_running_stages_and_requires_each_safe_stop
- V2 · `test/admin_order_early_close_test.dart:23` early close card requires comment and returns trimmed reason · `test/admin_order_early_close_test.dart:47` early close cancel returns no reason

**Kutilgan tekshiruv**  
Target bir xil, ref boshqa holatni queue hamda chatdan solishtiring. Boshqa role yoki apparatga ruxsat berilmasin. [Given / When / Then](../missing-scenarios/README.md#pm-013).

## PM-014

### WIP tarixidan qayta chop etishda egaga talab kuchliroq

**P2 · Biznes talabi ochiq · Yuqori ishonch · B, D, K, L**

**Sharoit**  
A, qr va qm, biriktirilgan uskuna, boshqa ishchi yaratgan WIP. O‘z WIPi yonma-yon.

**Dalil**  
V2 _canReprintWip o‘z ishchisiga qaraydi va opening_wip ni ajratadi. ERP sinovida boshqa ishchining batchi bilan ham qayta chop etish bor. R uchun Cut va batch doirasi qo‘shimcha. Qaysi kanalga keng ruxsat kerakligi ochiq.

**Qaror zanjiri**  
[X174](../end-to-end/09.md#x174)  
`POST /v1/mobile/admin/production-maps/progress-qr/reprint`  
ERP `src/http/handlers/admin/production_maps/progress_qr_parts/production_map_progress_qr_reprint.rs:1 admin::production_map_progress_qr_reprint`  
V2 `lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart:396 (manzil 469) adminProgressQrReprint`  
UI `lib/src/features/production/presentation/orders/wip/wip_history_sheet.dart:305,402`  
Qo‘shimcha manbalar · `src/http/admin_route_tests/queue_progress/report.rs:508–571` · `lib/src/features/production/presentation/orders/wip/wip_history_sheet.dart:241–261`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`reprint` · ERP src/http/admin_route_tests/queue_progress/report.rs:508–571 boshqa xodim yorlig‘i ham OK. UI tarixida own-only. Boshqa UI kirish nuqtasi alohida. [Testlar ro‘yxati](../test-coverage/README.md#reprint)
- ERP · `src/http/admin_route_tests/queue_progress/report.rs:277` progress_qr_history_lists_own_batches_and_reprints_existing_qr · `src/http/admin_route_tests/queue_progress/rezka_prepared_label.rs:146` bobina_sale_final_roll_survives_reprint_and_order_setting_change
- V2 · `test/admin_production_map_worker_completed_wip_test_part.dart:9` completed history retains downstream WIP and only reprints on $station · `test/admin_production_map_worker_completed_wip_test_part.dart:151` completed WIP reprint stops after account changes in printer picker

**Kutilgan tekshiruv**  
A→A, o‘zga A va R uchun bir xil batchni tarix va boshqaruv oynasida solishtiring. Oddiy ko‘rish chop huquqi deb olinmasin. [Given / When / Then](../missing-scenarios/README.md#pm-014).

## PM-015

### Opening WIP delete uchun qo‘shimcha admin talabi

**P2 · Ehtimoliy muammo · Yuqori ishonch · A, C, G, I**

**Sharoit**  
pm bilan kirgan, adm va br bo‘lmagan foydalanuvchi, foydalanilmagan boshlang‘ich qoldiq.

**Dalil**  
Ro‘yxat, yaratish va chop qilish bilan delete turlicha. V2 delete tugmasi obyekt holatidan kelib chiqadi, ERP aw shartini alohida qo‘llaydi.

**Qaror zanjiri**  
[X155](../end-to-end/09.md#x155)  
`DELETE /v1/mobile/admin/production-maps/opening-wip`  
ERP `src/http/handlers/admin/production_maps/opening_wip.rs:59 admin::production_map_opening_wip`  
V2 `lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart:140 (manzil 155) adminDeleteOpeningWipBatch`  
UI `lib/src/features/production/presentation/opening_wip/batch_list.dart:241`  
Qo‘shimcha manbalar · `lib/src/features/production/presentation/opening_wip/batch_list.dart:241` · `src/db/postgres_production_map_trait_impl_parts/postgres_map_execution.rs:293–322`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`opening` · Waiting, locked, QR exact, idempotency. Faqat production.map.manage bilan delete to‘liq juftlik emas. [Testlar ro‘yxati](../test-coverage/README.md#opening)
- ERP · `src/http/admin_route_tests/opening_wip.rs:149` opening_wip_worker_lookup_is_qr_exact_and_apparatus_scoped · `src/http/admin_route_tests/opening_wip.rs:6` opening_wip_admin_delete_accepts_query_without_body
- V2 · `test/admin_opening_wip_api_test.dart:29` serializes the complete Opening WIP roll passport · `test/admin_opening_wip_api_test.dart:45` parses the durable Opening WIP intake and batch contract

**Kutilgan tekshiruv**  
pm bilan o‘qish va yaratish saqlansin. Delete aw yo‘q bo‘lsa o‘zgarish qilmasin. aw borligida ham ishlatilgan qoldiq o‘chirilmasin. [Given / When / Then](../missing-scenarios/README.md#pm-015).

## PM-016

### WIP producer tarixida uskuna doirasi

**P2 · Biznes talabi ochiq · O‘rta ishonch · B, K, L**

**Sharoit**  
Bir orderda A ga faqat keyingi node biriktirilgan. Producer node boshqaniki.

**Dalil**  
V2 producer tarixi aniq ishlab chiqargan apparatga tayangan. ERP order o‘qish scope uchun kamida bitta assigned node yetishi mumkin. Keyingi natija filtrlarini va tayyor batchni DBda baholash talab etiladi.

**Qaror zanjiri**  
[X162](../end-to-end/09.md#x162)  
`GET /v1/mobile/admin/production-maps/wip-batches`  
ERP `src/http/handlers/admin/production_maps/wip.rs:72 admin::production_map_wip_batches`  
V2 `lib/src/core/api/admin/mobile_api_admin_order_lifecycle_MobileApiAdminOrderLifecycle_methods_01.dart:5 (manzil 84) adminWipBatches`  
UI `lib/src/features/production/presentation/orders/wip/wip_history_sheet.dart:151–201, lib/src/features/production/presentation/orders/detail/detail_map_widgets.dart:176, lib/src/features/production/presentation/orders/detail/read_only_sheet.dart:3730`  
Qo‘shimcha manbalar · `src/db/postgres_production_map_trait_impl_parts/postgres_map_execution.rs:286 wip_progress_batches` · `lib/src/features/production/presentation/orders/detail/read_only_sheet.dart:3730`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`wip` · Assigned, boshqa smena, mapdan foydalanish, begona apparat, paged. O‘sha orderdagi boshqa producer chegarasi kerak. [Testlar ro‘yxati](../test-coverage/README.md#wip)
- ERP · `src/http/admin_route_tests/queue_progress/wip.rs:309` wip_batches_endpoint_lists_batches_for_assigned_next_apparatus · `src/http/admin_route_tests/queue_progress/wip.rs:4` scoped_progress_qr_lookup_accepts_assigned_alternative_without_claiming
- V2 · `test/admin_production_map_worker_completed_wip_test_part.dart:9` completed history retains downstream WIP and only reprints on $station · `test/admin_production_map_worker_completed_wip_test_part.dart:151` completed WIP reprint stops after account changes in printer picker

**Kutilgan tekshiruv**  
Assigned producer, faqat boshqa node, butunlay begona order va global read bilan natija tarkibini solishtiring. [Given / When / Then](../missing-scenarios/README.md#pm-016).

## PM-017

### Kunlik WIP tuzatish read kodi bilan ham mumkin

**P1 · Biznes talabi ochiq · Yuqori ishonch · G, I, K, M**

**Sharoit**  
A, faqat qr, o‘zi ishlab chiqargan va hali kutayotgan batch.

**Dalil**  
Correction POST o‘qish yoki boshqarish kodini qabul qiladi. Owner va batch holati cheklovi saqlanadi. Read nomining o‘zi bu huquqni taqiqlaydi degan mahsulot talabi berilmagan.

**Qaror zanjiri**  
[X173](../end-to-end/09.md#x173)  
`POST /v1/mobile/admin/production-maps/progress-qr/correct`  
ERP `src/http/handlers/admin/production_maps/progress_qr.rs:405 admin::production_map_progress_batch_correct`  
V2 `lib/src/core/api/admin/mobile_api_admin_progress_qr_declarations_part_04.dart:283 (manzil 372) adminProgressBatchCorrect`  
UI `lib/src/features/shared/presentation/worker_daily_work_screen_details.dart:134–139, lib/src/features/shared/presentation/worker_daily_work_screen_state.dart:342–376`  
Qo‘shimcha manbalar · `lib/src/features/shared/presentation/worker_daily_work_screen_state.dart:342–385` · `src/db/postgres_production_map_trait_impl_parts/postgres_map_execution.rs:265 correct_progress_batch`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`correction` · Egasi, waiting, revision, yalpi va tara. Faqat qr bilan write uchun biznes tasdig‘i kerak. [Testlar ro‘yxati](../test-coverage/README.md#correction)
- ERP · `src/core/production_map/tests/service_flow.rs:5807` progress_batch_correction_updates_owned_waiting_batch_with_revision · `src/core/production_map/tests/service_flow.rs:5897` progress_batch_correction_rejects_in_use_or_other_workers_batch
- V2 · `test/aparatchi_daily_work_test.dart:54` Rezka master loads and pages team output for the selected day · `test/admin_progress_qr_history_test.dart:61` matching length correction is one fact and divergent fields remain separate

**Kutilgan tekshiruv**  
O‘z waiting batchiga qr bilan natijani qayd eting. Boshqa ishchi, ishlatilgan batch va boshqa rol uchun yozuv o‘zgarmasin. Kutilgan read-only siyosatini aniqlang. [Given / When / Then](../missing-scenarios/README.md#pm-017).

## PM-018

### Material biriktirish GET va barcode lookup doiralari farqli

**P1 · Biznes talabi ochiq · Yuqori ishonch · B, K, M**

**Sharoit**  
A, assigned X, qr va qm. Y apparati yoki boshqa order bo‘yicha obyekt doirasi ko‘rib chiqiladi.

**Dalil**  
Ro‘yxat GET da R order va Cut, M apparat, M/T material filtri bor. A uchun lookup dagi aynan assigned apparat sharti shu branchda topilmadi. Order yoki apparat query filtri aktorga egalik tekshiruvi emas. Haqiqiy yozuv ochilganiga dalil yo‘q.

**Qaror zanjiri**  
[X225](../end-to-end/12.md#x225)  
`GET /v1/mobile/admin/raw-material-assignments`  
ERP `src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs:2 admin::raw_material_assignments`  
V2 `lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart:281 (manzil 303) adminRawMaterialAssignments`  
UI `lib/src/features/production/presentation/orders/detail/read_only_sheet.dart:1154–1192, lib/src/features/admin/presentation/admin_factory_map_screen_models_part_02.dart:104`  
Qo‘shimcha manbalar · `src/http/handlers/admin/production_maps/raw_materials_parts/raw_material_assignments.rs:20–80 raw_material_assignments` · `lib/src/features/production/presentation/orders/detail/read_only_sheet.dart:1154–1192 _fetchMaterialAssignments`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`raw` · Active, groups, pastki scope, width, frozen, duplicate, unlink va stale. Scope bo‘yicha bir-biriga mosligi alohida sinov emas. [Testlar ro‘yxati](../test-coverage/README.md#raw)
- ERP · `src/http/admin_route_tests/raw_materials/assignment_flow.rs:577` raw_material_routes_assign_and_require_scan_for_queue_start · `src/http/admin_route_tests/raw_materials/assignment_flow.rs:5` raw_material_assignment_orders_only_return_active_orders
- V2 · `test/admin_raw_material_api_test.dart:1412` raw material rule and assignment endpoints use backend contract · `test/admin_raw_material_api_test.dart:1632` raw material assignments send order scope

**Kutilgan tekshiruv**  
Assigned va begona orderni ikkala o‘qish turida taqqoslang. Ruxsatli natija to‘plami aniq belgilanmaguncha keng ko‘rishni tasdiqlangan talab deb olmang. [Given / When / Then](../missing-scenarios/README.md#pm-018).

## PM-019

### Read-only apparatchida paddon yaratish va tarkib amallari

**P1 · Tasdiqlangan nuqson · Yuqori ishonch · A, C, E, G, I, K**

**Sharoit**  
A, faqat qr, bitta faol assigned Cut. List yuklangan yoki o‘ziga ko‘rinadigan ochiq paddon bor.

**Dalil**  
Ro‘yxatdagi yaratish sharti _needsApparatus ga bog‘langan. Detaildagi canManageItems holat va receiptga tayanadi. Yaratish, qo‘shish va chiqarish esa work talab qiladi. Tasdiqlangan eng kichik misol yaratish.

**Qaror zanjiri**  
[X245](../end-to-end/13.md#x245) · [X248](../end-to-end/13.md#x248) · [X249](../end-to-end/13.md#x249) · [X250](../end-to-end/13.md#x250) · [X251](../end-to-end/13.md#x251)  
`POST /v1/mobile/admin/production-maps/paddons/create`  
ERP `src/http/handlers/admin/production_maps/paddons_parts/production_map_paddon_create.rs:1 admin::production_map_paddon_create`  
V2 `lib/src/core/api/admin/mobile_api_paddons.dart:469 (manzil 477) adminPaddonCreate`  
UI `lib/src/features/paddons/presentation/paddon_list_screen.dart:186`  
Qo‘shimcha manbalar · `lib/src/features/paddons/presentation/paddon_list_screen.dart:97–113,186,285–298` · `src/db/postgres_production_map/paddon/helpers.rs:237 create_paddon`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`paddon` · Actor, apparat, visibility va delete. src/http/admin_route_tests/active_paddon.rs:158 dagi create dan so‘ng har bir Cut o‘z ro‘yxatini ko‘radi. O‘chirishda tasdiq, bekor qilish va 409 alohida. UI create yoki batch uchun read-only holati alohida tasdiqlanmagan. Create FAB va muvaffaqiyatli javob sinovi mavjud. Snapshotda can_manage_items va can_unlock alohida tekshiriladi. can_unlock yo‘q holat yopiq. Yo‘q can_manage_items uchun alohida assert tasdiqlanmadi. [Testlar ro‘yxati](../test-coverage/README.md#paddon)
- ERP · `src/http/admin_route_tests/active_paddon.rs:158` worker_paddon_inventories_and_active_selections_are_isolated_by_cut_apparatus
- V2 · `test/aparatchi_paddons_test.dart:510` paddon list FAB exposes only create and opens the new paddon

**Kutilgan tekshiruv**  
qr bilan ro‘yxat ochilsin, o‘zgarish bo‘lmasin. qm qo‘shilganda to‘g‘ri Cutdagi bo‘sh paddon yaratilishi mumkin. Qulflangan yoki qabul qilinganiga tarkib qo‘shilmasin. [Given / When / Then](../missing-scenarios/README.md#pm-019).

## PM-020

### Paddon delete tugmasi br kodini roldan alohida qabul qiladi

**P2 · Ehtimoliy muammo · Yuqori ishonch · A, C, F, G, J**

**Sharoit**  
A custom qr + brigader.access, lekin qm, pm, adm yo‘q. O‘z ochiq paddoni.

**Dalil**  
_canDeletePaddon br ni yakka OR sifatida ko‘radi. ERP da bu istisno faqat haqiqiy B bilan. Login roli A bo‘lib qoladi. Bunday paketdan real foydalanish tasdiqlanmadi.

**Qaror zanjiri**  
[X246](../end-to-end/13.md#x246)  
`POST /v1/mobile/admin/production-maps/paddons/delete`  
ERP `src/http/handlers/admin/production_maps/paddons_parts/production_map_paddon_create.rs:55 admin::production_map_paddon_delete`  
V2 `lib/src/core/api/admin/mobile_api_paddons.dart:502 (manzil 506) adminPaddonDelete`  
UI `lib/src/features/paddons/presentation/paddon_list_screen.dart:239`  
Qo‘shimcha manbalar · `lib/src/features/paddons/presentation/paddon_list_screen.dart:239,285–298 _canDeletePaddon` · `src/core/admin/service/roles.rs:89–111 principal_has_capability_for_admin_workspace` · `src/db/postgres_production_map/paddon/delete.rs:5`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`paddon` · Actor, apparat, visibility va delete. src/http/admin_route_tests/active_paddon.rs:158 dagi create dan so‘ng har bir Cut o‘z ro‘yxatini ko‘radi. O‘chirishda tasdiq, bekor qilish va 409 alohida. UI create yoki batch uchun read-only holati alohida tasdiqlanmagan. Create FAB va muvaffaqiyatli javob sinovi mavjud. Snapshotda can_manage_items va can_unlock alohida tekshiriladi. can_unlock yo‘q holat yopiq. Yo‘q can_manage_items uchun alohida assert tasdiqlanmadi. [Testlar ro‘yxati](../test-coverage/README.md#paddon)
- ERP · `src/http/admin_route_tests/active_paddon.rs:7` paddon_delete_requires_write_access_and_valid_input · `src/http/admin_route_tests/paddon_visibility.rs:7` paddon_visibility_defaults_to_owner_and_admin_can_enable_and_revoke_sharing
- V2 · `test/aparatchi_paddons_test.dart:722` empty paddon deletion requires long press and confirmation · `test/aparatchi_paddons_test.dart:769` paddon with $count rolls remains when server rejects history

**Kutilgan tekshiruv**  
A + br ga admin ekvivalentligi berilmasin. B + br va A + qm uchun o‘zaro tegishli yo‘llar saqlansin. Receipt bor paddon alohida rad etilsin. [Given / When / Then](../missing-scenarios/README.md#pm-020).

## PM-021

### R va boshqa yaratuvchining paddoni o‘rtasida ko‘chirish

**P1 · Biznes talabi ochiq · O‘rta ishonch · B, D, F, K**

**Sharoit**  
R, biriktirilgan Cut, ko‘rinadigan ikki paddon, free movement o‘chiq. Birini boshqa xodim yaratgan.

**Dalil**  
V2 operator uchun erkin ko‘chirish yoki yaratuvchiga moslik talabini ishlatadi. SQL transactiondagi aynan shu creator sharti A uchun. R da scope va ko‘rinish cheklovlari qoladi. Ikkala paddonni ko‘rish amalda mumkinligi alohida tekshirilishi kerak.

**Qaror zanjiri**  
[X252](../end-to-end/13.md#x252)  
`POST /v1/mobile/admin/production-maps/paddons/items/transfer`  
ERP `src/http/handlers/admin/production_maps/paddon_transfer.rs:4 admin::production_map_paddon_items_transfer`  
V2 `lib/src/core/api/admin/mobile_api_paddon_transfer.dart:4 (manzil 27) transferPaddonItems`  
UI `lib/src/features/paddons/presentation/transfer/paddon_transfer_screen.dart:95–103, lib/src/features/paddons/presentation/transfer/paddon_transfer_actions.dart:181`  
Qo‘shimcha manbalar · `lib/src/features/paddons/presentation/transfer/paddon_transfer_screen.dart:95–103` · `lib/src/features/paddons/presentation/transfer/paddon_transfer_actions.dart:181` · `src/db/postgres_production_map/paddon/transfer.rs:27–87`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`paddonItems` · Free movement, assigned, boshqa apparat, seal va QR. R boshqa egadan transfer holati uchun juft sinov kerak. [Testlar ro‘yxati](../test-coverage/README.md#paddonitems)
- ERP · `src/http/admin_route_tests/paddon_cross_apparatus.rs:57` paddon_cross_apparatus_http_uses_current_server_scope_and_refreshes_mutation_candidates · `src/http/admin_route_tests/paddon_management.rs:6` paddon_free_movement_is_off_by_default_and_only_admin_can_toggle_it
- V2 · `test/paddon_transfer_test.dart:180` transfer API validates the confirmed source, destination and selected WIPs · `test/paddon_transfer_test.dart:157` paddon list offers transfer only for a cutting worker: $operation

**Kutilgan tekshiruv**  
A va R uchun creator, boshqa creator va erkin ko‘chirish holatlarida ikkala ID ni bir xil saqlab qarorlarni solishtiring. Begona Cut va yopiq target rad etilsin. [Given / When / Then](../missing-scenarios/README.md#pm-021).

## PM-022

### Transferda chat oluvchisi va ombor vakili mezoni

**P2 · Biznes talabi ochiq · O‘rta ishonch · B, D, F, K, L**

**Sharoit**  
Transfer requested. Target omboriga ikki vakil biriktirilgan, bittasi xabarning aniq oluvchisi.

**Dalil**  
Chat karta requester va target rol + ref ni solishtiradi. ERP requested, approved, in_transit holati va tegishli ombor huquqiga tayanadi. Inventory detail uchun ayrim actionlar berilmaydi. Bu ataylab ajratilgan kanal bo‘lishi mumkin.

**Qaror zanjiri**  
[X302](../end-to-end/16.md#x302) · [X303](../end-to-end/16.md#x303) · [X304](../end-to-end/16.md#x304) · [X305](../end-to-end/16.md#x305) · [X306](../end-to-end/16.md#x306) · [X307](../end-to-end/16.md#x307) · [X308](../end-to-end/16.md#x308) · [X309](../end-to-end/16.md#x309) · [X310](../end-to-end/16.md#x310) · [X311](../end-to-end/16.md#x311)  
`POST /v1/mobile/admin/inventory/transfers/{id}/{action}`  
ERP `src/http/handlers/admin/system/inventory_movements.rs:270 admin::inventory_transfer_action`  
V2 `lib/src/core/api/admin/mobile_api_inventory_movements_MobileApiInventoryMovements_methods_03.dart:5 inventoryTransferAction`  
UI `lib/src/features/chat/presentation/widgets/chat_inventory_transfer_request_card.dart:190–226`  
Qo‘shimcha manbalar · `lib/src/features/chat/presentation/widgets/chat_inventory_transfer_request_card.dart:190–226` · `src/http/handlers/admin/system/inventory_movements.rs:235–336 inventory_actor_for_principal` · `src/core/inventory_movements_parts/part_01.rs:407–425`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`inv` · T scope, ikki ombor, internal, stale va chat model. Chat target bilan ombor vakilini alohida taqqoslash kerak. [Testlar ro‘yxati](../test-coverage/README.md#inv)
- ERP · `src/http/admin_route_tests/inventory_movements.rs:16` preparation_inventory_is_warehouse_scoped_and_transfers_raw_materials · `src/http/admin_route_tests/inventory_movements.rs:100` assigned_warehouse_users_complete_bilateral_inventory_transfer
- V2 · `test/inventory_movements_test.dart:238` bilateral transfer reaches received without changing quantity · `test/inventory_movements_test.dart:164` state relocation preserves quantity and custody

**Kutilgan tekshiruv**  
Bir xil omborning ikkinchi vakili, chat targeti, requester va begona xodim uchun approve, reject, dispatch, receive, cancel ni alohida o‘lchang. Oldingi statusga qaytib yozish bo‘lmasin. [Given / When / Then](../missing-scenarios/README.md#pm-022).

## PM-023

### Ombor sahifasining OR sharti summary va yozuvlarga yetmaydi

**P2 · Tasdiqlangan nuqson · Yuqori ishonch · A, C, E, F, G, H, I, J**

**Sharoit**  
D da faqat catalog.item_group.read bor. T standart paketda raw bor, lekin cat yo‘q. M va L maxsus tarmoqlar.

**Dalil**  
adminWarehouses route cat, cg yoki raw bilan ochiladi. Summary M uchun raw, L uchun inv, qolganlarda cat so‘raydi. D + cg uchun home orqali kirish mumkin. T profilida tegishli menyu borligi tasdiqlanmagan. Yozish uchun yana pm yoki aw kerak.

**Qaror zanjiri**  
[X313](../end-to-end/16.md#x313) · [X314](../end-to-end/16.md#x314) · [X315](../end-to-end/16.md#x315) · [X316](../end-to-end/16.md#x316) · [X318](../end-to-end/16.md#x318) · [X320](../end-to-end/16.md#x320) · [X321](../end-to-end/16.md#x321) · [X322](../end-to-end/16.md#x322) · [X588](../end-to-end/16.md#x588) · [X602](../end-to-end/16.md#x602) · [X603](../end-to-end/16.md#x603) · [X618](../end-to-end/16.md#x618)  
`GET /v1/mobile/admin/warehouses/summary`  
ERP `src/http/handlers/admin/system/warehouses.rs:132 admin::warehouse_summaries`  
V2 `lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_02.dart:193 (manzil 203) adminWarehouseSummaries`  
UI `lib/src/features/admin/presentation/admin_warehouses_screen__AdminWarehousesScreenState_methods_01.dart:40`  
Qo‘shimcha manbalar · `lib/src/features/admin/presentation/admin_warehouses_screen__AdminWarehousesScreenState_methods_01.dart:40–63,88–107,226–232 _load` · `src/http/handlers/admin/system/warehouses.rs:16–49,132–184 warehouse_summaries`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`ware` · M va Werka assignment, delete, chiqindi ombori va faol Q. Non-catalog custom huquqi uchun widget+server juftligi topilmadi. [Testlar ro‘yxati](../test-coverage/README.md#ware)
- ERP · `src/http/admin_route_tests/warehouses_groups.rs:1032` material_taminotchi_warehouse_summary_uses_assigned_warehouses_only · `src/http/admin_route_tests/warehouses_groups.rs:4` admin_warehouses_returns_real_warehouse_names
- V2 · `test/admin_warehouses_screen_test_cases_resplit_part_01.dart:5` warehouse stock pages filter, search, and paginate server-style · `test/admin_warehouses_screen_test_cases_resplit_part_01.dart:41` raw material correction preserves barcode and receipt identity

**Kutilgan tekshiruv**  
D + cg da route va birinchi GET natijasini juftlang. cat qo‘shilganda summary o‘tsin. M va L natijasi o‘z omboriga cheklansin. Yozish shartlari mustaqil tekshirilsin. [Given / When / Then](../missing-scenarios/README.md#pm-023).

## PM-024

### Chiqindi ombori switchi faqat haqiqiy admin uchun

**P2 · UI yoki holat cheklovi · Yuqori ishonch · B, D, F, K**

**Sharoit**  
B standart paket va D, bir xil yaroqli ombor nomi.

**Dalil**  
SwitchListTile aniq UserRole.admin bilan cheklangan. B admin workspace yordamchisi va pm orqali yaratish guardidan o‘tadi. Keyingi ro‘yxat haqiqiy admin bo‘lmaganlarga waste omborini bermaydi. UI ataylab tor, yaratish huquqining biznes chegarasi ochiq.

**Qaror zanjiri**  
[X319](../end-to-end/16.md#x319)  
`POST /v1/mobile/admin/warehouses`  
ERP `src/http/handlers/admin/system/warehouses.rs:9 admin::warehouses`  
V2 `lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_03.dart:103 (manzil 137) adminCreateWarehouse`  
UI `lib/src/features/admin/presentation/admin_warehouses_screen_widgets_part_01.dart:239–253,381–404`  
Qo‘shimcha manbalar · `lib/src/features/admin/presentation/admin_warehouses_screen_widgets_part_01.dart:239–253,381–404 _save` · `src/http/handlers/admin/system/warehouses.rs:33–49,88–95 warehouses`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`ware` · M va Werka assignment, delete, chiqindi ombori va faol Q. Non-catalog custom huquqi uchun widget+server juftligi topilmadi. [Testlar ro‘yxati](../test-coverage/README.md#ware)
- ERP · `src/http/admin_route_tests/warehouses_groups.rs:949` werka_gscale_warehouses_are_limited_to_assigned_warehouses · `src/http/admin_route_tests/warehouses_groups.rs:4` admin_warehouses_returns_real_warehouse_names
- V2 · `test/admin_warehouses_screen_test_cases_resplit_part_01.dart:5` warehouse stock pages filter, search, and paginate server-style · `test/admin_warehouses_screen_test_cases_resplit_part_01.dart:41` raw material correction preserves barcode and receipt identity

**Kutilgan tekshiruv**  
D da chiqindi turini tanlash, B da yashirilishi va oddiy ombor yaratish alohida tekshirilsin. Yaratish va keyingi ko‘rish siyosati uchun B qarori qayd etilsin. [Given / When / Then](../missing-scenarios/README.md#pm-024).

## PM-025

### Tayyorlov ishchisi bichim live uchun ticket ololmaydi

**P1 · Tasdiqlangan nuqson · Yuqori ishonch · A, C, F, H, M**

**Sharoit**  
I, faol jamoa, yangi sintetik sessiya, bichim navbati. Widget odatiy private live oqimini ishlatadi.

**Dalil**  
V2 connectPrivateLive birinchi POST auth/live-ticket yuboradi. I uchun enforce_scope POST ni yopadi. To‘g‘ridan-to‘g‘ri GET upgrade LiveSession bilan alohida tarmoqdan o‘tadi. ERP testi bearer orqali to‘g‘ridan-to‘g‘ri ulanishni tekshiradi. Oddiy queue GET ochiq. Bu navbatdagi barcha amallar ishlamaydi degani emas.

**Qaror zanjiri**  
[X378](../end-to-end/19.md#x378) · [X379](../end-to-end/19.md#x379)  
`POST /v1/mobile/auth/live-ticket`  
ERP `src/http/router/mobile/live_auth.rs:90 live_auth::issue`  
V2 `lib/src/core/api/mobile_api_private_live.dart:13 (manzil 64) connectPrivateLive`  
UI `lib/src/features/preparation/presentation/preparation_cutting_live.dart:14,25–47`  
Qo‘shimcha manbalar · `lib/src/features/preparation/presentation/preparation_cutting_work_screen.dart:67–70,93,232,287–303` · `lib/src/features/preparation/presentation/preparation_cutting_live.dart:14,25–47` · `lib/src/core/api/preparation/mobile_api_preparation_cutting.dart:62–79` · `lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart:9–32 _productionMapDecodedLive` · `lib/src/core/api/mobile_api_private_live.dart:13–29,61–91 connectPrivateLive` · `src/http/router/mobile.rs:16–34` · `src/http/router/mobile/brigader.rs:16–37,54–69 allows_preparation_cutting` · `src/http/router/mobile/live_auth.rs:72–101,108–145` · `src/http/admin_route_tests/preparation_orders.rs:727–734,1424–1436 connect_preparation_live`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`plive` · Mavjud scope, mock socket va umumiy ticket testlari bor. I + cutting/live ticket 200 ni tasdiqlovchi juft test ko‘rilmadi. Private live ticket boshqa roldagi scope testi, tayyorlov ishchisida aynan shu POST emas. [Testlar ro‘yxati](../test-coverage/README.md#plive)
- ERP · `src/http/admin_route_tests/preparation_orders.rs:303` preparation_cutting_handoff_serializes_claims_and_records_actual_rolls · `src/http/admin_route_tests/sales_permissions.rs:301` private_live_streams_enforce_the_same_scope_for_headers_and_path_tickets
- V2 · `test/private_live_ticket_test.dart:42` each connect to $route uses a fresh ticket and preserves all filters · `test/private_live_ticket_test.dart:72` upgrade 401 gets one fresh ticket (denied again = $deniedAgain)
- ERP testi to‘g‘ridan-to‘g‘ri Authorization sarlavhasi bilan GET qiladi. V2 ishchi uchun ticket POST dan foydalanadi. Testning GET natijasi ticket olishni tasdiqlamaydi.

**Kutilgan tekshiruv**  
V2 ketma-ketligida ticket natijasi, keyin ayni cutting/live ochilishi yoki radini bitta testda bog‘lang. Boshqa live mavzusi, begona jamoa va oddiy queue GET ni regressiya sifatida tekshiring. [Given / When / Then](../missing-scenarios/README.md#pm-025).

## PM-026

### Brigader master kartasida mas’ul materiallarni yuklay olmaydi

**P1 · Tasdiqlangan nuqson · Yuqori ishonch · A, C, F, G**

**Sharoit**  
B, katalogdan tayyorlov masteri kartasi tanlangan. Worker va ombor ma’lumoti mavjud.

**Dalil**  
Turi bo‘yicha _reload qo‘shimcha responsibilities GET kutadi. B uchun middleware bu yo‘lni tanimaydi va handler ham aynan admin.access so‘raydi. canUseAdminComponents bu yerda backenddagi guard bilan teng emas. Yuklash xatosi karta holatiga tushadi.

**Qaror zanjiri**  
[X347](../end-to-end/17.md#x347)  
`GET /v1/mobile/admin/preparation/responsibilities`  
ERP `src/http/handlers/preparation_parts/formula_variant_rename.rs:253 preparation::responsibilities_list`  
V2 `lib/src/core/api/preparation/mobile_api_preparation.dart:900 (manzil 910) preparationResponsibilities`  
UI `lib/src/features/directory/presentation/worker/worker_actions.dart:108`  
Qo‘shimcha manbalar · `lib/src/features/directory/presentation/users/directory_actions.dart:257–261` · `lib/src/features/directory/presentation/worker/worker_actions.dart:108–147 _loadAssignedResponsibilities, _reload` · `src/http/handlers/preparation.rs:78–94 authorize_admin` · `src/http/router/mobile/brigader.rs:80–159`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`presp` · Responsibility key normallashuvi va yaqin ombor tahriri. Brigader → master detali uchun to‘liq test aniqlanmadi. [Testlar ro‘yxati](../test-coverage/README.md#presp)
- ERP · `src/http/admin_route_tests/brigader_permissions.rs:147` brigader_cannot_escalate_its_fixed_role_or_enter_unlisted_admin_pages · `src/core/preparation_tests.rs:3` preparation_material_responsibility_keys_are_trimmed_and_bounded
- V2 · `test/admin_worker_detail_screen_test.dart:230` admin manages warehouses from a qolipchi profile
- Keltirilgan testlar yaqin holatlarni tekshiradi. Brigader tayyorlov masteri kartasini ochib, mas’ul materiallarni o‘qishi bevosita qamralgani tasdiqlanmadi.

**Kutilgan tekshiruv**  
B da boshqa xodim kartasi yuklanishi va T kartasida alohida javobni tekshiring. D da T mas’uliyatlarini olish, ruxsatsiz yozuvni rad etish saqlansin. [Given / When / Then](../missing-scenarios/README.md#pm-026).

## PM-027

### Bichimni muzlatishdagi occupied cheklovi

**P3 · UI yoki holat cheklovi · Yuqori ishonch · C, K**

**Sharoit**  
T, o‘z jamoasining active bichimi, mos revision. Bir holatda occupied va eski formulasiz ish, boshqasida formula bor.

**Dalil**  
V2 active uchun freeze ko‘rsatadi. DB team lock ostida occupied va formula holatini baholaydi. Eski band bichimda conflict qaytishi mumkin. Bu rol identifikatori nomuvofiqligi emas.

**Qaror zanjiri**  
[X381](../end-to-end/19.md#x381)  
`POST /v1/mobile/preparation/cutting/work-map/{id}/control`  
ERP `src/http/handlers/preparation/cutting_work.rs:146 preparation::control_cutting_job`  
V2 `lib/src/core/api/preparation/mobile_api_preparation_cutting.dart:115 preparationControlCutting`  
UI `lib/src/features/preparation/presentation/preparation_work_map_screen.dart:477`  
Qo‘shimcha manbalar · `lib/src/features/preparation/presentation/preparation_work_map_screen.dart:404–422,477` · `src/db/postgres_preparation/cutting_work.rs:780–814 control_cutting_job`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`pcut` · Master reja, ishchi va navbat. Har command uchun boshqa owner, stale, head va releaseRequested juft tekshiruvi zarur. [Testlar ro‘yxati](../test-coverage/README.md#pcut)
- ERP · `src/http/admin_route_tests/preparation_orders.rs:303` preparation_cutting_handoff_serializes_claims_and_records_actual_rolls · `src/core/preparation_parts/cutting_work.rs:546` rezka_layout_is_saved_without_lane_confirmation_and_selects_the_machine
- V2 · `test/preparation_cutting_edit_screen_test.dart:18` master edits the saved plan in place and running rolls stay read-only · `test/preparation_cutting_work_screen_test.dart:28` a worker opens Rezka from their assigned workspace

**Kutilgan tekshiruv**  
Bo‘sh active, band formulali va band eski bichimni alohida tekshiring. Stale revision yozmasin. Kutilgan state konflikti 403 sifatida tasniflanmasin. [Given / When / Then](../missing-scenarios/README.md#pm-027).

## PM-028

### Bo‘yoqchi workspace, qaytimlarni o‘qish va yakunlash

**P2 · Tasdiqlangan nuqson · Yuqori ishonch · A, C, E, G, H, I, J, M**

**Sharoit**  
Y custom faqat boyoqchi.access bilan kiradi. To‘liq paketga returned_paint.request.read ham kiradi.

**Dalil**  
Home va Astatka route ochiladi. Ro‘yxat uchun getpaint zarur. Xuddi shu read kodi waiting_for_boyoqchi_input yozuvini yakunlashda ishlatiladi. Rasm va yuborish uchun sendpaint alohida. Read bilan yakunlashning biznes talabi aniq emas.

**Qaror zanjiri**  
[X428](../end-to-end/22.md#x428) · [X429](../end-to-end/22.md#x429) · [X430](../end-to-end/22.md#x430) · [X431](../end-to-end/22.md#x431) · [X432](../end-to-end/22.md#x432) · [X433](../end-to-end/22.md#x433) · [X434](../end-to-end/22.md#x434)  
`GET /v1/mobile/returned-paint/requests`  
ERP `src/http/handlers/returned_paint.rs:38 returned_paint::requests`  
V2 `lib/src/core/api/boyoqchi/mobile_api_boyoqchi.dart:249 (manzil 265) boyoqchiReturnedPaintRequests`  
UI `lib/src/features/boyoqchi/presentation/boyoqchi_home_screen_widgets_part_01.dart:31 • lib/src/features/boyoqchi/presentation/boyoqchi_astatka_screen.dart:35`  
Qo‘shimcha manbalar · `lib/src/features/boyoqchi/presentation/boyoqchi_home_screen_widgets_part_01.dart:29–46 _load` · `lib/src/features/boyoqchi/presentation/boyoqchi_astatka_screen.dart:67` · `src/http/handlers/returned_paint.rs:38–111,164–213`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`ink` · A va Y standart, boshqa reader, image-only va Bosma. Model/draft testlari Y custom read yo‘qligini isbotlamaydi. [Testlar ro‘yxati](../test-coverage/README.md#ink)
- ERP · `src/http/admin_route_tests/boyoqchi_returned_paint.rs:58` aparatchi_sends_returned_paint_and_only_boyoqchi_can_read_it · `src/http/admin_route_tests/boyoqchi_returned_paint.rs:4` boyoqchi_is_independent_system_role_with_80_login_code
- V2 · `test/returned_paint_models_test.dart:6` returned paint rejects display name as apparatus identity · `test/returned_paint_models_test.dart:22` returned paint keeps rasxot and astatka values separate

**Kutilgan tekshiruv**  
Y + paint bilan login, list va xatoni tekshiring. getpaint qo‘shilganda ro‘yxat va waiting amalini, begona rasm hamda allaqachon yakunlangan requestni alohida sinang. [Given / When / Then](../missing-scenarios/README.md#pm-028).

## PM-029

### Kunlik chiqindi uchun Flutter va ERP testlari bir-biriga zid

**P1 · Tasdiqlangan nuqson · Yuqori ishonch · A, C, F, H**

**Sharoit**  
I, real profilga mos bo‘sh capabilities va jamoa. T va A + qr nazorat rollari.

**Dalil**  
RouteAccess va PreparationWorkerDrawer I uchun workerDailyWaste ni ochadi. Flutter testi muvaffaqiyatli metr javobini mock qiladi. Server daily handlerida I tarmog‘i bor, undan oldingi middleware GET ni o‘tkazmaydi. Rust testi ham I va T uchun 403 kutadi. V2 testidagi ortiqcha qr real I grantiga teng emas, I route bunga tayanmaydi.

**Qaror zanjiri**  
[X453](../end-to-end/25.md#x453)  
`GET /v1/mobile/waste/daily`  
ERP `src/http/handlers/waste.rs:252 waste::daily`  
V2 `lib/src/core/api/waste/mobile_api_waste.dart:255 workerDailyWaste`  
UI `lib/src/features/waste/presentation/worker_daily_waste_screen.dart:36`  
Qo‘shimcha manbalar · `lib/src/app/access/route_access.dart:25–35,54–62 RouteAccess.allows` · `lib/src/features/preparation/presentation/preparation_navigation.dart:14–24,61–81` · `lib/src/features/waste/presentation/worker_daily_waste_screen.dart:35` · `lib/src/core/api/waste/mobile_api_waste.dart:254–257,395–410 _wasteRequest` · `src/http/router/mobile/brigader.rs:28–37,54–69` · `src/http/handlers/waste.rs:252–296 daily` · `src/http/admin_route_tests/preparation_orders.rs:701–703` · `test/worker_daily_waste_screen_test.dart:18–45`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`wdaily` · ERP src/http/admin_route_tests/preparation_orders.rs:701–703 I va T uchun 403 kutadi. V2 A kg va I metrni mock 200 bilan kutadi. Qaysi qaror biznes talabi ekanligi noma’lum. [Testlar ro‘yxati](../test-coverage/README.md#wdaily)
- ERP · `src/http/admin_route_tests/preparation_orders.rs:303` preparation_cutting_handoff_serializes_claims_and_records_actual_rolls · `src/http/router/mobile/brigader.rs:182` preparation_worker_history_is_read_only_and_separate_from_master_history
- V2 · `test/worker_daily_waste_screen_test.dart:22` daily waste for ${role.name}
- src/http/admin_route_tests/preparation_orders.rs:701–703 da ERP ishchi va master uchun 403 kutadi. V2 soxta javob bilan ekranni sinaydi.

**Kutilgan tekshiruv**  
Bitta qaror tasdiqlangach, bo‘sh grantli I uchun drawer, GET va V2 natijasi aynan shu qarorga mos kelsin. A da o‘z kg, T da joriy 403 va boshqa ishchining natijalari yopiq qolishini tekshiring. [Given / When / Then](../missing-scenarios/README.md#pm-029).

## PM-030

### Tarozi route ochilishi RPS va oddiy kirimga teng emas

**P2 · Ehtimoliy muammo · Yuqori ishonch · A, C, E, G, H, I**

**Sharoit**  
Faqat gscale.catalog.read yoki gscale.print bilan dashboard ochilgan. T uchun qo‘shimcha prep mavjud.

**Dalil**  
Route uchta koddan birini oladi. OperatorDashboardPage ayrim transportlarda ishga tushishi bilan batch state so‘raydi. Bu rps.batch.manage talab qiladi. T simple receipt esa prep va print bilan cheklangan. Transport va ombor tanlovi natijaga ta’sir qiladi.

**Qaror zanjiri**  
[X435](../end-to-end/23.md#x435) · [X439](../end-to-end/23.md#x439) · [X441](../end-to-end/23.md#x441) · [X443](../end-to-end/23.md#x443)  
`GET /v1/mobile/rps/batch/state`  
ERP `src/http/handlers/rps_batch.rs:47 rps_batch::state`  
V2 `lib/src/core/api/gscale/mobile_api_gscale_declarations_part_01.dart:119 (manzil 122) gscaleRpsBatchState`  
UI `lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_01.dart:556`  
Qo‘shimcha manbalar · `lib/src/features/gscale/gscale_mobile_app__OperatorDashboardPageState_methods_01.dart:149` · `src/http/handlers/rps_batch.rs:20–80,330–394` · `src/http/handlers/preparation.rs:417–434 gscale_simple_receipt`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`rp` · Active batch, owner, stale, duplicate, confirm va payload. RPS-only, scale-only va print-only ajratilgan juftlik kerak. [Testlar ro‘yxati](../test-coverage/README.md#rp)
- ERP · `src/http/gscale_route_tests/rps_batch.rs:156` material_taminotchi_updates_active_batch_context_in_place · `src/http/gscale_route_tests/rps_batch.rs:18` tayyorlov_batch_accepts_other_warehouse_but_rejects_missing_destination
- V2 · `test/gscale_batch_endpoints_test.dart:53` batch changes retain their payloads and print decodes a receipt · `test/gscale_batch_endpoints_test.dart:77` the server detail takes precedence and the fallback names the action

**Kutilgan tekshiruv**  
scale-only, print-only va rps-only holatlarida katalog va state so‘rovlarini ajrating. T da assigned ombor, mos kg, tare va boshqa owner batchi tekshirilsin. [Given / When / Then](../missing-scenarios/README.md#pm-030).

## PM-031

### Ishlab chiqarish QR lookup va ombor doirasi

**P1 · Biznes talabi ochiq · Yuqori ishonch · B, D, F, K**

**Sharoit**  
Ishlab chiqarish bilan tutash stock entry QR. L va boshqa faol principal, bir xil barcode yoki EPC.

**Dalil**  
V2 stock lookup werka.access bilan ochiladi. Handler session va middleware dan so‘ng lookup portiga barcode va limit uzatadi. Principal yoki assigned warehouse argumenti yo‘q. Boshqa roldagi haqiqiy ma’lumot ochilgani tekshirilmagan.

**Qaror zanjiri**  
[X452](../end-to-end/24.md#x452)  
`GET /v1/mobile/stock-entry/lookup`  
ERP `src/http/handlers/stock_entry.rs:11 stock_entry::lookup`  
V2 `lib/src/core/api/werka/mobile_api_werka_MobileApiWerka_methods_01.dart:40 (manzil 46) werkaStockEntryLookup`  
UI `lib/src/features/werka/presentation/werka_stock_entry_lookup_screen_models_part_01.dart:40`  
Qo‘shimcha manbalar · `src/http/handlers/stock_entry.rs:11–49 lookup` · `lib/src/app/access/route_access.dart:94–120`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`stk` · Invalid barcode, mavjud/not found, source tanlovi. Ishlab chiqarish actorida werka.access yo‘q holatga maxsus test kerak. [Testlar ro‘yxati](../test-coverage/README.md#stk)
- ERP · `src/http/stock_entry_route_tests.rs:35` stock_entry_lookup_requires_barcode_like_go · `src/http/stock_entry_route_tests.rs:18` stock_entry_lookup_rejects_wrong_method_like_go
- V2 · `test/werka_stock_entry_lookup_test.dart:15` QR result submit preserves stock entry source metadata · `test/werka_stock_entry_lookup_test.dart:64` QR result submit falls back to scanned barcode for source

**Kutilgan tekshiruv**  
Bir ombor va boshqa ombordagi nazorat yozuvlari uchun kerakli natija tarkibini tasdiqlang. ID shakli xato bo‘lsa ham, ruxsatli rol bo‘lmasa ham kutilgan qarorni alohida tekshiring. [Given / When / Then](../missing-scenarios/README.md#pm-031).

## PM-032

### Rezka master chiqindi qutisi oynasiga kiradi, GET rad etiladi

**P1 · Tasdiqlangan nuqson · Yuqori ishonch · A, C, F, K**

**Sharoit**  
R, rezka.master.access va queue.read/manage bor. Cut faol, biriktirilgan, tanlangan tab orderlar tabi emas.

**Dalil**  
V2 _workerSelectedApparatus orqali WasteOperatorAction ko‘rsatadi. activeWasteBin so‘rovi R uchun yopiq. operator_capability R ni biladi, rezka middleware ro‘yxatida waste yo‘li yo‘q. Yozuvlar oldingi o‘qishdan keyin keladi.

**Qaror zanjiri**  
[X455](../end-to-end/25.md#x455) · [X456](../end-to-end/25.md#x456)  
`GET /v1/mobile/waste/bins/active`  
ERP `src/http/handlers/waste.rs:334 waste::active`  
V2 `lib/src/core/api/waste/mobile_api_waste.dart:280 activeWasteBin`  
UI `lib/src/features/waste/presentation/waste_operator_screen.dart:150`  
Qo‘shimcha manbalar · `lib/src/features/production/presentation/orders/production_orders_state.dart:449,510,994–1010 _workerSelectedApparatus` · `lib/src/features/waste/presentation/waste_operator_screen.dart:150` · `src/http/handlers/waste.rs:208–250,334–367 operator_capability` · `src/http/router/mobile/rezka_master.rs:28–140 allows`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`wop` · T, H, operatorning biriktirilmagan apparati, qabulchi flagi. R yopiq middleware va A faqat qr bo‘yicha maxsus juftlik topilmadi. [Testlar ro‘yxati](../test-coverage/README.md#wop)
- ERP · `tests/metalayzer_role.rs:280` waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus · `tests/waste_bin_options.rs:119` receiver_can_configure_bins_with_apparatuses_and_no_operator_selection
- V2 · `test/waste_bins_test.dart:90` the API does not request operator options without a token and passes QR denial through · `test/waste_bins_test.dart:73` the waste receiver has its own capability-gated system workspace
- Operator uchun umumiy guard va API misollari bor. Aynan rezka master faol Cut da shu so‘rovni bajarishi ikkala tomonda birga sinalgani tasdiqlanmadi.

**Kutilgan tekshiruv**  
R bilan faol Cutda tugma va GET natijasini juftlang. A + qr uchun o‘qish, A + qm bilan tegishli yozish va assigned bo‘lmagan targetga rad alohida qolsin. [Given / When / Then](../missing-scenarios/README.md#pm-032).

## PM-033

### Read-only operatorning chiqindi qutisi yozuvlari

**P2 · Ehtimoliy muammo · Yuqori ishonch · A, C, G, H, I, K**

**Sharoit**  
A + qr, assigned va mos bo‘sh quti. qm yo‘q. Yoki A + qm bo‘lib qr yo‘q.

**Dalil**  
GET active uchun qr, assign, submit va reconcile uchun qm. Client boshqaruvlari quti holati va tanlovga tayanadi. Faqat qm bo‘lsa yozishdan avvalgi o‘qish yopilishi mumkin.

**Qaror zanjiri**  
[X462](../end-to-end/25.md#x462) · [X463](../end-to-end/25.md#x463) · [X464](../end-to-end/25.md#x464) · [X465](../end-to-end/25.md#x465)  
`POST /v1/mobile/waste/bins/assign`  
ERP `src/http/handlers/waste.rs:501 waste::assign`  
V2 `lib/src/core/api/waste/mobile_api_waste.dart:326 assignWasteBin`  
UI `lib/src/features/waste/presentation/waste_operator_screen.dart:174`  
Qo‘shimcha manbalar · `lib/src/features/waste/presentation/waste_operator_screen.dart:150` · `src/http/handlers/waste.rs:208–250,501–543 operator_capability, assign`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`wop` · T, H, operatorning biriktirilmagan apparati, qabulchi flagi. R yopiq middleware va A faqat qr bo‘yicha maxsus juftlik topilmadi. [Testlar ro‘yxati](../test-coverage/README.md#wop)
- ERP · `tests/metalayzer_role.rs:280` waste_routes_require_native_receiver_and_scope_operators_to_assigned_apparatus · `tests/waste_bin_options.rs:119` receiver_can_configure_bins_with_apparatuses_and_no_operator_selection
- V2 · `test/waste_bins_test.dart:90` the API does not request operator options without a token and passes QR denial through · `test/waste_bins_test.dart:73` the waste receiver has its own capability-gated system workspace

**Kutilgan tekshiruv**  
qr, qm va ikkalasida bir xil quti bilan read va write natijasini yozing. Begona apparat, noto‘g‘ri tara yoki takroriy cycle rad etilsin. [Given / When / Then](../missing-scenarios/README.md#pm-033).

## PM-034

### Order tafsilotidagi qolip QR ni brigader qayta chopa olmaydi

**P2 · Tasdiqlangan nuqson · Yuqori ishonch · A, C, D, F, L, M**

**Sharoit**  
B, ochiq ishlab chiqarish orderi, biriktirilgan qolip va yaroqli printer tanlovi. M va S taqqoslanadi.

**Dalil**  
B shared GET bilan ro‘yxatni oladi. Qolipga long press qilinganda reprint callback faqat M va S ga null. API code-qr/print ga POST qiladi. B ning qolip allowlisti GET bilan cheklangan. To‘liq qolip moduliga kirish mold talab qiladi.

**Qaror zanjiri**  
[X471](../end-to-end/26.md#x471) · [X473](../end-to-end/26.md#x473) · [X474](../end-to-end/26.md#x474) · [X475](../end-to-end/26.md#x475) · [X484](../end-to-end/26.md#x484) · [X521](../end-to-end/29.md#x521) · [X522](../end-to-end/29.md#x522) · [X523](../end-to-end/29.md#x523) · [X524](../end-to-end/29.md#x524) · [X534](../end-to-end/29.md#x534)  
`POST /v1/mobile/qolip/code-qr/print`  
ERP `src/http/handlers/qolip_print_scan.rs:195 qolip::code_qr_print`  
V2 `lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart:162 (manzil 202) qolipPrintCodeQr`  
UI `lib/src/features/production/presentation/orders/detail/detail_material_widgets.dart:1454–1483`  
Qo‘shimcha manbalar · `lib/src/features/production/presentation/orders/detail/read_only_sheet.dart:1083–1118 _loadAttachedQolips` · `lib/src/features/production/presentation/orders/detail/detail_material_widgets.dart:1315–1319,1418–1483 _showAttachedQolipQrSheet, _reprintAttachedQolipCodeQr` · `src/http/router/mobile/brigader.rs:141–159 allows`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`qqr` · Forbidden block, legacy code, offline tayyorlash va uyani ajratish. M istisnosi hamda custom direct print holati alohida. [Testlar ro‘yxati](../test-coverage/README.md#qqr)
- ERP · `src/http/admin_route_tests/qolip_cell_qr.rs:120` qolip_code_qr_print_scan_and_validate_preserve_slash_code · `src/http/admin_route_tests/qolip_cell_qr.rs:8` qolip_cell_qr_print_reuses_same_payload_for_same_cell
- V2 · `test/qolip_cell_qr_flow_test.dart:58` qolip code qr print sends qolip code as stable payload · `test/qolip_cell_qr_flow_test.dart:40` qolip cell qr lookup resolves scanned cell address

**Kutilgan tekshiruv**  
B da GET natijasi, QR menyusi va POST ni bitta holatda tekshiring. Q haqiqiy qolip bilan, M uchun aniq rad hamda S da yashirin tugma qayta tekshirilsin. [Given / When / Then](../missing-scenarios/README.md#pm-034).

## PM-035

### Bo‘sh qolip paddoni uchun qulf va arxiv

**P3 · UI yoki holat cheklovi · Yuqori ishonch · C, K**

**Sharoit**  
Q, o‘z blokida unlocked, archive bo‘lmagan bo‘sh paddon va to‘g‘ri revision.

**Dalil**  
UI tugma holatida bo‘shlik alohida tekshirilmaydi. Transaction tarkibni qayta tekshiradi va lock yoki archive ni to‘xtatadi. Ikkala tomonda rol va asosiy grant mos. Muammo bo‘lsa u holatni ko‘rsatishga tegishli.

**Qaror zanjiri**  
[X510](../end-to-end/28.md#x510) · [X513](../end-to-end/28.md#x513)  
`POST /v1/mobile/qolip/paddons/action`  
ERP `src/http/handlers/qolip/paddons.rs:128 qolip::paddon_action`  
V2 `lib/src/core/api/qolip/mobile_api_qolip_storage.dart:269 qolipPaddonAction`  
UI `lib/src/features/qolip/presentation/qolip_storage_detail.dart:172`  
Qo‘shimcha manbalar · `lib/src/features/qolip/presentation/qolip_storage_detail.dart:202,468–490` · `src/db/postgres_qolip/paddons/actions.rs:177–205 paddon_action`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`qps` · Unrelated role, warehouse, locked, expected_revision, selection va duplicate request. Empty lock/archive uchun UI testi kerak. [Testlar ro‘yxati](../test-coverage/README.md#qps)
- ERP · `src/http/admin_route_tests/qolip_paddon_access.rs:16` qolip_paddon_and_archive_routes_require_authentication · `src/http/admin_route_tests/qolip_paddon_access.rs:29` qolip_paddon_and_archive_routes_deny_unrelated_roles
- V2 · `test/qolip_paddon_long_press_test.dart:84` long press opens the ordinary mold picker after detail loads · `test/qolip_paddon_long_press_test.dart:126` freshly empty pallet requires confirmation before deletion

**Kutilgan tekshiruv**  
Bo‘sh va bitta qolipli paddonlarda javobni taqqoslang. Conflict holatidagi tarkib o‘zgarmasin, boshqa ombor uchun rad alohida sinov bo‘lsin. [Given / When / Then](../missing-scenarios/README.md#pm-035).

## PM-036

### Qolip katalogida material ta’minotchining maxsus print taqiqi

**P2 · Ehtimoliy muammo · O‘rta ishonch · A, C, F, J, L**

**Sharoit**  
M ga custom qolip.manage ham berilgan. Katalogdagi mavjud spec va printer tanlangan deb oling.

**Dalil**  
Route capability katalogni ochishi mumkin. Biriktirilgan order oynasida M reprint callback ololmaydi, umumiy katalogda bir xil cheklov tasdiqlanmadi. Handler M rolini aniq rad etadi. Home va spec owner filtri sabab real ko‘rinish ochiq masala.

**Qaror zanjiri**  
[X533](../end-to-end/29.md#x533)  
`POST /v1/mobile/qolip/code-qr/print`  
ERP `src/http/handlers/qolip_print_scan.rs:195 qolip::code_qr_print`  
V2 `lib/src/core/api/qolip/mobile_api_qolip_MobileApiQolip_methods_04.dart:162 (manzil 202) qolipPrintCodeQr`  
UI `lib/src/features/qolip/presentation/qolip_code_details_sheet.dart:127, lib/src/features/qolip/presentation/qolip_home_screen__QolipAttachSheetState_methods_07.dart:114`  
Qo‘shimcha manbalar · `src/http/handlers/qolip_print_scan.rs:195–214 code_qr_print` · `lib/src/features/qolip/presentation/qolip_code_details_sheet.dart:127` · `lib/src/features/production/presentation/orders/detail/detail_material_widgets.dart:1453–1457`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`qqr` · Forbidden block, legacy code, offline tayyorlash va uyani ajratish. M istisnosi hamda custom direct print holati alohida. [Testlar ro‘yxati](../test-coverage/README.md#qqr)
- ERP · `src/http/admin_route_tests/qolip_cell_qr.rs:120` qolip_code_qr_print_scan_and_validate_preserve_slash_code · `src/http/admin_route_tests/qolip_cell_qr.rs:8` qolip_cell_qr_print_reuses_same_payload_for_same_cell
- V2 · `test/qolip_cell_qr_flow_test.dart:58` qolip code qr print sends qolip code as stable payload · `test/qolip_cell_qr_flow_test.dart:40` qolip cell qr lookup resolves scanned cell address

**Kutilgan tekshiruv**  
M + mold bilan katalog, order tafsiloti va POST ni solishtiring. Q va vakolatli admin yo‘li saqlansin. Boshqa ombordagi kod rad etilsin. [Given / When / Then](../missing-scenarios/README.md#pm-036).

## PM-037

### M guruhini tahrirlash custom paketni almashtirishi mumkin

**P1 · Ehtimoliy muammo · Yuqori ishonch · I, J, L, M**

**Sharoit**  
M native refga custom rol, apparat va kamida bir guruh berilgan. Haqli admin faqat material guruhini o‘zgartiradi.

**Dalil**  
update_material_taminotchi_item_groups oldingi assigned_apparatus ni oladi, role_id ga material_taminotchi ni yozadi. Boshqa UI yo‘lidagi buildMaterialSupplierAssignment joriy roleId ni saqlaydi. Grantlar kamayishi yoki ortishi mumkin. Bu almashuv ataylabmi, noma’lum. V2 404 javobidagina GET role-assignments va PUT orqali mavjud roleId ni saqlab tiklaydi. 403 bu shoxga kirmaydi.

**Qaror zanjiri**  
[X551](../end-to-end/30.md#x551)  
`PUT /v1/mobile/admin/material-taminotchilar/item-groups`  
ERP `src/http/handlers/admin/customers.rs:216 admin::material_taminotchi_item_groups`  
V2 `lib/src/core/api/admin/mobile_api_admin_suppliers_customers_MobileApiAdminSuppliersCustomers_methods_01.dart:236 (manzil 257) adminUpdateMaterialTaminotchiItemGroups`  
UI `lib/src/features/directory/presentation/party/party_detail_screen.dart:101–103, lib/src/features/directory/presentation/party/party_actions.dart:54–99,293–330`  
Qo‘shimcha manbalar · `src/core/admin/service/mutations/material_taminotchilar.rs:96–121 update_material_taminotchi_item_groups` · `src/core/authz/normalize.rs:64–99` · `lib/src/features/directory/presentation/party/party_actions.dart:293–330` · `lib/src/features/directory/logic/role_assignments.dart:62–75` · `lib/src/core/api/admin/mobile_api_admin_suppliers_customers_MobileApiAdminSuppliersCustomers_methods_01.dart:236–294 adminUpdateMaterialTaminotchiItemGroups` · `test/mobile_api_auth_profile_test.dart:114–153`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`people` · Standart M, assignment custom va guruh tahriri alohida. Guruhni tahrirlash custom paketni saqlaydimi degan integratsiya aniqlanmadi. 404 bo‘lganda material guruhi assignment orqali saqlanadi, custom rolning oldingi va keyingi holati tasdiqlanmagan. Material guruhlari, ombor va apparat saqlanishi tekshiriladi. [Testlar ro‘yxati](../test-coverage/README.md#people)
- ERP · `src/http/admin_route_tests/auth_roles.rs:222` admin_creates_material_taminotchi_with_seventy_prefix_code · `src/http/admin_route_tests/users_settings.rs:136` admin_user_list_returns_merged_paged_users_with_role_labels
- V2 · `test/mobile_api_auth_profile_test.dart:114` admin material groups fall back when dedicated endpoint is missing · `test/admin_customer_detail_screen_test_cases_resplit_part_02.dart:5` admin edits material item groups and warehouse scope

**Kutilgan tekshiruv**  
Guruh o‘zgarishidan avvalgi va keyingi roleId, apparat hamda 52 kodni taqqoslang. O‘zgarish faqat explicit rol tanlashda kerakmi, qarorni alohida tasdiqlang. Oddiy M va bo‘sh guruh nazorat bo‘lsin. [Given / When / Then](../missing-scenarios/README.md#pm-037).

## PM-038

### M kartasidagi telefon, kod, guruh va ombor uchun bitta UI sharti yetmaydi

**P2 · Ehtimoliy muammo · Yuqori ishonch · A, C, F, G, I, J**

**Sharoit**  
Katalogda M yozuvi. D custom adm + cr bilan kirgan, cw yoki cc yo‘q. Ombor bo‘limi alohida.

**Dalil**  
AppRouter canManageCustomer uchun admin workspace va !sales tekshiradi. Server telefon va guruh uchun cw, kod uchun cc talab qiladi. Ombor biriktirishda boshqa aw guard, guruh tanlashda cg ham kerak. Bir nechta tarmoq bir kartaga yig‘ilgan.

**Qaror zanjiri**  
[X550](../end-to-end/30.md#x550) · [X552](../end-to-end/30.md#x552) · [X609](../end-to-end/30.md#x609) · [X611](../end-to-end/16.md#x611) · [X615](../end-to-end/16.md#x615) · [X617](../end-to-end/16.md#x617)  
`PUT /v1/mobile/admin/material-taminotchilar/phone`  
ERP `src/http/handlers/admin/customers.rs:165 admin::material_taminotchi_phone`  
V2 `lib/src/core/api/admin/mobile_api_admin_suppliers_customers_MobileApiAdminSuppliersCustomers_methods_01.dart:193 (manzil 200) adminUpdateMaterialTaminotchiPhone`  
UI `lib/src/features/directory/presentation/party/party_detail_screen.dart:101–103, lib/src/features/directory/presentation/party/party_actions.dart:54–99,293–330`  
Qo‘shimcha manbalar · `lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart:466–486 canManageCustomer` · `lib/src/features/directory/presentation/party/party_detail_screen.dart:88–103,193–206,277–296` · `lib/src/features/directory/presentation/party/party_actions.dart:293–330`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`people` · Standart M, assignment custom va guruh tahriri alohida. Guruhni tahrirlash custom paketni saqlaydimi degan integratsiya aniqlanmadi. 404 bo‘lganda material guruhi assignment orqali saqlanadi, custom rolning oldingi va keyingi holati tasdiqlanmagan. Material guruhlari, ombor va apparat saqlanishi tekshiriladi. [Testlar ro‘yxati](../test-coverage/README.md#people)
- ERP · `src/http/admin_route_tests/users_settings.rs:669` admin_material_taminotchi_phone_and_code_management_use_material_routes · `src/http/admin_route_tests/auth_roles.rs:222` admin_creates_material_taminotchi_with_seventy_prefix_code
- V2 · `test/mobile_api_auth_profile_test.dart:114` admin material groups fall back when dedicated endpoint is missing · `test/admin_customer_detail_screen_test_cases_resplit_part_02.dart:5` admin edits material item groups and warehouse scope

**Kutilgan tekshiruv**  
cr bilan o‘qish, cw bilan telefon, cc bilan kodni alohida tekshiring. Har bir kodni bittadan olib tashlang. Boshqa shaxsga guruh yoki ombor yozilmasin. [Given / When / Then](../missing-scenarios/README.md#pm-038).

## PM-039

### Bir nechta mahsulotli orderda Combo uchun alohida create

**P2 · Ehtimoliy muammo · Yuqori ishonch · A, C, E, G, I**

**Sharoit**  
Yangi ko‘p komponentli order, mijoz va mahsulot o‘qilishi mumkin. new yoki pm bor, create yo‘q.

**Dalil**  
_needsComboIdentity orqali saqlash alohida POST yuboradi. ERP aw, pm yoki production.order.create shartidan tashqari catalog.item.create so‘raydi. Oddiy order, tanlangan mijoz va barcha mahsulot qidiruvi bir-biridan farq qiladi.

**Qaror zanjiri**  
[X554](../end-to-end/31.md#x554) · [X604](../end-to-end/31.md#x604) · [X605](../end-to-end/31.md#x605)  
`POST /v1/mobile/admin/combos`  
ERP `src/http/handlers/admin/combos.rs:89 admin::combos`  
V2 `lib/src/core/api/admin/mobile_api_admin_combos.dart:49 (manzil 101) adminSaveProductionCombo`  
UI `lib/src/features/production/presentation/calculator/calculation_actions.dart:15,31–51, lib/src/features/production/presentation/calculator/order_actions.dart:428`  
Qo‘shimcha manbalar · `lib/src/features/production/presentation/calculator/combo.dart:4–41 _needsComboIdentity` · `lib/src/features/production/presentation/calculator/calculation_actions.dart:15–52` · `lib/src/features/production/data/calculate_product_picker_loader.dart:45–74` · `src/http/handlers/admin/combos.rs:89–128 combos`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`combo` · Order va katalog identity, unauthorized va unassigned tooling, workerga yopiq. O‘zi create huquqisiz combo saqlashni solishtirish kerak. [Testlar ro‘yxati](../test-coverage/README.md#combo)
- ERP · `src/http/admin_route_tests/combos.rs:5` combo_routes_reject_unauthorized_and_unassigned_tooling_readers · `src/http/admin_route_tests/combos.rs:30` combo_order_rejects_forged_primary_identity_before_hydration_without_writes
- V2 · `test/admin_orders_list_widget_test.dart:885` combo order details expand below the date card:  · `test/calculate_product_picker_combo_test.dart:39` combo is selectable as a catalog parent but not a child, customer=$customerRef

**Kutilgan tekshiruv**  
Bitta va ikki mahsulotni ayni grantlar bilan taqqoslang. create yo‘qligida combo yaratilmasin, mavjud combo tanlash va oddiy order yo‘li mustaqil tekshirilsin. [Given / When / Then](../missing-scenarios/README.md#pm-039).

## PM-040

### Katalogda yaratish tugmasi va hisoblagichdagi picker bir xil tekshirmaydi

**P2 · Ehtimoliy muammo · Yuqori ishonch · A, C, G, H, I, J, L**

**Sharoit**  
cat va cg bor, create yo‘q. Yana bir profilda faqat create bor. M system va S finished goods alohida.

**Dalil**  
Katalog route cat, create yoki bulk bilan. FAB openItemCreateDialog ni chaqiradi. Kalkulyator picker create tekshiradi. UOM uchun aw yoki cat zarur. Guruh daraxti cg yoki scale, fallback cg. M bo‘lsa POST uchun aniq rad ham bor. Standart M uchun mahsulot katalogiga odatiy kirish tasdiqlanmadi.

**Qaror zanjiri**  
[X555](../end-to-end/31.md#x555) · [X556](../end-to-end/31.md#x556) · [X557](../end-to-end/31.md#x557) · [X562](../end-to-end/31.md#x562) · [X565](../end-to-end/31.md#x565) · [X566](../end-to-end/31.md#x566) · [X606](../end-to-end/31.md#x606) · [X607](../end-to-end/31.md#x607) · [X608](../end-to-end/31.md#x608) · [X610](../end-to-end/31.md#x610)  
`POST /v1/mobile/admin/items`  
ERP `src/http/handlers/admin/customers.rs:281 admin::items`  
V2 `lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_04.dart:330 (manzil 339) adminCreateItem`  
UI `lib/src/features/catalog/presentation/item_creation_actions.dart:113`  
Qo‘shimcha manbalar · `lib/src/features/catalog/presentation/item_catalog_screen.dart:126–150` · `lib/src/features/catalog/presentation/item_creation_actions.dart:12–34` · `lib/src/features/production/presentation/calculator/calculation_actions.dart:15–84` · `src/http/handlers/admin/customers.rs:281–345 items`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`icat` · Cover, finished goods, group parent, selection, bulk. M va faqat catalog.item.read uchun dialog va endpoint parity to‘liq emas. Cover upload permission va payload testi mavjud. [Testlar ro‘yxati](../test-coverage/README.md#icat)
- ERP · `src/http/admin_route_tests/suppliers_customers.rs:209` admin_finished_product_search_includes_combos_before_pagination_when_requested · `src/http/admin_route_tests/suppliers_customers.rs:4` item_cover_upload_checks_permissions_and_payload
- V2 · `test/admin_item_create_screen_test_cases_resplit_part_01.dart:5` duplicate item create shows temporary top notice · `test/admin_item_detail_screen_test.dart:35` shows full item details and edits name and code

**Kutilgan tekshiruv**  
Ikkala joydan picker va saqlashni tekshiring. bulk, cat, create kodlarini mustaqil almashtiring. M GScale items va S tayyor mahsulot chegarasi o‘zgarmasin. [Given / When / Then](../missing-scenarios/README.md#pm-040).

## PM-041

### Muqova almashtirishda brigader va admin.access turlicha

**P2 · Biznes talabi ochiq · Yuqori ishonch · B, D, F**

**Sharoit**  
B, adminItemDetail ochiq, haqiqiy mahsulot, test rejimi o‘chiq, kichik rasm.

**Dalil**  
_canReplaceCover aynan admin.access so‘raydi. Endpoint esa umumiy admin workspace yordamchisi bilan ishlaydi. B uchun items prefix ochiq, boshqa detal amallari uchun ham shu yordamchi bor. Rasmni tahrirlash admin bilan ataylab cheklanganmi, noma’lum.

**Qaror zanjiri**  
[X563](../end-to-end/31.md#x563)  
`PUT /v1/mobile/admin/items/image`  
ERP `src/http/handlers/admin/items.rs:12 admin::replace_item_cover`  
V2 `lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_05.dart:5 (manzil 25) adminReplaceItemCover`  
UI `lib/src/features/admin/presentation/admin_item_detail_screen_cover_edit.dart:78`  
Qo‘shimcha manbalar · `lib/src/features/admin/presentation/admin_item_detail_screen_cover_edit.dart:6–16 _canReplaceCover` · `src/http/handlers/admin/items.rs:12–34 replace_item_cover` · `src/http/router/mobile/brigader.rs:108–126`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`icat` · Cover, finished goods, group parent, selection, bulk. M va faqat catalog.item.read uchun dialog va endpoint parity to‘liq emas. Cover upload permission va payload testi mavjud. [Testlar ro‘yxati](../test-coverage/README.md#icat)
- ERP · `src/http/admin_route_tests/suppliers_customers.rs:4` item_cover_upload_checks_permissions_and_payload · `src/http/admin_route_tests/suppliers_customers.rs:165` admin_customers_and_items_read_like_go
- V2 · `test/admin_item_detail_screen_test.dart:35` shows full item details and edits name and code · `test/admin_item_detail_screen_test.dart:137` changes item group and refreshes finished goods state

**Kutilgan tekshiruv**  
B va D da cover UI hamda server qarorini, 6 MiB chegarasi va oddiy katalog ko‘rishni alohida tekshiring. B ga umumiy admin kodi berilmasin. [Given / When / Then](../missing-scenarios/README.md#pm-041).

## PM-042

### Settings read bilan saqlash taklifi

**P2 · Tasdiqlangan nuqson · Yuqori ishonch · A, C, G, H, I**

**Sharoit**  
D yoki A profilida faqat admin.settings.read. Sozlamalar yuklangan, formadagi qiymat o‘zgargan.

**Dalil**  
Save bandlikka qaraydi. _save avval GET, keyin PUT chaqiradi. Ikkinchisi admin.settings.manage kutadi. Manage-only uchun ham route va oldingi GET yopiq bo‘lishi mumkin.

**Qaror zanjiri**  
[X571](../end-to-end/32.md#x571)  
`PUT /v1/mobile/admin/settings`  
ERP `src/http/handlers/admin/suppliers.rs:3 admin::settings`  
V2 `lib/src/core/api/admin/mobile_api_admin_settings_monitor_declarations_part_02.dart:19 updateAdminSettings`  
UI `lib/src/features/admin/presentation/admin_settings_screen.dart:65`  
Qo‘shimcha manbalar · `lib/src/features/admin/presentation/admin_settings_screen.dart:36,51–74,141–154,235 _save` · `src/http/handlers/admin/suppliers.rs:3–46 settings`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`cfg` · Yaqin rol va route testlari. Faqat settings.read bo‘lganda Save ni turli tomonda tekshiruvchi test topilmadi. Settings read va write JSON testi ham bor. [Testlar ro‘yxati](../test-coverage/README.md#cfg)
- ERP · `src/http/admin_route_tests/auth_roles.rs:60` admin_capabilities_returns_role_builder_catalog · `src/http/admin_route_tests/brigader_permissions.rs:147` brigader_cannot_escalate_its_fixed_role_or_enter_unlisted_admin_pages
- V2 · `test/admin_roles_screen_test_helpers_part_01.dart:25` admin role screen loads roles and saves a custom role · `test/mobile_json_endpoints_test.dart:111` read and write settings retain typed responses and do not swallow bad JSON

**Kutilgan tekshiruv**  
sr bilan read saqlansin, yozuv o‘zgarmasin. sr + sw bilan tegishli yozuv saqlansin. sw-only profilning route va PUT qarorlari alohida yozilsin. [Given / When / Then](../missing-scenarios/README.md#pm-042).

## PM-043

### Standart bo‘yoqchida apparat nomlari manbasi rad etiladi

**P3 · Tasdiqlangan nuqson · Yuqori ishonch · A, F, H**

**Sharoit**  
Standart Y, boyoqchi.access va returned_paint.request.read. Nomga muhtoj qaytim mavjud.

**Dalil**  
initState apparat katalogini shartsiz so‘raydi. authorize_apparatus dagi yetti koddan hech biri bu paketda yo‘q. catch umumiy ro‘yxatni ochiq qoldiradi va canonical label topilmasa chiziq ko‘rinadi. Asosiy qaytim GET ishlashi mumkin.

**Qaror zanjiri**  
[X577](../end-to-end/22.md#x577)  
`GET /v1/mobile/admin/apparatus`  
ERP `src/http/handlers/admin/system/apparatus.rs:62 admin::apparatus`  
V2 `lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart:373 (manzil 391) adminApparatus`  
UI `lib/src/features/boyoqchi/presentation/boyoqchi_home_screen_widgets_part_01.dart:15–31,44–49`  
Qo‘shimcha manbalar · `lib/src/features/boyoqchi/presentation/boyoqchi_home_screen_widgets_part_01.dart:15–31,44–49 _loadApparatusCatalog` · `src/http/handlers/admin/system/apparatus.rs:62–85,193–211 authorize_apparatus`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`paintlabels` · Login, returned-paint va route nazorati. Boyoqchi + admin/apparatus javobiga bevosita test aniqlanmadi. [Testlar ro‘yxati](../test-coverage/README.md#paintlabels)
- ERP · `src/http/admin_route_tests/boyoqchi_returned_paint.rs:4` boyoqchi_is_independent_system_role_with_80_login_code · `src/http/admin_route_tests/warehouses_groups.rs:194` admin_apparatus_options_and_metadata_validation_are_enforced
- V2 · `test/app_route_capability_test.dart:275` boyoqchi home is isolated behind boyoqchi access · `test/app_session_capability_test.dart:200` boyoqchi role has its own home route and capabilities

**Kutilgan tekshiruv**  
Y fixtureda ikki GET natijasini ajrating. Ruxsatsiz to‘liq katalog ma’lumotini bermasdan kerakli nom yoki kelishilgan fallback ko‘rsatilishini tekshiring. [Given / When / Then](../missing-scenarios/README.md#pm-043).

## PM-044

### Rezka master uchun live delta uzilishidagi replay

**P2 · Ehtimoliy muammo · O‘rta ishonch · A, F, H**

**Sharoit**  
R, worker delta oqimi. Bir xil epoch, known revision bor va 200 dan kichik revision oralig‘i tushib qolgan.

**Dalil**  
_applyCanonicalLiveDelta ayrim bo‘shliqlarda GET replay chaqiradi. Rezka ro‘yxatida live va sequence bor, replay yo‘q. Klient qayta sinxronlashga urina oladi. R uchun ayni turdagi delta yetkazilishi real oqimda tasdiqlanmadi.

**Qaror zanjiri**  
[X105](../end-to-end/06.md#x105)  
`GET /v1/mobile/admin/production-maps/replay`  
ERP `src/http/handlers/admin/production_maps_parts/part_02.rs:361 admin::production_map_replay`  
V2 `lib/src/core/api/admin/mobile_api_admin_production_map_MobileApiAdminProductionMap_methods_02.dart:635 (manzil 642) adminProductionMapReplay`  
UI `lib/src/features/production/presentation/orders/sync/live_state.dart:446,683–695,758–798 _applyCanonicalLiveDelta, _recoverLiveDeltaGap`  
Qo‘shimcha manbalar · `lib/src/features/production/presentation/orders/sync/live_state.dart:363–370,446,683–695,758–798 _recoverLiveDeltaGap` · `src/http/router/mobile/rezka_master.rs:77–140`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`seq` · Read, reorder va sales chegarasi. Operator hamda maxsus paketlarning har biriga reorder widget sinovi tasdiqlanmadi. [Testlar ro‘yxati](../test-coverage/README.md#seq)
- ERP · `src/http/admin_route_tests/run_capabilities.rs:76` apparatus_queue_read_capability_can_only_read_production_maps · `src/http/admin_route_tests/run_capabilities.rs:175` qolipchi_and_material_taminotchi_can_read_order_sequence_but_not_reorder
- V2 · `test/admin_production_map_sequence_reorder_test_part.dart:20` admin reorder uses server placement: $scenario · `test/admin_production_map_sequence_reorder_test_part.dart:295` sequence move validates replies and sends only an idempotent operation

**Kutilgan tekshiruv**  
R uchun uzluksiz, bitta bo‘shliq va 200 lik chegarani taqqoslang. Rad holatida snapshotdan tiklanish va begona apparat ma’lumotini olmaslik tekshirilsin. [Given / When / Then](../missing-scenarios/README.md#pm-044).

## PM-045

### Biriktirilgan apparatni almashtirishda A paketining taqdiri sahifaga bog‘liq

**P1 · Ehtimoliy muammo · Yuqori ishonch · I, J, L**

**Sharoit**  
Native A ga custom paket va kamida bitta apparat berilgan. Katalogdagi ayni ref va worker ekranidan apparat tanlanadi.

**Dalil**  
ApparatusAssignmentCard chaqiradigan buildAparatchiAssignment doim roleId aparatchi yozadi. Worker settings joriy assignment rolini saqlaydi. M kartasida ham joriy roleId saqlanadi. Bir xil refga ikki UI mavjudligi va custom reset talabi aniqlashtirilishi kerak.

**Qaror zanjiri**  
[X598](../end-to-end/30.md#x598)  
`PUT /v1/mobile/admin/role-assignments`  
ERP `src/http/handlers/admin/system/roles.rs:59 admin::role_assignments`  
V2 `lib/src/core/api/admin/mobile_api_admin_users_workers_MobileApiAdminUsersWorkers_methods_02.dart:359 (manzil 401) adminUpsertRoleAssignment`  
UI `lib/src/features/directory/presentation/widgets/apparatus_assignment_card.dart:94–129, lib/src/features/directory/logic/role_assignments.dart:50–75`  
Qo‘shimcha manbalar · `lib/src/features/directory/logic/role_assignments.dart:50–75 buildAparatchiAssignment, buildMaterialSupplierAssignment` · `lib/src/features/directory/presentation/widgets/apparatus_assignment_card.dart:115–126` · `lib/src/features/admin/presentation/admin_worker_settings_screen__AdminWorkerSettingsScreenState_methods_01.dart:189–207`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`rolemap` · Assignment custom role, login va brigader subset. V2 rol saqlash mock. Bir xil end-to-end fixture ko‘rsatilmagan. [Testlar ro‘yxati](../test-coverage/README.md#rolemap)
- ERP · `src/http/admin_route_tests/auth_roles.rs:199` admin_rejects_material_system_role_on_customer_directory_ref · `src/http/admin_route_tests/auth_roles.rs:382` admin_role_assignment_limits_runtime_capabilities
- V2 · `test/admin_roles_screen_test_helpers_part_01.dart:106` admin role assignments save selected user role · `test/admin_roles_screen_test_helpers_part_01.dart:216` admin role assignments save selected system user role

**Kutilgan tekshiruv**  
A custom dagi 52 kodni ikkala tahrirdan oldin va keyin taqqoslang. Faqat apparatni almashtirish rolni almashtirishga rozilikmi, aniqlang. Assignment yo‘q yangi A nazorat holati bo‘lsin. [Given / When / Then](../missing-scenarios/README.md#pm-045).

## PM-046

### Xodim katalogida pr yoki cr route va serverdagi ikkala kod talabi

**P2 · Ehtimoliy muammo · Yuqori ishonch · A, C, G, H, I**

**Sharoit**  
pr yoki cr dan faqat bittasi mavjud, S emas. Directory ichida ishlab chiqarish xodim turini tanlash mumkin deb oling.

**Dalil**  
adminSuppliers OR bilan ochiladi. user_list S bo‘lmagan actor uchun pr va cr kodlarini ketma-ket tekshiradi. Workers alohida aw, assignments esa rr so‘raydi. Qaysi tur UI da ochiqligi alohida hisobga olinishi kerak.

**Qaror zanjiri**  
[X544](../end-to-end/30.md#x544) · [X600](../end-to-end/30.md#x600) · [X601](../end-to-end/30.md#x601)  
`GET /v1/mobile/admin/users/list`  
ERP `src/http/handlers/admin/suppliers.rs:128 admin::user_list`  
V2 `lib/src/core/api/admin/mobile_api_admin_users_list.dart:4 (manzil 117) adminUserList`  
UI `lib/src/features/directory/data/user_directory_repository.dart:10–23`  
Qo‘shimcha manbalar · `lib/src/features/directory/data/user_directory_repository.dart:10–46 loadDirectoryWorkers, loadDirectoryAssignments` · `src/http/handlers/admin/suppliers.rs:128–169 user_list`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`lookups` · Katalog sahifalari va rolling mock. Bir grant yetishmasa Future.wait rad etilishini ko‘rsatadigan yagona fixture kerak. [Testlar ro‘yxati](../test-coverage/README.md#lookups)
- ERP · `src/http/admin_route_tests/users_settings.rs:136` admin_user_list_returns_merged_paged_users_with_role_labels · `src/http/admin_route_tests/users_settings.rs:591` admin_user_list_filters_material_taminotchi_from_material_directory
- V2 · `test/admin_roles_screen_test_helpers_part_01.dart:25` admin role screen loads roles and saves a custom role · `test/admin_roles_screen_test_helpers_part_01.dart:106` admin role assignments save selected user role

**Kutilgan tekshiruv**  
pr, cr, pr + cr va aw + rr bilan tegishli tur so‘rovlarini yozing. S ga faqat mijoz filtri va ishlab chiqarish turi uchun rad saqlansin. [Given / When / Then](../missing-scenarios/README.md#pm-046).

## PM-047

### Worker detail ichida ishni boshqarish va material amali turlicha

**P2 · Ehtimoliy muammo · O‘rta ishonch · A, C, F, G, I, K, L**

**Sharoit**  
A faqat qr bilan assigned Printda. Alohida R assigned Cutda, B shared worker yo‘lida.

**Dalil**  
Worker detail ayrim panellarni workerMode, assignment yoki interaction bo‘yicha ochadi. Material use A va qm, start delivery va alert alohida role va kodlarni kutadi. Print yoki Laminatsiya bilan R ga tegishli Cutni bitta holat deb olib bo‘lmaydi. Haqiqiy interaction per action tasdiqlanmagan.

**Qaror zanjiri**  
[X139](../end-to-end/07.md#x139) · [X140](../end-to-end/07.md#x140) · [X157](../end-to-end/09.md#x157) · [X158](../end-to-end/09.md#x158) · [X167](../end-to-end/09.md#x167) · [X168](../end-to-end/09.md#x168) · [X178](../end-to-end/10.md#x178) · [X180](../end-to-end/10.md#x180) · [X181](../end-to-end/10.md#x181) · [X184](../end-to-end/10.md#x184) · [X185](../end-to-end/10.md#x185) · [X186](../end-to-end/10.md#x186) · [X187](../end-to-end/10.md#x187) · [X188](../end-to-end/10.md#x188) · [X189](../end-to-end/10.md#x189) · [X190](../end-to-end/10.md#x190) · [X204](../end-to-end/11.md#x204) · [X205](../end-to-end/11.md#x205) · [X207](../end-to-end/11.md#x207) · [X209](../end-to-end/11.md#x209)  
`GET /v1/mobile/worker-material-use`  
ERP `src/http/handlers/admin/production_maps/worker_material_use.rs:18 admin::worker_material_use`  
V2 `lib/src/core/api/admin/mobile_api_worker_material_use.dart:27 (manzil 32) workerMaterialCandidates`  
UI `lib/src/features/production/presentation/orders/detail/detail_widgets.dart:508–527`  
Qo‘shimcha manbalar · `lib/src/features/production/presentation/orders/detail/detail_widgets.dart:508–535` · `lib/src/features/production/presentation/orders/detail/read_only_sheet.dart:1154–1197,3527–3573` · `src/http/router/mobile/rezka_master.rs:59–140`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`use` · Uskuna ruxsati, placement version, scanner va boshqa akkaunt. Role va custom alohida takrorlanmagan. [Testlar ro‘yxati](../test-coverage/README.md#use)
- ERP · `src/db/tests/worker_material_use.rs:36` worker_material_use_rechecks_permission_placement_dimensions_and_commits_atomically
- V2 · `test/worker_material_use_panel_test.dart:50` no button without eligible material, permission=$enabled · `test/worker_material_use_panel_test.dart:71` precomputed material scan: $scenario

**Kutilgan tekshiruv**  
Bir xil grantlar bilan scanRequired, material assignment on yoki off hamda intakeAllowed holatlarini solishtiring. Cutga tegishli bo‘lmagan material intake ko‘rsatilmasin. Mavjud A + qm yo‘li saqlansin. [Given / When / Then](../missing-scenarios/README.md#pm-047).

## PM-048

### Umumiy WIP va tarix menyularida yopiq role ro‘yxatlari

**P2 · Ehtimoliy muammo · O‘rta ishonch · A, C, F, K, L**

**Sharoit**  
Assigned Cutli R uchun opening WIP QR, S uchun bosqich tafsiloti, laminatsiya uchun alohida tarix tugmasi.

**Dalil**  
Bir xil QR yoki order detail oynasidan bir nechta handlerga o‘tiladi. Scope da opening-wip GET borligi opening-wip subpathlariga avtomatik ruxsat bermaydi. QR turi va stage sabab tegishli so‘rovga yetishish noma’lum.

**Qaror zanjiri**  
[X153](../end-to-end/09.md#x153) · [X159](../end-to-end/09.md#x159) · [X193](../end-to-end/10.md#x193)  
`POST /v1/mobile/admin/production-maps/opening-wip/qr/report`  
ERP `src/http/handlers/admin/production_maps/opening_wip.rs:358 admin::production_map_opening_wip_qr_report`  
V2 `lib/src/core/api/admin/mobile_api_admin_opening_wip_declarations_part_02.dart:79 (manzil 114) adminOpeningWipQrReport`  
UI `lib/src/features/production/presentation/orders/wip/wip_scan.dart:40`  
Qo‘shimcha manbalar · `lib/src/features/production/data/progress_qr_lookup.dart:29–35` · `lib/src/features/production/presentation/orders/wip/wip_scan.dart:40` · `src/http/router/mobile/rezka_master.rs:77–140` · `src/http/router/mobile/sales.rs:72–129`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`opening` · Waiting, locked, QR exact, idempotency. Faqat production.map.manage bilan delete to‘liq juftlik emas. [Testlar ro‘yxati](../test-coverage/README.md#opening)
- ERP · `src/http/admin_route_tests/opening_wip.rs:77` opening_wip_qr_report_finds_batch_without_apparatus_or_order · `src/http/admin_route_tests/opening_wip.rs:6` opening_wip_admin_delete_accepts_query_without_body
- V2 · `test/admin_opening_wip_api_test.dart:102` test mode creates idempotently, lists, and prepares every roll QR · `test/admin_opening_wip_api_test.dart:29` serializes the complete Opening WIP roll passport

**Kutilgan tekshiruv**  
Bir xil ko‘rinadigan batchni oddiy progress QR va opening QR sifatida ajrating. Cutdan laminatsiya tarixiga kirishni faqat haqiqiy navigatsiya bo‘lsa ijobiy deb oling. [Given / When / Then](../missing-scenarios/README.md#pm-048).

## PM-049

### Q va R da universal material lookup hamda assignment yo‘li

**P2 · Biznes talabi ochiq · O‘rta ishonch · A, F, G, K, L**

**Sharoit**  
Q inventory ga inv bilan, R progress skanerga rez bilan kiradi. Buyurtma yoki barcode real formatda.

**Dalil**  
Lookup va nomzodlar uchun aw, pm, raw yoki ayrimida qm kerak. R ro‘yxatida barcha raw yo‘llar ochiq emas. Q ga inv yoki mold berilishi materialni biriktirish huquqi emas. Haqiqiy QR dispatch va material tablarining mavjudligi noaniq.

**Qaror zanjiri**  
[X220](../end-to-end/12.md#x220) · [X222](../end-to-end/12.md#x222) · [X223](../end-to-end/12.md#x223) · [X224](../end-to-end/12.md#x224)  
`GET /v1/mobile/admin/raw-material-assignments/lookup`  
ERP `src/http/handlers/admin/production_maps/raw_materials_history.rs:167 admin::raw_material_assignment_lookup`  
V2 `lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_03.dart:166 (manzil 204) adminRawMaterialLookup`  
UI `lib/src/features/material_taminotchi/presentation/widgets/raw_material_order_assignment_section.dart:90`  
Qo‘shimcha manbalar · `lib/src/features/production/data/progress_qr_lookup.dart:29–35` · `lib/src/features/raw_materials/presentation/assignment/assignment_loading_and_scanning.dart:75,269` · `src/http/router/mobile/rezka_master.rs:59–75`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`raw` · Active, groups, pastki scope, width, frozen, duplicate, unlink va stale. Scope bo‘yicha bir-biriga mosligi alohida sinov emas. [Testlar ro‘yxati](../test-coverage/README.md#raw)
- ERP · `src/http/admin_route_tests/raw_materials/assignment_flow.rs:1431` material_taminotchi_raw_material_assignment_rejects_unassigned_item_group · `src/http/admin_route_tests/raw_materials/assignment_flow.rs:5` raw_material_assignment_orders_only_return_active_orders
- V2 · `test/admin_raw_material_api_test.dart:1412` raw material rule and assignment endpoints use backend contract · `test/admin_raw_material_api_test.dart:1632` raw material assignments send order scope

**Kutilgan tekshiruv**  
Faqat inv bilan inventarni o‘qish saqlansin. QR turlari, order turi, assigned Cut va Q uchun faqat qolip bo‘lgan kontekstlar alohida yuborilsin. Yozish huquqi taxmin qilinmasin. [Given / When / Then](../missing-scenarios/README.md#pm-049).

## PM-050

### Yordamchi apparat so‘rovi ochiladigan route dan kengroq grant kutadi

**P2 · Ehtimoliy muammo · Yuqori ishonch · A, C, G, H, I, J, L**

**Sharoit**  
fl-only factory locations, rule-only raw rules va qm-only worker alohida sintetik profil. Nomlangan sahifa shartli ravishda ochilgan.

**Dalil**  
adminApparatus kodi fl, rule, map.read yoki qm ni mustaqil qabul qilmaydi. Factory locations Future.wait da katalog majburiy. Rules da group tree ham kerak. Daily work xatoni ushlaydi, paddon ro‘yxati katalogni kutadi. Bir xil 403 barcha sahifani bir xil to‘xtatmaydi.

**Qaror zanjiri**  
[X575](../end-to-end/04.md#x575) · [X578](../end-to-end/04.md#x578) · [X581](../end-to-end/09.md#x581) · [X582](../end-to-end/13.md#x582) · [X583](../end-to-end/13.md#x583) · [X584](../end-to-end/09.md#x584) · [X585](../end-to-end/12.md#x585) · [X586](../end-to-end/12.md#x586) · [X595](../end-to-end/05.md#x595)  
`GET /v1/mobile/admin/apparatus`  
ERP `src/http/handlers/admin/system/apparatus.rs:62 admin::apparatus`  
V2 `lib/src/core/api/admin/mobile_api_admin_items_MobileApiAdminItems_methods_01.dart:373 (manzil 391) adminApparatus`  
UI `lib/src/features/admin/presentation/admin_factory_locations_screen_widgets_part_01.dart:34–54`  
Qo‘shimcha manbalar · `lib/src/features/admin/presentation/admin_factory_locations_screen_widgets_part_01.dart:34–54` · `lib/src/features/raw_materials/presentation/settings/settings_actions.dart:5–13` · `lib/src/features/shared/presentation/worker_daily_work_screen_state.dart:46–55` · `lib/src/features/paddons/presentation/paddon_list_screen.dart:97–115` · `src/http/handlers/admin/system/apparatus.rs:193–211`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`mach` · Queue reader ko‘radi, yarata olmaydi. Model ID, revision va projection testlari. [Testlar ro‘yxati](../test-coverage/README.md#mach)
- ERP · `src/http/admin_route_tests/apparatus_aasx.rs:14` authenticated_canonical_apparatus_routes_commit_only_through_postgres_service · `src/http/admin_route_tests/warehouses_groups.rs:194` admin_apparatus_options_and_metadata_validation_are_enforced
- V2 · `test/admin_apparatus_master_data_test_cases_resplit_part_01.dart:69` custom apparatus collections CRUD does not mutate canonical apparatus · `test/admin_apparatus_master_data_test_cases_resplit_part_01.dart:5` apparatus master options expose canonical picker values

**Kutilgan tekshiruv**  
Har bir holatni cat yoki qr qo‘shishdan oldin va keyin tekshiring. Factory, xomashyo qoidalari, paddon va jurnal natijalarini bir-biridan ajrating. Assigned bo‘lmagan apparatda ishga ruxsat berilmasin. [Given / When / Then](../missing-scenarios/README.md#pm-050).

## PM-051

### Yangi tayyorlov sarfi ekraniga faol kirish tasdiqlanmagan

**P2 · Biznes talabi ochiq · O‘rta ishonch · B, D, L**

**Sharoit**  
T va prep, mos mas’uliyat, assigned ombor, buyurtma released. Bir holatda yangi sarf, ikkinchisida mavjud pending command.

**Dalil**  
PreparationOrderConsumptionScreen POST yuboradi, test uni bevosita yaratadi. lib ichida shu konstruktorga ishlaydigan navigation chaqiruvi topilmadi. PreparationScreen tasdiqlanmagan buyruqni qayta yuboradi. Yangi amal va retry alohida baholandi.

**Qaror zanjiri**  
[X427](../end-to-end/21.md#x427) · [X619](../end-to-end/21.md#x619)  
`POST /v1/mobile/preparation/consumptions`  
ERP `src/http/handlers/preparation.rs:441 preparation::consumption`  
V2 `lib/src/core/api/preparation/mobile_api_preparation.dart:224 preparationSubmit`  
Qo‘shimcha manbalar · `lib/src/features/preparation/presentation/preparation_order_consumption.dart:3–13,140–183 PreparationOrderConsumptionScreen` · `lib/src/features/preparation/presentation/preparation_screen.dart:45,189–202,360–376 _submit` · `test/preparation_order_consumption_test.dart:28–47` · `src/db/tests/preparation.rs:289,465–490,546–566`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`consume` · FIFO, takroran yozish va eskirgan expected_order_kg Rust fixtureda. V2 testi ekranni bevosita quradi. Faol menyudan birinchi kirish ochiq masala. [Testlar ro‘yxati](../test-coverage/README.md#consume)
- ERP · `src/db/tests/preparation.rs:289` preparation_postgres_partial_fifo_atomic_retry_concurrency_and_scope · `src/db/tests/preparation.rs:1100` preparation_order_scope_ignores_stale_and_unrelated_templates
- V2 · `test/preparation_order_consumption_test.dart:28` order consumption reviews only spendable Seriyo and retries the same command · `test/preparation_test.dart:184` receipt history long press exposes cancellation action

**Kutilgan tekshiruv**  
Sarfni menyudan boshlash talabi va haqiqiy kirish nuqtasini tasdiqlang. Bir xil request takrori ikki yechim yozmasin. Boshqa owner, eskirgan kg va yopiq order rad etilsin. [Given / When / Then](../missing-scenarios/README.md#pm-051).

## PM-052

### Raw assignment sahifasida M va boshqa rollarning dastlabki GET shartlari turlicha

**P2 · Tasdiqlangan nuqson · Yuqori ishonch · A, C, E, F, G, H, I, J, L**

**Sharoit**  
D ga faqat raw_material.assign berilgan, home orqali RawMaterialSettingsScreen ochiladi. M + raw bilan solishtiring.

**Dalil**  
Raw-only profilga adminRawMaterialSettings ochiladi. M uchun supplyOnly tarmog‘i ishlaydi. Qolgan profillarda hatto assignments tabi tanlanganda ham _load bir vaqtning o‘zida apparat, raw rules va group tree chaqiradi. RawMaterialRuleManage hamda cg yoki scale bo‘lmasa sahifa retryga tushadi. T va L da menyuga yetishish alohida shart.

**Qaror zanjiri**  
[X215](../end-to-end/12.md#x215) · [X216](../end-to-end/12.md#x216) · [X226](../end-to-end/12.md#x226) · [X229](../end-to-end/12.md#x229) · [X585](../end-to-end/12.md#x585) · [X586](../end-to-end/12.md#x586)  
`GET /v1/mobile/admin/raw-material-rules`  
ERP `src/http/handlers/admin/production_maps/raw_materials.rs:379 admin::raw_material_rules`  
V2 `lib/src/core/api/admin/mobile_api_admin_raw_materials_MobileApiAdminRawMaterials_methods_01.dart:5 (manzil 11) adminRawMaterialRules`  
UI `lib/src/features/raw_materials/presentation/settings/raw_material_settings_screen.dart:43–50,74–108,121–135, lib/src/features/raw_materials/presentation/settings/settings_actions.dart:5–13`  
Qo‘shimcha manbalar · `lib/src/features/raw_materials/presentation/settings/raw_material_settings_screen.dart:43–50,74–108,121–135 _isMaterialAssignmentMode` · `lib/src/features/raw_materials/logic/material_taminotchi/assignment_scope.dart:5–17 useSupplyLayout` · `lib/src/features/raw_materials/presentation/settings/settings_actions.dart:5–13 _load` · `lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart:378–392`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`materialRules` · Materiallar tartibi va raw qoida bu bir xil permission emas. Rule-only custom alohida kerak. [Testlar ro‘yxati](../test-coverage/README.md#materialrules)
- ERP · `src/http/admin_route_tests/raw_materials/assignment_flow.rs:577` raw_material_routes_assign_and_require_scan_for_queue_start · `src/http/admin_route_tests/calculate_materials.rs:4` calculate_material_sequence_is_admin_only_and_validates_visible_ids
- V2 · `test/admin_raw_material_rules_screen_test_cases_resplit_part_01.dart:32` group save preserves optional canonical material policy · `test/admin_calculate_materials_screen_test.dart:41` shows and edits material density and microns

**Kutilgan tekshiruv**  
D + raw, D + raw + rule + cg, M + raw va bo‘sh guruhli M uchun birinchi uch so‘rovni va ochilgan tabni tekshiring. Assignment yozish huquqi rules yozish huquqiga aylanmasin. [Given / When / Then](../missing-scenarios/README.md#pm-052).

## PM-053

### Paddon javobida ikkita boshqaruv belgisi yo‘q bo‘lsa natija turlicha

**P3 · Biznes talabi ochiq · Yuqori ishonch · C, H, I, K**

**Sharoit**  
Ochiq paddon. can_manage_items va can_unlock navbat bilan yo‘q, null, false yoki true. Yopiq paddon nazorat.

**Dalil**  
AdminPaddonSnapshot.fromJson ning ajratilgan hisobida ochiq paddon va yo‘q yoki null can_manage_items → true, can_unlock → false. Qulflanganda canManageItems har doim false. ERP detailda ikkala maydon ham yuboriladi. Amaldagi server javobi bilan ruxsat oshishi tasdiqlanmadi. Bu fallback mosligi savoli.

**Qaror zanjiri**  
[X243](../end-to-end/13.md#x243) · [X257](../end-to-end/13.md#x257)  
`GET /v1/mobile/admin/production-maps/paddons/detail`  
ERP `src/http/handlers/admin/production_maps/paddons.rs:176 admin::production_map_paddon_detail`  
V2 `lib/src/core/api/admin/mobile_api_paddons.dart:371 adminPaddonDetail`  
UI `lib/src/features/paddons/presentation/detail/paddon_item_actions.dart:9`  
Qo‘shimcha manbalar · `lib/src/core/api/admin/mobile_api_paddons.dart:66–83,111–124 AdminPaddonSnapshot.fromJson` · `lib/src/features/paddons/presentation/detail/paddon_detail_view.dart:11,151–159,269` · `src/http/handlers/admin/production_maps/paddons.rs:176–210 production_map_paddon_detail` · `src/http/handlers/admin/production_maps/paddon_print_lock.rs:16–41 can_unlock_snapshot` · `src/http/admin_route_tests/paddon_unlock.rs:7,119–120` · `test/paddon_unlock_test.dart:198–201`  
Tekshirilgan commitlar · `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` ERP, `ed74dd5c68f6323dffef7c03e2caa32de1453fa9` V2.

**Test dalili**  
`paddon` · Actor, apparat, visibility va delete. src/http/admin_route_tests/active_paddon.rs:158 dagi create dan so‘ng har bir Cut o‘z ro‘yxatini ko‘radi. O‘chirishda tasdiq, bekor qilish va 409 alohida. UI create yoki batch uchun read-only holati alohida tasdiqlanmagan. Create FAB va muvaffaqiyatli javob sinovi mavjud. Snapshotda can_manage_items va can_unlock alohida tekshiriladi. can_unlock yo‘q holat yopiq. Yo‘q can_manage_items uchun alohida assert tasdiqlanmadi. [Testlar ro‘yxati](../test-coverage/README.md#paddon)
- ERP · `src/http/admin_route_tests/paddon_unlock.rs:7` paddon_unlock_permissions_follow_lock_owner_and_the_admin_setting
- V2 · `test/paddon_unlock_test.dart:198` missing unlock permission fails closed

**Kutilgan tekshiruv**  
Hozirgi ERP detail javobida ikkala boolean majburiyligini tekshiring. Legacy javobda maydon kelmasa ochiq paddondagi tahrir tugmasi qanday ishlashi kerakligini kelishib oling. Aniq false va locked holatlari yozishga o‘tmasin. [Given / When / Then](../missing-scenarios/README.md#pm-053).
