use crate::core::raw_material_split::machines;
use super::PostgresPreparationStore;
use crate::core::{
    preparation::PreparationError,
    workers::{Worker, normalize_level},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{Postgres, Transaction};

#[derive(sqlx::FromRow)]
pub(crate) struct PreparationMember {
    pub id: String,
    pub name: String,
    pub phone: String,
    pub level: String,
    pub preparation_only: bool,
    #[sqlx(default)]
    pub can_manage_login: bool,
    #[sqlx(default)]
    pub apparatus: Option<String>,
    #[sqlx(default)]
    pub rezka_machine_id: Option<String>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum WorkerApparatus {
    Preparation,
    Large,
    Small,
    Metalayzer,
}

impl WorkerApparatus {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Preparation => "preparation",
            Self::Large => "large",
            Self::Small => "small",
            Self::Metalayzer => "metalayzer",
        }
    }
}

impl PreparationMember {
    pub fn worker(&self) -> Worker {
        Worker {
            id: self.id.clone(),
            name: self.name.clone(),
            phone: self.phone.clone(),
            level: self.level.clone(),
        }
    }
}

#[derive(sqlx::FromRow, Serialize)]
pub(crate) struct PreparationTeam {
    pub id: i64,
    pub master_ref: Option<String>,
}

#[derive(sqlx::FromRow, Serialize)]
pub(crate) struct PreparationTeamMaster {
    pub id: String,
    pub name: String,
}

#[derive(sqlx::FromRow, Serialize)]
pub(crate) struct PreparationTeamWorker {
    pub team_id: i64,
    pub id: String,
    pub name: String,
    pub level: String,
}

#[derive(Serialize)]
pub(crate) struct PreparationTeams {
    pub teams: Vec<PreparationTeam>,
    pub masters: Vec<PreparationTeamMaster>,
    pub workers: Vec<PreparationTeamWorker>,
}

impl PostgresPreparationStore {
    pub(crate) async fn team_workers(
        &self,
        master: &str,
    ) -> Result<Vec<PreparationMember>, PreparationError> {
        let mut tx = self.pool.begin().await?;
        require_worker_settings(&mut tx, master).await?;
        let rows = sqlx::query_as::<_, PreparationMember>(
            "SELECT w.id, w.name, COALESCE(c.phone, w.phone, '') AS phone, m.level, w.preparation_only, m.apparatus, m.rezka_machine_id,
                    w.preparation_only AND (SELECT started_by FROM mini_preparation_team_memberships
                       WHERE worker_id = w.id ORDER BY id LIMIT 1) = $1 AS can_manage_login
             FROM mini_preparation_teams t
             JOIN mini_preparation_team_memberships m ON m.team_id = t.id AND m.ended_at IS NULL
             JOIN mini_workers w ON w.id = m.worker_id AND w.active
             LEFT JOIN mini_preparation_worker_credentials c ON c.worker_id = w.id
             WHERE t.master_ref = $1
             ORDER BY lower(w.name), w.id",
        )
        .bind(master)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(rows)
    }

    #[cfg(test)]
    pub(crate) async fn set_worker_apparatus(
        &self, master: &str, id: &str, apparatus: WorkerApparatus,
    ) -> Result<(), PreparationError> {
        self.assign_worker_machine(master, id, apparatus, None).await
    }

