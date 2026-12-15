# 11. Biznes shartlari

[To‘liq matritsa](../invariant-matrix.csv) · [102 qatorni o‘qish](register.md) · [SQL bilan bog‘lanish](../locking/resources.csv) · [Aniqlashtirish](../open-questions/README.md)

`INV` bitta mantiqiy kalitga tegishli shart. Bir jadvalda bir nechta mustaqil shart bor. Masalan, `SESSION` bir juftlikda ochiq ishni, `OCCUPANCY` bir apparatdagi turli orderlarni, `REPORT` shu sessiyadagi yozuvni tekshiradi. `db_protection` PostgreSQL yoki uning chegarasi, `combined_controls` esa Rust bilan birgalikdagi mexanizm. `ddl_history` migratsiya tarixi. Keyingi DROP va almashtirishlarni [DDL](../postgresql/ddl.csv) bilan tekshiring.

| Natija | Soni | Qamrovi |
|---|---:|---|
| PROTECTED | 50 | Faqat ko‘rsatilgan predikat, masalan ochiq membership yoki bitta batchning faol a’zoligi |
| STATICALLY_PROVEN | 19 | Kamida bitta manbali holatda kafolat uzilishi, oraliq natija yoki javob farqi bor. Barcha 19 holatda ham DB buzilishi kuzatilgan degani emas |
| POTENTIAL_RISK | 7 | Yo‘llarning amalda kesishishi, payload yoki lockdan keyingi holat laboratoriyada tekshiriladi |
| BUSINESS_DECISION_REQUIRED | 7 | Kutish siyosati noaniq |
| UNKNOWN | 19 | Dalil barcha tegishli tarmoqlar bo‘yicha yetarli emas. Faqat test predikati berildi |

Statusni `parallel`, `failure` va `limits` bilan birga o‘qing. `S` hisobidagi `PLACE` da bazada haqiqiy oxirgi joy saqlanadi, A javobida boshqa versiya chiqadi. `GLOBAL` da oldingi targetlar saqlanadi, global blok baribir faol bo‘lishi mumkin. `CREDENTIAL` da revoke qayta chaqirilmasligi ko‘rsatilgan. Real foydalanuvchi biron amaldan o‘ta olishi isbotlanmagan. `WASTE` da takror hisobotning o‘zi ko‘rsatilgan, aynan ikki marta hisoblangan real chiqindi miqdori aniqlanmagan.

## O‘lchash qoidalari

- **Mashina va smena.** `E:migrations/postgres/0066` :771–774 kanonik apparat va order juftidagi ochiq sessiyalarga tegishli. `E:src/db/postgres_production_map/capacity/helpers.rs:456-490` dagi profil va bandlikni fixtureda oling. `temporary_pause.rs:89-137` Start va Resume uchun jamlangan state qayta tekshiruvini ham bajaradi. Ikki slotli PEER sinovi universal biznes limiti emas. Yangi state bilan qayta tayyorlangan qonuniy ikkinchi ish boshqa sinov.
- **Qoldiq.** `E:src/db/postgres_preparation_parts/consume.rs:96-125` da to‘liq consumed qatorida eski qty qoladi. Foydalanish mumkin bo‘lgan balansni eligibility va status bilan o‘lchang. 10 kg lotdan 7 kg so‘ralgan ikki order, boshqa lot yo‘q. Bitta sarf bo‘lsa 3 kg, boshqa sarfga Insufficient. Reversalda eski harakatning aynan bir marta teskarilanganini solishtiring.
- **Split.** `0242` dan so‘ng `source_kg = output_kg + waste_kg + difference_kg`, issue bo‘lmasa farq 0. Gross va bobina berilganida netni ham tekshiring. Childlar jamini alohida hisoblang. Raw splitni boshqa turdagi progress batch merge bilan to‘g‘ridan-to‘g‘ri bir FK deb olmang.
- **Dalil.** Jurnaldagi oxirgi satrga qo‘shimcha ravishda claim, chronology, reversal referensi, oldingi va yangi session, actor, status, checkout, keyingi bosqich va UI receiptni solishtiring. Current stock yagonaligi tarixi ham to‘g‘ri bo‘lishini kafolatlamaydi. Birinchi kirim, keyingi tuzatish va qaytarishni roll bo‘yicha ayiring. `EPC` sinovida ikkita yangi tasdiq orasida ruxsatli tuzatish yo‘q.
- **Qayta yuborish.** `duplicate` da oldingi niyat, `test_design` da uni buzishi mumkin bo‘lgan aniq kirish bor. Aniq sinov dalili bo‘lmasa `existing_tests=UNKNOWN`. Har bir invariant uchun qo‘shimcha sinov nomzodini muhim va noyob `GAP`lar soniga qayta qo‘shmang.
