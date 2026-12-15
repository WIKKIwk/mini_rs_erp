ref('floorweb','a:admin/system/factory_locations','factory_locations','factory_location','factory_location_apparatus')
ref('floor','l:factory_locations_parts/part_01',(94,138),'refresh_apparatus_snapshots',(163,192),'required_name')
ref('floorpg','b:postgres_factory_location',(28,49),(65,81),(90,127),'insert_links','load_locations')
ref('floorddl','g:28',(20,43))
ref('floorfk','g:65',(1591,1594))
ref('floorsync','g:29',(98,126))
ref('flooruse','p:material_link_requests',(107,120))
ref('floorlayer','p:layer_remainder',(229,238),281)
httptests('factory_locations','floorrt 6 Apparat almashtirish ID va nomni o‘zgartirmaydi.')
group('l:factory_locations_parts/part_02',"""floorid 41 Yaratish, o‘chirish belgisi va inactive joyga yangi apparat. ID saqlanadi.
floornm 87 Uskuna nomi yangilanganda joy IDsi saqlanadi.
floorbad 136 Display name va eski ID rad etiladi.
floordup 158 Bo‘sh ro‘yxat bilan yaratish, takroriy nom va noma’lum uskuna rad.
floorret 188 Retired apparatga yangi bog‘lanish rad.""")
group('b:postgres_inline_tests',"""flsql 796 Joy va apparat FKlari uchun migration matni.
csql 355 Guruh migration matnidagi constraintlar.""",'migration')
role('floor','Ishlab chiqarish joyi sozlovchisi','FactoryLocationManage','Kanonik state ID. Ishchi session egasi bilan cheklanmaydi.','Bog‘lashda faol canonical ID.','Joyga apparat bog‘lash materialni ko‘chirmaydi.','floorweb floor floorpg')
ent('factory_location','Ishlab chiqarish joyi','state_ prefiksli ID','mini_factory_locations.active, mini_factory_location_apparatus_links va mini_inventory_locations','Joydagi real qoldiq va shu qoldiqni apparatga tanlash imkoniyati alohida.','floorweb floorpg floorsync flooruse floorlayer','Yaratish → active ↔ inactive. Ikki holatda ham nom va apparatlar ro‘yxati o‘zgaradi. Delete route topilmadi.','apparatus placement material link_request layer')
sts('factory_location',"""none Location ID hali yo‘q.|floorpg|absence
active active=true. Inventory kind=state faol.
inactive active=false. Mavjud apparat bog‘lanishlari o‘zi o‘chmaydi.""",'floorpg floorsync')
facet('factory_location','unlinked','active inactive','apparatus links bo‘sh','Ushbu joy apparat bilan cheklangan JOINga kirmaydi.','flooruse floorlayer floor','floordup')
guard('floorname','Trimdan so‘ng bo‘sh bo‘lmagan nom. lower(name) takrorlanmaydi.','floor floorddl floorpg','MissingName yoki DuplicateName','floordup flsql')
guard('floorlink','Har bir ID canonical, topilgan va active. BTreeSet takrorlarni yo‘qotadi. Bo‘sh ro‘yxat mumkin.','floor floorfk','InvalidApparatus','floorbad floorret floordup')
guard('floorid','Mavjud joy IDsi. PUT joy tahririda kamida name yoki active berilgan. Apparatlar ro‘yxati boshqa endpointda almashtiriladi.','floorweb floor floorpg','NotFound / invalid input','floorid floorrt')
for a,m,command,req in [
 ('create','none>active','POST yangi joy','floorname floorlink'),
 ('rename','active,inactive>=','PUT name, active berilmagan yoki o‘sha','floorid floorname'),
 ('activate','inactive,active>active','PUT active=true','floorid'),
 ('deactivate','active,inactive>inactive','PUT active=false','floorid'),
 ('replace','active,inactive>=','PUT apparatus_ids','floorid floorlink')]:
    create=a=='create'
    change=a=='replace'
    action('factory_location',a,m,command,'floor','Nom birga berilsa nom guardi ham amal qiladi. Active va name bitta PUTda yozilishi mumkin.',req,'floorweb floor floorpg floorsync floorddl floorfk flooruse floorlayer','Joy va bog‘lanishlar transactionda.' if create or change else 'Name va active COALESCE. Inventory joyi trigger bilan sinxron.','apparatus placement material link_request layer',add='Joy, inventory joyi va berilgan links.' if create else 'So‘ralgan apparat bog‘lanishlari' if change else '',upd='' if create else 'Joy timestampi' if change else 'Location va inventory mirror',delete='Oldingi bog‘lanishlar' if change else '',side='Faol joy va apparat bo‘yicha material so‘rovi va layer raw selection qayta hisoblanadi. Placement qatori ushbu writerda ko‘chmaydi.',back='Keyingi PUT bilan almashtirish mumkin. Snapshot rollback yoki CAS ko‘rinmadi.',flow='floor',other='-' if create else 'D',deny='Mavjud joy talab etiladi.',reverse=a=='activate')