    pub(crate) async fn assign_worker_machine(
        &self,
        master: &str,
        id: &str,
        apparatus: WorkerApparatus,
        requested: Option<&str>,
    ) -> Result<(), PreparationError> {
        let mut tx = self.pool.begin().await?;
        require_worker_settings(&mut tx, master).await?;
        let team = lock_master_team(&mut tx, master).await?;
        lock_active_worker(&mut tx, id).await?;
        let current: (Option<String>, Option<String>) = sqlx::query_as(
            "SELECT m.apparatus, m.rezka_machine_id FROM mini_preparation_team_memberships m
             JOIN mini_workers w ON w.id = m.worker_id AND w.preparation_only
             WHERE m.team_id=$1 AND m.worker_id=$2 AND m.ended_at IS NULL",
        )
        .bind(team)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(PreparationError::Forbidden)?;
        let stage = apparatus.as_str();
        let machine = if matches!(apparatus, WorkerApparatus::Preparation) {
            if requested.is_some() { return Err(PreparationError::Invalid("Apparat turini tekshiring")); }
            None
        } else if matches!(apparatus, WorkerApparatus::Metalayzer) {
            let settings = locked_apparatus_settings(&mut tx, master).await?;
            Some(machines::assigned_metalayzer(&settings, requested)
                .ok_or(PreparationError::Invalid("Faol Metalayzer apparatini tanlang"))?.apparatus_id)
        } else {
            let settings = locked_apparatus_settings(&mut tx, master).await?;
            let setup = configured_rezka(&settings).ok_or(PreparationError::Invalid("Avval Katta va Kichik Rezka apparatlarini sozlang."))?;
            Some(machines::assigned(&settings, &setup, stage, requested)
                .ok_or(PreparationError::Invalid("Faol rezka apparatini tanlang"))?.apparatus_id)
        };
        if current.0.as_deref() == Some(stage)
            && current.1.as_deref().or_else(|| machines::default_id(stage)) == machine.as_deref() {
            return Ok(());
        }
        if worker_has_active_cutting(&mut tx, id).await? {
            return Err(PreparationError::Conflict("Avval ishchining boshlangan bichimini tugating."));
        }
        sqlx::query(
            "UPDATE mini_preparation_team_memberships SET apparatus=$3, rezka_machine_id=$4
             WHERE team_id=$1 AND worker_id=$2 AND ended_at IS NULL",
        )
        .bind(team)
        .bind(id)
        .bind(stage)
        .bind(machine)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub(crate) async fn worker_apparatus(&self, id: &str) -> Result<Option<String>, PreparationError> {
        let mut tx = self.pool.begin().await?;
        let (_, apparatus, _) = lock_worker_membership(&mut tx, id).await?;
        tx.commit().await?;
        Ok(apparatus)
    }

    pub(crate) async fn create_worker(
        &self,
        master: &str,
        request_id: &str,
        name: &str,
        level: &str,
    ) -> Result<Worker, PreparationError> {
        let name = name.trim();
        if name.is_empty() || request_id.is_empty() || request_id.len() > 128 {
            return Err(PreparationError::Invalid(
                "Ishchi nomi yoki so‘rov kaliti noto‘g‘ri",
            ));
        }
        let level = worker_level(level)?;
        let id = worker_id(master, request_id);
        let mut tx = self.pool.begin().await?;
        require_worker_settings(&mut tx, master).await?;
        let team = team_for_master(&mut tx, master).await?;
        let inserted = sqlx::query(
            "INSERT INTO mini_workers (id, name, level, payload_json, preparation_only)
             VALUES ($1, $2, $3, jsonb_build_object('id', $1::text, 'name', $2::text,
                 'level', $3::text, 'phone', ''), true)
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(&id)
        .bind(name)
        .bind(&level)
        .execute(&mut *tx)
        .await?;
        if inserted.rows_affected() == 1 {
            add_membership(&mut tx, team, &id, &level, master, None, None).await?;
        }
        let saved = sqlx::query_as::<_, PreparationMember>(
            "SELECT w.id, w.name, COALESCE(w.phone, '') AS phone, m.level, w.preparation_only
             FROM mini_workers w
             JOIN mini_preparation_team_memberships m ON m.worker_id = w.id AND m.ended_at IS NULL
             WHERE w.id = $1 AND w.active AND w.preparation_only AND m.team_id = $2
               AND w.name = $3 AND m.level = $4",
        )
        .bind(&id)
        .bind(team)
        .bind(name)
        .bind(&level)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(PreparationError::Conflict(
            "Bu so‘rov bilan ishchi avval saqlangan",
        ))?;
        tx.commit().await?;
        Ok(saved.worker())
    }

    pub(crate) async fn update_worker(
        &self,
        master: &str,
        id: &str,
        name: Option<&str>,
        level: Option<&str>,
    ) -> Result<Worker, PreparationError> {
        let name = name.map(str::trim);
        if name == Some("") || (name.is_none() && level.is_none()) {
            return Err(PreparationError::Invalid("Ishchi ma’lumotini kiriting"));
        }
        let level = level.map(worker_level).transpose()?;
        let mut tx = self.pool.begin().await?;
        require_worker_settings(&mut tx, master).await?;
        let team = lock_master_team(&mut tx, master).await?;
        let id = id.trim();
        lock_active_worker(&mut tx, id).await?;
        let mut member = sqlx::query_as::<_, PreparationMember>(
            "SELECT w.id, w.name, COALESCE(w.phone, '') AS phone, m.level, w.preparation_only
             FROM mini_workers w
             JOIN mini_preparation_team_memberships m ON m.worker_id = w.id AND m.ended_at IS NULL
             WHERE w.id = $1 AND m.team_id = $2",
        )
        .bind(id)
        .bind(team)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(PreparationError::Forbidden)?;
        if let Some(name) = name {
            if !member.preparation_only {
                return Err(PreparationError::Forbidden);
            }
            sqlx::query(
                "UPDATE mini_workers SET name = $2, updated_at = now(),
                     payload_json = jsonb_set(payload_json, '{name}', to_jsonb($2::text), true)
                 WHERE id = $1",
            )
            .bind(id)
            .bind(name)
            .execute(&mut *tx)
            .await?;
            member.name = name.into();
        }
        if let Some(level) = level {
            sqlx::query(
                "UPDATE mini_preparation_team_memberships SET level = $2
                 WHERE worker_id = $1 AND ended_at IS NULL",
            )
            .bind(id)
            .bind(&level)
            .execute(&mut *tx)
            .await?;
            member.level = level;
        }
        tx.commit().await?;
        Ok(member.worker())
    }

    pub(crate) async fn preparation_teams(&self) -> Result<PreparationTeams, PreparationError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")
            .execute(&mut *tx)
            .await?;
        let teams = sqlx::query_as("SELECT id, master_ref FROM mini_preparation_teams ORDER BY id")
            .fetch_all(&mut *tx)
            .await?;
        let masters = sqlx::query_as(
            "SELECT id, name FROM mini_system_users WHERE role = 'tayyorlov_masteri'
             ORDER BY lower(name), id",
        )
        .fetch_all(&mut *tx)
        .await?;
        let workers = sqlx::query_as(
            "SELECT m.team_id, w.id, w.name, m.level
             FROM mini_preparation_team_memberships m
             JOIN mini_workers w ON w.id = m.worker_id AND w.active
             WHERE m.ended_at IS NULL ORDER BY lower(w.name), w.id",
        )
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(PreparationTeams {
            teams,
            masters,
            workers,
        })
    }

    pub(crate) async fn assign_team_worker(
        &self,
        admin: &str,
        id: &str,
        master: &str,
        expected_team: Option<i64>,
        level: &str,
    ) -> Result<(), PreparationError> {
        let level = worker_level(level)?;
        let mut tx = self.pool.begin().await?;
        let team = team_for_master(&mut tx, master).await?;
        lock_active_worker(&mut tx, id).await?;
        let current: Option<(i64, String, Option<String>, Option<String>)> = sqlx::query_as(
            "SELECT team_id, level, apparatus, rezka_machine_id FROM mini_preparation_team_memberships
             WHERE worker_id = $1 AND ended_at IS NULL",
        )
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
        if current
            .as_ref()
            .is_some_and(|(current_team, current_level, _, _)| {
                *current_team == team && *current_level == level
            })
        {
            return Ok(());
        }
        if current.as_ref().map(|row| row.0) != expected_team {
            return Err(PreparationError::Conflict(
                "Ishchining jamoasi o‘zgargan. Ro‘yxatni yangilang",
            ));
        }
        let retained_apparatus = current.as_ref().filter(|row| row.0 == team)
            .and_then(|row| row.2.as_deref());
        if current.as_ref().is_some_and(|row| row.0 != team)
            && worker_has_active_cutting(&mut tx, id).await?
        {
            return Err(PreparationError::Conflict(
                "Avval ishchining boshlangan bichimini tugating.",
            ));
        }
        if current.is_some() {
            sqlx::query(
                "UPDATE mini_preparation_team_memberships
                 SET ended_at = clock_timestamp(), ended_by = $2
                 WHERE worker_id = $1 AND ended_at IS NULL",
            )
            .bind(id)
            .bind(admin)
            .execute(&mut *tx)
            .await?;
        }
        add_membership(&mut tx, team, id, &level, admin, retained_apparatus, current.as_ref().filter(|r| r.0 == team).and_then(|r| r.3.as_deref())).await?;
        tx.commit().await?;
        Ok(())
    }

    pub(crate) async fn replace_team_master(
        &self,
        team: i64,
        expected_master: Option<&str>,
        master: &str,
    ) -> Result<(), PreparationError> {
        let mut tx = self.pool.begin().await?;
        lock_master_account(&mut tx, master).await?;
        let current: Option<String> = sqlx::query_scalar(
            "SELECT master_ref FROM mini_preparation_teams WHERE id = $1 FOR UPDATE",
        )
        .bind(team)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(PreparationError::Invalid("Tayyorlov jamoasi topilmadi"))?;
        if current.as_deref() == Some(master) {
            return Ok(());
        }
        if current.as_deref() != expected_master {
            return Err(PreparationError::Conflict(
                "Jamoa masteri o‘zgargan. Ro‘yxatni yangilang",
            ));
        }
        let result = sqlx::query("UPDATE mini_preparation_teams SET master_ref = $2 WHERE id = $1")
            .bind(team)
            .bind(master)
            .execute(&mut *tx)
            .await;
        if let Err(error) = result {
            if error
                .as_database_error()
                .is_some_and(|error| error.is_unique_violation())
            {
                return Err(PreparationError::Conflict(
                    "Bu masterga jamoa biriktirilgan",
                ));
            }
            return Err(error.into());
        }
        tx.commit().await?;
        Ok(())
    }
}

async fn worker_has_active_cutting(tx: &mut Transaction<'_, Postgres>, id: &str) -> Result<bool, PreparationError> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM mini_preparation_cutting_jobs
         WHERE worker_id=$1 AND status IN ('in_progress', 'paused'))
         OR EXISTS(SELECT 1 FROM mini_preparation_split_starts a
                   JOIN mini_raw_material_stock s ON s.id=a.stock_id
                   WHERE a.worker_id=$1 AND a.revision=extract(epoch FROM s.updated_at)::text)",
    ).bind(id).fetch_one(&mut **tx).await?)
}

