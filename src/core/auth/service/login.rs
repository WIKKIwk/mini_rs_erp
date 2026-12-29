use crate::core::auth::models::{Principal, PrincipalRole};

use super::helpers::{is_numeric_access_code, normalize_phone, requires_numeric_access_code};
use super::{AuthError, AuthIdentity, AuthService};

use super::Proof;

impl AuthService {
    pub async fn login(&self, phone: &str, code: &str) -> Result<Principal, AuthError> {
        self.login_guarded(phone, code).await.map(|(actor, _)| actor)
    }

    // Keep the per-phone guard through token issuance or credential replacement.
    // A login verified just before a change must not issue a token after revocation.
    pub(crate) async fn login_guarded(&self, phone: &str, code: &str)
        -> Result<(Principal, impl Send + use<>), AuthError> {
        let normalized_phone = normalize_phone(phone).map_err(|_| AuthError::InvalidCredentials)?;
        let attempts = self
            .login_throttle
            .lock()
            .map_err(|_| AuthError::Internal)?
            .for_phone(&normalized_phone, std::time::Instant::now())?;
        // Serialize authentication for this phone so parallel failures cannot
        // bypass the limit, without counting successful requests as attempts.
        let mut attempts = attempts.lock_owned().await;
        attempts.check(std::time::Instant::now())?;
        let result = self.authenticate(normalized_phone, code.trim()).await;
        match &result {
            Ok(principal) => {
                attempts.reset();
                if principal.role != PrincipalRole::TayyorlovIshchisi
                    && let Some(store) = &self.admin_state_lookup
                {
                    // A recovery failure must not turn a correct login into a failure.
                    if store
                        .remember_access_code(&principal.ref_, code.trim())
                        .await
                        .is_err()
                    {
                        tracing::warn!("could not preserve verified access code for admin display");
                    }
                }
            }
            Err(AuthError::InvalidCredentials | AuthError::InvalidRole) => {
                attempts.record_failure(std::time::Instant::now());
            }
            Err(_) => {}
        }
        result.map(|actor| (actor, attempts))
    }

    async fn authenticate(
        &self,
        normalized_phone: String,
        code: &str,
    ) -> Result<Principal, AuthError> {
        let identity = self.identity.read().expect("auth identity lock").clone();

        if let Some(principal) = self
            .login_builtin(
                "admin",
                PrincipalRole::Admin,
                &normalized_phone,
                Proof::Code(code),
                (
                    &identity.admin_phone,
                    &identity.admin_name,
                    &self.admin_code,
                ),
            )
            .await?
        {
            return Ok(principal);
        }

        let role = self.infer_role(code)?;
        if requires_numeric_access_code(&role) && !is_numeric_access_code(code) {
            return Err(AuthError::InvalidCredentials);
        }

        self.resolve_role(normalized_phone, role, Proof::Code(code), &identity).await
    }

    pub(crate) async fn linked_principal(
        &self, role: PrincipalRole, id: &str, phone: &str, version: &[u8],
    ) -> Result<Principal, AuthError> {
        let phone = normalize_phone(phone)?;
        let identity = self.identity.read().expect("auth identity lock").clone();
        let proof = Proof::Linked { id, version };
        if role == PrincipalRole::Admin {
            return self.login_builtin("admin", role, &phone, proof, (
                &identity.admin_phone, &identity.admin_name, &self.admin_code,
            )).await?.ok_or(AuthError::InvalidCredentials);
        }
        self.resolve_role(phone, role, proof, &identity).await
    }

    async fn resolve_role(
        &self, normalized_phone: String, role: PrincipalRole, code: Proof<'_>, identity: &AuthIdentity,
    ) -> Result<Principal, AuthError> {
        match role {
            PrincipalRole::Supplier => self.login_supplier(&normalized_phone, code).await,
            PrincipalRole::Werka => self.login_werka(normalized_phone, code, identity).await,
            PrincipalRole::Customer => self.login_customer(&normalized_phone, code).await,
            PrincipalRole::Aparatchi => self.login_aparatchi(&normalized_phone, code).await,
            PrincipalRole::Qolipchi => self.login_qolipchi(&normalized_phone, code).await,
            PrincipalRole::Boyoqchi => self.login_boyoqchi(&normalized_phone, code).await,
            PrincipalRole::TayyorlovIshchisi => self.login_preparation_worker(&normalized_phone, code).await,
            PrincipalRole::TayyorlovMasteri => {
                self.login_system_user_by_role(&normalized_phone, code, role)
                    .await
            }
            PrincipalRole::HomashyoRezkachi
            | PrincipalRole::SalesManager
            | PrincipalRole::Brigader
            | PrincipalRole::RezkaMaster
            | PrincipalRole::Metalayzer
            | PrincipalRole::Hr
            | PrincipalRole::Director
            | PrincipalRole::Otk
            | PrincipalRole::ChiqindiQabulchi => {
                self.login_system_user_by_role(&normalized_phone, code, role)
                    .await
            }
            PrincipalRole::MaterialTaminotchi => {
                self.login_material_taminotchi(normalized_phone, code, identity)
                    .await
            }
            PrincipalRole::Admin => Err(AuthError::InvalidRole),
        }
    }

