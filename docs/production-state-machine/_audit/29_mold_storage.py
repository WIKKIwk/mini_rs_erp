cover('rework.returned.retry',vdh='rwpartial')
pair('rwpartial','rework.open.return rework.returned.retry')
pair('mileold','mileage.off.meter mileage.off.begin mileage.active.correct')
pair('milefirst','mileage.off.begin mileage.active.meter')
ref('mpstore','b:postgres_qolip/paddons','owner','molds','paddon','snapshot')
ref('mpact','b:postgres_qolip/paddons/actions','action','check_available','paddon_action',116,127,142,168,177,190,200,225,238,254)
ref('mparch','b:postgres_qolip/paddons/archive','insert_archive','restore_entry','archive_action',51,86)
ref('mpnorm','l:qolip/paddons','normalize','storage_action',135,178,232)
ref('mpapi','a:qolip/paddons','paddon_action','archive_action','paddon_qr_print')
ref('mpsql','g:173',1,18,32)
ref('mpdel','g:180',1)
ref('moltr','b:postgres_inventory_movements_parts/part_02',120,184,299,430)
group('b:postgres_qolip/paddons/tests',"""mpround 135 QP create, add, lock, archive, inspect, restore, unlock, remove, ikki snapshot, retry.
mparch 305 Standalone arxiv atomar, qaytariladi.
mprace 386 Parallel membership va create retry.
mpdel 455 Faqat bo‘sh QP o‘chadi, tarix saqlanadi.""",'postgres')
group('l:qolip/paddons',"""mprev refuses_stale_unversioned_actions Revision shart.
mpsel canonicalizes_physical_selection Kodlar saralanadi.
mpid archive_restore_requires_visit_identity Restore visit bilan.
mpdelete delete_requires_a_current_revision Delete revision talab qiladi.
mpinvalid unknown_actions_and_empty_selection_fail Noma’lum yoki bo‘sh amal rad.""")
httptests('qolip_paddon_access',"""mpdeny 29 Boshqa rol rad.
mpinput 48 Method va format xatosi.""")
guard('mpkey','Actor role/ref + request_id. Normal input teng bo‘lsa scope qayta tekshirilib avvalgi response. Yangi create uchun bo‘sh ro‘yxat va mavjud Qolip ombori.','mpact mpnorm mpstore','Oldingi natija joriy snapshotdan farq qilishi mumkin. Body farqida conflict.','mpround mprace mpinput')
guard('mprev','Kod va expected_revision ≥1, PGdagi joriy qiymat teng. Yangi action faqat ruxsatli omborda.','mpnorm mpact mpstore','Paddon changed yoki scope xatosi.','mprev mpround mpdelete mpdeny')
guard('mpfree','1..1000 kod, case-normalized, bir omborli QP. Archive, bandlik, rework, transfer, custody mismatch va boshqa QP yo‘q.','mpact mpstore mpnorm','Qisman muvaffaqiyat yo‘q.','mprace mpsel mpinvalid')
guard('mppack','Unlocked, archived emas. Adddan keyin ≤1000. Remove ro‘yxati joriy a’zolardan.','mpact mpnorm','Band yoki stale selection.','mpround')
guard('mparch','Bo‘sh bo‘lmagan QP. Snapshotdagi har kod band emas, rework, transfer yoki custody mismatch yo‘q. Lock holati saqlanadi.','mpact mpstore','Empty yoki in_use.','mpround')
guard('mpback','Standalone restore uchun ayni ochiq entry_id, kind=qolip, current identity va omborlar mos. QP uchun revision va current code ga tegishli ochiq QP entry.','mparch mpact mpnorm','Visit yo‘q yoki o‘zgargan.','mpid mparch mpround')
guard('mpdel','Joriy QP active members soni nol. Soft delete predicate qayta tekshiriladi.','mpact mpdel','A’zo qolsa rad.','mpdel')
ent('mold_pallet','Qolip paddoni (QP)','QP-code × revision','mini_qolip_paddons, mini_qolip_paddon_members, mini_qolip_paddon_events, mini_qolip_storage_requests','Mahsulot paddoni alohida. Inspect ham revision o‘zgartiradi.','mpact mpnorm mpstore mpsql mpdel','Create empty → add → lock yoki archive → restore → unlock → remove → empty → delete.','mold_storage mold')
sts('mold_pallet',"""none Yaratilmagan.||absence
empty A’zo yo‘q, locked_at, archived_at, deleted_at NULL.
open A’zo bor, qulf yo‘q, arxivda emas.
locked locked_at bor, archived_at yo‘q.
archive_open archived_at bor, locked_at yo‘q.
archive_locked archived_at ham locked_at ham bor.
deleted deleted_at bor.|mpact mpdel|derived|IMPLEMENTED|Tarix saqlanadi.""",kind='derived')
def qpmove(a,m,title,cond,gu,db,add='',upd='',back='',deny='',revflag=False):
    action('mold_pallet',a,m,title,'mold',cond,'mpkey '+('mprev ' if a not in ['create','retry'] else '')+gu,'mpapi mpact mpnorm mpstore mpsql mpdel',db,'mold_storage',add=add,upd=upd,hist='Paddon event, revision va request receipt.' if a!='retry' else 'Oldingi response.',side='Membership yoki archive o‘zgarsa storage notify.',back=back,flow='mold_pallet',other='-',deny=deny,reverse=revflag)