pub(crate) async fn lock_worker_membership(
    tx: &mut Transaction<'_, Postgres>,
    id: &str,
) -> Result<(i64, Option<String>, Option<String>), PreparationError> {
    sqlx::query_scalar::<_, String>(
        "SELECT id FROM mini_workers WHERE id=$1 AND active AND preparation_only FOR SHARE",
    ).bind(id).fetch_optional(&mut **tx).await?.ok_or(PreparationError::Forbidden)?;
    sqlx::query_as(
        "SELECT m.team_id, m.apparatus, m.rezka_machine_id FROM mini_preparation_team_memberships m
         JOIN mini_preparation_worker_credentials c ON c.worker_id=m.worker_id
         WHERE m.worker_id=$1 AND m.ended_at IS NULL AND c.credential_hash IS NOT NULL
         FOR SHARE OF m, c",
    ).bind(id).fetch_optional(&mut **tx).await?.ok_or(PreparationError::Forbidden)
}

pub(crate) async fn locked_apparatus_settings(
    tx: &mut Transaction<'_, Postgres>,
    master: &str,
) -> Result<serde_json::Value, PreparationError> {
    sqlx::query_scalar(
        "SELECT settings_json FROM mini_preparation_apparatus_settings WHERE owner_ref=$1 FOR SHARE",
    ).bind(master).fetch_optional(&mut **tx).await?.ok_or(PreparationError::Forbidden)
}

