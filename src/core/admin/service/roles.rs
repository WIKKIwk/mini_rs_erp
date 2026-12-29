use std::collections::{BTreeSet, VecDeque};

use super::*;
use crate::core::admin::service::helpers::dedupe_strings;

impl AdminService {
    pub async fn principal_is_active(&self, principal: &Principal) -> Result<bool, AdminPortError> {
        match &self.state_port {
            Some(port) => port.account_is_active(principal.ref_.trim()).await,
            None => Ok(AdminState::default().is_active()),
        }
    }

    pub fn with_role_store(mut self, role_store: Arc<dyn RoleDefinitionStorePort>) -> Self {
        self.role_store = role_store;
        self
    }

    pub async fn role_definitions(&self) -> Result<Vec<RoleDefinition>, AdminPortError> {
        self.all_role_definitions().await
    }

    async fn all_role_definitions(&self) -> Result<Vec<RoleDefinition>, AdminPortError> {
        let mut roles = system_role_definitions();
        let system_role_ids: std::collections::BTreeSet<String> =
            roles.iter().map(|role| role.id.clone()).collect();
        roles.extend(
            self.role_store
                .role_definitions()
                .await
                .map_err(|_| AdminPortError::LookupFailed)?
                .into_iter()
                .filter(|role| !system_role_ids.contains(&role.id)),
        );
        roles.sort_by(|left, right| {
            left.system
                .cmp(&right.system)
                .reverse()
                .then_with(|| left.id.cmp(&right.id))
        });
        Ok(roles)
    }

    pub async fn role_assignments(&self) -> Result<Vec<RoleAssignment>, AdminPortError> {
        self.role_store
            .role_assignments()
            .await
            .map_err(|_| AdminPortError::LookupFailed)
    }

    pub async fn upsert_role_definition(
        &self,
        input: RoleDefinitionUpsert,
    ) -> Result<RoleDefinition, AdminPortError> {
        let role = normalize_custom_role(input)
            .map_err(|error| AdminPortError::InvalidInput(error.to_string()))?;
        self.role_store
            .put_role_definition(role.clone())
            .await
            .map_err(|_| AdminPortError::LookupFailed)?;
        Ok(role)
    }

    pub async fn upsert_role_assignment(
        &self,
        input: RoleAssignmentUpsert,
    ) -> Result<RoleAssignment, AdminPortError> {
        let roles = self.all_role_definitions().await?;
        let assignment = normalize_role_assignment(input, &roles)
            .map_err(|error| AdminPortError::InvalidInput(error.to_string()))?;
        self.ensure_system_role_assignment_uses_native_principal(&assignment)
            .await?;
        self.role_store
            .put_role_assignment(assignment.clone())
            .await
            .map_err(|_| AdminPortError::LookupFailed)?;
        Ok(assignment)
    }

    pub async fn delete_role_assignment(
        &self,
        role: &PrincipalRole,
        ref_: &str,
    ) -> Result<(), AdminPortError> {
        self.role_store
            .delete_role_assignment(role, ref_)
            .await
            .map_err(|_| AdminPortError::LookupFailed)
    }

    /// Administrative components reused by the closed brigader workspace.
    /// This is intentionally separate from AdminAccess: advertised grants and
    /// non-HTTP integrations must never treat a brigader as a system admin.
    pub async fn principal_has_admin_workspace_access(&self, principal: &Principal) -> bool {
        self.principal_has_capability(principal, Capability::AdminAccess)
            .await
            || (principal.workspace_role() == PrincipalRole::Brigader
                && self
                    .principal_has_capability(principal, Capability::BrigaderAccess)
                    .await)
    }

    pub async fn principal_has_capability_for_admin_workspace(
        &self,
        principal: &Principal,
        capability: Capability,
    ) -> bool {
        if capability == Capability::AdminAccess {
            self.principal_has_admin_workspace_access(principal).await
        } else {
            self.principal_has_capability(principal, capability).await
        }
    }

    pub async fn principal_has_capability(
        &self,
        principal: &Principal,
        capability: Capability,
    ) -> bool {
        if capability == Capability::OtkAccess && principal.role != PrincipalRole::Otk {
            return false;
        }
        if capability == Capability::HrAccess && principal.role != PrincipalRole::Hr {
            return false;
        }
        if capability == Capability::DirectorAccess && principal.role != PrincipalRole::Director {
            return false;
        }
        if principal.role == PrincipalRole::TayyorlovIshchisi {
            return false;
        }
        if !matches!(self.principal_is_active(principal).await, Ok(true)) {
            return false;
        }
        if principal.workspace_role() != principal.role && capability != Capability::DirectorAccess {
            return crate::core::authz::capability_catalog().iter().any(|entry|
                entry.capability == capability && entry.default_roles.contains(&principal.workspace_role()));
        }
        // Fixed system workspaces cannot gain powers outside their catalog
        // through a custom role assignment.
        if matches!(
            principal.role,
            PrincipalRole::SalesManager
                | PrincipalRole::Brigader
                | PrincipalRole::RezkaMaster
                | PrincipalRole::Metalayzer
                | PrincipalRole::Hr
                | PrincipalRole::Director
                | PrincipalRole::Otk
                | PrincipalRole::ChiqindiQabulchi
        ) && !has_capability(principal, capability)
        {
            return false;
        }
        match self.principal_assigned_role(principal).await {
            Ok(Some(role)) => capability_code(capability)
                .map(|code| role.capability_codes.iter().any(|item| item == code))
                .unwrap_or(false),
            Ok(None) => has_capability(principal, capability),
            Err(error) => {
                tracing::error!(
                    %error,
                    role = ?principal.role,
                    principal_ref = %principal.ref_,
                    capability = ?capability,
                    "authorization dependency failed; denying capability"
                );
                false
            }
        }
    }

