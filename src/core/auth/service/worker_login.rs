use super::Proof;
use crate::core::auth::models::{Principal, PrincipalRole};
use crate::core::auth::ports::{SystemUserLookup, SystemUserRecord, WorkerLookup, WorkerRecord};

use super::helpers::{local_phone_query, merge_worker_records, phone_matches_normalized};
use super::{AuthError, AuthService};

impl AuthService {
    pub(crate) async fn login_preparation_worker(
        &self,
        phone: &str,
        code: Proof<'_>,
    ) -> Result<Principal, AuthError> {
        let lookup = self.preparation_worker_lookup.as_ref().ok_or(AuthError::InvalidCredentials)?;
        let credential = lookup
            .preparation_worker_credentials(phone)
            .await
            .map_err(|_| AuthError::Internal)?
            .ok_or(AuthError::InvalidCredentials)?;
        if !code.accepts(&credential.worker.id, &credential.hash).await? {
            return Err(AuthError::InvalidCredentials);
        }
        let worker = credential.worker;
        if let Proof::Code(code) = code
            && !credential.has_encrypted_code
            && lookup
                .remember_preparation_worker_code(&worker.id, &credential.hash, code)
                .await
                .is_err()
        {
            tracing::warn!("could not store recoverable preparation worker access code");
        }
        Ok(Principal {
            role: PrincipalRole::TayyorlovIshchisi,
            display_name: worker.name.clone(),
            legal_name: worker.name,
            ref_: worker.id,
            phone: worker.phone,
            avatar_url: String::new(),
        })
    }

    pub(super) async fn login_aparatchi(
        &self,
        normalized_phone: &str,
        code: Proof<'_>,
    ) -> Result<Principal, AuthError> {
        match self
            .login_worker_by_role(normalized_phone, code, PrincipalRole::Aparatchi)
            .await
        {
            Ok(principal) => Ok(principal),
            Err(AuthError::InvalidCredentials) => {
                self.login_customer_party(normalized_phone, code, PrincipalRole::Aparatchi)
                    .await
            }
            Err(error) => Err(error),
        }
    }

    pub(super) async fn login_qolipchi(
        &self,
        normalized_phone: &str,
        code: Proof<'_>,
    ) -> Result<Principal, AuthError> {
        self.login_system_user_by_role(normalized_phone, code, PrincipalRole::Qolipchi)
            .await
    }

    pub(super) async fn login_boyoqchi(
        &self,
        normalized_phone: &str,
        code: Proof<'_>,
    ) -> Result<Principal, AuthError> {
        self.login_system_user_by_role(normalized_phone, code, PrincipalRole::Boyoqchi)
            .await
    }

    pub(super) async fn login_system_user_by_role(
        &self,
        normalized_phone: &str,
        code: Proof<'_>,
        role: PrincipalRole,
    ) -> Result<Principal, AuthError> {
        let lookup = self
            .system_user_lookup
            .as_ref()
            .ok_or(AuthError::InvalidCredentials)?;
        let admin_state_lookup = self
            .admin_state_lookup
            .as_ref()
            .ok_or(AuthError::InvalidCredentials)?;
        let mut users = self
            .search_system_users_for_login(lookup.as_ref(), normalized_phone, role)
            .await?;

        users.retain(|user| user.role == role && phone_matches_normalized(&user.phone, normalized_phone));
        let states = super::helpers::candidate_states(
            admin_state_lookup.as_ref(),
            users.iter().map(|user| user.id.as_str()),
        )
        .await?;

        for user in users {
            let state = states
                .get(user.id.trim())
                .ok_or(AuthError::Internal)?;
            if state.removed || state.blocked {
                continue;
            }
            if !state.custom_code.trim().is_empty()
                && code.accepts(&user.id, &state.custom_code).await?
            {
                return Ok(Principal {
                    role,
                    display_name: user.name.clone(),
                    legal_name: user.name,
                    ref_: user.id,
                    phone: user.phone,
                    avatar_url: String::new(),
                });
            }
        }

        Err(AuthError::InvalidCredentials)
    }

    async fn login_worker_by_role(
        &self,
        normalized_phone: &str,
        code: Proof<'_>,
        role: PrincipalRole,
    ) -> Result<Principal, AuthError> {
        let worker_lookup = self
            .worker_lookup
            .as_ref()
            .ok_or(AuthError::InvalidCredentials)?;
        let admin_state_lookup = self
            .admin_state_lookup
            .as_ref()
            .ok_or(AuthError::InvalidCredentials)?;

        let mut workers = self
            .search_workers_for_login(worker_lookup.as_ref(), normalized_phone)
            .await?;
        workers.retain(|worker| phone_matches_normalized(&worker.phone, normalized_phone));
        let states = super::helpers::candidate_states(
            admin_state_lookup.as_ref(),
            workers.iter().map(|worker| worker.id.as_str()),
        )
        .await?;

        for worker in workers {
            let state = states
                .get(worker.id.trim())
                .ok_or(AuthError::Internal)?;
            if state.removed || state.blocked {
                continue;
            }
            let code_value = state.custom_code.trim();
            if code_value.is_empty() {
                continue;
            }
            if code.accepts(&worker.id, code_value).await? {
                return Ok(Principal {
                    role,
                    display_name: worker.name.clone(),
                    legal_name: worker.name,
                    ref_: worker.id,
                    phone: worker.phone,
                    avatar_url: String::new(),
                });
            }
        }

        Err(AuthError::InvalidCredentials)
    }

    async fn search_workers_for_login(
        &self,
        worker_lookup: &dyn WorkerLookup,
        normalized_phone: &str,
    ) -> Result<Vec<WorkerRecord>, AuthError> {
        let mut workers = worker_lookup
            .search_workers(normalized_phone, 50)
            .await
            .map_err(|_| AuthError::Internal)?;
        if let Some(local_phone) = local_phone_query(normalized_phone) {
            let local_matches = worker_lookup
                .search_workers(&local_phone, 50)
                .await
                .map_err(|_| AuthError::Internal)?;
            merge_worker_records(&mut workers, local_matches);
        }
        if workers.is_empty() {
            workers = worker_lookup
                .search_workers("", 500)
                .await
                .map_err(|_| AuthError::Internal)?;
        }
        Ok(workers)
    }

    async fn search_system_users_for_login(
        &self,
        lookup: &dyn SystemUserLookup,
        normalized_phone: &str,
        role: PrincipalRole,
    ) -> Result<Vec<SystemUserRecord>, AuthError> {
        let mut users = lookup
            .search_system_users(role, normalized_phone, 50)
            .await
            .map_err(|_| AuthError::Internal)?;
        if let Some(local_phone) = local_phone_query(normalized_phone) {
            let local_matches = lookup
                .search_system_users(role, &local_phone, 50)
                .await
                .map_err(|_| AuthError::Internal)?;
            for user in local_matches {
                if !users.iter().any(|existing| existing.id == user.id) {
                    users.push(user);
                }
            }
        }
        if users.is_empty() {
            users = lookup
                .search_system_users(role, "", 500)
                .await
                .map_err(|_| AuthError::Internal)?;
        }
        Ok(users)
    }
}