qpmove('create','none>empty','QP yaratish','Bo‘sh paddon.','', 'Yangi QP sequence.',add='Paddon va create event.',back='Faqat bo‘sh holda delete.')
qpmove('add','empty,open>open locked,archive_open,archive_locked>D','Qolip qo‘shish','Fizik kodlar ko‘rsatilgan.','mpfree mppack','A’zolik ochiladi.',add='members',back='Remove.',deny='Lock yoki arxiv bor.')
qpmove('remove','open>open:part open>empty:last empty,locked,archive_open,archive_locked>D','A’zoni chiqarish','Tanlangan a’zolar.','mppack','Soft remove.',upd='removed_at, removed_by',back='Keyingi add yangi a’zolik.',deny='Aktiv a’zo yo‘q yoki qulf/arxiv bor.',revflag=True)
rows[tid('mold_pallet','open','remove','part')]['precondition']='Kamida bitta a’zo qoladi.'
rows[tid('mold_pallet','open','remove','last')]['precondition']='Barcha joriy a’zolar chiqariladi.'
qpmove('lock','open>locked empty,locked,archive_open,archive_locked>D','Qulflash','Bo‘sh emas va ochiq.','','Tahrir yopiladi.',upd='locked_at',back='Unlock.',deny='Faqat ochiq va a’zoli paddon.')
qpmove('unlock','locked>open empty,open,archive_open,archive_locked>D','Qulfni olish','Qulfli, arxivda emas.','','Qulf yechiladi.',upd='locked_at=NULL',deny='Qulf yo‘q yoki arxivda.',revflag=True)
qpmove('archive','open>archive_open locked>archive_locked empty,archive_open,archive_locked>D','Arxivlash','Joriy snapshot olinadi.','mparch','Arxiv visit ochiladi.',add='Archive entry, snapshot.',upd='archived_at',back='QP restore.',deny='Bo‘sh yoki oldin arxivlangan.')
qpmove('restore','archive_locked>locked archive_open>open empty,open,locked>D','Arxivdan qaytarish','Faol visit.','mpback','Lock saqlangan holda arxiv yopiladi.',upd='Entry restored_at/by, QP archived_at=NULL',deny='Arxivda emas.',revflag=True)
qpmove('inspect','empty,open,locked,archive_open,archive_locked>=','Tarkibni solishtirish','Kutilgan va kuzatilgan to‘plamlar.','','Found, missing, unexpected. Tarkib o‘zgarmaydi.',upd='revision + 1')
qpmove('delete','empty>deleted open,locked,archive_open,archive_locked>D','Bo‘sh QPni o‘chirish','Aktiv bo‘sh QP.','mpdel','CAS va deleted_at stamp.',upd='deleted_at, revision',deny='A’zolar bor yoki arxivda.')
qpmove('retry','empty,open,locked,archive_open,archive_locked,deleted>=','Mos request_id replay','Oldingi receipt va ruxsat.','','Eski javob. Yangi revision olinmaydi.')
cover('mold_pallet.none.create',vd='mpround mprace')
cover('mold_pallet.empty.add mold_pallet.open.lock mold_pallet.locked.archive mold_pallet.archive_locked.inspect',vsxh='mpround')
cover('mold_pallet.locked.remove',ng='mpround')
cover('mold_pallet.archive_locked.restore mold_pallet.locked.unlock mold_pallet.open.remove.part',vrsh='mpround')
cover('mold_pallet.archive_locked.retry',vd='mpround')
cover('mold_pallet.empty.delete',vh='mpdel',ng='mpdelete')
cover('mold_pallet.open.delete',ng='mpdel')
pair('mpround','mold_pallet.none.create mold_pallet.empty.add mold_pallet.open.lock mold_pallet.locked.archive mold_pallet.archive_locked.inspect mold_pallet.archive_locked.restore mold_pallet.locked.unlock mold_pallet.open.remove.part mold_pallet.open.lock mold_pallet.locked.archive mold_pallet.archive_locked.retry')
cover('mold_pallet.open.remove.last',vrh='mpdel')
cover('mold_pallet.deleted.retry',vdh='mpdel')
denrow=rows[tid('mold_pallet','deleted','add')]
denrow.update(verdict='DENIED',target=denrow['current'],precondition='deleted_at IS NULL filteridan o‘tmaydi.',database='Asosiy mutatsiya bajarilmaydi.')
cover('mold_pallet.deleted.add',ng='mpdel')
pair('mpdel','mold_pallet.open.remove.last mold_pallet.empty.delete mold_pallet.deleted.retry')
ref('mpphysical','b:postgres_qolip/paddons',(108,113))
ref('mpidentity','l:qolip/service_matches','qolip_location_matches_spec')
ref('mpowner','g:94',59,82)
ent('mold_storage','Qolip saqlash va harakat cheklovi','Fizik kod va location.id. A’zolik va ombor alohida','mini_qolip_storage_state(), mini_qolip_locations, mini_qolip_paddon_members, mini_qolip_archive_entries','Joy va transaction cheklovining kesimi. Oddiy bo‘lsa ham checkout, rework, lock tekshiriladi.','molhist molcat mpact mparch mpphysical moltr','Erkin → QP yoki mustaqil archive yoki transfer. Restore ayni tashuvchiga.','mold mold_pallet shipment checkout rework')
sts('mold_storage',"""loose Storage funksiya bo‘sh va transfer yo‘q. Joy ham bo‘lmasligi mumkin.
packed A’zolik removed_at NULL, QP archived_at NULL, storage state paddon.
archived Yakka qolip uchun archive entry.restored_at NULL.
packed_archive A’zolik saqlangan, QP archived_at mavjud. storage state archived.
transfer location.inventory_transfer_id bo‘sh emas. Transfer storage funksiyasidan tashqari.|moltr molcat""",kind='derived')
facet('mold_storage','mismatch','loose transfer','spec payload.warehouse va fizik location.warehouse mos emas.','QP va archive rad, standalone set Startda location match farqlanadi.','mpphysical mpidentity mpact moltr')
facet('mold_storage','uncelled','loose','Inventory receive dan keyin block bor, row_letter bo‘sh, column_number NULL.','Aniq cellga qo‘yish alohida amal.','moltr molloc')
facet('mold_storage','history_locked','loose','Hatto chiqarilgan QP member yoki yopilgan yakka archive entry mavjud.','ID rename va delete trigger bilan rad.','molhist')
action('mold_storage','stock','loose>= packed,archived,packed_archive>D','Joyga qo‘yish','mold','Ruxsatli block, spec va joy mos.','molcatalog','molapi molsvc molloc moltrigger','Upsert location.','mold',add='Kerak bo‘lsa spec/location.',upd='Quantity va joy.',deny='Storage trigger yopadi.',flow='mold_catalog')
action('mold_storage','move','loose>= packed,archived,packed_archive>D','Bir yoki bir nechta joyni ko‘chirish','mold','Eski location mavjud.','molmove','molhttp molsvc molloc moltrigger','Mos cellga transactionda ko‘chadi.','mold',upd='Target qty yoki yangi location.',delete='To‘liq ko‘chishda eski joy bo‘shashi mumkin.',back='Yangi move yangi tekshiruv bilan.',deny='Storage trigger yopadi.',flow='checkout')
action('mold_storage','pack','loose>packed packed,archived,packed_archive,transfer>D','QPga qo‘shish','mold','Ochiq QP.','mpfree mppack mprev','mpact mpphysical molhist','A’zolik kodi bilan band.','mold_pallet',add='Paddon member.',hist='added_by',back='Unlocked holda remove.',deny='check_available da mos emas.',flow='mold_pallet')
action('mold_storage','unpack','packed>loose packed_archive>D','QPdan chiqarish','mold','Ochiq QP va mos a’zo.','mppack mprev','mpact molhist','Removed_at stamp.','mold_pallet',upd='Member',hist='Eski ID va kod tarixi.',other='-',deny='Avval restore, kerak bo‘lsa unlock.',reverse=True,flow='mold_pallet')
action('mold_storage','archive','loose>archived packed,archived,packed_archive,transfer>D','Yakka kod arxivi','mold','Kodni yoki batchni tanlash.','mpkey mpfree','mparch mpact mpnorm mpphysical','Storage archived.','mold',add='Qolip visit va request.',hist='Snapshot.',back='Exact entry id.',deny='Band yoki boshqa scope.',flow='mold_archive')
action('mold_storage','restore','archived>loose packed_archive>D','Yakka kodni qaytarish','mold','Ayni eski visit va uy ombori.','mpback mpkey','mparch mpact mpnorm','Stamp restored_at va actor, joy saqlanadi.','mold',upd='Archive entry.',hist='Visit o‘chmaydi.',other='-',deny='Kind=paddon tashuvchini to‘liq qaytarish kerak.',reverse=True,flow='mold_archive')
for a,s,t,desc in [('group_archive','packed','packed_archive','QP bilan arxivga'),('group_restore','packed_archive','packed','QP bilan arxivdan')]:
    action('mold_storage',a,s+'>'+t,desc,'derived','Parent QP amaliga bog‘liq.','mparch' if a=='group_archive' else 'mpback','mpact molhist','Fizik joy va membership o‘zgarmaydi.','mold_pallet',upd='Parent archive status.',hist='A’zolar snapshoti.',other='-',reverse=a=='group_restore',flow='mold_pallet')
