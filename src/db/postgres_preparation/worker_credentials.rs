use super::workers::{lock_active_worker, lock_master_team, require_worker_settings};
use super::*;
use crate::core::auth::code_vault::CodeCipher;
use crate::core::auth::ports::{
    AuthPortError, PreparationWorkerCredential, PreparationWorkerLookup, WorkerRecord,
};
use serde::Serialize;

#[derive(Serialize, sqlx::FromRow)]
pub(crate) struct WorkerLoginProfile {
    name: String,
    level: String,
    pub phone: String,
    login_enabled: bool,
    #[serde(skip)]
    credential_hash: Option<String>,
    #[serde(skip)]
    encrypted_code: Option<String>,
}

impl WorkerLoginProfile {
    pub(crate) fn access_code(&self, worker: &str) -> Result<Option<String>, PreparationError> {
        let Some((hash, encrypted)) = self
            .credential_hash
            .as_ref()
            .zip(self.encrypted_code.as_ref())
        else {
            return Ok(None);
        };
        CodeCipher::load()
            .and_then(|cipher| cipher.decrypt(&code_binding(worker), hash, encrypted))
            .map(Some)
            .map_err(|_| PreparationError::StoreFailed)
    }
}

fn code_binding(worker: &str) -> String {
    format!("preparation_worker:{worker}")
}

fn encrypt_code(worker: &str, hash: &str, code: &str) -> Result<String, String> {
    CodeCipher::load()?.encrypt(&code_binding(worker), hash, code)
}

pub(crate) enum WorkerLoginChange {
    Phone(String),
    Code { hash: String, code: String },
    Disable,
}

impl PostgresPreparationStore {
    pub(crate) async fn worker_login_profile(
        &self,
        master: &str,
        worker: &str,
        change: Option<WorkerLoginChange>,
    ) -> Result<(WorkerLoginProfile, bool), PreparationError> {
        let mut tx = self.pool.begin().await?;
        require_worker_settings(&mut tx, master).await?;
        let team = lock_master_team(&mut tx, master).await?;
        lock_active_worker(&mut tx, worker).await?;
        let read_profile = |team, worker: &str, master: &str| {
            sqlx::query_as::<_, WorkerLoginProfile>(
                "SELECT w.name, m.level, COALESCE(c.phone, '') AS phone,
                        c.credential_hash IS NOT NULL AS login_enabled,
                        c.credential_hash, c.encrypted_code
                 FROM mini_workers w
                 JOIN mini_preparation_team_memberships m ON m.worker_id = w.id
                     AND m.team_id = $1 AND m.ended_at IS NULL
                 LEFT JOIN mini_preparation_worker_credentials c ON c.worker_id = w.id
                 WHERE w.id = $2 AND w.active AND w.preparation_only
                   AND (SELECT started_by FROM mini_preparation_team_memberships
                        WHERE worker_id = w.id ORDER BY id LIMIT 1) = $3",
            )
            .bind(team)
            .bind(worker.to_owned())
            .bind(master.to_owned())
        };
        let profile = read_profile(team, worker, master)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(PreparationError::Forbidden)?;
        let updated = match change {
            None => false,
            Some(WorkerLoginChange::Phone(phone)) if phone == profile.phone => false,
            Some(WorkerLoginChange::Phone(phone)) => {
                let result = sqlx::query(
                    "INSERT INTO mini_preparation_worker_credentials (worker_id, phone)
                     VALUES ($1, $2) ON CONFLICT (worker_id) DO UPDATE
                     SET phone = EXCLUDED.phone, credential_hash = NULL, encrypted_code = NULL",
                )
                .bind(worker)
                .bind(phone)
                .execute(&mut *tx)
                .await;
                if result.as_ref().is_err_and(|error| {
                    error
                        .as_database_error()
                        .is_some_and(|e| e.is_unique_violation())
                }) {
                    return Err(PreparationError::Conflict(
                        "Bu telefon raqami boshqa ishchida bor",
                    ));
                }
                result?;
                true
            }
            Some(WorkerLoginChange::Code { hash, code }) => {
                if profile.phone.is_empty() {
                    return Err(PreparationError::Invalid("Avval telefon raqamini saqlang"));
                }
                let encrypted = encrypt_code(worker, &hash, &code)
                    .map_err(|_| PreparationError::StoreFailed)?;
                sqlx::query(
                    "UPDATE mini_preparation_worker_credentials
                     SET credential_hash = $2, encrypted_code = $3, personal_code = false
                     WHERE worker_id = $1",
                )
                .bind(worker)
                .bind(hash)
                .bind(encrypted)
                .execute(&mut *tx)
                .await?;
                true
            }
            Some(WorkerLoginChange::Disable) => {
                sqlx::query(
                    "UPDATE mini_preparation_worker_credentials
                     SET credential_hash = NULL, encrypted_code = NULL
                     WHERE worker_id = $1 AND credential_hash IS NOT NULL",
                )
                .bind(worker)
                .execute(&mut *tx)
                .await?
                .rows_affected()
                    != 0
            }
        };
        let profile = if updated {
            read_profile(team, worker, master)
                .fetch_one(&mut *tx)
                .await?
        } else {
            profile
        };
        tx.commit().await?;
        Ok((profile, updated))
    }
}

#[async_trait::async_trait]
impl PreparationWorkerLookup for PostgresPreparationStore {
    async fn preparation_worker_credentials(
        &self,
        phone: &str,
    ) -> Result<Option<PreparationWorkerCredential>, AuthPortError> {
        let row = sqlx::query_as::<_, (String, String, String, bool)>(
            "SELECT w.id, w.name, c.credential_hash, (c.personal_code OR c.encrypted_code IS NOT NULL)
             FROM mini_preparation_worker_credentials c
             JOIN mini_workers w ON w.id = c.worker_id AND w.active AND w.preparation_only
             WHERE c.phone = $1 AND c.credential_hash IS NOT NULL",
        )
        .bind(phone)
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| AuthPortError::LookupFailed)?;
        Ok(row.map(
            |(id, name, hash, has_encrypted_code)| PreparationWorkerCredential {
                worker: WorkerRecord {
                    id,
                    name,
                    phone: phone.to_owned(),
                },
                hash,
                has_encrypted_code,
            },
        ))
    }

    async fn remember_preparation_worker_code(
        &self,
        worker: &str,
        hash: &str,
        code: &str,
    ) -> Result<(), AuthPortError> {
        let encrypted =
            encrypt_code(worker, hash, code).map_err(|_| AuthPortError::LookupFailed)?;
        sqlx::query(
            "UPDATE mini_preparation_worker_credentials SET encrypted_code = $3
             WHERE worker_id = $1 AND credential_hash = $2 AND encrypted_code IS NULL AND NOT personal_code",
        )
        .bind(worker)
        .bind(hash)
        .bind(encrypted)
        .execute(&self.pool)
        .await
        .map_err(|_| AuthPortError::LookupFailed)?;
        Ok(())
    }
}
