use super::*;
use crate::core::auth::service::{AuthError, AuthService};
use crate::store::{json_file, private_file};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use time::OffsetDateTime;

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Action {
    List,
    Rename { device_id: String, name: String },
    RevokeSession { session_id: String },
    RevokeDevice { device_id: String },
    RevokeOthers,
    RevokeAll,
}

#[derive(Serialize)]
pub(crate) struct SessionView {
    session_id: String,
    device_id: String,
    name: String,
    model: String,
    os: String,
    app_version: String,
    ip: String,
    current: bool,
    #[serde(with = "time::serde::rfc3339::option")]
    created_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    last_active: Option<OffsetDateTime>,
}

#[derive(Serialize)]
pub(crate) struct ResultView {
    sessions: Vec<SessionView>,
    current_revoked: bool,
}

#[derive(Default)]
pub(super) struct Names {
    pub(super) path: Option<PathBuf>,
    pub(super) memory: RwLock<BTreeMap<String, String>>,
}

impl Names {
    async fn load(&self) -> Result<BTreeMap<String, String>, AppError> {
        match &self.path {
            Some(path) => json_file::read_map(path).await,
            None => Ok(self.memory.read().await.clone()),
        }
    }

    async fn save(&self, names: &BTreeMap<String, String>) -> Result<(), AppError> {
        match &self.path {
            Some(path) => private_file::write_private(path, serde_json::to_vec(names)?).await?,
            None => *self.memory.write().await = names.clone(),
        }
        Ok(())
    }
}

// Neither the bearer, ticket locator, nor the installation identifier is a public handle.
fn handle(domain: &str, owner: &str, bytes: &[u8]) -> String {
    let hash = Sha256::new()
        .chain_update(domain)
        .chain_update(owner.len().to_string())
        .chain_update(b":")
        .chain_update(owner)
        .chain_update(bytes)
        .finalize();
    URL_SAFE_NO_PAD.encode(hash)
}

fn device_id(owner: &str, record: &SessionRecord) -> String {
    record
        .device
        .as_ref()
        .filter(|d| !d.id.is_empty())
        .map(|d| handle("device", owner, d.id.as_bytes()))
        .unwrap_or_default()
}

impl SessionManager {
    pub(crate) fn with_admin_auth(mut self, auth: AuthService) -> Self {
        self.admin_auth = Some(auth);
        self
    }

    pub(super) async fn check_version(&self, record: &SessionRecord) -> Result<(), AppError> {
        if record.principal.role == PrincipalRole::Admin
            && let Some(auth) = &self.admin_auth
        {
            let version =
                auth.credential_version(&record.principal)
                    .await
                    .map_err(|err| match err {
                        AuthError::Internal => {
                            AppError::Storage("admin credentials unavailable".into())
                        }
                        _ => AppError::Unauthorized,
                    })?;
            if record
                .device
                .as_ref()
                .is_none_or(|d| d.credential_version != version)
            {
                return Err(AppError::Unauthorized);
            }
        }
        Ok(())
    }

    // Activity does not extend expiry. Serialize with logout and profile refresh,
    // and re-read before writing so a revoked token cannot be restored.
    pub(super) async fn touch_admin(&self, token: &str, digest: [u8; 32]) -> Result<(), AppError> {
        let Ok(_guard) = self.operations.try_write() else {
            return Ok(());
        };
        let mut record = self.store.get(token).await?.ok_or(AppError::Unauthorized)?;
        self.require_unexpired(&digest, &record).await?;
        let now = OffsetDateTime::now_utc();
        if record
            .updated_at
            .is_none_or(|t| (now - t).whole_seconds() >= 60)
        {
            record.updated_at = Some(now);
            self.store.put(token, &record).await?;
            self.cache.write().await.insert(digest, record);
        }
        Ok(())
    }

