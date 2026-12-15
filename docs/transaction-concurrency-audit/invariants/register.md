# Invariantlar bo‘yicha qisqa ko‘rsatkich

[To‘liq dalil](../invariant-matrix.csv) · [Talqin](README.md)

## Ko‘rsatilgan shartda aniq cheklov (19)

| Invariant | Tekshirilgan kesim | Sinov |
| --- | --- | --- |
| ASSIGN | Eski full PUT so‘nggi boshqa tanlovni yopadi · Rename xatosida runtime map yangilanib qolishi mumkin | Bir workerga M1 va M2 o‘zgartirish, active va paused |
| ROLE | Mutex navbatlaydi, boshqa bosqichdagi o‘qish so‘nggi mapni ko‘radi · Fayl va xotira boshqacha qaror berishi mumkin | Rename Err, B tahriri, toza instansiyada o‘qish |
| CREDENTIAL | PG yozuvi va session bekori o‘rtasida oraliq bor · Store xatosi credential commitini qaytarmaydi | Sessiya store Err, teng retry, credential qayta o‘qish |
| PLACE | Joriy DB joyi bitta, A javobida Z va v2 aralashishi mumkin · Summary Err bo‘lsa placement va event qoladi | Ikki distinct relocate, qaytgan joy va version birligi |
| STOCK-REV | Ikki yaroqli tahrir va EPC draft yozuvi avvalgi qiymatni bosishi mumkin · Edit bir TX, keyingi submit va partiya mustaqil | 10 va 12, bitta EPC hamda manba vazni tahriri |
| RAW-HISTORY | Locklangan reversal bir marta, unlink logi boshqa qadam · DELETEdan keyin history yozuvi yo‘qolishi mumkin | Unlink commit va har bir logda bittadan Err |
| STOCK-PRINT | Takror tasdiq ikki log yozishi mumkin · Ixtiyoriy log yiqilganda asosiy chop bekor bo‘lmaydi | Bir fizik chiqish, ikki confirmation va warn |
| MAP | Expected revision bo‘lmasa keyingi PUT eski maydonni qaytarishi mumkin · Fallbackda restore va template avvalgi TXdan alohida | Shartsiz PUT, CAS, teskari saqlash va yangi tahrir |
| ORDER | Ikki auto uchun boshqa raqamli yaroqli orderlar · Alohida ochilishlar mustaqil. Sheet va ajratilgan raqam tashqarida | Bir pending draft, auto qayta bosish va raqam oxiri |
| ALERT | Bir chat duplicate guardi boshqa recipientga mustaqil · Keyingi yetkazish xatosida avvalgi DM saqlanadi | Ikkinchi recipient Err va o‘sha request_id |
| DOWNTIME | Bir sekunddagi ikki apparat uchun id bir xil chiqishi mumkin · Bitta TX abort bo‘lsa boshqa yozuv saqlanadi | Bir sekundga mahkamlangan ikki apparat va keyingi takror |
| REPORT | Lam turli server ID bilan yana yozilishi mumkin · Yangi report TXi oldingisini qaytarmaydi | Bir xil Lam bilan chiqindi, keyin Re-pause |
| GLOBAL | Global so‘rov bilan targetlar ajralgan, ustki holat ishlaydi · Bitta navbat saqlanib keyingi nishon kutishi mumkin | Ikki hold, stop va thawning ikkinchi targetida Err |
| PAINT | Boshqa payload uchun ikkala caller OK olishi mumkin · DB Err bilan nol satr ikki xil. Mobil draftning tozalanishini o‘lcha | Bir xil id va turli miqdor yoki rasm, birinchi commitni o‘qi |
| BATCH | Bir jarayondagi mutex mustaqil draft va batchni atomar qilmaydi · Kirim commit va batch yozuvi oralig‘i bor | Bitta EPC ikki miqdor, lifecycle lock va ikkinchi process |
| CALC | Reorder o‘z TXida, katalog alohida · Katalog yangi, material saqlanmagan bo‘lishi mumkin | Sync OK, material Err, parallel tartib |
| MOLD-LOCATION | Har bir row lockdan keyin ham ikki marta kamayish mumkin · Bir batch deadlock aborti oldingi boshqa batchni qaytarmaydi | 3 dona, 1 dan ikki marta, teskari batch tartibi |
| MOLD-OUT | Checkoutdan keyin eski qabul yana joyda qoldiq bera oladi · Bir return Err bo‘lsa tegishli restore ham qaytsin | Bir jismoniy qolipni qabul, berish, eski qabul |
| EPC | Ikki dastlabki bo‘sh o‘qishdan keyin stock va tarix boshqa kgda bo‘lishi mumkin · Draft, submit, log va batch chegarasini alohida solishtir | 10 va 12, 10 va 10, ikkita owner va teskari lock |