pub(crate) fn configured_rezka(settings: &serde_json::Value) -> Option<crate::core::raw_material_split::guided::RezkaSetup> {
    use crate::core::raw_material_split::guided::RezkaSetup;
    if settings["rezka_apparatus_enabled"] != true {
        return None;
    }
    let mut setup: RezkaSetup = serde_json::from_value(settings["rezka_setup"].clone()).ok()?;
    setup.use_preparation_apparatus();
    setup.valid().then_some(setup)
}

pub(super) async fn require_worker_settings(
    tx: &mut Transaction<'_, Postgres>,
    master: &str,
) -> Result<(), PreparationError> {
    let enabled: Option<bool> = sqlx::query_scalar(
        "SELECT settings_json->'worker_required' = 'true'::jsonb
         FROM mini_preparation_apparatus_settings WHERE owner_ref = $1 FOR SHARE",
    )
    .bind(master)
    .fetch_optional(&mut **tx)
    .await?
    .flatten();
    if enabled == Some(true) {
        Ok(())
    } else {
        Err(PreparationError::Forbidden)
    }
}

async fn lock_master_account(
    tx: &mut Transaction<'_, Postgres>,
    master: &str,
) -> Result<(), PreparationError> {
    sqlx::query_scalar::<_, String>(
        "SELECT id FROM mini_system_users WHERE id = $1 AND role = 'tayyorlov_masteri' FOR UPDATE",
    )
    .bind(master)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(PreparationError::Invalid("Tayyorlov masteri topilmadi"))?;
    Ok(())
}

