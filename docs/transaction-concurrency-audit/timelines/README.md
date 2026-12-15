# Ikki yoki uch ishtirokchi bo‘yicha tartiblar

Dastlabki 36 qator topshiriqdagi misollar tartibida. Qolganlari manba tekshiruvidan. [CSV](../race-conditions/scenarios.csv) da tanlangan resurslar bo‘yicha SQL manzillari, ikkala saqlash funksiyasi va Git SHA bor. `sql_a/b` shu yo‘l uchun nomzodlar, bajarilgan trace emas. [SQL matnlari](../operations/sql.csv), [DDL](../postgresql/ddl.csv), [alohida testlar](../missing-tests/README.md). Keltirilgan kod satrlari ketma-ketlikni cheklaydi. E ERP, V mobil. Tartibdagi bir raqam ichida bir ishtirokchining bir necha SQL amali bo‘lishi mumkin.

Odatda A va B alohida so‘rov va mustaqil connection, C uchinchi oldingi yoki oraliq harakat. M — bir canonical apparatus, S — bitta session, O — order. Commitlar aniq ajratilgan. Guard sabab bir nusxada parallel tayyorgarlik yopiq bo‘lsa `PG2` uchun xotirasi mustaqil ikkita service bilan sinov mo‘ljallangan. Serverlar soni aniqlanmagan. `PG` uchun bitta service va ikki connection, `RUST` uchun izolyatsiyalangan store. READ COMMITTED sharti [izolyatsiya qaydlarida](../postgresql/README.md). `OK` handler muvaffaqiyatini yoki ko‘rsatilgan service natijasini bildiradi. Kodda alohida post-read bo‘lsa xatosi boshqa tajriba. Vaqtni kutish sinxronlash vositasi emas.

PROTECTED yozuvida severity himoya buzilsa mumkin bo‘lgan oqibat. Bu yozuvlar topilma soniga kirmaydi. STATICALLY_PROVEN ham PostgreSQLda bajarilgan sinov degani emas. Har bir timeline shartli, faqat ko‘rsatilgan actor, input va tartib uchun.