cover('factory_location.none.create',vsx='floorid floorrt',v='floordup floornm',ng='floorbad floordup floorret',a='vfl82 vfl100')
cover('factory_location.active.deactivate factory_location.inactive.replace',vsx='floorid')
cover('factory_location.active.replace',vsx='floorrt',a='vfl82')
pair('floorid','factory_location.none.create factory_location.active.deactivate factory_location.inactive.replace')
pair('floorrt','factory_location.none.create factory_location.active.replace')
link('factory_location','link_request','Deactivate yoki apparatusni olib tashlash','Faol joy va mos apparat JOINi ushbu qoldiqni yangi variantlar qatoridan chiqaradi. Mavjud so‘rovni o‘zi bekor qilmaydi.','flooruse floorsync floorpg mreqpg')
link('factory_location','layer','Deactivate yoki rebind','Joy va apparat bo‘yicha raw tanlash hamda placed tekshiruvi o‘zgaradi.','floorlayer floorsync floorpg')
inv('floor','Joy faol va apparat unga bog‘langan bo‘lsa shu apparatning joy bo‘yicha filtri o‘tadi. Mavjud receiptning o‘zi yetmaydi.','factory_location placement layer link_request','factory_location.active.deactivate factory_location.inactive.activate factory_location.active.replace','SQL trigger va ikkita alohida JOIN.','Tanlovdan so‘ng joy almashtirilsa, save vaqtida o‘qilgan ma’lumotni alohida tekshirish zarur.','floorsync flooruse floorlayer floorpg','','Faollikni o‘zgartirishdan oldin va keyin bir xil receipt ID bilan tanlash va yozish.')
spec('floor','Faol joyda raw receipt, J1 → M1. M2 uchun link yo‘q.','So‘rovni ochish, J1ni inactive qilish, M2ga bog‘lash, qayta faollashtirish.','Yangi ro‘yxatda M1 uchun variant yo‘q. M2ga joy active bo‘lgandagina chiqishi mumkin. Placement ID o‘zgarmaydi. Avval ochilgan dialogning save natijasini qayd etish.','factory_location.active.deactivate factory_location.inactive.replace factory_location.inactive.activate','flooruse floorlayer floorsync','P2')
vanchors('vfloor',('ad:factory_locations',22,84,158,216),('f:admin/presentation/admin_factory_locations_screen_widgets_part_01',(75,108),(159,172),(196,209)),('f:admin/presentation/admin_factory_locations_screen_widgets_part_02',111))
vtest('vfl','admin_factory_locations_test',[33,64,82,100],'api')
vtest('vfl','admin_factory_locations_test',[121,138])
par('floor','GET/POST/PUT','!factory-locations !factory-locations/{id} !factory-locations/{id}/apparatus','Joylar ekrani → nom, faollik va tanlangan apparat IDlari.','name, active yoki apparatus_ids. Faqat o‘zgargan to‘plam uchun PUT.','Yangi ID yoki update, links uchun replace va inventory trigger.','Joy va apparatlar snapshoti.','saved.id bo‘yicha ro‘yxatni yangilaydi.','vfloor floorweb floor floorpg floorsync','vfl33 vfl64 vfl82 vfl100 vfl121 vfl138 floorid floorrt')

ref('collweb','a:admin/system/apparatus_collections','apparatus_collections','apparatus_collection')
ref('coll','l:apparatus_collections',(115,151),'resolve_apparatus','normalized_name','valid_revision')
ref('collpg','b:postgres_apparatus_collection','create','update','delete','insert_members','revision_miss')
ref('collddl','g:75',(1,35))
httptests('apparatus_collections',"""cnew 4 Create, LIST, sort va dedup. Kanonik apparat o‘zgarmaydi.
ccas 78 Update rev 2. Eski revisionda Delete conflict. Joriy revision bilan 204, bo‘sh ro‘yxat.""")
ent('apparatus_collection','Sozlamadagi maxsus apparatlar guruhi','apparatus-collection ID va revision','mini_apparatus_collections va mini_apparatus_collection_members','Admin guruhiga kiritishning o‘zi worker assignment bermaydi.','collweb coll collpg collddl','Yangi group, to‘liq ro‘yxatni yangilash, joriy revision bilan o‘chirish.','apparatus assignment')
sts('apparatus_collection',"""none Shu ID uchun yozuv yo‘q.|collpg|absence
empty Yozuv mavjud, a’zolar soni nol.|coll collpg|derived
populated Kamida bitta canonical apparatus ID bog‘langan.|collpg collddl|derived""")
guard('collection','Trim qilingan nom 1…80, lower unique. Xom ro‘yxat ko‘pi bilan 500. Barchasi faol apparat, takrorlar chiqariladi.','coll collddl','InvalidApparatus, TooManyApparatus yoki nom xatosi','cnew csql')
guard('collectionrev','Guruh IDsi va expected_revision > 0, DBdagi qiymatga teng.','coll collpg','NotFound / RevisionConflict','ccas')
for a,m in [('create','none>empty:zero none>populated:members'),('replace','empty,populated>empty:zero empty,populated>populated:members'),('delete','empty,populated>none')]:
    c=a=='create'
    d=a=='delete'
    action('apparatus_collection',a,m,{'create':'POST guruh','replace':'PUT nom va a’zolar','delete':'DELETE joriy revision'}[a],'catalog','Zero tarmoqda IDlar bo‘sh. Members tarmoqda to‘plam bo‘sh emas.' if not d else 'ID va revision yetarli.','collection' if c else 'collectionrev' if d else 'collection collectionrev','collweb coll collpg collddl','DELETE CAS va a’zolar CASCADE.' if d else 'Guruh rev=1 va members tx.' if c else 'CAS revision+1 va members replace tx.','apparatus',add='' if d else 'Guruh va members' if c else 'Yangilangan to‘plam a’zolari',upd='Guruh nomi, vaqt va revision' if a=='replace' else '',delete='Guruh bilan bog‘langan members va guruh' if d else '' if c else 'Eski a’zolar',side='Kanonik apparatning o‘ziga yozmaydi.',back='Guruh saqlanib tursa yangi revision. Delete ortidan yangi ID.',flow='collection',other='-' if c else 'D',deny='Guruh IDsi topilishi kerak.')
