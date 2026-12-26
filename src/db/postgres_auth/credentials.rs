use super::{AdminState, PostgresAuthStore};
use crate::core::auth::{
    credentials::{Change, ChangeError, CommitCredentials, CredentialStore},
    models::PrincipalRole,
    service::normalize_phone,
};
use sha2::{Digest, Sha256};
use sqlx::{Postgres, Transaction};

impl From<sqlx::Error> for ChangeError {
    fn from(e: sqlx::Error) -> Self {
        if e.as_database_error()
            .is_some_and(|err| err.is_unique_violation())
        {
            Self::Duplicate
        } else {
            Self::Unavailable
        }
    }
}

#[async_trait::async_trait]
impl CredentialStore for PostgresAuthStore {
    async fn prepare(&self, c: &Change) -> Result<CommitCredentials, ChangeError> {
        let mut tx = self.pool.begin().await?;
        let role = serde_json::to_value(c.role).map_err(|_| ChangeError::Unavailable)?;
        let role = role.as_str().ok_or(ChangeError::Unavailable)?;
        if c.role == PrincipalRole::TayyorlovIshchisi {
            let updated = sqlx::query(
                "UPDATE mini_preparation_worker_credentials c
                 SET phone=$2, credential_hash=COALESCE($3,c.credential_hash),
                     encrypted_code=CASE WHEN $3::text IS NULL THEN c.encrypted_code ELSE NULL END,
                     personal_code=c.personal_code OR $3::text IS NOT NULL
                 FROM mini_workers w WHERE c.worker_id=$1 AND w.id=c.worker_id
                 AND w.active AND w.preparation_only AND c.phone=$4 AND c.credential_hash=$5",
            )
            .bind(&c.id)
            .bind(&c.phone)
            .bind(&c.new_hash)
            .bind(&c.old_phone)
            .bind(&c.old_hash)
            .execute(&mut *tx)
            .await?;
            if updated.rows_affected() != 1 {
                return Err(ChangeError::Stale);
            }
        } else {
            let state = sqlx::query_scalar::<_, sqlx::types::Json<AdminState>>(
                "SELECT access_state FROM mini_auth_accounts
                 WHERE principal_ref=$1 AND credential_hash=$2 FOR UPDATE",
            )
            .bind(&c.id)
            .bind(&c.old_hash)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(ChangeError::Stale)?;
            if state.blocked || state.removed {
                return Err(ChangeError::Stale);
            }
            update_directory(&mut tx, c, role).await?;
            if let Some(hash) = &c.new_hash {
                sqlx::query(
                    "UPDATE mini_auth_accounts SET credential_hash=$2, personal_code=true,
                             updated_at=now() WHERE principal_ref=$1",
                )
                .bind(&c.id)
                .bind(hash)
                .execute(&mut *tx)
                .await?;
            }
        }
        // Only carry a currently valid Google binding forward. Admin resets still invalidate it.
        sqlx::query("UPDATE mini_google_account_links SET phone=$3, credential_version=$4
                     WHERE principal_ref=$1 AND profile_role=$2 AND phone=$5 AND credential_version=$6")
            .bind(&c.id).bind(role).bind(&c.phone)
            .bind(Sha256::digest(c.new_hash.as_ref().unwrap_or(&c.old_hash).as_bytes()).to_vec())
            .bind(&c.old_phone).bind(Sha256::digest(c.old_hash.as_bytes()).to_vec())
            .execute(&mut *tx).await?;
        Ok(Box::pin(async move {
            tx.commit().await.map_err(ChangeError::from)
        }))
    }
}

async fn update_directory(
    tx: &mut Transaction<'_, Postgres>,
    c: &Change,
    role: &str,
) -> Result<(), ChangeError> {
    let operator = c.role == PrincipalRole::Aparatchi;
    let worker = if operator {
        sqlx::query_scalar::<_, String>(
            "SELECT COALESCE(phone,'') FROM mini_workers
             WHERE id=$1 AND active AND NOT preparation_only FOR UPDATE",
        )
        .bind(&c.id)
        .fetch_optional(&mut **tx)
        .await?
    } else {
        None
    };
    // Older operators may be stored in the customer directory instead.
    let old = if let Some(phone) = &worker {
        Some(phone.clone())
    } else if operator {
        sqlx::query_scalar("SELECT COALESCE(phone,'') FROM mini_customers WHERE ref=$1 FOR UPDATE")
            .bind(&c.id)
            .fetch_optional(&mut **tx)
            .await?
    } else {
        sqlx::query_scalar("SELECT phone FROM mini_system_users WHERE id=$1 AND role=$2 FOR UPDATE")
            .bind(&c.id)
            .bind(role)
            .fetch_optional(&mut **tx)
            .await?
    };
    if old
        .as_deref()
        .and_then(|s| normalize_phone(s).ok())
        .as_ref()
        != Some(&c.old_phone)
    {
        return Err(ChangeError::Stale);
    }
    if c.phone == c.old_phone {
        return Ok(());
    }
    // Match both accepted representations, including local nine-digit legacy records.
    let mut keys = vec![c.phone.trim_start_matches('+').to_owned()];
    if let Some(local) = c.phone.strip_prefix("+998") {
        keys.push(local.to_owned());
    }
    let occupied: bool = if operator {
        // Workers and legacy operators share a login namespace, but their
        // unique indexes are separate. Lock the target before reading either.
        sqlx::query(
            "SELECT pg_advisory_xact_lock(hashtextextended('operator-login-phone:' || $1, 0))",
        )
        .bind(&c.phone)
        .execute(&mut **tx)
        .await?;
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM mini_workers WHERE active AND phone_key=ANY($1))
                           OR EXISTS (SELECT 1 FROM mini_customers WHERE phone_key=ANY($1))",
        )
        .bind(&keys)
        .fetch_one(&mut **tx)
        .await?
    } else {
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM mini_system_users WHERE role=$2 AND phone_key=ANY($1))",
        )
        .bind(&keys)
        .bind(role)
        .fetch_one(&mut **tx)
        .await?
    };
    if occupied {
        return Err(ChangeError::Duplicate);
    }
    let sql = if worker.is_some() {
        "UPDATE mini_workers SET phone=$2, updated_at=now(),
         payload_json=jsonb_set(payload_json,'{phone}',to_jsonb($2::text),true) WHERE id=$1"
    } else if operator {
        "UPDATE mini_customers SET phone=$2, updated_at=now(),
         payload_json=jsonb_set(payload_json,'{phone}',to_jsonb($2::text),true) WHERE ref=$1"
    } else {
        "UPDATE mini_system_users SET phone=$2, updated_at=now(),
         payload_json=jsonb_set(payload_json,'{phone}',to_jsonb($2::text),true) WHERE id=$1"
    };
    if sqlx::query(sql)
        .bind(&c.id)
        .bind(&c.phone)
        .execute(&mut **tx)
        .await?
        .rows_affected()
        != 1
    {
        return Err(ChangeError::Stale);
    }
    if worker.is_some() {
        crate::db::postgres_worker::sync_phone_alias(tx, &c.id, &c.phone).await?;
    }
    Ok(())
}
