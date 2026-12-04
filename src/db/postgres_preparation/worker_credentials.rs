use super::workers::{lock_active_worker, lock_master_team, require_worker_settings};
use super::*;
use crate::core::auth::ports::{AuthPortError, PreparationWorkerLookup, WorkerRecord};
use serde::Serialize;

#[derive(Serialize, sqlx::FromRow)]
pub(crate) struct WorkerLoginProfile {
    name: String,
    level: String,
    pub phone: String,
    login_enabled: bool,
}

pub(crate) enum WorkerLoginChange {
    Phone(String),
    CodeHash(String),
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
                        c.credential_hash IS NOT NULL AS login_enabled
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
                     SET phone = EXCLUDED.phone, credential_hash = NULL",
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
            Some(WorkerLoginChange::CodeHash(hash)) => {
                if profile.phone.is_empty() {
                    return Err(PreparationError::Invalid("Avval telefon raqamini saqlang"));
                }
                sqlx::query(
                    "UPDATE mini_preparation_worker_credentials SET credential_hash = $2
                     WHERE worker_id = $1",
                )
                .bind(worker)
                .bind(hash)
                .execute(&mut *tx)
                .await?;
                true
            }
            Some(WorkerLoginChange::Disable) => {
                sqlx::query(
                    "UPDATE mini_preparation_worker_credentials SET credential_hash = NULL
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
    ) -> Result<Option<(WorkerRecord, String)>, AuthPortError> {
        let row = sqlx::query_as::<_, (String, String, String)>(
            "SELECT w.id, w.name, c.credential_hash FROM mini_preparation_worker_credentials c
             JOIN mini_workers w ON w.id = c.worker_id AND w.active AND w.preparation_only
             WHERE c.phone = $1 AND c.credential_hash IS NOT NULL",
        )
        .bind(phone)
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| AuthPortError::LookupFailed)?;
        Ok(row.map(|(id, name, hash)| {
            (
                WorkerRecord {
                    id,
                    name,
                    phone: phone.to_owned(),
                },
                hash,
            )
        }))
    }
}