| ID | Nomi | Hodisa | Baho |
| --- | --- | --- | --- |
| [RACE-MAP-001](planning.md) | Versiyasiz karta avvalgi tahrirni bosadi | LOST_UPDATE | STATICALLY_PROVEN |
| [RACE-MAP-CAS-001](planning.md) | Ikki tahrir bir xil fingerprint bilan | STALE_WRITE | PROTECTED |
| [RACE-SEQUENCE-001](planning.md) | To‘liq navbat PUT oldingi ko‘chirishni bosadi | STALE_WRITE | POTENTIAL_RISK |
| [RACE-SEQUENCE-READ-001](planning.md) | Ikki snapshot orasida route a’zoligi o‘zgaradi | NON_REPEATABLE_READ | PROTECTED |
| [RACE-DECISION-001](planning.md) | Bir muammoli yakunga ikki qaror | STALE_WRITE | PROTECTED |
| [RACE-FREEZE-001](planning.md) | Global muzlatish oralig‘ida yangi Start | PARTIAL_COMPLETION | PROTECTED |
| [RACE-DOWNTIME-001](planning.md) | Ikki apparatdagi to‘xtashga bitta soniya IDsi | LOST_UPDATE | STATICALLY_PROVEN |
| [RACE-AUTO-001](planning.md) | Avtomatik order tugmasidan ikki marta bir xil hisob | DUPLICATE_CREATION | STATICALLY_PROVEN |
| [RACE-ORDER-DRAFT-001](planning.md) | Ayni draft kalitli order ikki marta | DUPLICATE_CREATION | PROTECTED |
| [RACE-MAP-START-001](planning.md) | Karta tahriridan keyin eski WIP preview bilan Start | STALE_READ | PROTECTED |
| [RACE-START-001](session.md) | Ikki operator bir ishni boshlaydi | DUPLICATE_CREATION | PROTECTED |
| [RACE-PEER-001](session.md) | Turli ishlar bitta apparatga da’vo qiladi | WRITE_SKEW | PROTECTED |
| [RACE-TAP-START-001](session.md) | Bir operator Startni ikki marta bosadi | DUPLICATE_CREATION | PROTECTED |
| [RACE-START-CANCEL-001](session.md) | Start va Cancel Start ketma-ket keladi | STALE_WRITE | PROTECTED |
| [RACE-PAUSE-FINISH-001](session.md) | Pause bilan oddiy Finish raqobati | STALE_WRITE | PROTECTED |
| [RACE-RESUME-001](session.md) | Ikki Resume bir pauzadan | STALE_WRITE | PROTECTED |
| [RACE-RESUME-FINISH-001](session.md) | Resume va Finish chegarasi | CHECK_THEN_ACT | PROTECTED |
| [RACE-RESUME-CANCEL-001](session.md) | Resume va avvalgi Startni bekor qilish | STALE_WRITE | PROTECTED |
| [RACE-FINISH-001](session.md) | Bir sessionni ikki marta yakunlash | DUPLICATE_CREATION | PROTECTED |
| [RACE-FINISH-REOPEN-001](session.md) | Finish ortidan darhol Reopen | STALE_READ | PROTECTED |
| [RACE-REOPEN-001](session.md) | Ikki bir xil Reopen | DUPLICATE_CREATION | PROTECTED |
| [RACE-RECLOSE-001](session.md) | Bir continuationni ikki marta qayta yopish | DUPLICATE_CREATION | PROTECTED |
| [RACE-TEMP-001](session.md) | Vaqtincha pauza va bir vaqtning o‘zida yakun | STALE_WRITE | PROTECTED |
| [RACE-REPAUSE-001](session.md) | Re-pause va Rezka chiqimi | STALE_WRITE | PROTECTED |
| [RACE-ASSIGN-WORKER-001](assignment.md) | Ikki Rezka masteri bitta ishchini tahrirlaydi | LOST_UPDATE | PROTECTED |
| [RACE-ASSIGN-MACHINE-001](assignment.md) | Ikki master bir apparatni turli operatorga beradi | WRITE_SKEW | BUSINESS_DECISION_REQUIRED |
| [RACE-ASSIGN-START-001](assignment.md) | Assignment o‘zgarayotganda Start | CHECK_THEN_ACT | PROTECTED |
| [RACE-ASSIGN-ACTIVE-001](assignment.md) | Ishlayotgan apparatni olib tashlash | CHECK_THEN_ACT | PROTECTED |
| [RACE-SHIFT-001](assignment.md) | Smena topshirish va davom ettirish | STALE_READ | PROTECTED |
| [RACE-ASSIGN-PUT-001](assignment.md) | Umumiy assignment saqlash Rezka o‘zgarishini bosadi | LOST_UPDATE | STATICALLY_PROVEN |
| [RACE-ASSIGN-CANCEL-001](assignment.md) | Vakolat olib tashlanayotganda Cancel Start | CHECK_THEN_ACT | POTENTIAL_RISK |
| [RACE-ASSIGN-PAUSED-001](assignment.md) | Paused ishda mashinani olish siyosati | STALE_READ | BUSINESS_DECISION_REQUIRED |
| [RACE-AVAILABLE-001](material.md) | Ikki amal bir available lotni ko‘rdi | PHANTOM_READ | PROTECTED |
| [RACE-OVERDRAW-001](material.md) | Parallel sarf miqdordan oshishi | DOUBLE_CONSUMPTION | PROTECTED |
| [RACE-WEIGHT-001](material.md) | Ikki operator bitta chiqim vaznini tuzatadi | LOST_UPDATE | PROTECTED |
| [RACE-WEIGHT-FINISH-001](material.md) | Rezka kadr tahriri va Finish | STALE_WRITE | PROTECTED |
| [RACE-TARE-001](material.md) | Tara va batch natijasini birga yozish | STALE_READ | PROTECTED |
| [RACE-RETURN-001](material.md) | Kirimni bekor qilish va undan yangi sarf | DOUBLE_CONSUMPTION | PROTECTED |
| [RACE-LINK-REVERSE-001](material.md) | Biriktirishni kutgan reversal eski mavjudlik belgilarini ishlatadi | PHANTOM_READ | POTENTIAL_RISK |
| [RACE-UNLINK-ABA-001](material.md) | Eski olib tashlash yangi bog‘lamaga tegishi | STALE_WRITE | POTENTIAL_RISK |
| [RACE-STOCK-CAS-001](material.md) | Ikki ombor tuzatishi bir xil eski og‘irlikdan | LOST_UPDATE | STATICALLY_PROVEN |
| [RACE-PARTIAL-KG-001](material.md) | Qisman sarfdan keyin eski stock tahriri | STALE_WRITE | POTENTIAL_RISK |
| [RACE-MULTI-OWNER-001](material.md) | Bitta orderda ikki mas’ul master | INCORRECT_AGGREGATE | BUSINESS_DECISION_REQUIRED |
| [RACE-PAINT-001](material.md) | Ikkinchi hisob qabul qilinmaydi, ikki operatorga ham OK | STALE_WRITE | STATICALLY_PROVEN |
| [RACE-QR-001](roll.md) | Ikki xodim ayni QRni skan qiladi | CHECK_THEN_ACT | PROTECTED |
| [RACE-TWO-SESSIONS-001](roll.md) | Bir opening ruloni ikkita sessiyaga | DUPLICATE_CREATION | PROTECTED |
| [RACE-DOUBLE-CONSUME-001](roll.md) | Bitta rulon ikki marta sarflanadi | DOUBLE_CONSUMPTION | PROTECTED |
| [RACE-CONSUME-RETURN-001](roll.md) | WIP ishlatilishi va skanni qaytarish | DOUBLE_CONSUMPTION | PROTECTED |
| [RACE-SPLIT-CONSUME-001](roll.md) | Split va tayyorlov sarfi bir lotda | DOUBLE_CONSUMPTION | PROTECTED |
| [RACE-MERGE-SPLIT-001](roll.md) | Queue Merge va raw Split kalitlarini solishtirish | DISJOINT_KEYS | PROTECTED |
| [RACE-ROLLBACK-NEXT-001](roll.md) | Reopen va keyingi ishlov | STALE_READ | PROTECTED |
| [RACE-CANCEL-MATERIAL-001](roll.md) | Start bekori va materialning boshqa ishlatilishi | STALE_WRITE | PROTECTED |
| [RACE-SCAN-TOKEN-001](roll.md) | Ayni claimni ikki marta qaytarish | DUPLICATE_CREATION | PROTECTED |
| [RACE-OUTPUT-001](history.md) | Bir Rezka natijasi bir vaqtda ikki marta | DUPLICATE_CREATION | PROTECTED |
| [RACE-JOURNAL-001](history.md) | Qatlam jurnalida parallel o‘lchov | LOST_UPDATE | PROTECTED |
| [RACE-HISTORY-001](history.md) | Reprint tasdig‘i tarixga ikki marta tushishi | DUPLICATE_CREATION | STATICALLY_PROVEN |
| [RACE-REOPEN-MARK-001](history.md) | Reopen va eski sessiya uchun yangi jurnal | STALE_WRITE | PROTECTED |
| [RACE-RECLOSE-REPLAY-001](history.md) | Reclose bilan eski Reopen qayta keladi | STALE_WRITE | PROTECTED |
| [RACE-FIRST-NOTE-001](history.md) | Hali yaratilmagan izohga ikki yozuvchi | DUPLICATE_CREATION | PROTECTED |
| [RACE-LAYER-FINISH-001](history.md) | Yangi ochiq qatlam bilan yakun | CHECK_THEN_ACT | PROTECTED |
| [RACE-OUTPUT-RETRY-001](history.md) | Siklsiz RollComplete javobdan keyin qayta yuboriladi | DUPLICATE_CREATION | POTENTIAL_RISK |
| [RACE-LAM-001](history.md) | Oddiy laminatsiya hisobotini javob yo‘qolgach takrorlash | DUPLICATE_CREATION | STATICALLY_PROVEN |
| [RACE-EPC-001](scale.md) | Ikki tasdiq bir xil EPCga har xil net kiritadi | INCORRECT_AGGREGATE | STATICALLY_PROVEN |
| [RACE-EPC-SAME-001](scale.md) | Bir xil EPC va bir xil payload faol batchni to‘xtatadi | PARTIAL_COMPLETION | STATICALLY_PROVEN |
| [RACE-EPC-OWNER-001](scale.md) | Bitta EPC ikki owner batch jurnalida | DUPLICATE_CREATION | POTENTIAL_RISK |
| [RACE-EPC-LOCK-001](scale.md) | Stock va receiptga teskari qulf tartibi | DEADLOCK | POTENTIAL_RISK |
| [RACE-RPS-LOST-001](scale.md) | Ikki service bir egadagi ikki turli EPCni yozadi | LOST_UPDATE | POTENTIAL_RISK |
| [RACE-RPS-STOP-001](scale.md) | Eski snapshot to‘xtagan batchni tiriltiradi | STALE_WRITE | POTENTIAL_RISK |
| [RACE-PRINT-GAP-001](scale.md) | Yorliq chiqarish va tasdiqlash orasida Stop | PARTIAL_COMPLETION | STATICALLY_PROVEN |
| [RACE-TRANSFER-001](logistics.md) | Xomashyo jo‘natilishi va bekori | STALE_WRITE | PROTECTED |
| [RACE-LINK-001](logistics.md) | Material so‘rovida rozilik va bekor | STALE_READ | PROTECTED |
| [RACE-BIN-001](logistics.md) | Bir siklni ikki tarozi qabul qiladi | DUPLICATE_CREATION | PROTECTED |
| [RACE-CUT-001](logistics.md) | Bir rolli bichim yakuni ikki telefon orqali | DUPLICATE_CREATION | PROTECTED |
| [RACE-PADDON-001](logistics.md) | Bir QRni ikki paddonga qo‘shish | DUPLICATE_CREATION | PROTECTED |
| [RACE-MOLD-STALE-001](logistics.md) | Berib bo‘lingan qolip katakka eski saqlashdan qaytadi | STALE_WRITE | STATICALLY_PROVEN |
| [RACE-MOLD-DELTA-001](logistics.md) | Qisman ko‘chirish bir xil tanada ikkinchi marta yechiladi | DUPLICATE_CREATION | STATICALLY_PROVEN |
| [RACE-MOLD-LOCK-001](logistics.md) | Ikki guruh ko‘chirishda alohida juftlar tartiblangan, to‘plam teskari | DEADLOCK | POTENTIAL_RISK |
| [RACE-MOLD-RETURN-001](logistics.md) | Bir ochiq checkout ikki marta qaytariladi | DUPLICATE_CREATION | PROTECTED |
| [RACE-PLACE-ACK-001](logistics.md) | Joy va versiya boshqa-boshqa yozuvdan qaytadi | NON_REPEATABLE_READ | STATICALLY_PROVEN |
| [RACE-TRANSFER-DROP-001](logistics.md) | Ishlab chiqarish materiali transferi va manba omborni o‘chirish | PHANTOM_READ | PROTECTED |