action('mold_storage','reserve','loose>transfer packed,archived,packed_archive,transfer>D','Omborlararo rezerv','inventory','Location mavjud va available.','move_new','mvasset moltr mvnew','Transfer ID o‘rnatiladi.','shipment',upd='Location.inventory_transfer_id',side='Issuance/Start guardi uchun transfer.',back='Cancel/reject yoki receive.',deny='storage_unavailable yoki reserved.',flow='shipment')
action('mold_storage','receive','transfer>loose','Omborlararo kirim','inventory','Destination receive_block mos.','move_step','moltr mvstep moveraw','Warehouse va block o‘zgaradi, row va column tozalanadi.','shipment mold',upd='Location va placement.',hist='Movement event.',side='Spec home mosligini qayta tekshirish zarur.',other='-',flow='shipment_action')
action('mold_storage','release','transfer>loose','Transfer cancel yoki reject','inventory','Transfer ID mos.','move_step','moltr mvstep','Bandlik yechiladi.','shipment',upd='inventory_transfer_id',hist='Shipment qarori.',other='-',reverse=True,flow='shipment_action')
cover('mold_storage.loose.move',vx='molmove molbatch',ng='molatomic')
cover('mold_storage.loose.stock',v='molloc')
cover('mold_storage.loose.pack',vx='mpround mprace')
cover('mold_storage.packed.unpack',vr='mpround mpdel')
cover('mold_storage.loose.archive mold_storage.archived.restore',vsh='mparch')
cover('mold_storage.archived.restore',r='mparch')
cover('mold_storage.packed.group_archive mold_storage.packed_archive.group_restore',vsxh='mpround')
cover('mold_storage.packed_archive.group_restore',r='mpround')
pair('mpround','mold_storage.loose.pack mold_storage.packed.group_archive mold_storage.packed_archive.group_restore mold_storage.packed.unpack')
pair('mparch','mold_storage.loose.archive mold_storage.archived.restore')
scenario('qparch','QP arxiv → inspect → restore → unlock → remove','mold_pallet.locked.archive mold_pallet.archive_locked.inspect mold_pallet.archive_locked.restore mold_pallet.locked.unlock mold_pallet.open.remove.part','Arxivda ham inspect revisionni oshiradi. Restore qulfni saqlaydi.','Eski visit, a’zolar, tekshiruv diff.','Yangi tarkib bilan yana lock, archive.','mpact mpnorm mpstore','mpround',loop=True)
inv('mp','Bir qolip bir vaqtda faqat bitta aktiv QPda. Arxivdan qaytarishda oldingi snapshot o‘zgarmaydi.','mold_storage mold_pallet mold','mold_storage.*.pack mold_storage.*.archive mold_pallet.*.archive mold_pallet.*.restore mold_pallet.*.inspect','Code lock, active member, trigger va revision.','Ruxsatli replay joriy revisionni ko‘rsatmasligi mumkin.','mpact mparch mpsql molhist','mpround mparch mprace','Offline inspectdan so‘ng ikki xil client bir revision bilan remove.')
link('mold_pallet','mold_storage','Archive','Har a’zo packed_archive. Restore packed ga qaytaradi.','mpact molhist','mpround')
link('mold_storage','mold','Saqlash','Katalog ko‘rinsa ham Start uchun packed/archived/transfer blok.','molcat moltrigger molcheck')
link('shipment','mold_storage','Receive','Block yangilanadi, cell bo‘shaydi.','moltr mvstep')
rev('mp','Yakka yoki QP archive production uchun bandlik ochadi.','Yakka entry orqali bo‘shaydi. QP restore uning eski qulfini va a’zolikni saqlaydi.','Visit va snapshot, history lock.','Archive davrida qo‘lda Start, rework va berish guard/triggerda blok.','Request retry avvalgi javob. Yangi so‘rovga joriy ID/revision zarur.','mpact mparch molhist moltrigger','mpround mparch')
spec('mpcustody','Standalone set member location A va home A.','Inventory transfer orqali B ga receipt, so‘ng prepare, pack va eski joyga qaytarish.','Joy va spec warehouse ni solishtirish, custody mismatch bo‘lsa pack rad. Oddiy item bilan standalone match shartini alohida tekshirish.','mold_storage.transfer.receive mold_storage.loose.pack mold.available.scan','moltr mpidentity mpphysical mpact mpowner')
question('mpcustody','Qolip boshqa omborga transferdan keyin katalog home ham o‘zgarishi kerakmi?','Location o‘zgaradi, pack custody mismatchni tekshiradi.','moltr mpidentity mpphysical mpowner')
