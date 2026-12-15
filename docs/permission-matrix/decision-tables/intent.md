# Standart paketdagi maqsadli farqlar

Kod nusxalari · ERP `7f4bea35b3314e58e28ee20bc7f362dbd23a5dbb` · Mobile V2 `ed74dd5c68f6323dffef7c03e2caa32de1453fa9`.

Yopiq UI va shartli ochiq ERP birikmasi. `specific` maxsus rol yoki ekran sharti, `other` boshqa ish joyiga ajratilgan variant. Bir xil handlerga boshqa ekran yoki boshqa parametrdan murojaat qilish mumkin. Yakuniy mahsulot talabi alohida kelishiladi. X havolasidan class, handler, biznes doirasi va testlarga o‘tiladi.

| ID | Asos | UI filtri | Keyingi shart | ERP filtri | Kontekst | Manba |
| --- | --- | --- | --- | --- | --- | --- |
| X001-B | specific | `1` | `1` | `rr` | Future.wait tarkibida so‘rov ketadi, ekran uchun settings, supplier, customer, apparatus va users ham kerak | [X001](../end-to-end/02.md#x001) |
| X002-B | specific | `1` | `1` | `rr` | Future.wait tarkibida so‘rov ketadi, ekran uchun settings, supplier, customer, apparatus va users ham kerak | [X002](../end-to-end/02.md#x002) |
| X003-B | specific | `1` | `1` | `rr` | Future.wait tarkibida so‘rov ketadi, ekran uchun settings, supplier, customer, apparatus va users ham kerak | [X003](../end-to-end/02.md#x003) |
| X006-B | specific | `rolesload` | `1` | `rw\|(@B&br&rr)` | Principal va paket tanlangan, apparatchi formasi uskuna so‘raydi | [X006](../end-to-end/02.md#x006) |
| X060-S | specific | `boss` | `1` | `aw\|read` | sahifa ochilganda yoki yangilanganda | [X060](../end-to-end/04.md#x060) |
| X062-A | specific | `boss` | `1` | `mapr\|qm` | sahifa ochilganda yoki yangilanganda | [X062](../end-to-end/04.md#x062) |
| X062-S | specific | `boss` | `1` | `mapr\|qm` | sahifa ochilganda yoki yangilanganda | [X062](../end-to-end/04.md#x062) |
| X112-S | specific | `!@S` | `1` | `maps` | sahifa ochilganda yoki yangilanganda | [X112](../end-to-end/06.md#x112) |
| X197-A | specific | `@DB` | `1` | `(@A&qm)\|(@DB&(aw\|read\|qm))` | Faqat isAdminOrBrigader, !allowWrite, log.apparatus mavjud. | [X197](../end-to-end/10.md#x197) |
| X230-T | specific | `@M` | `1` | `raw` | Assignment mavjud, unlinkga holat mos, tasdiq. Order detailda _allowMaterialUnlink M. | [X230](../end-to-end/12.md#x230) |
| X230-B | specific | `@M` | `1` | `raw` | Assignment mavjud, unlinkga holat mos, tasdiq. Order detailda _allowMaterialUnlink M. | [X230](../end-to-end/12.md#x230) |
| X230-D | specific | `@M` | `1` | `raw` | Assignment mavjud, unlinkga holat mos, tasdiq. Order detailda _allowMaterialUnlink M. | [X230](../end-to-end/12.md#x230) |
| X258-A | specific | `@DB\|rcut` | `1` | `work\|qr` | sahifa ochilganda yoki yangilanganda | [X258](../end-to-end/13.md#x258) |
| X273-I | other | `@H&split` | `1` | `cutworker` | sahifa ochilganda yoki yangilanganda | [X273](../end-to-end/14.md#x273) |
| X274-I | other | `@H&split` | `1` | `cutworker` | forma to‘g‘ri, so‘rov band emas | [X274](../end-to-end/14.md#x274) |
| X275-I | other | `@H&split` | `1` | `cutworker` | Guide bo‘lsa ready, guided_apparatus_id va aniq sxema tasdiqlangan. Bo‘lmasa erkin miqdor va kenglik. | [X275](../end-to-end/14.md#x275) |
| X276-I | other | `@H&split` | `1` | `cutworker` | forma to‘g‘ri, so‘rov band emas | [X276](../end-to-end/14.md#x276) |
| X277-H | other | `@I` | `1` | `cutworker` | sahifa ochilganda yoki yangilanganda | [X277](../end-to-end/14.md#x277) |
| X278-H | other | `@I` | `1` | `cutworker` | forma to‘g‘ri, so‘rov band emas | [X278](../end-to-end/14.md#x278) |
| X279-H | other | `@I` | `1` | `cutworker` | Guide bo‘lsa ready, guided_apparatus_id va aniq sxema tasdiqlangan. Bo‘lmasa erkin miqdor va kenglik. | [X279](../end-to-end/14.md#x279) |
| X280-H | other | `@I` | `1` | `cutworker` | forma to‘g‘ri, so‘rov band emas | [X280](../end-to-end/14.md#x280) |
| X319-B | specific | `@D` | `1` | `pm&aw` | Faqat role == admin SwitchListTile orqali isWaste=true qila oladi. Nom shart, receiver ixtiyoriy, !_saving. | [X319](../end-to-end/16.md#x319) |
| X363-T | specific | `@ARH` | `1` | `rcut\|(@H&split)\|(@A&(qr\|qm\|inv))\|master\|metalwork\|(@L&(wh\|inv))\|(@M&(raw\|inv))\|(@D&(adm\|pm\|inv))\|(@B&br)\|(@Q&inv)` | Login, test mode o‘chiq, QR bo‘sh emas, scope o‘zgarmagan. 403, 404 yoki null matn → ko‘rsatilmaydi. | [X363](../end-to-end/18.md#x363) |
| X363-B | specific | `@ARH` | `1` | `rcut\|(@H&split)\|(@A&(qr\|qm\|inv))\|master\|metalwork\|(@L&(wh\|inv))\|(@M&(raw\|inv))\|(@D&(adm\|pm\|inv))\|(@B&br)\|(@Q&inv)` | Login, test mode o‘chiq, QR bo‘sh emas, scope o‘zgarmagan. 403, 404 yoki null matn → ko‘rsatilmaydi. | [X363](../end-to-end/18.md#x363) |
| X363-D | specific | `@ARH` | `1` | `rcut\|(@H&split)\|(@A&(qr\|qm\|inv))\|master\|metalwork\|(@L&(wh\|inv))\|(@M&(raw\|inv))\|(@D&(adm\|pm\|inv))\|(@B&br)\|(@Q&inv)` | Login, test mode o‘chiq, QR bo‘sh emas, scope o‘zgarmagan. 403, 404 yoki null matn → ko‘rsatilmaydi. | [X363](../end-to-end/18.md#x363) |
| X363-M | specific | `@ARH` | `1` | `rcut\|(@H&split)\|(@A&(qr\|qm\|inv))\|master\|metalwork\|(@L&(wh\|inv))\|(@M&(raw\|inv))\|(@D&(adm\|pm\|inv))\|(@B&br)\|(@Q&inv)` | Login, test mode o‘chiq, QR bo‘sh emas, scope o‘zgarmagan. 403, 404 yoki null matn → ko‘rsatilmaydi. | [X363](../end-to-end/18.md#x363) |
| X363-Z | specific | `@ARH` | `1` | `rcut\|(@H&split)\|(@A&(qr\|qm\|inv))\|master\|metalwork\|(@L&(wh\|inv))\|(@M&(raw\|inv))\|(@D&(adm\|pm\|inv))\|(@B&br)\|(@Q&inv)` | Login, test mode o‘chiq, QR bo‘sh emas, scope o‘zgarmagan. 403, 404 yoki null matn → ko‘rsatilmaydi. | [X363](../end-to-end/18.md#x363) |
| X363-Q | specific | `@ARH` | `1` | `rcut\|(@H&split)\|(@A&(qr\|qm\|inv))\|master\|metalwork\|(@L&(wh\|inv))\|(@M&(raw\|inv))\|(@D&(adm\|pm\|inv))\|(@B&br)\|(@Q&inv)` | Login, test mode o‘chiq, QR bo‘sh emas, scope o‘zgarmagan. 403, 404 yoki null matn → ko‘rsatilmaydi. | [X363](../end-to-end/18.md#x363) |
| X363-L | specific | `@ARH` | `1` | `rcut\|(@H&split)\|(@A&(qr\|qm\|inv))\|master\|metalwork\|(@L&(wh\|inv))\|(@M&(raw\|inv))\|(@D&(adm\|pm\|inv))\|(@B&br)\|(@Q&inv)` | Login, test mode o‘chiq, QR bo‘sh emas, scope o‘zgarmagan. 403, 404 yoki null matn → ko‘rsatilmaydi. | [X363](../end-to-end/18.md#x363) |
| X454-A | other | `1` | `1` | `recv\|(@D&adm)\|reader\|master\|metalwork\|(@H&split)` | Ro‘yxat va status filtri. | [X454](../end-to-end/25.md#x454) |
| X454-T | other | `1` | `1` | `recv\|(@D&adm)\|reader\|master\|metalwork\|(@H&split)` | Ro‘yxat va status filtri. | [X454](../end-to-end/25.md#x454) |
| X454-D | specific | `1` | `1` | `recv\|(@D&adm)\|reader\|master\|metalwork\|(@H&split)` | Ro‘yxat va status filtri. | [X454](../end-to-end/25.md#x454) |
| X454-H | other | `1` | `1` | `recv\|(@D&adm)\|reader\|master\|metalwork\|(@H&split)` | Ro‘yxat va status filtri. | [X454](../end-to-end/25.md#x454) |
| X454-Z | other | `1` | `1` | `recv\|(@D&adm)\|reader\|master\|metalwork\|(@H&split)` | Ro‘yxat va status filtri. | [X454](../end-to-end/25.md#x454) |
| X455-D | other | `@ARTHZ` | `(@A&qr)\|master\|metalwork\|(@H&split)` | `recv\|(@D&adm)\|reader\|master\|metalwork\|(@H&split)` | Assigned apparatus, active o‘qilgan, bo‘sh quti yoki QR tanlovi. | [X455](../end-to-end/25.md#x455) |
| X455-W | other | `@ARTHZ` | `(@A&qr)\|master\|metalwork\|(@H&split)` | `recv\|(@D&adm)\|reader\|master\|metalwork\|(@H&split)` | Assigned apparatus, active o‘qilgan, bo‘sh quti yoki QR tanlovi. | [X455](../end-to-end/25.md#x455) |
| X456-D | specific | `@ARTHZ` | `1` | `recv\|(@D&adm)\|reader\|master\|metalwork\|(@H&split)` | assignedApparatus bo‘sh emas, tanlangan tabdagi ID mos, workerMode yoki T/H/Z sahifasi. H’da apparatusLabel null. | [X456](../end-to-end/25.md#x456) |
| X457-A | other | `1` | `1` | `recv\|(@D&adm)\|reader\|master\|metalwork\|(@H&split)` | Quti kodi yoki avvalgi cycle tanlangan. | [X457](../end-to-end/25.md#x457) |
| X457-T | other | `1` | `1` | `recv\|(@D&adm)\|reader\|master\|metalwork\|(@H&split)` | Quti kodi yoki avvalgi cycle tanlangan. | [X457](../end-to-end/25.md#x457) |
| X457-D | specific | `1` | `1` | `recv\|(@D&adm)\|reader\|master\|metalwork\|(@H&split)` | Quti kodi yoki avvalgi cycle tanlangan. | [X457](../end-to-end/25.md#x457) |
| X457-H | other | `1` | `1` | `recv\|(@D&adm)\|reader\|master\|metalwork\|(@H&split)` | Quti kodi yoki avvalgi cycle tanlangan. | [X457](../end-to-end/25.md#x457) |
| X457-Z | other | `1` | `1` | `recv\|(@D&adm)\|reader\|master\|metalwork\|(@H&split)` | Quti kodi yoki avvalgi cycle tanlangan. | [X457](../end-to-end/25.md#x457) |
| X458-D | specific | `1` | `1` | `recv\|(@D&adm)` | Mavjud quti, band emas. | [X458](../end-to-end/25.md#x458) |
| X466-D | specific | `1` | `1` | `recv\|(@D&adm)` | Qabul, manzil tanlovi yoki omborlar ekrani. | [X466](../end-to-end/25.md#x466) |
| X562-S | specific | `!@S` | `1` | `aw\|cat` | includeImages va serverdan haqiqiy URL. | [X562](../end-to-end/31.md#x562) |
| X612-T | specific | `!@T&(adm\|pm\|cat\|(@L&scale)\|(@M&raw))` | `1` | `aw\|pm\|cat\|qr\|raw\|scale` | role argumenti yo‘q tarmoq. T har doim preparationSnapshot dan foydalanadi. role berilsa D/B/L/M alohida ruxsat. | [X612](../end-to-end/16.md#x612) |