cover('apparatus_collection.none.create.members',vx='cnew ccas',u='vcl151',a='vcl69')
cover('apparatus_collection.populated.replace.members apparatus_collection.populated.delete',vs='ccas',a='vcl69')
cover('apparatus_collection.populated.delete',ng='ccas')
pair('ccas','apparatus_collection.none.create.members apparatus_collection.populated.replace.members apparatus_collection.populated.delete')
link('apparatus_collection','apparatus','Yaratish, a’zolikni almashtirish yoki Delete','Alohida FK jadvali. Revision apparat headiga tegmaydi.','collddl collpg coll','cnew vcl69')
vanchors('vcollection',('ad:admin_items_MobileApiAdminItems_methods_01',449),('ad:admin_items_MobileApiAdminItems_methods_02',5,38,60,113,131,158),('f:admin/presentation/admin_apparatus_settings_screen__AdminApparatusSettingsScreenState_methods_02',(145,168),(318,327)))
vtest('vcl','admin_apparatus_master_data_test_cases_resplit_part_01',[69],'api')
vtest('vcl','admin_apparatus_master_data_test_cases_resplit_part_01',[117,151])
par('collection','GET/POST/PUT/DELETE','!apparatus-collections !apparatus-collections/{id}','Apparatus settings → custom group editor, tanlangan IDlar, delete tasdig‘i.','name va apparatus_ids. O‘zgartirish va o‘chirishda expected_revision.','Kanonik IDlar saralanadi, name va revision tekshiriladi. TX guruh va a’zolarga yozadi.','Collection yoki 204.','_replaceCollection(saved) yoki ID bo‘yicha chiqarish.','vcollection collweb coll collpg','vcl69 vcl117 vcl151 cnew ccas')
ref('aasxweb','a:admin/system/apparatus_aasx','apparatus_aasx','export_apparatus','expected_revision')
ref('aasxsvc','l:apparatus_standard/service/mod',(232,256))
ref('aasxrev','l:apparatus_standard/service/repository',(183,195))
group('e:src/http/admin_route_tests/apparatus_aasx','apimp 14 Import, stale import 409, katta paket 413. PG revision va outbox soni.','postgres-http')
guard('aasx','POST ≤16 MiB, If-Match revision, yaroqli canonicalized paket va pathdagi ID.','aasxweb aasxsvc machdb','400, 413 yoki IdentityConflict / RevisionConflict','apimp apupdate')
action('apparatus','aasx','active>=:current active>retired:retire','Canonical AASX import','catalog','Imported draftda active bo‘lsa current, retirement sababli retired bo‘lsa retire.','apparatus aasx','aasxweb aasxsvc aasxrev mach machv machdb','Yangi revision va artifact, head va derived projection commit.','machine routing schedule assignment',add='Revision, AASX, change outbox',upd='Head va projection',hist='AasxImport, SHA256 source_reference, vaqt va actor',side='apparatus_updated va production_maps.notify_live.',back='Joriy active bo‘lsa boshqa valid draft. Retired uchun qayta import rad.',flow='aasx',other='D',deny='Mavjud faol apparat talab etiladi.')
cover('apparatus.active.aasx.current',vsh='apupdate apimp',ng='apimp')
par('aasx','GET/POST','!apparatus/{id}/aasx','V2da /aasx paket importi yoki eksporti uchun bevosita chaqiruvchi aniqlanmadi.','ERP GET ETag, POST If-Match va bytes.','Paket identifikatori, head revision va lifecycle guard. TX canonical update.','Artifact yoki committed canonical apparatus.','Live notification. V2da to‘g‘ridan-to‘g‘ri importdan keyingi handler aniqlanmadi.','aasxweb aasxsvc aasxrev machdb','apimp apupdate','NO_CLIENT','V2dagi model metadata maydonlari paket importi dalili bo‘lmaydi.')