    async fn login_werka(
        &self,
        normalized_phone: String,
        code: Proof<'_>,
        identity: &AuthIdentity,
    ) -> Result<Principal, AuthError> {
        self.login_builtin(
            "werka",
            PrincipalRole::Werka,
            &normalized_phone,
            code,
            (
                &identity.werka_phone,
                &identity.werka_name,
                &identity.werka_code,
            ),
        )
        .await?
        .ok_or(AuthError::InvalidCredentials)
    }

    async fn login_material_taminotchi(
        &self,
        normalized_phone: String,
        code: Proof<'_>,
        identity: &AuthIdentity,
    ) -> Result<Principal, AuthError> {
        if let Some(principal) = self
            .login_builtin(
                "material_taminotchi",
                PrincipalRole::MaterialTaminotchi,
                &normalized_phone,
                code,
                (
                    &identity.material_taminotchi_phone,
                    &identity.material_taminotchi_name,
                    &identity.material_taminotchi_code,
                ),
            )
            .await?
        {
            return Ok(principal);
        }

        match self
            .login_material_taminotchi_party(&normalized_phone, code)
            .await
        {
            Ok(principal) => Ok(principal),
            Err(AuthError::InvalidCredentials) if code.permits_material_customer() => {
                self.login_customer_party(
                    &normalized_phone,
                    code,
                    PrincipalRole::MaterialTaminotchi,
                )
                .await
            }
            Err(error) => Err(error),
        }
    }

    async fn login_builtin(
        &self,
        ref_: &str,
        role: PrincipalRole,
        phone: &str,
        code: Proof<'_>,
        fallback: (&str, &str, &str),
    ) -> Result<Option<Principal>, AuthError> {
        let (name, hash) = if let Some(lookup) = &self.admin_state_lookup
            && let Some(identity) = lookup.builtin_identity(ref_).await.map_err(|_| AuthError::Internal)?
        {
            if !super::helpers::phone_matches_normalized(&identity.phone, phone) {
                return Ok(None);
            }
            let mut states = lookup.states_for_refs(&[ref_]).await.map_err(|_| AuthError::Internal)?;
            let state = states.remove(ref_).ok_or(AuthError::Internal)?;
            if state.blocked || state.removed {
                return Ok(None);
            }
            (identity.name, state.custom_code)
        } else {
            if self.builtin_credentials_from_store
                || !super::helpers::phone_matches_normalized(fallback.0, phone)
            {
                return Ok(None);
            }
            (fallback.1.to_owned(), fallback.2.to_owned())
        };
        if !code.accepts(ref_, &hash).await? {
            return Ok(None);
        }
        Ok(Some(Principal {
            role,
            display_name: name.clone(),
            legal_name: name,
            ref_: ref_.to_string(),
            phone: phone.to_string(),
            avatar_url: String::new(),
        }))
    }

    fn infer_role(&self, code: &str) -> Result<PrincipalRole, AuthError> {
        let trimmed = code.trim();

        if trimmed.starts_with(&self.supplier_prefix) {
            Ok(PrincipalRole::Supplier)
        } else if trimmed.starts_with(&self.werka_prefix) {
            Ok(PrincipalRole::Werka)
        } else if trimmed.starts_with("40") {
            Ok(PrincipalRole::Aparatchi)
        } else if trimmed.starts_with("50") {
            Ok(PrincipalRole::Qolipchi)
        } else if trimmed.starts_with("80") {
            Ok(PrincipalRole::Boyoqchi)
        } else if trimmed.starts_with(crate::core::auth::access_codes::PREPARATION_WORKER_CODE_PREFIX) {
            Ok(PrincipalRole::TayyorlovIshchisi)
        } else if trimmed.starts_with("99") {
            Ok(PrincipalRole::Hr)
        } else if trimmed.starts_with("98") {
            Ok(PrincipalRole::Director)
        } else if trimmed.starts_with("89") {
            Ok(PrincipalRole::Otk)
        } else if trimmed.starts_with("96") {
            Ok(PrincipalRole::ChiqindiQabulchi)
        } else if trimmed.starts_with("95") {
            Ok(PrincipalRole::Metalayzer)
        } else if trimmed.starts_with("94") {
            Ok(PrincipalRole::RezkaMaster)
        } else if trimmed.starts_with("93") {
            Ok(PrincipalRole::Brigader)
        } else if trimmed.starts_with("92") {
            Ok(PrincipalRole::SalesManager)
        } else if trimmed.starts_with("91") {
            Ok(PrincipalRole::HomashyoRezkachi)
        } else if trimmed.starts_with("90") {
            Ok(PrincipalRole::TayyorlovMasteri)
        } else if trimmed.starts_with("70") || trimmed.starts_with("60") {
            Ok(PrincipalRole::MaterialTaminotchi)
        } else if trimmed.starts_with("30") {
            Ok(PrincipalRole::Customer)
        } else {
            Err(AuthError::InvalidRole)
        }
    }
}