## Laboratoriyada tekshirilishi kerak (7)

| Invariant | Tekshirilgan kesim | Sinov |
| --- | --- | --- |
| WASTE | Bir xil hisobotga turli ID bilan ikki yozuvga yo‘l bor · Bir reportdagi Err shu reportni qaytaradi, avvalgisini saqlaydi | Musbat chiqindi va ikki Lam, yakuniy expectedni solishtir |
| BARCODE | Link va reverse, eski unlink va qayta bog‘lashni ajrat · Unlink saqlanib keyingi ikkita log ajraladi | Kutayotgan link, stock delete va ABA |
| AVAILABLE | Oddiy overdraw to‘siladi, qisman sarf va edit alohida · Ikkinchi lot yetmasa oldingi debit ham qaytadi | 10 kirim, 4 sarf, eski gross edit va 6 qoldiq |
| TEMPLATE | Fallbackda compensation bilan yangi save ustma-ust kelishi mumkin · Map saqlanib shablon eski qolishi mumkin | Mustaqil fallback va atomar create tarmog‘ini alohida sinash |
| SEQUENCE | SEQ-MOVE va legacy almashtirish bir xil guard ishlatmasligi mumkin · Batchdagi bitta yaroqsiz move hammaga ta’sir qilsin | Legacy ro‘yxatni move commitidan keyin yuborish |
| OUTPUT | Finish guard yetarli bo‘lgan tarmoq va incremental outputni farqla · Chiqim va progress shu TXda, fizik yorliq tashqarida | Yo‘qolgan ACK, saqlangan va bo‘sh cycle |
| BATCH-HISTORY | Ikki jarayonda kech snapshot stopped holatni bosishi mumkin · Complete TX o‘zida yaxlit, stock boshqa TXda | Stop va confirm turli AppState, current va history summasi |

## Biznes kutilmasi ochiq (7)

| Invariant | Tekshirilgan kesim | Sinov |
| --- | --- | --- |
| CAPACITY | Profil kamayib turgandagi ishlar uchun kutilma UNKNOWN · Profil TX aborti joriy ishni qaytarmaydi | Faol ishlar ustidan limitni pasaytirish va yangi claim |
| TEAM | Master almashganda avvalgi ishni kim tugatadi UNKNOWN · Yangi team TX xatosi avvalgi ishga tegmasin | Master switch, ish boshlandi va Finish kutilmoqda |
| DOCUMENT | Ikki order uchun umumiy raqam siyosati UNKNOWN · Tegishli DML bekor bo‘lsa eski qiymatni tekshir | Ikki order va ayni raqam, eski tahrir |
| LAM-SETTING | Bir xil flagni ikki qiymatga almashtirish ustuvorligi UNKNOWN · Statement abortida eski sozlama | Print flag o‘qilgach almashtirib qoldiq yozish |
| FORMULA-SET | Ikki nomga qaysi biri ustuvor UNKNOWN · Bitta DML xato bersa oldingi nom saqlanadi | A va B teng va turli nom, lot sarfiga ta’siri |
| WAREHOUSE-ROLE | Avvaldan boshlangan ishga revoke qachon tatbiq etiladi UNKNOWN · Vakolatni o‘zgartirish avvalgi commitni qaytarmaydi | Revoke, pending receipt, yangi va eski actor |
| PREP-REQUEST | Turli mas’ul ikkita mustaqil sarf qilishi bo‘yicha limit UNKNOWN · Allocation xatosi bo‘lsa o‘sha operation ham bekor | Bitta order va ikki owner, bir xil va alohida stock |

