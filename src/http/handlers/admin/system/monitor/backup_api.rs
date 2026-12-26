use super::*;
use crate::core::admin::models::AdminServerMonitorBackupSnapshot;
use crate::core::backup_doctor::{BackupArtifact, BackupDoctor, BackupDoctorError};
use axum::body::Body;
use axum::extract::Path;
use axum::http::header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE};
use http_body_util::BodyExt;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::time::{Duration, timeout};

const MAX_BACKUP_IMPORT_BYTES: u64 = 8 * 1024 * 1024 * 1024;
const BACKUP_IMPORT_IDLE_TIMEOUT: Duration = Duration::from_secs(120);

pub async fn system_backup_create(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AdminError> {
    let principal = authorize_capability(&state, &headers, Capability::AdminAccess).await?;
    let requested_by = if principal.display_name.trim().is_empty() {
        principal.ref_
    } else {
        principal.display_name
    };
    let job = state
        .backup_doctor
        .start_manual_backup(requested_by)
        .map_err(backup_error)?;
    Ok((StatusCode::ACCEPTED, Json(job)).into_response())
}

pub async fn system_backup_download(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, AdminError> {
    authorize_capability(&state, &headers, Capability::AdminAccess).await?;
    let doctor = state.backup_doctor.clone();
    // Older clients expect a 409 before any bytes on corruption. Only clients
    // pinning the catalog checksum opt into verification during transfer.
    let pinned = headers.get("x-backup-sha256").cloned();
    let (artifact, snapshot) = tokio::task::spawn_blocking(move || {
        let Some(pinned) = pinned else {
            return doctor.artifact(&id).map(|artifact| (artifact, None));
        };
        let (artifact, snapshot) = doctor.download_snapshot(&id)?;
        if artifact.size_bytes == 0
            || pinned.as_bytes().len() != 64
            || pinned.as_bytes() != snapshot.checksum_sha256.as_bytes()
        {
            return Err(BackupDoctorError::NotReady);
        }
        Ok((artifact, Some(snapshot)))
    })
    .await
    .map_err(|_| server_error("backup_verification_failed"))?
    .map_err(backup_error)?;
    let file = tokio::fs::File::open(&artifact.path)
        .await
        .map_err(|_| server_error("backup_download_open_failed"))?;
    let filename = safe_download_name(&artifact.filename);
    let size = artifact.size_bytes;
    let mut response = Response::new(Body::from_stream(download_stream(file, artifact, snapshot)));
    response.headers_mut().insert(
        CONTENT_TYPE,
        HeaderValue::from_static("application/octet-stream"),
    );
    response.headers_mut().insert(
        CONTENT_DISPOSITION,
        HeaderValue::from_str(&format!("attachment; filename=\"{filename}\""))
            .map_err(|_| server_error("backup_download_filename_failed"))?,
    );
    response.headers_mut().insert(
        CONTENT_LENGTH,
        HeaderValue::from_str(&size.to_string())
            .map_err(|_| server_error("backup_download_size_failed"))?,
    );
    response
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(response)
}

fn download_stream(
    mut file: tokio::fs::File,
    artifact: BackupArtifact,
    snapshot: Option<AdminServerMonitorBackupSnapshot>,
) -> impl futures_core::Stream<Item = std::io::Result<Bytes>> {
    let size = artifact.size_bytes;
    async_stream::try_stream! {
        let mut digest = Sha256::new();
        let mut remaining = size;
        while remaining > 0 {
            let mut chunk = vec![0_u8; remaining.min(256 * 1024) as usize];
            file.read_exact(&mut chunk).await?;
            remaining -= chunk.len() as u64;
            if snapshot.is_some() {
                digest.update(&chunk);
            }
            // Never send the final chunk of an invalid response. Content-Length
            // makes a failed stream incomplete even through an HTTP proxy.
            if remaining == 0 && let Some(snapshot) = snapshot.as_ref()
                && (format!("{:x}", digest.finalize_reset()) != snapshot.checksum_sha256
                    || file.metadata().await?.len() != size)
            {
                let failed = snapshot.clone();
                let invalid = artifact.clone();
                tokio::task::spawn_blocking(move || {
                    BackupDoctor::reject_corrupt_artifact(&invalid, failed)
                }).await.map_err(std::io::Error::other)?
                    .map_err(std::io::Error::other)?;
                Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "backup checksum mismatch"))?;
            }
            yield Bytes::from(chunk);
        }
    }
}