    pub(crate) async fn manage_devices(
        &self,
        token: &str,
        action: Action,
    ) -> Result<Option<ResultView>, AppError> {
        let _operation = self.operations.write().await;
        let digest = session_digest(token);
        let current = self.store.get(token).await?.ok_or(AppError::Unauthorized)?;
        self.require_unexpired(&digest, &current).await?;
        self.require_active(&current.principal).await?;
        let owner = &current.principal.ref_;
        if current.principal.role != PrincipalRole::Admin || owner.trim().is_empty() {
            return Err(AppError::Unauthorized);
        }
        let here = device_id(owner, &current);
        let now = OffsetDateTime::now_utc();
        let mut rows = self.store.admin_sessions(owner).await?;
        let version = |r: &SessionRecord| r.device.as_ref().map(|d| d.credential_version.clone());
        rows.retain(|(_, r)| {
            !r.is_expired(now, self.ttl_seconds)
                && (self.admin_auth.is_none() || version(r) == version(&current))
        });
        let mut names = self.names.load().await?;
        if let Action::Rename {
            device_id: id,
            name,
        } = &action
        {
            if id.is_empty() || !rows.iter().any(|(_, r)| device_id(owner, r) == *id) {
                return Ok(None);
            }
            names.insert(id.clone(), name.trim().to_owned());
            self.names.save(&names).await?;
        }
        let mut sessions = Vec::new();
        let mut removed = Vec::new();
        let mut current_revoked = false;
        for (key, record) in rows {
            let is_current = key == digest;
            let id = device_id(owner, &record);
            let sid = handle("session", owner, &key);
            let revoke = match &action {
                Action::RevokeAll => true,
                Action::RevokeOthers => !is_current && (here.is_empty() || id != here),
                Action::RevokeSession { session_id } => sid == *session_id,
                Action::RevokeDevice { device_id } => !id.is_empty() && id == *device_id,
                _ => false,
            };
            if revoke {
                current_revoked |= is_current;
                removed.push(key);
                continue;
            }
            let device = record.device.unwrap_or_default();
            sessions.push(SessionView {
                session_id: sid,
                name: names.get(&id).cloned().unwrap_or_default(),
                device_id: id,
                model: device.model,
                os: device.os,
                app_version: device.app_version,
                ip: device.ip,
                current: is_current,
                created_at: record.created_at,
                last_active: if is_current {
                    Some(now)
                } else {
                    record.updated_at
                },
            });
        }
        if removed.is_empty()
            && matches!(
                action,
                Action::RevokeDevice { .. } | Action::RevokeSession { .. }
            )
        {
            return Ok(None);
        }
        if matches!(action, Action::RevokeAll) {
            self.delete_principal_records(&PrincipalRole::Admin, owner)
                .await?;
        } else if !removed.is_empty() {
            let mut cache = self.cache.write().await;
            self.store.revoke_selected(owner, removed.clone()).await?;
            for key in removed {
                cache.remove(key.as_slice());
            }
        }
        sessions.sort_by_key(|r| std::cmp::Reverse((r.current, r.last_active)));
        Ok(Some(ResultView {
            sessions,
            current_revoked,
        }))
    }
}

impl SessionManager {
    pub(crate) async fn audit_identity(
        &self,
        token: &str,
        actor: &Principal,
        reported: Option<crate::core::session::models::DeviceInfo>,
        ip: Option<std::net::IpAddr>,
    ) -> Result<crate::core::session::models::SessionAudit, AppError> {
        let _operation = self.operations.read().await;
        let digest = session_digest(token);
        let record = self.store.get(token).await?.ok_or(AppError::Unauthorized)?;
        self.require_unexpired(&digest, &record).await?;
        self.require_active(&record.principal).await?;
        if actor.role != record.principal.role
            || actor.ref_ != record.principal.ref_
            || actor.ref_.trim().is_empty()
        {
            return Err(AppError::Unauthorized);
        }
        let owner = &actor.ref_;
        let mut device = record.device.unwrap_or_default();
        if let Some(client) = reported {
            if !device.id.is_empty() && device.id != client.id {
                return Err(AppError::Unauthorized);
            }
            device = client;
        }
        let (id, name) = if device.id.is_empty() {
            (String::new(), String::new())
        } else {
            let id = handle("device", owner, device.id.as_bytes());
            let name = self.names.load().await?.remove(&id).unwrap_or_default();
            (id, name)
        };
        let platform = match device
            .os
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str()
        {
            "ios" | "ipados" => "ios",
            "android" => "android",
            "web" => "web",
            "linux" => "linux",
            "windows" => "windows",
            "macos" => "macos",
            _ => "unknown",
        };
        Ok(crate::core::session::models::SessionAudit {
            session_id: handle("session", owner, &digest),
            device_id: id,
            device_name: name,
            device_model: device.model,
            platform: platform.into(),
            os: device.os,
            app_version: device.app_version,
            ip_address: ip.map(|addr| addr.to_string()).unwrap_or_default(),
        })
    }
}