## Qamrov yetarli emas (19)

| Invariant | Tekshirilgan kesim | Sinov |
| --- | --- | --- |
| APP | Runtime o‘qish bilan canonical update locklari bir xil bo‘lishi shart emas · Bitta projection TX qaytsa oldingi configuration qoladi | Retire bilan oldin tayyorlangan Start |
| LOCATION | Nom yagonaligi yo‘qotilgan tahrirni o‘zi to‘smaydi · Alohida nom tahriri boshqa saqlangan bog‘lanishni qaytarmaydi | Ikki registr, eski edit va new link |
| LOCATION-LINK | Har juft yagona, butun majmuaning eskirishi alohida · Tegishli replacement bir TXda | Apparatni boshqa joyga o‘tkazib eski arizani tasdiqlash |
| GROUP | Guruhni almashtirish bilan worker chiqarishni birga sinash kerak · Saqlangan remove keyingi role Errda qoladi | Remove, roster replace va deactivate ketma-ketligi |
| IMAGE | Tasvir va shablon update mustaqil bo‘lishi mumkin · Asosiy saqlash yiqilsa avvalgi rasmni tekshir | Rasm bor, shablon rollback, havola va owner |
| RESERVE | Claim va keyingi profil o‘zgarishi bir snapshot bo‘lishi shart emas · Queue va status birga yoziladigan tarmoqni alohida tekshir | Bir vaqt oralig‘i, claim, downtime va profil pasayishi |
| STAGE | Global stop va bitta stage control kesishishi mumkin · Tanlangan branchda queue yoki control chegarasi | Stage thaw va global freeze, boshqa apparat nazorati |
| PALLET-RULE | Qoidani almashtirish bilan avvalgi tanlovni qo‘llash oralig‘i bor · Sozlama update oldingi harakatni bekor qilmaydi | Move boshlanganda flag o‘zgaradi, ruxsat chegarasi |
| GOODS | Bir WIPni yakka va paddon yo‘li bo‘yicha taqqoslash kerak · Tegishli receipt va WIP holati birgaligi nazorat qilinadi | Bir batchni ikkita kirim yo‘li bilan yuborish |
| CUT-SET | Full va partial sozlama bir-birini bosishini tekshirish kerak · Bitta sozlama statementi keyingi jobni o‘zgartirmaydi | Bir vaqtga PUT va PATCH, turli flaglar |
| RECIPE | Revision guard barcha tarmoqlarda tengligi isbotlanmadi · Bir to‘plamdagi ulushlar qisman qolmasin | Share va edit, eski va yangi expected, summa |
| SELECTION | Order tahriri bilan avvalgi tanlovni tekshirish kerak · Yozish abort bo‘lsa avvalgi pin qolishi kerak | Variant o‘zgargan paytda pin va order edit |
| RESPONSIBILITY | O‘qilgandan keyin mas’ullik olinishi mumkin bo‘lgan chegarani aniqlash kerak · Avvalgi revoke keyingi sarf abortida o‘zgarmaydi | Unassign bilan bir paytda consume va recipe |
| MATERIAL-CATALOG | Nom va eski lot snapshotining vaqti turli · Catalogdagi shu TXdan tashqari commitlarni ajrat | Material delete va undan foydalanayotgan receipt |
| WAREHOUSE | Nom o‘zgarganda oldingi warehouse snapshotni tekshir · Ombor ichidagi bog‘liq rename rollbackini tekshir | Prep warehouse rename va eski nomda receipt |
| PAINT-IMAGE | Upload bilan attach orasidagi delete tekshiriladi · Upload bo‘lib request yiqilganda ajralgan fayl qolishi mumkin | Ikki requestga bir image, orphan va parallel drop |
| MOLD-SPEC | Composition lock va ishlab chiqarishda mavjud reworkni tekshirish kerak · Tegishli TXda tuzilma qisman saqlanmasin | Spec va parallel Start, storage guard, avtomatik tanlov |
| MOLD-OVERRIDE | Hisoblangan tarkib va keyingi checkout orasidagi guardni tekshir · Bitta composition TX abortida eski tarkib qolsin | Mahsulotlararo transfer va joriy checkout |
| MOLD-CELL | Blok rename va get-or-create bir xil joyni ko‘rsatishini tekshir · DB xatosi eski yorliqni yo‘q qilmaydi | Ikki qurilma, o‘zgargan joy nomi va eski QR |

