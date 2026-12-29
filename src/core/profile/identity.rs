use crate::core::auth::models::PrincipalRole;

use std::collections::BTreeMap;

use super::ports::{ProfilePrefs, ProfileStoreError, ProfileStorePort};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileIdentity {
    role_key: &'static str,
    principal_ref: String,
}

impl ProfileIdentity {
    pub fn new(role_key: &str, principal_ref: &str) -> Option<Self> {
        let role_key = canonical_role_key(role_key)?;
        let principal_ref = principal_ref.trim();
        if principal_ref.is_empty() {
            return None;
        }
        Some(Self {
            role_key,
            principal_ref: principal_ref.to_string(),
        })
    }

    pub fn from_principal(role: &PrincipalRole, principal_ref: &str) -> Option<Self> {
        Self::new(principal_role_key(role), principal_ref)
    }

    pub fn role_key(&self) -> &'static str {
        self.role_key
    }

    pub fn principal_ref(&self) -> &str {
        &self.principal_ref
    }

    pub fn vault_key(&self) -> String {
        format!("{}:{}", self.role_key, self.principal_ref)
    }

    pub fn lookup_keys(&self) -> Vec<String> {
        let mut keys = Vec::with_capacity(2);
        keys.push(self.vault_key());
        let legacy_role = match self.role_key {
            "aparatchi" => Some("worker"),
            "qolipchi" => Some("system_user"),
            _ => None,
        };
        if let Some(legacy_role) = legacy_role {
            keys.push(format!("{legacy_role}:{}", self.principal_ref));
        }
        keys
    }
}

pub async fn load_profile_prefs(
    store: &dyn ProfileStorePort,
    identity: &ProfileIdentity,
) -> Result<ProfilePrefs, ProfileStoreError> {
    let canonical_key = identity.vault_key();
    for key in identity.lookup_keys() {
        let prefs = store.get(&key).await?;
        if !profile_prefs_has_data(&prefs) {
            continue;
        }
        if key != canonical_key {
            store.put(&canonical_key, prefs.clone()).await?;
        }
        return Ok(prefs);
    }
    Ok(ProfilePrefs::default())
}

pub async fn load_profile_prefs_batch(
    store: &dyn ProfileStorePort,
    identities: &[ProfileIdentity],
) -> Result<Vec<ProfilePrefs>, ProfileStoreError> {
    if identities.is_empty() {
        return Ok(Vec::new());
    }

    let mut keys = Vec::with_capacity(identities.len());
    let mut identity_key_ranges = Vec::with_capacity(identities.len());
    for identity in identities {
        let start = keys.len();
        keys.extend(identity.lookup_keys());
        identity_key_ranges.push(start..keys.len());
    }

    let mut stored = store.get_many(&keys).await?;
    if stored.len() != keys.len() {
        return Err(ProfileStoreError::StoreFailed);
    }

    let mut result = Vec::with_capacity(identities.len());
    let mut migrations = BTreeMap::<String, ProfilePrefs>::new();
    for positions in identity_key_ranges {
        let canonical_position = positions.start;
        let selected_position = positions
            .into_iter()
            .find(|position| profile_prefs_has_data(&stored[*position]));
        match selected_position {
            Some(position) => {
                let prefs = std::mem::take(&mut stored[position]);
                if position != canonical_position {
                    migrations.insert(keys[canonical_position].clone(), prefs.clone());
                }
                result.push(prefs);
            }
            None => result.push(ProfilePrefs::default()),
        }
    }
    if !migrations.is_empty() {
        store
            .put_many(&migrations.into_iter().collect::<Vec<_>>())
            .await?;
    }
    Ok(result)
}

pub fn profile_prefs_has_data(prefs: &ProfilePrefs) -> bool {
    !prefs.nickname.trim().is_empty()
        || !prefs.avatar_url.trim().is_empty()
        || !prefs.avatar_object_key.trim().is_empty()
}

