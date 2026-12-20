use std::collections::BTreeMap;

use async_trait::async_trait;
use tokio::sync::RwLock;

use crate::core::auth::models::PrincipalRole;

use super::models::{RoleAssignment, RoleDefinition, RoleStoreError};
use super::normalize::role_assignment_key;

// Match stored values, including legacy files whose map keys differ from
// their contents. An explicit apparatus operator binding always wins.
pub(crate) fn find_assignment<'a>(
    assignments: impl Iterator<Item = &'a RoleAssignment> + Clone,
    role: &PrincipalRole,
    reference: &str,
) -> Option<&'a RoleAssignment> {
    let find = |kind: &PrincipalRole| {
        assignments.clone().find(|item| {
            item.principal_role == *kind && item.principal_ref.trim() == reference.trim()
        })
    };
    find(role).or_else(|| match role {
        PrincipalRole::Aparatchi => find(&PrincipalRole::Customer),
        _ => None,
    })
}

pub(crate) fn resolve_role<'a>(
    id: &str,
    custom: impl Iterator<Item = &'a RoleDefinition>,
) -> Result<RoleDefinition, RoleStoreError> {
    // Only the built-in catalog is immutable. Always read mutable roles from
    // the store, preserving system precedence and stable order for equal IDs.
    static BUILT_INS: std::sync::LazyLock<Vec<RoleDefinition>> =
        std::sync::LazyLock::new(super::system_role_definitions);
    BUILT_INS
        .iter()
        .find(|role| role.id == id)
        .or_else(|| {
            custom
                .filter(|role| role.id == id)
                .min_by_key(|role| !role.system)
        })
        .cloned()
        .ok_or(RoleStoreError::StoreFailed)
}

#[async_trait]
pub trait RoleDefinitionStorePort: Send + Sync {
    async fn role_definitions(&self) -> Result<Vec<RoleDefinition>, RoleStoreError>;
    /// Only a missing assignment permits native permissions. A dangling
    /// assignment or store error must never be turned into a missing one.
    async fn assigned_role(
        &self,
        role: &PrincipalRole,
        reference: &str,
    ) -> Result<Option<RoleDefinition>, RoleStoreError> {
        let assignments = self.role_assignments().await?;
        let Some(binding) = find_assignment(assignments.iter(), role, reference) else {
            return Ok(None);
        };
        resolve_role(&binding.role_id, self.role_definitions().await?.iter()).map(Some)
    }
    async fn put_role_definition(&self, role: RoleDefinition) -> Result<(), RoleStoreError>;
    async fn role_assignments(&self) -> Result<Vec<RoleAssignment>, RoleStoreError>;
    async fn put_role_assignment(&self, assignment: RoleAssignment) -> Result<(), RoleStoreError>;
    async fn delete_role_assignment(
        &self,
        role: &PrincipalRole,
        ref_: &str,
    ) -> Result<(), RoleStoreError>;
}

pub struct MemoryRoleDefinitionStore {
    roles: RwLock<BTreeMap<String, RoleDefinition>>,
    assignments: RwLock<BTreeMap<String, RoleAssignment>>,
}

impl MemoryRoleDefinitionStore {
    pub fn new() -> Self {
        Self {
            roles: RwLock::new(BTreeMap::new()),
            assignments: RwLock::new(BTreeMap::new()),
        }
    }
}

impl Default for MemoryRoleDefinitionStore {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl RoleDefinitionStorePort for MemoryRoleDefinitionStore {
    async fn role_definitions(&self) -> Result<Vec<RoleDefinition>, RoleStoreError> {
        Ok(self.roles.read().await.values().cloned().collect())
    }

    async fn put_role_definition(&self, role: RoleDefinition) -> Result<(), RoleStoreError> {
        self.roles.write().await.insert(role.id.clone(), role);
        Ok(())
    }

    async fn role_assignments(&self) -> Result<Vec<RoleAssignment>, RoleStoreError> {
        Ok(self.assignments.read().await.values().cloned().collect())
    }

    async fn put_role_assignment(&self, assignment: RoleAssignment) -> Result<(), RoleStoreError> {
        self.assignments.write().await.insert(
            role_assignment_key(&assignment.principal_role, &assignment.principal_ref),
            assignment,
        );
        Ok(())
    }

    async fn delete_role_assignment(
        &self,
        role: &PrincipalRole,
        ref_: &str,
    ) -> Result<(), RoleStoreError> {
        self.assignments
            .write()
            .await
            .remove(&role_assignment_key(role, ref_));
        Ok(())
    }
}