## Ko‘rsatilgan holatda himoya (50)

| Invariant | Tekshirilgan kesim | Sinov |
| --- | --- | --- |
| BIN | Bitta kod bilan ikki registrationni lock va kalit cheklaydi · Sozlama tasdiqlanmasa eski bin o‘qilishi kerak | Tara tahriri va ochiq sikl, eski expected |
| CYCLE | Bir paytga mos ikki sikl commit bo‘lmaydi · Qabul Err bo‘lsa yangi seal ham bekor | Bitta idish ikki apparatda, reset va late submit |
| CREDIT | Bir siklga ikkinchi warehouse credit cheklangan · Warehouse INSERT yiqilsa o‘sha yangi receipt ham qaytadi | Legacy destination va yangi receive, mos kelmagan ombor |
| HEAD | Ayni revisionda ikkita keyingi head olinmasin · Projection xatosida head va outboxni ham solishtir | Ikki yangi head, bir revisionda patch va retire |
| POLICY | Temporary yo‘lida revision o‘zgarishi qayta tekshiriladi · Guard Err bo‘lsa yangi holat qo‘llanmaydi | Policy almashtirish o‘rtasida Resume va temporary |
| COLLECTION | Revision sharti eski tahrirni ajratadi · A’zolar Err bo‘lsa yagona TX bekor | Edit va delete bir revision, bir xil nom registr farqi |
| WORKER | Aktiv telefonga ikki worker da’vosi to‘siladi · Deaktivatsiya oldidagi guruh bekori saqlanishi mumkin | Ikki bir xil phone, eski alias, offboard rollback |
| MEMBER | Bir worker ikki ochiq membership ololmaydi · Oldingisini yopish va yangisini ochishni birga tekshir | Ikki master bir workerni oladi, birinchisi rollback |
| TRANSFER | Terminal o‘tishdan keyin boshqa yo‘l statusni qayta tekshiradi · Transfer TX abort bo‘lsa shu urinishdagi custody delta 0 | Receive va cancel, dispatch va receive, post-read xato |
| TRANSFER-STOCK | Asset lock va mos transfer holati asosiy to‘siq · Ikkinchi asset Err bo‘lganda birinchi transferni tekshir | Bir batchdagi boshqa stock stale, noto‘g‘ri transfer |
| LINK | Aynan bir ariza terminalini lock ajratadi · Ro‘yxatning oldingi reconcile saqlanishi mumkin | Ikki tasdiq, rad va birinchi pendingni yopish |
| MATERIAL | Bitta order va locked stockni qayta ishlatish asosiy guardda cheklanadi · Finishda bir TXdagi stock bilan event birga qoladi yoki qaytadi | Ayni stock ikki stage, keyingi dalil va bekor qilish |
| SPLIT | Bitta parent boshqa splitda qayta ishlatilmaydi · Child yoki event Err ham parentni qaytaradi | 0.000001 farq, chiqindi, issue va ikkita child |
| SPLIT-ISSUE | Bir dalil bilan ikkita haqiqiy split cheklangan · Issue avvaldan commit bo‘lsa keyingi split abortida saqlanadi | O‘zgargan gross, boshqa actor, ayni issue |
| PALLET-RAW | Bir stock ikki ochiq paddonda bo‘lolmaydi · Issue saqlash xatosida tarkibni qayta o‘qi | Attach va bir vaqtda issue, issued kodni split |
| RAW-LABEL | Bitta manbaga ikkita bir xil PK qolmaydi · Chopdan keyin server Err bo‘lsa fizik holat alohida | Chop OK, ACK yo‘q, qayta tasdiq va label qidirish |
| MOLD-AUTO | Startda tegishli sozlama qayta tekshiriladi · Guard Errda bandlik yaratilmasin | Yangi policy, qo‘lda tanlash va avtomatik Start |
| CREATE | Bir draftning ayni owneri transactionda bir natijaga keladi · Receipt va order shu TXda, nextval ortga qaytmaydi | Birinchi insert rollback, ayni owner, boshqa owner va o‘chirilgan karta |
| NOTE | Birinchi insertda order advisory, keyingi CAS · Stale rad oldingi note saqlaydi | Ikki birinchi tahrir va reset orasidan eski PUT |
| OUTPUT-NOTE | Guruhdagi revisionlar va natija soni tekshiriladi · Oxirgi satr stale bo‘lsa birinchi ham qaytsin | Bir o‘ram stale, boshqa ikkitasi mos |
| QUEUE | Oddiy Start va Resume o‘zgargan states snapshotini rad qiladi · Queue va yangi session birga qaytadi | Bir xil juft, turli peer, eski sikl, yarim yo‘ldagi Err |
| OCCUPANCY | Start va Resume eski peer holatini qayta tekshiradi, sig‘im konfiguratsiyaga bog‘liq · Abortda yangi claim ko‘rinmasin | Ruxsatli profilning oxirgi sloti va o‘zgargan peer, limitni fixtureda belgilash |
| SESSION | Bitta juftlikda ikki ochiq session to‘siladi. Payloadning barcha maydonlari uchun CAS emas · Finish xatosi eski sessionni qoldiradi | Bir vaqtda start, paused va frozen, Reopen payti yangi ish |
| LAYER | Jurnal va Finishda lock hamda ochiq qatlam sharti · Trigger rad bo‘lsa o‘sha yakun bekor | Open layer va UPDATE, INSERTni alohida salbiy nazorat |
| ISSUE | Approve va reject bittagina qarorni o‘zgartiradi · Oxirgi UPDATE 0 ham resolutionni bekor qiladi | Qaror A/B, ordinary Finish, eski notification |
| HISTORY | Mos voqeani ikki xil payload bilan yozishdan guard bor · Queue event xatosida status ham qaytadi, reset maxsus | Ayni event id, boshqa payload va keyingi lifecycle sikli |
| PREFLIGHT | Yangi hold eski ochiq bilan birga commit bo‘lmaydi · Startning locklangan consume xatosida oldingi hold qoladi | TTLning ikki tomoni, hold cancel va Start |
| WIP | Ayni claimni tekshiradigan yo‘l downstream bilan hisoblashadi · O‘tish va parent effekti umumiy TXda | Scan, cancel va downstream restore, qisman miqdor |
| OPENING | Bir batchni ikki sessionga olish status va count bilan to‘siladi · Oxirgi child yo‘qotilgach reload xatosi voidni qaytarmaydi | Bitta va ikki child, delete va claim, eski fingerprint |
| CLAIM | Bitta claimda ikkita joriy egani WIP tekshiruvi bilan cheklaydi · Oxirgi history Errda promotion ham bekor | Claimni yopib qayta olish, eski return token |
| CORRECTION | Tahrirlar joriy revisionni lockda tekshiradi · Yangi batch vazni va correction izini birga solishtir | Ayni eski weight, ikki patch, Finish bilan kesishish |
| PROGRESS | Qaytarishdan oldin downstream progress tekshiriladi · Progress yozilmasa active TXdagi session qolmaydi, avvalgisi turadi | Keyingi progress bilan parallel rollback, manba va chiqim |
| REMAINDER | Ayni source ikki qoldiqqa aylanishi cheklangan · Yangi qoldiq holati va event shu TXda | Bir manba, boshqa ID va parallel qayta ochish |
| PALLET | Membership va confirm bir paddonga lock oladi · Summary xatosi lock yoki yaratilgan kodni qaytarmaydi | Edit va print, so‘ng ACKsiz yana create |
| PALLET-ITEM | Faol a’zo ikki paddonda bo‘la olmaydi · Bir nechta item qo‘shishda kech xato barcha membershipni qaytarsin | Ikki paddonga bitta batch, bir dona stale |
| ACTIVE-PALLET | Paddon qulflanganda boshqa tanlovlar ham bo‘shatiladi · Lock commitidan keyin clear qaytmaydi | Ikki qurilma, confirm va keyin successor |
| CUT | Shu teamda ikkinchi shunday job to‘siladi · Job yangilanishi event Errda qaytadi | Detach true va false, yangi ish va resume |
| CUT-EVENT | Ayni revisionda bir xil job eventi ikki nusxa bo‘lmaydi · Final insert xatosi job hamda shu TXdagi rollni qaytaradi | Finish va remainder, oldingi command, boshqa actor |
| VARIANT | Bir xil doirada ikkita defaultni DDL cheklaydi · Yaratish abortida tanlov osilib qolmasin | Defaultlar raqobati, nomlar registri, reuse |
| EXCLUDE | Ayni exclusion ikki marta yozilmasin · Yopilgan istisno va tanlovni solishtir | Bitta egada drop va reuse, boshqa orderda o‘zgarishsiz |
| LOT | Ayni stock boshqa lotda takror bog‘lanmasligi kerak · Lot yozuvi xatosi avvalgi stockga ta’sir qilmasin | Bitta stock bo‘yicha accept va transfer receipt |
| ALLOCATION | Receiptga sarf tushgandan keyin oddiy reverse guard mavjud · Ikkinchi lot Errda birinchisi ham qaytadi | Bir receipt, parallel consume va reverse |
| COMBO | Guardli qaror eski tarkibni ajratadi · Master saqlash abortida katalog ham qaytsin | Ikkita patch va eski revisionli saqlash |
| BLOCK | Bir xil nom cheklangan, oldingi nomdagi joy alohida · Rename ichidagi keyingi jadval xatosi butun TXga tegadi | Blok rename, bir xil nom va faol joy |
| MOLD-INFO | Bir xil oldingi revisiondagi ikki write birga o‘tmaydi · Bitta shartli statement | Dastlabki insert va parallel patch |
| MOLD-PALLET-INFO | Bitta paddon izohidagi CAS keyingi tahrirni ajratadi · Bir statement o‘tsa butun attachment yangilanadi | Bir revision, archive va eski tahrir |
| MOLD-ARCHIVE-INFO | Bitta arxiv kalitidagi teng revisionni ajratadi · Statement xatosi avvalgi matnni saqlaydi | Restore, eski tahrir va arxiv kaliti |
| MOLD-NAME | Turli setda bir xil normalized nom to‘siladi · Xatoda boshqa set nomi o‘zgarmasin | Ikki set va ayni nom, turli registr |
| MOLD-STORE | Bir request boshqa storagega mosligini tekshiradi · Receipt va storage o‘zgarishini birga tekshir | Paddon va archive buyruqlari ayni key bilan |
| MOLD-REWORK | Bitta qolipga ikki ochiq rework to‘siladi · Ochiq ishga ruxsat va joy tiklanishi bitta TXda sinovdan o‘tsin | Restore bilan start, ikki rework |
