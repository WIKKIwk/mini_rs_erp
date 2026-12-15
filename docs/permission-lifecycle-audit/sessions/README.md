# Sessiyalar va ularning muddati

ERP `3419a1200b57a00a8890892e59042d25c9753c58` · V2 `23d3404308e5d666e50a5a6733ccb436229fb366`. [Manbalar](../decision-tables/evidence.md) · [Indeks](../INDEX.md)

[9 mexanizm](../session-inventory.csv) ichida ERP da 1 ta asosiy autentifikatsiya sessiyasi, undan keladigan 2 ta qisqa ticket va 1 ta live aloqa bor. V2 dagi 4 ta mexanizm xotira, saqlangan akkaunt, eski formatni tiklash va qayta kirishni qamraydi. MES ish sessiyasi to‘qqizinchi, mustaqil hayot davri. LMDB va JSON bir abstraksiyaning variantlari. Ularni ikki marta sanamadik.

## Sessiyaning uch soati

| Hodisa | Kuzatilgan oqim |
| --- | --- |
| Login | SessionRecord uchun `created_at=updated_at=now`. `expires_at=now+TTL`. Default 720 soat. Yangi login avvalgi barcha tokenlarni izlab o‘chirmaydi. [E32](../decision-tables/evidence.md#e32) [E35](../decision-tables/evidence.md#e35) [E36](../decision-tables/evidence.md#e36) |
| Oddiy API | `get` digest orqali avval RAM, keyin store. Har ikkisida expiry va active. Oddiy read o‘zi muddatni surmaydi. [E30](../decision-tables/evidence.md#e30) [E32](../decision-tables/evidence.md#e32) [E33](../decision-tables/evidence.md#e33) |
| GET me yoki profil, profil PUT, avatar | Yozuv mavjud va yaroqli bo‘lishi shart. Principalni yangilab created_at saqlanadi, yangi deadline hisoblanadi. Token satri almashmaydi. Profilni muntazam tekshirish shu sabab sessiyani ham uzaytiradi. [E05](../decision-tables/evidence.md#e05) [E06](../decision-tables/evidence.md#e06) [E34](../decision-tables/evidence.md#e34) |
| Chegara | `now >= expires_at` rad. TTL yoqilgan eski muddatsiz yozuv ham rad. Session store da shartli delete, RAM da chiqarish. [E33](../decision-tables/evidence.md#e33) [E35](../decision-tables/evidence.md#e35) [E37](../decision-tables/evidence.md#e37) [E38](../decision-tables/evidence.md#e38) |
| Block, remove, yangi kod | Admin state saqlangach 15 rol bo‘yicha revoker. Oldin chiqarilgan sessiya blok olib tashlanganda tirilmaydi. `AdminState` topilmagani bilan saqlashdagi xato farq qiladi. [E11](../decision-tables/evidence.md#e11) [E30](../decision-tables/evidence.md#e30) [E31](../decision-tables/evidence.md#e31) |
| Tayyorlov ishchisi | O‘z credential oqimida changed bo‘lsa alohida revoke. Login yaratish oxirida ham qayta tekshiruv bor. [E02](../decision-tables/evidence.md#e02) [E04](../decision-tables/evidence.md#e04) [E24](../decision-tables/evidence.md#e24) [E25](../decision-tables/evidence.md#e25) |
| Logout / ikkinchi qurilma | Server ishlaganida faqat berilgan token o‘chadi. Boshqa qurilma sessiyasi va ish yozuvi boshqa obyekt. Xotira va store o‘rtasidagi lock shu manager clone lariga umumiy. [E05](../decision-tables/evidence.md#e05) [E34](../decision-tables/evidence.md#e34) [E46](../decision-tables/evidence.md#e46) |
| Ticket va socket | Avatar 300 s, live 30 s. Ochiq kanalda asosiy sessiya va handler sharti qayta tekshiriladi. Har send oldidan va recv kutayotganda 20 s interval. Bu barcha kanallar uchun 20 s ichida UI yopiladi degan kafolat emas. [E39](../decision-tables/evidence.md#e39) [E42](../decision-tables/evidence.md#e42) [E45](../decision-tables/evidence.md#e45) |

**Masala** · Bir xil ref bo‘yicha PostgreSQL directory roli yoki package tahriri `persist_access_state` bilan aynan bir operatsiya emas. Faol principalni tayyorlov masteridan brigaderga o‘zgartirish bilan eski profilni yangilash boshqa-boshqa oqimlar. Qayta login ham eski credential va yangi rol mosligiga bog‘liq. Serverning rollout sozlamasi, ishlayotgan jarayonlar soni va aniq TTL o‘qilmadi.

[Lokal omborlar](../cache/README.md) · [Faol ish](../production-sessions/README.md) · [WebSocket bo‘yicha qolgan ish](../PROGRESS.md)
