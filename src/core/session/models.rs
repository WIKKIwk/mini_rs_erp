use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::core::auth::models::Principal;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub id: String,
    pub model: String,
    pub os: String,
    pub app_version: String,
    #[serde(default)]
    pub ip: String,
    #[serde(default)]
    pub credential_version: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<DeviceInfo>,
    pub principal: Principal,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none",
        default
    )]
    pub created_at: Option<OffsetDateTime>,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none",
        default
    )]
    pub updated_at: Option<OffsetDateTime>,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none",
        default
    )]
    pub expires_at: Option<OffsetDateTime>,
}

impl SessionRecord {
    pub fn new(
        principal: Principal,
        now: OffsetDateTime,
        created_at: Option<OffsetDateTime>,
        ttl_seconds: Option<u64>,
    ) -> Self {
        Self {
            principal,
            device: None,
            created_at: Some(created_at.unwrap_or(now)),
            updated_at: Some(now),
            expires_at: ttl_seconds.map(|seconds| now + time::Duration::seconds(seconds as i64)),
        }
    }

    pub fn is_expired(&self, now: OffsetDateTime, ttl_seconds: Option<u64>) -> bool {
        self.expires_at.map_or(ttl_seconds.is_some(), |expires_at| now >= expires_at)
    }
}

/// A durable, non-secret attribution snapshot. Never serialize SessionRecord
/// or DeviceInfo into an operation log.
#[derive(Debug, Clone, Default)]
pub struct SessionAudit {
    pub session_id: String,
    pub device_id: String,
    pub device_name: String,
    pub device_model: String,
    pub platform: String,
    pub os: String,
    pub app_version: String,
    pub ip_address: String,
}