pub(super) async fn lock_master_team(
    tx: &mut Transaction<'_, Postgres>,
    master: &str,
) -> Result<i64, PreparationError> {
    sqlx::query_scalar("SELECT id FROM mini_preparation_teams WHERE master_ref = $1 FOR SHARE")
        .bind(master)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or(PreparationError::Forbidden)
}

async fn team_for_master(
    tx: &mut Transaction<'_, Postgres>,
    master: &str,
) -> Result<i64, PreparationError> {
    lock_master_account(tx, master).await?;
    sqlx::query(
        "INSERT INTO mini_preparation_teams (master_ref) VALUES ($1)
         ON CONFLICT (master_ref) DO NOTHING",
    )
    .bind(master)
    .execute(&mut **tx)
    .await?;
    lock_master_team(tx, master).await
}

pub(super) async fn lock_active_worker(
    tx: &mut Transaction<'_, Postgres>,
    id: &str,
) -> Result<(), PreparationError> {
    sqlx::query_scalar::<_, String>(
        "SELECT id FROM mini_workers WHERE id = $1 AND active FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(PreparationError::Forbidden)?;
    Ok(())
}

async fn add_membership(
    tx: &mut Transaction<'_, Postgres>,
    team: i64,
    id: &str,
    level: &str,
    actor: &str,
    apparatus: Option<&str>,
    machine: Option<&str>,
) -> Result<(), PreparationError> {
    sqlx::query(
        "INSERT INTO mini_preparation_team_memberships (team_id, worker_id, level, started_at, started_by, apparatus, rezka_machine_id)
         VALUES ($1, $2, $3, clock_timestamp(), $4, $5, $6)",
    )
    .bind(team)
    .bind(id)
    .bind(level)
    .bind(actor)
    .bind(apparatus)
    .bind(machine)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

fn worker_level(level: &str) -> Result<String, PreparationError> {
    normalize_level(level)
        .ok()
        .filter(|level| level != "Brigader")
        .ok_or(PreparationError::Invalid(
            "Tayyorlov ishchisiga Master yoki 1–3 daraja tanlang",
        ))
}

fn worker_id(owner: &str, request_id: &str) -> String {
    let mut hash = Sha256::new();
    hash.update(b"preparation-worker\0");
    hash.update(owner.as_bytes());
    hash.update([0]);
    hash.update(request_id.as_bytes());
    format!(
        "worker_{}",
        data_encoding::HEXLOWER.encode(&hash.finalize()[..12])
    )
}
