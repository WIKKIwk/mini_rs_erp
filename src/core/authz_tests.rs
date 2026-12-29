use super::*;
use crate::core::apparatus_standard::ApparatusId;
use crate::core::auth::models::PrincipalRole;

#[test]
fn raw_material_split_role_has_only_its_independent_workspace_capability() {
    assert_eq!(
        capability_codes_for_role(PrincipalRole::HomashyoRezkachi),
        vec!["raw_material.split"]
    );
    let role = system_role_definitions()
        .into_iter()
        .find(|r| r.id == "homashyo_rezkachi")
        .unwrap();
    assert_eq!(role.base_role, Some(PrincipalRole::HomashyoRezkachi));
    assert_eq!(role.label, "Homashyo rezkachisi");
    for old in [
        PrincipalRole::Admin,
        PrincipalRole::Werka,
        PrincipalRole::Aparatchi,
        PrincipalRole::MaterialTaminotchi,
    ] {
        assert!(
            !capability_codes_for_role(old)
                .iter()
                .any(|c| c == "raw_material.split")
        );
    }
}

#[test]
fn aparatchi_system_role_assigns_to_customer_principal() {
    let roles = system_role_definitions();
    let role = roles
        .iter()
        .find(|role| role.id == "aparatchi")
        .expect("aparatchi role");
    assert_eq!(role.base_role, None);
    assert!(
        role.capability_codes
            .iter()
            .any(|code| code == "returned_paint.request.create")
    );

    let assignment = normalize_role_assignment(
        RoleAssignmentUpsert {
            principal_role: PrincipalRole::Customer,
            principal_ref: "CUS-1".to_string(),
            role_id: "aparatchi".to_string(),
            assigned_apparatus: vec!["apparatus:catalog:godex-001".to_string()],
            assigned_item_groups: Vec::new(),
        },
        &roles,
    )
    .expect("aparatchi assignment");

    assert_eq!(assignment.principal_role, PrincipalRole::Customer);
    assert_eq!(assignment.principal_ref, "CUS-1");
    assert_eq!(assignment.role_id, "aparatchi");
    assert_eq!(
        assignment.assigned_apparatus,
        vec!["apparatus:catalog:godex-001"]
    );
}

#[test]
fn aparatchi_system_role_assigns_to_aparatchi_principal() {
    let roles = system_role_definitions();
    let assignment = normalize_role_assignment(
        RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: "aparatchi - 4".to_string(),
            role_id: "aparatchi".to_string(),
            assigned_apparatus: vec!["apparatus:catalog:pechat-7-a".to_string()],
            assigned_item_groups: Vec::new(),
        },
        &roles,
    )
    .expect("aparatchi assignment");

    assert_eq!(assignment.principal_role, PrincipalRole::Aparatchi);
    assert_eq!(assignment.principal_ref, "aparatchi - 4");
}

#[test]
fn apparatus_scope_is_exact_id_and_rejects_titles() {
    let roles = system_role_definitions();
    let assignment = normalize_role_assignment(
        RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: "worker-1".to_string(),
            role_id: "aparatchi".to_string(),
            assigned_apparatus: vec!["apparatus:catalog:shared-001".to_string()],
            assigned_item_groups: Vec::new(),
        },
        &roles,
    )
    .expect("canonical apparatus assignment");
    let scope = assignment.apparatus_scope().expect("typed apparatus scope");
    assert_eq!(scope.len(), 1);
    assert_eq!(scope[0].as_str(), "apparatus:catalog:shared-001");
    assert!(assignment.allows_apparatus(&scope[0]));
    assert!(
        !assignment.allows_apparatus(&ApparatusId::new("apparatus:catalog:shared-0010").unwrap())
    );

    let title = normalize_role_assignment(
        RoleAssignmentUpsert {
            principal_role: PrincipalRole::Aparatchi,
            principal_ref: "worker-1".to_string(),
            role_id: "aparatchi".to_string(),
            assigned_apparatus: vec!["Shared apparatus".to_string()],
            assigned_item_groups: Vec::new(),
        },
        &roles,
    );
    assert!(matches!(
        title,
        Err(RoleAssignmentError::InvalidAssignedApparatus(_))
    ));
}

#[test]
fn qolipchi_system_role_has_qolip_capability() {
    let roles = system_role_definitions();
    let role = roles
        .iter()
        .find(|role| role.id == "qolipchi")
        .expect("qolipchi role");

    assert_eq!(role.base_role, Some(PrincipalRole::Qolipchi));
    assert!(
        role.capability_codes
            .iter()
            .any(|code| code == "qolip.manage")
    );
}