fn principal_role_key(role: &PrincipalRole) -> &'static str {
    match role {
        PrincipalRole::Supplier => "supplier",
        PrincipalRole::Werka => "werka",
        PrincipalRole::Customer => "customer",
        PrincipalRole::Aparatchi => "aparatchi",
        PrincipalRole::Qolipchi => "qolipchi",
        PrincipalRole::Boyoqchi => "boyoqchi",
        PrincipalRole::TayyorlovMasteri => "tayyorlov_masteri",
        PrincipalRole::TayyorlovIshchisi => "tayyorlov_ishchisi",
        PrincipalRole::HomashyoRezkachi => "homashyo_rezkachi",
        PrincipalRole::SalesManager => "sales_manager",
        PrincipalRole::Brigader => "brigader",
        PrincipalRole::RezkaMaster => "rezka_master",
        PrincipalRole::Metalayzer => "metalayzer",
        PrincipalRole::Hr => "hr",
        PrincipalRole::Director => "director",
        PrincipalRole::Otk => "otk",
        PrincipalRole::ChiqindiQabulchi => "chiqindi_qabulchi",
        PrincipalRole::MaterialTaminotchi => "material_taminotchi",
        PrincipalRole::Admin => "admin",
    }
}

fn canonical_role_key(value: &str) -> Option<&'static str> {
    let value = value.trim();
    if value.eq_ignore_ascii_case("supplier") {
        Some("supplier")
    } else if value.eq_ignore_ascii_case("werka") || value.eq_ignore_ascii_case("omborchi") {
        Some("werka")
    } else if value.eq_ignore_ascii_case("customer") || value.eq_ignore_ascii_case("haridor") {
        Some("customer")
    } else if ["worker", "ishchi", "aparatchi", "apparatchi"]
        .iter()
        .any(|role| value.eq_ignore_ascii_case(role))
    {
        Some("aparatchi")
    } else if ["qolipchi", "system_user", "system-user"]
        .iter()
        .any(|role| value.eq_ignore_ascii_case(role))
    {
        Some("qolipchi")
    } else if ["boyoqchi", "bo'yoqchi", "bo‘yoqchi"]
        .iter()
        .any(|role| value.eq_ignore_ascii_case(role))
    {
        Some("boyoqchi")
    } else if [
        "material_taminotchi",
        "material-taminotchi",
        "materialtaminotchi",
    ]
    .iter()
    .any(|role| value.eq_ignore_ascii_case(role))
    {
        Some("material_taminotchi")
    } else if value.eq_ignore_ascii_case("brigader") {
        Some("brigader")
    } else if value.eq_ignore_ascii_case("metalayzer") {
        Some("metalayzer")
    } else if value.eq_ignore_ascii_case("hr") {
        Some("hr")
    } else if value.eq_ignore_ascii_case("director") {
        Some("director")
    } else if value.eq_ignore_ascii_case("otk") {
        Some("otk")
    } else if value.eq_ignore_ascii_case("chiqindi_qabulchi") {
        Some("chiqindi_qabulchi")
    } else if value.eq_ignore_ascii_case("rezka_master") {
        Some("rezka_master")
    } else if value.eq_ignore_ascii_case("sales_manager") {
        Some("sales_manager")
    } else if value.eq_ignore_ascii_case("admin") {
        Some("admin")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::ProfileIdentity;

    #[test]
    fn sales_manager_uses_an_independent_profile_vault_identity() {
        let identity = ProfileIdentity::new("sales_manager", "sales_manager_1").unwrap();
        assert_eq!(identity.vault_key(), "sales_manager:sales_manager_1");
        assert_eq!(
            identity.lookup_keys(),
            vec!["sales_manager:sales_manager_1"]
        );
    }

    #[test]
    fn brigader_uses_an_independent_profile_vault_identity() {
        let identity = ProfileIdentity::new("brigader", "brigader_1").unwrap();
        assert_eq!(identity.vault_key(), "brigader:brigader_1");
        assert_eq!(
            identity.lookup_keys(),
            vec!["brigader:brigader_1"]
        );
    }

    #[test]
    fn worker_alias_uses_aparatchi_vault_with_legacy_fallback() {
        let identity = ProfileIdentity::new("worker", " worker_001 ").expect("identity");

        assert_eq!(identity.role_key(), "aparatchi");
        assert_eq!(identity.principal_ref(), "worker_001");
        assert_eq!(identity.vault_key(), "aparatchi:worker_001");
        assert_eq!(
            identity.lookup_keys(),
            ["aparatchi:worker_001", "worker:worker_001"]
        );
    }
}
