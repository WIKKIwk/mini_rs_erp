# V2 yo‘llari va holat manbalari

[Indeks](INDEX.md) · [Rollar](roles.md) · [HTTP mijozlari](HTTP.md) · [Aloqa va tiklash](rules/sync.md)

79 ta nomlangan navigatsiya konteksti. Bir ekran ko‘p amalni bajarishi va bir xil API bir necha ekrandan ishlatilishi mumkin. Kartaga aloqa ish oqimi bo‘yicha berildi. Amaldagi yozish yo‘lini HTTP kartasidagi metod va chaqiruvchi bilan tekshiring. Modal, ichki widget va serverning o‘zi chaqiradigan amalda mustaqil AppRoutes kaliti bo‘lmasligi mumkin.

## Tekshiruv tartibi

1. [`_appRouterOnGenerateRoute`:6](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L6) → [`canOpenRoute`:11](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class.dart#L11) → [`allows`:22](../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L22). Paddon yo‘lida query dan path ajratiladi. Tayyorlov ishchisiga profil bo‘yicha maxsus erta javob bor. Keyin umumiy yo‘llar, login va profil tekshiruvi.
2. [`allows`:54](../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L54) kunlik chiqindi va [`allows`:58](../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L58) qabulchi, [`allows`:65](../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L65) metallash, [`allows`:71](../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L71) xomashyo paddoni va inventar uchun alohida qaror qiladi.
3. [`allows`:84](../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L84) master va brigader ro‘yxatidan darhol javob qaytaradi. Shuning uchun keyin keladigan admin cheklovini oldingi ruxsatga qo‘shmang. [`allows`:94](../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L94) tayyorlov boshqaruvi va sales ro‘yxatini, [`allows`:102](../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L102) qolip, sozlamalar va split rolini tekshiradi. Oxirida [`allows`:116](../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L116) ro‘yxatda kamida bitta huquqni so‘raydi, noma’lum nom yopiq.
4. [BR-SYNC-001](rules/sync.md#br-sync-001) · [BR-SYNC-002](rules/sync.md#br-sync-002) · [BR-SYNC-004](rules/sync.md#br-sync-004) · [BR-SYNC-011](rules/sync.md#br-sync-011) · [BR-SYNC-013](rules/sync.md#br-sync-013) ro‘yxat, to‘liq nazorat, live delta, cache va hisob almashtirishni ajratadi. O‘qilgan row yoki xotiradagi tugma serverdagi qayta tekshiruvni almashtirmaydi.

## Route-adminAdditionalSettings

[`/admin-additional-settings`:64](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L64) → [`AppRoutes.adminAdditionalSettings`:288](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L288) · [`Tekshiruv`:152](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L152)

Umumiy tarmoq — `admin.access`. Ro‘yxat — [`rezkaMasterRoutes`:11](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L11) · [`brigaderRoutes`:30](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L30).

[BR-MACHINE-005](rules/machine.md#br-machine-005) · [BR-PADDON-002](rules/paddon.md#br-paddon-002) · [BR-QOLIP-002](rules/qolip.md#br-qolip-002)

## Route-adminApparatusCreate

[`/admin-apparatus-create`:88](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L88) → [`AppRoutes.adminApparatusCreate`:394](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L394) · [`Tekshiruv`:197](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L197)

Umumiy tarmoq — `admin.access`, `production.map.manage`. Ro‘yxat — [`brigaderRoutes`:54](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L54).

[BR-MACHINE-007](rules/machine.md#br-machine-007)

## Route-adminApparatusGroups

[`/admin-apparatus-groups`:83](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L83) → [`AppRoutes.adminApparatusGroups`:371](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L371) · [`Tekshiruv`:190](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L190)

Umumiy tarmoq — `admin.access`, `production.map.manage`. Ro‘yxat — [`brigaderRoutes`:29](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L29).

[BR-MACHINE-009](rules/machine.md#br-machine-009)

## Route-adminApparatusSettings

[`/admin-apparatus-settings`:82](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L82) → [`AppRoutes.adminApparatusSettings`:368](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L368) · [`Tekshiruv`:189](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L189)

Umumiy tarmoq — `admin.access`, `production.map.manage`. Ro‘yxat — [`brigaderRoutes`:28](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L28).

[BR-MACHINE-001](rules/machine.md#br-machine-001) · [BR-MACHINE-007](rules/machine.md#br-machine-007) · [BR-MACHINE-008](rules/machine.md#br-machine-008) · [BR-QUEUE-006](rules/queue.md#br-queue-006)

## Route-adminCalculate

[`/admin-calculate`:59](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L59) → [`AppRoutes.adminCalculate`:260](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L260) · [`Tekshiruv`:127](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L127)

Umumiy tarmoq — `admin.access`, `production.map.manage`, `production.order.create`, `production.order.edit`. Ro‘yxat — [`brigaderRoutes`:19](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L19) · [`salesManagerRoutes`:77](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L77).

[BR-MAP-006](rules/map.md#br-map-006) · [BR-CALC-002](rules/calc.md#br-calc-002) · [BR-CALC-003](rules/calc.md#br-calc-003) · [BR-PLAN-002](rules/plan.md#br-plan-002) · [BR-PLAN-004](rules/plan.md#br-plan-004) · [BR-PLAN-005](rules/plan.md#br-plan-005) · [BR-PLAN-006](rules/plan.md#br-plan-006) · [BR-PLAN-007](rules/plan.md#br-plan-007) · [BR-PLAN-009](rules/plan.md#br-plan-009)

## Route-adminCalculateMaterials

[`/admin-calculate-materials`:60](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L60) → [`AppRoutes.adminCalculateMaterials`:275](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L275) · [`Tekshiruv`:133](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L133)

Umumiy tarmoq — `admin.access`, `production.map.manage`. Ro‘yxat — [`brigaderRoutes`:36](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L36).

[BR-CALC-006](rules/calc.md#br-calc-006) · [BR-CALC-007](rules/calc.md#br-calc-007)

## Route-adminCalculateOrders

[`/admin-calculate-orders`:61](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L61) → [`AppRoutes.adminCalculateOrders`:278](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L278) · [`Tekshiruv`:137](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L137)

Umumiy tarmoq — `admin.access`, `production.map.manage`, `production.order.create`. Ro‘yxat — [`brigaderRoutes`:18](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L18) · [`salesManagerRoutes`:78](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L78).

[BR-CALC-004](rules/calc.md#br-calc-004) · [BR-PLAN-001](rules/plan.md#br-plan-001) · [BR-PLAN-003](rules/plan.md#br-plan-003)

## Route-adminCustomerCreate

[`/admin-customer-create`:100](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L100) → [`AppRoutes.adminCustomerCreate`:458](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L458) · [`Tekshiruv`:231](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L231)

Umumiy tarmoq — `party.customer.manage`. Ro‘yxat — [`brigaderRoutes`:42](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L42) · [`salesManagerRoutes`:82](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L82).

[BR-CATALOG-009](rules/catalog.md#br-catalog-009)

## Route-adminCustomerDetail

[`/admin-customer-detail`:101](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L101) → [`AppRoutes.adminCustomerDetail`:460](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L460) · [`Tekshiruv`:232](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L232)

Umumiy tarmoq — `party.customer.read`. Ro‘yxat — [`brigaderRoutes`:43](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L43) · [`salesManagerRoutes`:84](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L84).

[BR-CATALOG-003](rules/catalog.md#br-catalog-003)

## Route-adminEmergencyReset

[`/admin-emergency-reset`:67](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L67) → [`AppRoutes.adminEmergencyReset`:292](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L292) · [`Tekshiruv`:155](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L155)

Umumiy tarmoq — `admin.access`.

[BR-MAP-013](rules/map.md#br-map-013)

## Route-adminFactoryLocations

[`/admin-factory-locations`:79](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L79) → [`AppRoutes.adminFactoryLocations`:356](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L356) · [`Tekshiruv`:186](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L186)

Umumiy tarmoq — `factory.location.manage`. Ro‘yxat — [`brigaderRoutes`:32](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L32).

[BR-MACHINE-010](rules/machine.md#br-machine-010)

## Route-adminFactoryMap

[`/admin-factory-map`:78](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L78) → [`AppRoutes.adminFactoryMap`:354](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L354) · [`Tekshiruv`:185](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L185)

Umumiy tarmoq — `admin.access`. Ro‘yxat — [`brigaderRoutes`:17](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L17).

[BR-MACHINE-011](rules/machine.md#br-machine-011) · [BR-MACHINE-012](rules/machine.md#br-machine-012) · [BR-MACHINE-013](rules/machine.md#br-machine-013)

## Route-adminItemBulkMove

[`/admin-item-bulk-move`:108](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L108) → [`AppRoutes.adminItemBulkMove`:537](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L537) · [`Tekshiruv`:243](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L243)

Umumiy tarmoq — `catalog.item.bulk_move`. Ro‘yxat — [`brigaderRoutes`:24](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L24).

[BR-CATALOG-007](rules/catalog.md#br-catalog-007)

## Route-adminItemCreate

[`/admin-item-create`:105](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L105) → [`AppRoutes.adminItemCreate`:518](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L518) · [`Tekshiruv`:236](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L236)

Umumiy tarmoq — `catalog.item.read`, `catalog.item.create`, `catalog.item.bulk_move`. Ro‘yxat — [`brigaderRoutes`:47](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L47) · [`salesManagerRoutes`:85](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L85).

[BR-CATALOG-002](rules/catalog.md#br-catalog-002)

## Route-adminItemDetail

[`/admin-item-detail`:106](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L106) → [`AppRoutes.adminItemDetail`:525](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L525) · [`Tekshiruv`:241](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L241)

Umumiy tarmoq — `admin.access`. Ro‘yxat — [`brigaderRoutes`:48](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L48).

[BR-CATALOG-001](rules/catalog.md#br-catalog-001) · [BR-CATALOG-004](rules/catalog.md#br-catalog-004) · [BR-CATALOG-005](rules/catalog.md#br-catalog-005) · [BR-CATALOG-008](rules/catalog.md#br-catalog-008)

## Route-adminItemGroupCreate

[`/admin-item-group-create`:107](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L107) → [`AppRoutes.adminItemGroupCreate`:534](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L534) · [`Tekshiruv`:242](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L242)

Umumiy tarmoq — `catalog.item_group.manage`. Ro‘yxat — [`brigaderRoutes`:38](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L38).

[BR-CATALOG-006](rules/catalog.md#br-catalog-006)

## Route-adminOpeningWip

[`/admin-opening-wip`:73](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L73) → [`AppRoutes.adminOpeningWip`:327](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L327) · [`Tekshiruv`:169](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L169)

Umumiy tarmoq — `admin.access`, `production.map.manage`. Ro‘yxat — [`brigaderRoutes`:25](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L25).

[BR-WIP-002](rules/wip.md#br-wip-002) · [BR-WIP-003](rules/wip.md#br-wip-003) · [BR-WIP-004](rules/wip.md#br-wip-004)

## Route-adminProductionMapOrders

[`/admin-production-map-orders`:72](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L72) → [`AppRoutes.adminProductionMapOrders`:324](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L324) · [`Tekshiruv`:164](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L164)

Umumiy tarmoq — `admin.access`, `production.map.manage`, `production.map.read`. Ro‘yxat — [`brigaderRoutes`:21](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L21) · [`salesManagerRoutes`:80](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L80).

[BR-MACHINE-004](rules/machine.md#br-machine-004) · [BR-QUEUE-001](rules/queue.md#br-queue-001) · [BR-QUEUE-004](rules/queue.md#br-queue-004) · [BR-QUEUE-005](rules/queue.md#br-queue-005) · [BR-QUEUE-007](rules/queue.md#br-queue-007) · [BR-QUEUE-008](rules/queue.md#br-queue-008) · [BR-CLOSE-006](rules/close.md#br-close-006) · [BR-MAP-002](rules/map.md#br-map-002) · [BR-MAP-003](rules/map.md#br-map-003) · [BR-MAP-004](rules/map.md#br-map-004) · [BR-MAP-005](rules/map.md#br-map-005) · [BR-MAP-007](rules/map.md#br-map-007) · [BR-MAP-008](rules/map.md#br-map-008) · [BR-MAP-010](rules/map.md#br-map-010) · [BR-MAP-011](rules/map.md#br-map-011) · [BR-MAP-012](rules/map.md#br-map-012) · [BR-MAP-017](rules/map.md#br-map-017) · [BR-HISTORY-003](rules/history.md#br-history-003) · [BR-HISTORY-004](rules/history.md#br-history-004) · [BR-HISTORY-012](rules/history.md#br-history-012) · [BR-HISTORY-013](rules/history.md#br-history-013) · [BR-SYNC-005](rules/sync.md#br-sync-005) · [BR-SYNC-010](rules/sync.md#br-sync-010) · [BR-SYNC-011](rules/sync.md#br-sync-011) · [BR-SYNC-012](rules/sync.md#br-sync-012) · [BR-SYNC-013](rules/sync.md#br-sync-013) · [BR-MATERIAL-010](rules/material.md#br-material-010) · [BR-MATERIAL-011](rules/material.md#br-material-011)

## Route-adminProductionMapTest

[`/admin-production-map-test`:71](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L71) → [`AppRoutes.adminProductionMapTest`:300](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L300) · [`Tekshiruv`:159](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L159)

Umumiy tarmoq — `admin.access`, `production.map.manage`, `production.map.edit`. Ro‘yxat — [`brigaderRoutes`:20](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L20) · [`salesManagerRoutes`:79](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L79).

[BR-MAP-001](rules/map.md#br-map-001) · [BR-MAP-006](rules/map.md#br-map-006) · [BR-MAP-009](rules/map.md#br-map-009) · [BR-TRAIN-002](rules/train.md#br-train-002) · [BR-PLAN-008](rules/plan.md#br-plan-008)

## Route-adminProgressQrScan

[`/admin-progress-qr-scan`:76](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L76) → [`AppRoutes.adminProgressQrScan`:344](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L344) · [`Tekshiruv`:178](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L178)

Umumiy tarmoq — `admin.access`, `production.map.manage`, `apparatus.queue.read`, `apparatus.queue.manage`. Ro‘yxat — [`rezkaMasterRoutes`:5](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L5) · [`brigaderRoutes`:55](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L55).

[BR-WIP-001](rules/wip.md#br-wip-001) · [BR-QR-001](rules/qr.md#br-qr-001) · [BR-QR-002](rules/qr.md#br-qr-002) · [BR-QR-003](rules/qr.md#br-qr-003) · [BR-QR-004](rules/qr.md#br-qr-004) · [BR-HISTORY-008](rules/history.md#br-history-008)

## Route-adminQueuePolicies

[`/admin-queue-policies`:81](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L81) → [`AppRoutes.adminQueuePolicies`:361](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L361) · [`Tekshiruv`:188](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L188)

Umumiy tarmoq — `admin.access`, `production.map.manage`. Ro‘yxat — [`brigaderRoutes`:53](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L53).

[BR-QUEUE-003](rules/queue.md#br-queue-003)

## Route-adminRawMaterialAssignments

[`/admin-raw-material-assignments`:86](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L86) → [`AppRoutes.adminRawMaterialAssignments`:384](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L384) · [`Tekshiruv`:196](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L196)

Umumiy tarmoq — `raw_material.assign`. Ro‘yxat — [`brigaderRoutes`:35](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L35).

[BR-MATERIAL-002](rules/material.md#br-material-002) · [BR-MATERIAL-003](rules/material.md#br-material-003) · [BR-STOCK-016](rules/stock.md#br-stock-016) · [BR-MATERIAL-010](rules/material.md#br-material-010) · [BR-MATERIAL-011](rules/material.md#br-material-011)

## Route-adminRawMaterialRules

[`/admin-raw-material-rules`:85](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L85) → [`AppRoutes.adminRawMaterialRules`:381](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L381) · [`Tekshiruv`:195](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L195)

Umumiy tarmoq — `raw_material.rule.manage`. Ro‘yxat — [`brigaderRoutes`:34](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L34).

[BR-MATERIAL-009](rules/material.md#br-material-009)

## Route-adminRoles

[`/admin-roles`:69](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L69) → [`AppRoutes.adminRoles`:296](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L296) · [`Tekshiruv`:157](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L157)

Umumiy tarmoq — `role.capability.read`.

[BR-ACCESS-001](rules/access.md#br-access-001) · [BR-ACCESS-007](rules/access.md#br-access-007) · [BR-ACCESS-008](rules/access.md#br-access-008)

## Route-adminSuppliers

[`/admin-suppliers`:95](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L95) → [`AppRoutes.adminSuppliers`:448](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L448) · [`Tekshiruv`:218](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L218)

Umumiy tarmoq — `party.supplier.read`, `party.customer.read`. Ro‘yxat — [`brigaderRoutes`:22](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L22) · [`salesManagerRoutes`:83](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L83).

[BR-ACCESS-012](rules/access.md#br-access-012) · [BR-CATALOG-001](rules/catalog.md#br-catalog-001)

## Route-adminTraining

[`/admin-training`:66](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L66) → [`AppRoutes.adminTraining`:290](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L290) · [`Tekshiruv`:154](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L154)

Umumiy tarmoq — `admin.access`, `production.map.manage`.

[BR-TRAIN-001](rules/train.md#br-train-001) · [BR-TRAIN-002](rules/train.md#br-train-002) · [BR-TRAIN-003](rules/train.md#br-train-003) · [BR-TRAIN-006](rules/train.md#br-train-006) · [BR-TRAIN-007](rules/train.md#br-train-007) · [BR-TRAIN-008](rules/train.md#br-train-008)

## Route-adminUserCreate

[`/admin-user-create`:98](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L98) → [`AppRoutes.adminUserCreate`:454](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L454) · [`Tekshiruv`:225](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L225)

Umumiy tarmoq — `party.supplier.manage`, `party.customer.manage`, `werka.code.manage`. Ro‘yxat — [`brigaderRoutes`:40](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L40) · [`salesManagerRoutes`:81](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L81).

[BR-ACCESS-009](rules/access.md#br-access-009) · [BR-ACCESS-012](rules/access.md#br-access-012)

## Route-adminWarehouses

[`/admin-warehouses`:97](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L97) → [`AppRoutes.adminWarehouses`:452](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L452) · [`Tekshiruv`:220](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L220)

Umumiy tarmoq — `catalog.item.read`, `catalog.item_group.read`, `raw_material.assign`. Ro‘yxat — [`brigaderRoutes`:31](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L31).

[BR-STOCK-008](rules/stock.md#br-stock-008) · [BR-STOCK-009](rules/stock.md#br-stock-009) · [BR-STOCK-010](rules/stock.md#br-stock-010) · [BR-STOCK-011](rules/stock.md#br-stock-011)

## Route-adminWipBatches

[`/admin-wip-batches`:80](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L80) → [`AppRoutes.adminWipBatches`:359](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L359) · [`Tekshiruv`:187](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L187)

Umumiy tarmoq — `admin.access`, `production.map.manage`. Ro‘yxat — [`brigaderRoutes`:26](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L26).

[BR-WIP-005](rules/wip.md#br-wip-005)

## Route-adminWorkerDetail

[`/admin-worker-detail`:102](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L102) → [`AppRoutes.adminWorkerDetail`:490](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L490) · [`Tekshiruv`:233](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L233)

Umumiy tarmoq — `admin.access`. Ro‘yxat — [`brigaderRoutes`:44](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L44).

[BR-ACCESS-010](rules/access.md#br-access-010)

## Route-adminWorkerSettings

[`/admin-worker-settings`:96](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L96) → [`AppRoutes.adminWorkerSettings`:450](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L450) · [`Tekshiruv`:219](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L219)

Umumiy tarmoq — `admin.access`. Ro‘yxat — [`rezkaMasterRoutes`:10](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L10) · [`brigaderRoutes`:37](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L37).

[BR-ACCESS-008](rules/access.md#br-access-008) · [BR-ACCESS-010](rules/access.md#br-access-010) · [BR-ACCESS-011](rules/access.md#br-access-011) · [BR-MACHINE-002](rules/machine.md#br-machine-002) · [BR-MACHINE-006](rules/machine.md#br-machine-006) · [BR-PREP-001](rules/prep.md#br-prep-001) · [BR-PREP-007](rules/prep.md#br-prep-007)

## Route-apparatusDailyWork

[`/apparatus-daily-work`:92](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L92) → [`AppRoutes.apparatusDailyWork`:416](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L416) · [`Tekshiruv`:206](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L206)

Umumiy tarmoq — `apparatus.queue.read`, `apparatus.queue.manage`. Ro‘yxat — [`rezkaMasterRoutes`:6](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L6) · [`brigaderRoutes`:58](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L58).

[BR-CLOSE-001](rules/close.md#br-close-001) · [BR-HISTORY-001](rules/history.md#br-history-001) · [BR-HISTORY-012](rules/history.md#br-history-012)

## Route-apparatusPaddonDetail

[`/apparatus-paddon-detail`:94](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L94) → [`AppRoutes.apparatusPaddonDetail`:428](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L428) · [`Tekshiruv`:214](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L214)

Umumiy tarmoq — `apparatus.queue.read`, `apparatus.queue.manage`. Ro‘yxat — [`rezkaMasterRoutes`:9](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L9) · [`brigaderRoutes`:60](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L60).

[BR-PADDON-004](rules/paddon.md#br-paddon-004) · [BR-PADDON-005](rules/paddon.md#br-paddon-005) · [BR-PADDON-006](rules/paddon.md#br-paddon-006) · [BR-PADDON-007](rules/paddon.md#br-paddon-007) · [BR-PADDON-008](rules/paddon.md#br-paddon-008) · [BR-PADDON-009](rules/paddon.md#br-paddon-009)

## Route-apparatusPaddons

[`/apparatus-paddons`:93](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L93) → [`AppRoutes.apparatusPaddons`:420](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L420) · [`Tekshiruv`:210](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L210)

Umumiy tarmoq — `apparatus.queue.read`, `apparatus.queue.manage`. Ro‘yxat — [`rezkaMasterRoutes`:8](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L8) · [`brigaderRoutes`:59](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L59).

[BR-PADDON-001](rules/paddon.md#br-paddon-001) · [BR-PADDON-003](rules/paddon.md#br-paddon-003)

## Route-apparatusQueue

[`/apparatus-queue`:89](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L89) → [`AppRoutes.apparatusQueue`:402](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L402) · [`Tekshiruv`:198](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L198)

Umumiy tarmoq — `apparatus.queue.read`, `apparatus.queue.manage`. Ro‘yxat — [`rezkaMasterRoutes`:4](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L4) · [`brigaderRoutes`:56](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L56).

[BR-ACCESS-002](rules/access.md#br-access-002) · [BR-ACCESS-004](rules/access.md#br-access-004) · [BR-MACHINE-001](rules/machine.md#br-machine-001) · [BR-MACHINE-003](rules/machine.md#br-machine-003) · [BR-QUEUE-001](rules/queue.md#br-queue-001) · [BR-QUEUE-002](rules/queue.md#br-queue-002) · [BR-RUN-001](rules/run.md#br-run-001) · [BR-RUN-002](rules/run.md#br-run-002) · [BR-RUN-003](rules/run.md#br-run-003) · [BR-RUN-004](rules/run.md#br-run-004) · [BR-RUN-005](rules/run.md#br-run-005) · [BR-RUN-006](rules/run.md#br-run-006) · [BR-RUN-007](rules/run.md#br-run-007) · [BR-RUN-008](rules/run.md#br-run-008) · [BR-PAUSE-001](rules/pause.md#br-pause-001) · [BR-PAUSE-002](rules/pause.md#br-pause-002) · [BR-PAUSE-003](rules/pause.md#br-pause-003) · [BR-PAUSE-004](rules/pause.md#br-pause-004) · [BR-PAUSE-005](rules/pause.md#br-pause-005) · [BR-PAUSE-006](rules/pause.md#br-pause-006) · [BR-PAUSE-007](rules/pause.md#br-pause-007) · [BR-PAUSE-008](rules/pause.md#br-pause-008) · [BR-CANCEL-001](rules/cancel.md#br-cancel-001) · [BR-CANCEL-002](rules/cancel.md#br-cancel-002) · [BR-CANCEL-003](rules/cancel.md#br-cancel-003) · [BR-CANCEL-004](rules/cancel.md#br-cancel-004) · [BR-CANCEL-005](rules/cancel.md#br-cancel-005) · [BR-CANCEL-006](rules/cancel.md#br-cancel-006) · [BR-CLOSE-001](rules/close.md#br-close-001) · [BR-CLOSE-002](rules/close.md#br-close-002) · [BR-CLOSE-003](rules/close.md#br-close-003) · [BR-CLOSE-004](rules/close.md#br-close-004) · [BR-CLOSE-005](rules/close.md#br-close-005) · [BR-CLOSE-006](rules/close.md#br-close-006) · [BR-MAP-003](rules/map.md#br-map-003) · [BR-MAP-012](rules/map.md#br-map-012) · [BR-WIP-001](rules/wip.md#br-wip-001) · [BR-WIP-003](rules/wip.md#br-wip-003) · [BR-WIP-006](rules/wip.md#br-wip-006) · [BR-QR-001](rules/qr.md#br-qr-001) · [BR-QR-003](rules/qr.md#br-qr-003) · [BR-QR-004](rules/qr.md#br-qr-004) · [BR-QR-005](rules/qr.md#br-qr-005) · [BR-REZKA-001](rules/rezka.md#br-rezka-001) · [BR-REZKA-002](rules/rezka.md#br-rezka-002) · [BR-REZKA-003](rules/rezka.md#br-rezka-003) · [BR-REZKA-004](rules/rezka.md#br-rezka-004) · [BR-REZKA-005](rules/rezka.md#br-rezka-005) · [BR-REZKA-006](rules/rezka.md#br-rezka-006) · [BR-MATERIAL-001](rules/material.md#br-material-001) · [BR-MATERIAL-004](rules/material.md#br-material-004) · [BR-MATERIAL-005](rules/material.md#br-material-005) · [BR-MATERIAL-006](rules/material.md#br-material-006) · [BR-MATERIAL-007](rules/material.md#br-material-007) · [BR-MATERIAL-008](rules/material.md#br-material-008) · [BR-CALC-001](rules/calc.md#br-calc-001) · [BR-CALC-005](rules/calc.md#br-calc-005) · [BR-HISTORY-008](rules/history.md#br-history-008) · [BR-HISTORY-009](rules/history.md#br-history-009) · [BR-HISTORY-010](rules/history.md#br-history-010) · [BR-HISTORY-011](rules/history.md#br-history-011) · [BR-PADDON-003](rules/paddon.md#br-paddon-003) · [BR-QOLIP-001](rules/qolip.md#br-qolip-001) · [BR-QOLIP-002](rules/qolip.md#br-qolip-002) · [BR-QOLIP-003](rules/qolip.md#br-qolip-003) · [BR-WASTE-002](rules/waste.md#br-waste-002) · [BR-WASTE-004](rules/waste.md#br-waste-004) · [BR-WASTE-005](rules/waste.md#br-waste-005) · [BR-WASTE-006](rules/waste.md#br-waste-006) · [BR-WASTE-007](rules/waste.md#br-waste-007) · [BR-PAINT-001](rules/paint.md#br-paint-001) · [BR-SYNC-001](rules/sync.md#br-sync-001) · [BR-SYNC-002](rules/sync.md#br-sync-002) · [BR-SYNC-003](rules/sync.md#br-sync-003) · [BR-SYNC-004](rules/sync.md#br-sync-004) · [BR-SYNC-006](rules/sync.md#br-sync-006) · [BR-SYNC-008](rules/sync.md#br-sync-008) · [BR-SYNC-010](rules/sync.md#br-sync-010) · [BR-SYNC-011](rules/sync.md#br-sync-011) · [BR-SYNC-013](rules/sync.md#br-sync-013) · [BR-TRAIN-004](rules/train.md#br-train-004) · [BR-TRAIN-005](rules/train.md#br-train-005) · [BR-CLOSE-007](rules/close.md#br-close-007) · [BR-MATERIAL-010](rules/material.md#br-material-010)

## Route-boyoqchiAstatka

[`/boyoqchi-astatka`:149](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L149) → [`AppRoutes.boyoqchiAstatka`:663](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L663) · [`Tekshiruv`:94](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L94)

Umumiy tarmoq — `boyoqchi.access`.

[BR-PAINT-002](rules/paint.md#br-paint-002) · [BR-PAINT-003](rules/paint.md#br-paint-003) · [BR-PAINT-004](rules/paint.md#br-paint-004) · [BR-PAINT-005](rules/paint.md#br-paint-005)

## Route-boyoqchiHome

[`/boyoqchi-home`:129](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L129) → [`AppRoutes.boyoqchiHome`:616](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L616) · [`Tekshiruv`:78](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L78)

Umumiy tarmoq — `boyoqchi.access`.

[BR-PAINT-004](rules/paint.md#br-paint-004)

## Route-brigaderHome

[`/brigader-home`:57](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L57) → [`AppRoutes.brigaderHome`:256](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L256) · [`Tekshiruv`:126](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L126)

Umumiy tarmoq — `brigader.access`. Ro‘yxat — [`brigaderRoutes`:15](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L15).

[BR-ACCESS-003](rules/access.md#br-access-003)

## Route-gscaleMode

[`/gscale-mode`:117](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L117) → [`AppRoutes.gscaleMode`:577](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L577) · [`Tekshiruv`:46](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L46)

Umumiy tarmoq — `gscale.catalog.read`, `gscale.print`, `rps.batch.manage`.

[BR-PREP-011](rules/prep.md#br-prep-011) · [BR-BATCH-001](rules/batch.md#br-batch-001) · [BR-BATCH-002](rules/batch.md#br-batch-002) · [BR-BATCH-003](rules/batch.md#br-batch-003) · [BR-BATCH-004](rules/batch.md#br-batch-004) · [BR-BATCH-005](rules/batch.md#br-batch-005) · [BR-BATCH-006](rules/batch.md#br-batch-006) · [BR-BATCH-007](rules/batch.md#br-batch-007) · [BR-BATCH-008](rules/batch.md#br-batch-008)

## Route-inventoryMovements

[`/inventory-movements`:116](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L116) → [`AppRoutes.inventoryMovements`:237](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L237) · [`Tekshiruv`:65](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L65)

Umumiy tarmoq — `inventory.movement.manage`. Ro‘yxat — [`brigaderRoutes`:61](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L61).

[BR-STOCK-001](rules/stock.md#br-stock-001) · [BR-STOCK-002](rules/stock.md#br-stock-002) · [BR-STOCK-003](rules/stock.md#br-stock-003) · [BR-STOCK-004](rules/stock.md#br-stock-004) · [BR-STOCK-005](rules/stock.md#br-stock-005) · [BR-STOCK-006](rules/stock.md#br-stock-006) · [BR-STOCK-007](rules/stock.md#br-stock-007) · [BR-STOCK-008](rules/stock.md#br-stock-008) · [BR-MATERIAL-011](rules/material.md#br-material-011)

## Route-login

[`/`:2](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L2) → [`AppRoutes.login`:14](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L14) · [`Tekshiruv`:27](../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L27)

[BR-ACCESS-013](rules/access.md#br-access-013)

## Route-materialHistory

[`/material-history`:115](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L115) → [`AppRoutes.materialHistory`:234](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L234) · [`Tekshiruv`:58](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L58)

Umumiy tarmoq — `gscale.catalog.read`, `gscale.print`, `rps.batch.manage`, `catalog.item.create`, `raw_material.assign`.

[BR-BATCH-006](rules/batch.md#br-batch-006) · [BR-STOCK-012](rules/stock.md#br-stock-012) · [BR-MATERIAL-010](rules/material.md#br-material-010)

## Route-materialHome

[`/material-home`:113](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L113) → [`AppRoutes.materialHome`:226](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L226) · [`Tekshiruv`:51](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L51)

Umumiy tarmoq — `gscale.catalog.read`, `gscale.print`, `rps.batch.manage`, `catalog.item.create`, `raw_material.assign`.

[BR-BATCH-001](rules/batch.md#br-batch-001) · [BR-STOCK-012](rules/stock.md#br-stock-012) · [BR-STOCK-013](rules/stock.md#br-stock-013) · [BR-STOCK-014](rules/stock.md#br-stock-014) · [BR-STOCK-015](rules/stock.md#br-stock-015) · [BR-MATERIAL-010](rules/material.md#br-material-010) · [BR-MATERIAL-011](rules/material.md#br-material-011)

## Route-materialPaddons

[`/material-paddons`:114](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L114) → [`AppRoutes.materialPaddons`:229](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L229) · [`Tekshiruv`:71](../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L71)

[BR-PADDON-012](rules/paddon.md#br-paddon-012) · [BR-PADDON-013](rules/paddon.md#br-paddon-013) · [BR-PADDON-014](rules/paddon.md#br-paddon-014) · [BR-PADDON-015](rules/paddon.md#br-paddon-015)

## Route-materialTasks

[`/material-tasks`:75](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L75) → [`AppRoutes.materialTasks`:334](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L334) · [`Tekshiruv`:74](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L74)

Umumiy tarmoq — `raw_material.assign`.

[BR-MATERIAL-006](rules/material.md#br-material-006) · [BR-SYNC-007](rules/sync.md#br-sync-007)

## Route-metalayzer

[`/metalayzer`:143](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L143) → [`AppRoutes.metalayzer`:654](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L654) · [`Tekshiruv`:89](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L89)

Umumiy tarmoq — `metalayzer.access`.

[BR-METAL-001](rules/metal.md#br-metal-001) · [BR-METAL-002](rules/metal.md#br-metal-002)

## Route-metalayzerMaterials

[`/metalayzer-materials`:147](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L147) → [`AppRoutes.metalayzerMaterials`:656](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L656) · [`Tekshiruv`:92](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L92)

Umumiy tarmoq — `metalayzer.access`.

[BR-METAL-003](rules/metal.md#br-metal-003)

## Route-preparation

[`/preparation`:130](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L130) → [`AppRoutes.preparation`:618](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L618) · [`Tekshiruv`:79](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L79)

Umumiy tarmoq — `preparation.access`.

[BR-PREP-002](rules/prep.md#br-prep-002) · [BR-PREP-014](rules/prep.md#br-prep-014) · [BR-PREP-015](rules/prep.md#br-prep-015)

## Route-preparationApparatusWorkers

[`/preparation-apparatus-workers`:135](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L135) → [`AppRoutes.preparationApparatusWorkers`:629](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L629) · [`Tekshiruv`:84](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L84)

Umumiy tarmoq — `preparation.access`. Ro‘yxat — [`preparationManagementRoutes`:67](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L67).

[BR-PREP-003](rules/prep.md#br-prep-003) · [BR-PREP-006](rules/prep.md#br-prep-006) · [BR-CUT-010](rules/cut.md#br-cut-010)

## Route-preparationFormulas

[`/preparation-formulas`:132](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L132) → [`AppRoutes.preparationFormulas`:622](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L622) · [`Tekshiruv`:81](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L81)

Umumiy tarmoq — `preparation.access`.

[BR-FORMULA-001](rules/formula.md#br-formula-001) · [BR-FORMULA-002](rules/formula.md#br-formula-002) · [BR-FORMULA-003](rules/formula.md#br-formula-003) · [BR-FORMULA-004](rules/formula.md#br-formula-004) · [BR-FORMULA-005](rules/formula.md#br-formula-005) · [BR-FORMULA-006](rules/formula.md#br-formula-006) · [BR-FORMULA-007](rules/formula.md#br-formula-007) · [BR-FORMULA-008](rules/formula.md#br-formula-008) · [BR-SYNC-003](rules/sync.md#br-sync-003)

## Route-preparationProduction

[`/preparation-production`:133](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L133) → [`AppRoutes.preparationProduction`:625](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L625) · [`Tekshiruv`:82](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L82)

Umumiy tarmoq — `preparation.access`. Ro‘yxat — [`preparationManagementRoutes`:65](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L65).

[BR-HISTORY-005](rules/history.md#br-history-005) · [BR-HISTORY-006](rules/history.md#br-history-006) · [BR-HISTORY-007](rules/history.md#br-history-007) · [BR-FORMULA-008](rules/formula.md#br-formula-008) · [BR-SYNC-009](rules/sync.md#br-sync-009)

## Route-preparationTransferHistory

[`/preparation-transfer-history`:141](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L141) → [`AppRoutes.preparationTransferHistory`:638](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L638) · [`Tekshiruv`:87](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L87)

Umumiy tarmoq — `preparation.access`. Ro‘yxat — [`preparationManagementRoutes`:71](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L71).

[BR-PREP-016](rules/prep.md#br-prep-016)

## Route-preparationTransfers

[`/preparation-transfers`:140](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L140) → [`AppRoutes.preparationTransfers`:637](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L637) · [`Tekshiruv`:86](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L86)

Umumiy tarmoq — `preparation.access`. Ro‘yxat — [`preparationManagementRoutes`:70](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L70).

[BR-PREP-012](rules/prep.md#br-prep-012) · [BR-STOCK-006](rules/stock.md#br-stock-006)

## Route-preparationWarehouse

[`/preparation-warehouse`:131](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L131) → [`AppRoutes.preparationWarehouse`:620](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L620) · [`Tekshiruv`:80](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L80)

Umumiy tarmoq — `preparation.access`. Ro‘yxat — [`preparationManagementRoutes`:69](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L69).

[BR-PREP-008](rules/prep.md#br-prep-008) · [BR-PREP-009](rules/prep.md#br-prep-009) · [BR-PREP-010](rules/prep.md#br-prep-010) · [BR-PREP-011](rules/prep.md#br-prep-011) · [BR-PREP-012](rules/prep.md#br-prep-012) · [BR-PREP-013](rules/prep.md#br-prep-013) · [BR-PREP-016](rules/prep.md#br-prep-016)

## Route-preparationWorkerDaily

[`/preparation-worker-daily`:139](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L139) → [`AppRoutes.preparationWorkerDaily`:415](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L415) · [`Tekshiruv`:30](../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L30)

[BR-ACCESS-005](rules/access.md#br-access-005) · [BR-CUT-011](rules/cut.md#br-cut-011)

## Route-preparationWorkerQueue

[`/preparation-worker-queue`:138](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L138) → [`AppRoutes.preparationWorkerQueue`:635](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L635) · [`Tekshiruv`:29](../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L29)

[BR-ACCESS-005](rules/access.md#br-access-005) · [BR-CUT-004](rules/cut.md#br-cut-004) · [BR-CUT-005](rules/cut.md#br-cut-005) · [BR-CUT-006](rules/cut.md#br-cut-006) · [BR-CUT-008](rules/cut.md#br-cut-008) · [BR-CUT-009](rules/cut.md#br-cut-009) · [BR-SPLIT-003](rules/split.md#br-split-003) · [BR-SYNC-003](rules/sync.md#br-sync-003)

## Route-preparationWorkers

[`/preparation-workers`:137](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L137) → [`AppRoutes.preparationWorkers`:632](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L632) · [`Tekshiruv`:85](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L85)

Umumiy tarmoq — `preparation.access`. Ro‘yxat — [`preparationManagementRoutes`:68](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L68).

[BR-PREP-004](rules/prep.md#br-prep-004) · [BR-PREP-005](rules/prep.md#br-prep-005)

## Route-preparationWorkMap

[`/preparation-work-map`:134](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L134) → [`AppRoutes.preparationWorkMap`:627](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L627) · [`Tekshiruv`:83](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L83)

Umumiy tarmoq — `preparation.access`. Ro‘yxat — [`preparationManagementRoutes`:66](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L66).

[BR-CUT-001](rules/cut.md#br-cut-001) · [BR-CUT-002](rules/cut.md#br-cut-002) · [BR-CUT-003](rules/cut.md#br-cut-003) · [BR-CUT-007](rules/cut.md#br-cut-007) · [BR-CUT-011](rules/cut.md#br-cut-011) · [BR-CUT-012](rules/cut.md#br-cut-012)

## Route-profile

[`/profile`:44](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L44) → [`AppRoutes.profile`:183](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L183) · [`Tekshiruv`:28](../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L28)

[BR-ACCESS-014](rules/access.md#br-access-014) · [BR-ACCESS-015](rules/access.md#br-access-015) · [BR-ACCESS-016](rules/access.md#br-access-016)

## Route-qolipArchive

[`/qolip-archive`:124](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L124) → [`AppRoutes.qolipArchive`:607](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L607) · [`Tekshiruv`:72](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L72)

Umumiy tarmoq — `qolip.manage`.

[BR-QOLIP-012](rules/qolip.md#br-qolip-012) · [BR-QOLIP-013](rules/qolip.md#br-qolip-013)

## Route-qolipBlocks

[`/qolip-blocks`:119](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L119) → [`AppRoutes.qolipBlocks`:597](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L597) · [`Tekshiruv`:67](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L67)

Umumiy tarmoq — `qolip.manage`.

[BR-QOLIP-006](rules/qolip.md#br-qolip-006) · [BR-QOLIP-007](rules/qolip.md#br-qolip-007)

## Route-qolipCheckouts

[`/qolip-checkouts`:126](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L126) → [`AppRoutes.qolipCheckouts`:609](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L609) · [`Tekshiruv`:75](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L75)

Umumiy tarmoq — `qolip.manage`.

[BR-QOLIP-004](rules/qolip.md#br-qolip-004) · [BR-QOLIP-005](rules/qolip.md#br-qolip-005)

## Route-qolipLocationTransfer

[`/qolip-location-transfer`:127](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L127) → [`AppRoutes.qolipLocationTransfer`:611](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L611) · [`Tekshiruv`:76](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L76)

Umumiy tarmoq — `qolip.manage`.

[BR-QOLIP-006](rules/qolip.md#br-qolip-006)

## Route-qolipPaddons

[`/qolip-paddons`:123](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L123) → [`AppRoutes.qolipPaddons`:605](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L605) · [`Tekshiruv`:71](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L71)

Umumiy tarmoq — `qolip.manage`.

[BR-QOLIP-012](rules/qolip.md#br-qolip-012) · [BR-QOLIP-013](rules/qolip.md#br-qolip-013)

## Route-qolipProducts

[`/qolip-products`:120](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L120) → [`AppRoutes.qolipProducts`:599](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L599) · [`Tekshiruv`:68](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L68)

Umumiy tarmoq — `qolip.manage`.

[BR-QOLIP-008](rules/qolip.md#br-qolip-008) · [BR-QOLIP-013](rules/qolip.md#br-qolip-013) · [BR-QOLIP-014](rules/qolip.md#br-qolip-014) · [BR-PLAN-007](rules/plan.md#br-plan-007)

## Route-qolipProductTransfer

[`/qolip-product-transfer`:128](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L128) → [`AppRoutes.qolipProductTransfer`:614](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L614) · [`Tekshiruv`:77](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L77)

Umumiy tarmoq — `qolip.manage`.

[BR-QOLIP-010](rules/qolip.md#br-qolip-010)

## Route-qolipReworks

[`/qolip-reworks`:122](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L122) → [`AppRoutes.qolipReworks`:603](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L603) · [`Tekshiruv`:70](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L70)

Umumiy tarmoq — `qolip.manage`.

[BR-QOLIP-011](rules/qolip.md#br-qolip-011) · [BR-QOLIP-014](rules/qolip.md#br-qolip-014)

## Route-qolipSets

[`/qolip-sets`:121](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L121) → [`AppRoutes.qolipSets`:601](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L601) · [`Tekshiruv`:69](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L69)

Umumiy tarmoq — `qolip.manage`.

[BR-QOLIP-009](rules/qolip.md#br-qolip-009)

## Route-qolipTasks

[`/qolip-tasks`:125](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L125) → [`AppRoutes.qolipTasks`:329](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L329) · [`Tekshiruv`:73](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L73)

Umumiy tarmoq — `qolip.manage`.

[BR-SYNC-007](rules/sync.md#br-sync-007)

## Route-rawMaterialSplit

[`/raw-material-split`:142](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L142) → [`AppRoutes.rawMaterialSplit`:648](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L648) · [`Tekshiruv`:88](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L88)

Umumiy tarmoq — `raw_material.split`.

[BR-SPLIT-001](rules/split.md#br-split-001) · [BR-SPLIT-002](rules/split.md#br-split-002) · [BR-SPLIT-004](rules/split.md#br-split-004) · [BR-SPLIT-005](rules/split.md#br-split-005)

## Route-rawMaterialSplitHistory

[`/raw-material-split-history`:148](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L148) → [`AppRoutes.rawMaterialSplitHistory`:658](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L658) · [`Tekshiruv`:31](../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L31)

Umumiy tarmoq — `raw_material.split`.

[BR-SPLIT-001](rules/split.md#br-split-001) · [BR-SPLIT-006](rules/split.md#br-split-006)

## Route-rezkaSplit

[`/rezka-split`:150](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L150) → [`AppRoutes.rezkaSplit`:665](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L665) · [`Tekshiruv`:95](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L95)

Umumiy tarmoq — `rezka.split.manage`.

[BR-SPLIT-007](rules/split.md#br-split-007)

## Route-salesHome

[`/sales-home`:56](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L56) → [`AppRoutes.salesHome`:255](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L255) · [`Tekshiruv`:125](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L125)

Umumiy tarmoq — `sales.access`. Ro‘yxat — [`salesManagerRoutes`:75](../../../accord_mobile_v2/lib/src/app/access/role_routes.dart#L75).

[BR-ACCESS-006](rules/access.md#br-access-006)

## Route-wasteReceiving

[`/waste-receiving`:144](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L144) → [`AppRoutes.wasteReceiving`:650](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L650) · [`Tekshiruv`:90](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L90)

Umumiy tarmoq — `waste.receive`.

[BR-WASTE-002](rules/waste.md#br-waste-002) · [BR-WASTE-003](rules/waste.md#br-waste-003) · [BR-WASTE-008](rules/waste.md#br-waste-008) · [BR-WASTE-009](rules/waste.md#br-waste-009)

## Route-wasteWarehouses

[`/waste-warehouses`:146](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L146) → [`AppRoutes.wasteWarehouses`:652](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L652) · [`Tekshiruv`:91](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L91)

Umumiy tarmoq — `waste.receive`.

[BR-WASTE-009](rules/waste.md#br-waste-009)

## Route-werkaPaddonReceive

[`/werka-paddon-receive`:23](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L23) → [`AppRoutes.werkaPaddonReceive`:95](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L95) · [`Tekshiruv`:30](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L30)

Umumiy tarmoq — `werka.access`.

[BR-PADDON-010](rules/paddon.md#br-paddon-010)

## Route-werkaQrPreview

[`/werka-qr-preview`:22](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L22) → [`AppRoutes.werkaQrPreview`:92](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L92) · [`Tekshiruv`:29](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L29)

Umumiy tarmoq — `werka.access`.

[BR-PADDON-010](rules/paddon.md#br-paddon-010) · [BR-PADDON-011](rules/paddon.md#br-paddon-011)

## Route-werkaStockEntryLookup

[`/werka-stock-entry-lookup`:24](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L24) → [`AppRoutes.werkaStockEntryLookup`:98](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L98) · [`Tekshiruv`:31](../../../accord_mobile_v2/lib/src/app/access/route_capabilities.dart#L31)

Umumiy tarmoq — `werka.access`.

[BR-STOCK-017](rules/stock.md#br-stock-017)

## Route-workerDailyWaste

[`/worker-daily-waste`:145](../../../accord_mobile_v2/lib/src/app/app_routes.dart#L145) → [`AppRoutes.workerDailyWaste`:418](../../../accord_mobile_v2/lib/src/app/app_router_AppRouter_resplit_class_AppRouter_resplit2_static_methods_01.dart#L418) · [`Tekshiruv`:32](../../../accord_mobile_v2/lib/src/app/access/route_access.dart#L32)

[BR-ACCESS-005](rules/access.md#br-access-005) · [BR-WASTE-001](rules/waste.md#br-waste-001)
