use super::{models::PrincipalRole, service::normalize_phone};

pub(crate) struct Change {
    pub role: PrincipalRole,
    pub id: String,
    pub old_phone: String,
    pub phone: String,
    pub old_hash: String,
    pub new_hash: Option<String>,
}

pub(crate) enum ChangeError {
    Duplicate,
    Stale,
    Unavailable,
}

/// All validation and writes are staged, but remain invisible until this
/// future is awaited. Dropping it (e.g. on revocation failure) rolls back.
pub(crate) type CommitCredentials =
    std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), ChangeError>> + Send>>;

#[async_trait::async_trait]
pub(crate) trait CredentialStore: Send + Sync {
    async fn prepare(&self, change: &Change) -> Result<CommitCredentials, ChangeError>;
}

pub(crate) fn clean_phone(raw: &str) -> Option<String> {
    let clean = raw.replace([' ', '-', '(', ')'], "");
    let digits = clean.strip_prefix('+').unwrap_or(&clean);
    if !digits.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let phone = normalize_phone(&clean).ok()?;
    if phone.starts_with("+998") && phone.len() != 13 {
        return None;
    }
    Some(phone)
}

pub(crate) fn valid_new_code(current: &str, new_code: &str) -> bool {
    (8..=18).contains(&new_code.len())
        && new_code.bytes().all(|c| c.is_ascii_digit())
        && new_code != current
        && new_code.get(..2) == current.get(..2)
}