// Dropping the HTTP future on a disconnect bypasses stream error handling.
// Keep the reservation only after the restore worker has taken ownership.
struct PendingUpload<'a> {
    doctor: &'a BackupDoctor,
    id: Option<String>,
}

impl Drop for PendingUpload<'_> {
    fn drop(&mut self) {
        if let Some(id) = self.id.take() {
            self.doctor.abort_import(&id, "backup upload oqimi uzildi");
        }
    }
}

pub async fn system_backup_import(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut body: Body,
) -> Result<Response, AdminError> {
    let principal = authorize_capability(&state, &headers, Capability::AdminAccess).await?;
    let declared = headers
        .get(CONTENT_LENGTH)
        .map(|value| {
            value
                .to_str()
                .ok()
                .and_then(|value| value.parse::<u64>().ok())
                .ok_or_else(|| bad_request("backup_import_invalid"))
        })
        .transpose()?;
    if declared.is_some_and(|length| length > MAX_BACKUP_IMPORT_BYTES) {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(AdminErrorResponse::new("backup_import_too_large")),
        ));
    }
    let requested_by = if principal.display_name.trim().is_empty() {
        principal.ref_.clone()
    } else {
        principal.display_name
    };
    let filename = headers
        .get("x-backup-filename")
        .map(|value| {
            value
                .to_str()
                .map_err(|_| bad_request("backup_import_invalid"))
        })
        .transpose()?
        .unwrap_or("mini_rs_erp.dump");
    if headers.contains_key("x-backup-total")
        || headers.contains_key("x-backup-offset")
        || headers.contains_key("x-backup-upload-id")
    {
        let number = |key: &str| {
            headers
                .get(key)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok())
                .ok_or_else(|| bad_request("backup_import_invalid"))
        };
        let total = number("x-backup-total")?;
        let offset = number("x-backup-offset")?;
        if total > MAX_BACKUP_IMPORT_BYTES {
            return Err((
                StatusCode::PAYLOAD_TOO_LARGE,
                Json(AdminErrorResponse::new("backup_import_too_large")),
            ));
        }
        if !filename.to_ascii_lowercase().ends_with(".tar.gz") || total == 0 {
            return Err(bad_request("backup_import_invalid"));
        }
        let id = headers
            .get("x-backup-upload-id")
            .map(|v| v.to_str().map_err(|_| bad_request("backup_import_invalid")))
            .transpose()?;
        let bytes = timeout(
            BACKUP_IMPORT_IDLE_TIMEOUT,
            axum::body::to_bytes(body, 8 * 1024 * 1024),
        )
        .await
        .map_err(|_| server_error("backup_import_upload_timeout"))?
        .map_err(|_| bad_request("backup_import_invalid"))?;
        if declared.is_some_and(|length| length != bytes.len() as u64) {
            return Err(bad_request("backup_import_invalid"));
        }
        let job = state
            .backup_doctor
            .archive_chunk(&principal.ref_, &requested_by, id, offset, total, &bytes)
            .await
            .map_err(|err| match err {
                BackupDoctorError::EngineUnavailable => {
                    server_error("backup_full_restore_unavailable")
                }
                other => backup_error(other),
            })?;
        let received = offset + bytes.len() as u64;
        if received < total {
            return Ok(
                Json(serde_json::json!({"upload_id":job.id, "received":received})).into_response(),
            );
        }
        return Ok((StatusCode::ACCEPTED, Json(job)).into_response());
    }
    let upload = state
        .backup_doctor
        .prepare_import(requested_by, filename)
        .map_err(backup_error)?;
    let mut pending = PendingUpload {
        doctor: &state.backup_doctor,
        id: Some(upload.job.id.clone()),
    };
    let upload_id = &upload.job.id;
    let mut options = tokio::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(0o600);
    let mut file = match options.open(&upload.path).await {
        Ok(file) => file,
        Err(_) => {
            state
                .backup_doctor
                .abort_import(upload_id, "backup upload fayli yaratilmadi");
            return Err(server_error("backup_import_upload_failed"));
        }
    };
    let mut received = 0_u64;
    loop {
        let frame = match timeout(BACKUP_IMPORT_IDLE_TIMEOUT, body.frame()).await {
            Ok(Some(frame)) => frame,
            Ok(None) => break,
            Err(_) => {
                state
                    .backup_doctor
                    .abort_import(upload_id, "backup upload oqimi vaqtida uzildi");
                return Err(server_error("backup_import_upload_timeout"));
            }
        };
        let frame = match frame {
            Ok(frame) => frame,
            Err(_) => {
                state
                    .backup_doctor
                    .abort_import(upload_id, "backup upload oqimi uzildi");
                return Err(server_error("backup_import_upload_failed"));
            }
        };
        let Ok(data) = frame.into_data() else {
            continue;
        };
        received = received.saturating_add(data.len() as u64);
        if received > MAX_BACKUP_IMPORT_BYTES {
            state
                .backup_doctor
                .abort_import(upload_id, "backup fayli hajmi limitdan oshdi");
            return Err((
                StatusCode::PAYLOAD_TOO_LARGE,
                Json(AdminErrorResponse::new("backup_import_too_large")),
            ));
        }
        if file.write_all(&data).await.is_err() {
            state
                .backup_doctor
                .abort_import(upload_id, "backup upload fayliga yozilmadi");
            return Err(server_error("backup_import_upload_failed"));
        }
    }
    if file.flush().await.is_err() || file.sync_all().await.is_err() {
        state
            .backup_doctor
            .abort_import(upload_id, "backup upload fayli yopilmadi");
        return Err(server_error("backup_import_upload_failed"));
    }
    if received == 0 || declared.is_some_and(|length| length != received) {
        state
            .backup_doctor
            .abort_import(upload_id, "backup fayli bo‘sh yoki chala");
        return Err(bad_request("backup_import_invalid"));
    }
    drop(file);
    let job = state
        .backup_doctor
        .complete_import(upload)
        .map_err(backup_error)?;
    pending.id = None;
    Ok((StatusCode::ACCEPTED, Json(job)).into_response())
}

fn backup_error(error: BackupDoctorError) -> AdminError {
    match error {
        BackupDoctorError::ResourcePressure => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(AdminErrorResponse::new("backup_resource_pressure")),
        ),
        BackupDoctorError::NotConfigured | BackupDoctorError::EngineUnavailable => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(AdminErrorResponse::new("backup_service_unavailable")),
        ),
        BackupDoctorError::AlreadyRunning => (
            StatusCode::CONFLICT,
            Json(AdminErrorResponse::new("backup_already_running")),
        ),
        BackupDoctorError::NotFound => not_found("backup_not_found"),
        BackupDoctorError::NotReady => (
            StatusCode::CONFLICT,
            Json(AdminErrorResponse::new("backup_not_ready")),
        ),
        BackupDoctorError::Storage | BackupDoctorError::RuntimeUnavailable => {
            server_error("backup_service_failed")
        }
        BackupDoctorError::InvalidImport => bad_request("backup_import_invalid"),
    }
}

fn safe_download_name(value: &str) -> String {
    let name = value
        .chars()
        .filter(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')
        })
        .collect::<String>();
    if name.is_empty() {
        "mini_rs_erp.dump".to_string()
    } else {
        name
    }
}