#[test]
fn material_taminotchi_system_role_has_raw_material_and_gscale_capabilities() {
    let roles = system_role_definitions();
    let role = roles
        .iter()
        .find(|role| role.id == "material_taminotchi")
        .expect("material taminotchi role");

    assert_eq!(role.base_role, Some(PrincipalRole::MaterialTaminotchi));
    for expected in [
        "gscale.catalog.read",
        "gscale.print",
        "rps.batch.manage",
        "catalog.item.create",
        "raw_material.assign",
    ] {
        assert!(
            role.capability_codes.iter().any(|code| code == expected),
            "missing capability {expected}"
        );
    }
    assert!(
        !role
            .capability_codes
            .iter()
            .any(|code| code == "admin.access")
    );
}

#[test]
fn material_taminotchi_assignment_keeps_item_group_scope() {
    let assignment = normalize_role_assignment(
        RoleAssignmentUpsert {
            principal_role: PrincipalRole::MaterialTaminotchi,
            principal_ref: "material-1".to_string(),
            role_id: "material_taminotchi".to_string(),
            assigned_apparatus: Vec::new(),
            assigned_item_groups: vec![
                " Kraska ".to_string(),
                "Kley".to_string(),
                "Kraska".to_string(),
            ],
        },
        &system_role_definitions(),
    )
    .expect("material assignment");

    assert_eq!(assignment.principal_role, PrincipalRole::MaterialTaminotchi);
    assert_eq!(assignment.role_id, "material_taminotchi");
    assert_eq!(assignment.assigned_item_groups, vec!["Kley", "Kraska"]);
}

#[test]
fn material_taminotchi_assignment_requires_item_group_scope() {
    let error = normalize_role_assignment(
        RoleAssignmentUpsert {
            principal_role: PrincipalRole::MaterialTaminotchi,
            principal_ref: "material-1".to_string(),
            role_id: "material_taminotchi".to_string(),
            assigned_apparatus: Vec::new(),
            assigned_item_groups: Vec::new(),
        },
        &system_role_definitions(),
    )
    .expect_err("material assignment needs item groups");

    assert_eq!(error, RoleAssignmentError::MissingAssignedItemGroups);
}

#[test]
fn core_system_role_rejects_wrong_principal_role() {
    let error = normalize_role_assignment(
        RoleAssignmentUpsert {
            principal_role: PrincipalRole::Customer,
            principal_ref: "CUS-1".to_string(),
            role_id: "werka".to_string(),
            assigned_apparatus: Vec::new(),
            assigned_item_groups: Vec::new(),
        },
        &system_role_definitions(),
    )
    .expect_err("werka customer assignment must fail");

    assert_eq!(error, RoleAssignmentError::RoleBaseMismatch);
}

#[test]
fn sales_manager_system_role_has_only_sales_planning_and_catalog_capabilities() {
    let role = system_role_definitions()
        .into_iter()
        .find(|role| role.id == "sales_manager")
        .expect("sales system role");
    assert!(role.system);
    assert_eq!(role.base_role, Some(PrincipalRole::SalesManager));
    let actual = role
        .capability_codes
        .into_iter()
        .collect::<std::collections::BTreeSet<_>>();
    let expected = [
        "sales.access",
        "production.map.read",
        "production.order.create",
        "production.order.edit",
        "production.map.edit",
        "catalog.item.read",
        "catalog.item.create",
        "catalog.item_group.read",
        "party.customer.read",
        "party.customer.manage",
        "push.token.manage",
    ]
    .into_iter()
    .map(str::to_string)
    .collect();
    assert_eq!(actual, expected);
    let custom = normalize_custom_role(RoleDefinitionUpsert {
        id: "sales_manager".into(),
        label: "Replacement".into(),
        base_role: None,
        capability_codes: vec!["admin.access".into()],
    });
    assert_eq!(custom, Err(RoleDefinitionError::ReservedId));
}

#[test]
fn director_system_role_cannot_manage_business_data() {
    let role = system_role_definitions().into_iter().find(|r| r.id == "director").unwrap();
    assert!(role.system);
    assert_eq!(role.base_role, Some(PrincipalRole::Director));
    assert!(role.capability_codes.iter().any(|code| code == "director.access"));
    assert!(role.capability_codes.iter().all(|code| matches!(code.as_str(),
        "director.access" | "push.token.manage" | "production.map.read")));
}

#[test]
fn otk_is_an_independent_system_role_without_operator_or_admin_access() {
    let role = system_role_definitions().into_iter().find(|r| r.id == "otk").unwrap();
    assert!(role.system);
    assert_eq!(role.base_role, Some(PrincipalRole::Otk));
    assert_eq!(role.capability_codes, ["otk.access"]);
    for other in [PrincipalRole::Admin, PrincipalRole::Aparatchi, PrincipalRole::ChiqindiQabulchi] {
        assert!(!capability_codes_for_role(other).iter().any(|code| code == "otk.access"));
    }
}
