use std::collections::BTreeMap;

use async_trait::async_trait;

use crate::core::auth::models::PrincipalRole;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SupplierRecord {
    pub id: String,
    pub name: String,
    pub phone: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CustomerRecord {
    pub id: String,
    pub name: String,
    pub phone: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MaterialTaminotchiRecord {
    pub id: String,
    pub name: String,
    pub phone: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorkerRecord {
    pub id: String,
    pub name: String,
    pub phone: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemUserRecord {
    pub id: String,
    pub name: String,
    pub phone: String,
    pub role: PrincipalRole,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AdminAccessState {
    /// Encoded Argon2id PHC string. Never expose this value through an API.
    pub custom_code: String,
    pub blocked: bool,
    pub removed: bool,
}

#[async_trait]
pub trait SupplierLookup: Send + Sync {
    async fn search_suppliers(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<SupplierRecord>, AuthPortError>;
}

#[async_trait]
pub trait CustomerLookup: Send + Sync {
    async fn search_customers(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<CustomerRecord>, AuthPortError>;
}

#[async_trait]
pub trait MaterialTaminotchiLookup: Send + Sync {
    async fn search_material_taminotchilar(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<MaterialTaminotchiRecord>, AuthPortError>;
}

#[async_trait]
pub trait WorkerLookup: Send + Sync {
    async fn search_workers(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<WorkerRecord>, AuthPortError>;
}

#[async_trait]
pub trait PreparationWorkerLookup: Send + Sync {
    async fn preparation_worker_credentials(
        &self,
        phone: &str,
    ) -> Result<Option<PreparationWorkerCredential>, AuthPortError>;

    async fn remember_preparation_worker_code(
        &self,
        worker: &str,
        hash: &str,
        code: &str,
    ) -> Result<(), AuthPortError>;
}

pub struct PreparationWorkerCredential {
    pub worker: WorkerRecord,
    pub hash: String,
    pub has_encrypted_code: bool,
}

#[async_trait]
pub trait SystemUserLookup: Send + Sync {
    async fn search_system_users(
        &self,
        role: PrincipalRole,
        query: &str,
        limit: usize,
    ) -> Result<Vec<SystemUserRecord>, AuthPortError>;
}

#[async_trait]
pub trait AdminAccessStateLookup: Send + Sync {
    async fn states_for_refs(
        &self,
        refs: &[&str],
    ) -> Result<BTreeMap<String, AdminAccessState>, AuthPortError>;

    /// Preserve a successfully used legacy code for the administrator without rotating it.
    async fn remember_access_code(&self, _ref: &str, _code: &str) -> Result<(), AuthPortError> {
        Ok(())
    }

    async fn builtin_identity(&self, _ref: &str) -> Result<Option<BuiltinLoginIdentity>, AuthPortError> {
        Ok(None)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltinLoginIdentity {
    pub phone: String,
    pub name: String,
}

pub trait AuthConfigSink: Send + Sync {
    fn set_runtime_identity(
        &self,
        werka_phone: &str,
        werka_code: &str,
        werka_name: &str,
        admin_phone: &str,
        admin_name: &str,
    );
}

#[derive(Debug, thiserror::Error)]
#[allow(dead_code)]
pub enum AuthPortError {
    #[error("lookup failed")]
    LookupFailed,
}
