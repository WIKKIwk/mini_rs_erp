use super::{AuthError, AuthService, helpers, is_password_hash};
use crate::core::auth::models::{Principal, PrincipalRole};
use sha2::{Digest, Sha256};

/// Only the server's persisted binding, after Google token verification, can
/// supply a Linked proof. Directory, role and access checks remain shared.
#[derive(Clone, Copy)]
pub(crate) enum Proof<'a> {
    Code(&'a str),
    Linked { id: &'a str, version: &'a [u8] },
}

impl Proof<'_> {
    pub(super) fn permits_material_customer(self) -> bool {
        match self {
            Self::Code(code) => code.trim().starts_with("60"),
            Self::Linked { .. } => true,
        }
    }

    pub(super) async fn accepts(self, candidate: &str, hash: &str) -> Result<bool, AuthError> {
        match self {
            Self::Code(code) => helpers::code_matches(hash, code).await,
            Self::Linked { id, version } => Ok(!id.is_empty()
                && id == candidate
                && is_password_hash(hash)
                && &Sha256::digest(hash.as_bytes())[..] == version),
        }
    }
}

impl AuthService {
    // The external admin reset command can commit between login and session creation.
    // Check the submitted code against the exact revision bound to this session.
    pub(crate) async fn admin_login_version(
        &self, principal: &Principal, code: Option<&str>,
    ) -> Result<Vec<u8>, crate::error::AppError> {
        use crate::error::AppError;
        let hash = self.credential_hash(principal).await.map_err(|err| match err {
            AuthError::Internal => AppError::Storage("admin credentials unavailable".into()),
            _ => AppError::Unauthorized,
        })?;
        if let Some(code) = code && !helpers::code_matches(&hash, code).await
            .map_err(|_| AppError::Storage("admin credential check failed".into()))? {
            return Err(AppError::Unauthorized);
        }
        Ok(Sha256::digest(hash.as_bytes()).to_vec())
    }

    // Invalidate an old binding when a code is reset or a directory ID is reused.
    // Never persist the worker's code or their password verifier in a Google link.
    pub(crate) async fn credential_version(
        &self,
        principal: &Principal,
    ) -> Result<Vec<u8>, AuthError> {
        Ok(Sha256::digest(self.credential_hash(principal).await?.as_bytes()).to_vec())
    }

    pub(crate) async fn credential_hash(&self, principal: &Principal) -> Result<String, AuthError> {
        let hash = if principal.role == PrincipalRole::TayyorlovIshchisi {
            self.preparation_worker_lookup
                .as_ref()
                .ok_or(AuthError::Internal)?
                .preparation_worker_credentials(&helpers::normalize_phone(&principal.phone)?)
                .await
                .map_err(|_| AuthError::Internal)?
                .filter(|c| c.worker.id == principal.ref_)
                .ok_or(AuthError::InvalidCredentials)?
                .hash
        } else {
            let lookup = self
                .admin_state_lookup
                .as_ref()
                .ok_or(AuthError::Internal)?;
            lookup
                .states_for_refs(&[&principal.ref_])
                .await
                .map_err(|_| AuthError::Internal)?
                .remove(&principal.ref_)
                .filter(|s| !s.blocked && !s.removed)
                .ok_or(AuthError::InvalidCredentials)?
                .custom_code
        };
        if !is_password_hash(&hash) {
            return Err(AuthError::InvalidCredentials);
        }
        Ok(hash)
    }
}