    pub async fn principal_capability_codes(&self, principal: &Principal) -> Vec<String> {
        if principal.role == PrincipalRole::TayyorlovIshchisi {
            return Vec::new();
        }
        if !matches!(self.principal_is_active(principal).await, Ok(true)) {
            return Vec::new();
        }
        if principal.workspace_role() != principal.role {
            return crate::core::authz::capability_codes_for_role(principal.workspace_role());
        }
        match self.principal_assigned_role(principal).await {
            Ok(Some(role))
                if matches!(
                    principal.role,
                    PrincipalRole::SalesManager
                        | PrincipalRole::Brigader
                        | PrincipalRole::RezkaMaster
                        | PrincipalRole::Metalayzer
                        | PrincipalRole::Hr
                        | PrincipalRole::Director
                        | PrincipalRole::Otk
                        | PrincipalRole::ChiqindiQabulchi
                ) =>
            {
                let allowed = capability_codes_for_role(principal.role);
                role.capability_codes
                    .into_iter()
                    .filter(|code| allowed.contains(code))
                    .collect()
            }
            Ok(Some(role)) => role.capability_codes,
            Ok(None) => capability_codes_for_role(principal.role),
            Err(error) => {
                tracing::error!(
                    %error,
                    role = ?principal.role,
                    principal_ref = %principal.ref_,
                    "authorization dependency failed; returning no capabilities"
                );
                Vec::new()
            }
        }
    }

    pub async fn principal_assigned_apparatus(&self, principal: &Principal) -> Vec<String> {
        match self.principal_assignment(principal).await {
            Ok(Some(assignment)) => assignment.assigned_apparatus,
            Ok(None) => Vec::new(),
            Err(error) => {
                tracing::error!(
                    %error,
                    role = ?principal.role,
                    principal_ref = %principal.ref_,
                    "authorization dependency failed; returning no apparatus scope"
                );
                Vec::new()
            }
        }
    }

    pub async fn principal_assigned_item_groups(&self, principal: &Principal) -> Vec<String> {
        match self.principal_assignment(principal).await {
            Ok(Some(assignment)) => assignment.assigned_item_groups,
            Ok(None) => Vec::new(),
            Err(error) => {
                tracing::error!(
                    %error,
                    role = ?principal.role,
                    principal_ref = %principal.ref_,
                    "authorization dependency failed; returning no item-group scope"
                );
                Vec::new()
            }
        }
    }

    pub async fn principal_assigned_item_group_scope(
        &self,
        principal: &Principal,
    ) -> Result<Vec<String>, AdminPortError> {
        let Some(assignment) = self.principal_assignment(principal).await? else {
            return Ok(Vec::new());
        };
        self.item_group_scope(assignment.assigned_item_groups).await
    }

    pub async fn item_group_scope(
        &self,
        groups: Vec<String>,
    ) -> Result<Vec<String>, AdminPortError> {
        let groups = dedupe_strings(groups);
        if groups.is_empty() {
            return Ok(Vec::new());
        }
        let tree = self.item_group_tree().await?;
        Ok(expand_item_groups_with_descendants(groups, &tree))
    }

    async fn principal_assigned_role(
        &self,
        principal: &Principal,
    ) -> Result<Option<RoleDefinition>, AdminPortError> {
        self.role_store
            .assigned_role(&principal.role, &principal.ref_)
            .await
            .map_err(|_| AdminPortError::LookupFailed)
    }

    pub(crate) async fn principal_assignment(
        &self,
        principal: &Principal,
    ) -> Result<Option<RoleAssignment>, AdminPortError> {
        let assignments = self.role_assignments().await?;
        Ok(crate::core::authz::find_assignment(
            assignments.iter(), &principal.role, &principal.ref_,
        ).cloned())
    }

    async fn ensure_system_role_assignment_uses_native_principal(
        &self,
        assignment: &RoleAssignment,
    ) -> Result<(), AdminPortError> {
        if assignment.role_id != "material_taminotchi"
            || assignment.principal_role != PrincipalRole::MaterialTaminotchi
        {
            return Ok(());
        }
        let ref_key = assignment.principal_ref.trim().to_ascii_uppercase();
        if ref_key.starts_with("CUST") || ref_key.starts_with("CUS-") || ref_key.starts_with("SUP")
        {
            return Err(AdminPortError::InvalidInput(
                "material_taminotchi role cannot be assigned to another system directory ref"
                    .to_string(),
            ));
        }
        Ok(())
    }
}

fn expand_item_groups_with_descendants(
    groups: Vec<String>,
    tree: &[crate::core::admin::models::AdminItemGroup],
) -> Vec<String> {
    let mut scope = Vec::new();
    let mut seen = BTreeSet::new();
    let mut queue = VecDeque::new();
    for group in groups {
        push_item_group_scope(&group, &mut scope, &mut seen, &mut queue);
    }
    while let Some(parent) = queue.pop_front() {
        for group in tree {
            if !group
                .parent_item_group
                .trim()
                .eq_ignore_ascii_case(parent.trim())
            {
                continue;
            }
            let name = group.item_group_name.trim();
            let name = if name.is_empty() {
                group.name.trim()
            } else {
                name
            };
            push_item_group_scope(name, &mut scope, &mut seen, &mut queue);
        }
    }
    scope
}

fn push_item_group_scope(
    group: &str,
    scope: &mut Vec<String>,
    seen: &mut BTreeSet<String>,
    queue: &mut VecDeque<String>,
) {
    let group = group.trim();
    if group.is_empty() {
        return;
    }
    if seen.insert(group.to_ascii_lowercase()) {
        scope.push(group.to_string());
        queue.push_back(group.to_string());
    }
}
