use crate::core::auth::{
    google::{GoogleError, Link, Links},
    models::PrincipalRole,
};
use sqlx::PgPool;

pub(crate) struct PostgresGoogleLinks(pub PgPool);

type Row = (String, String, String, Vec<u8>, String, String, String);

fn role_name(role: PrincipalRole) -> Result<String, GoogleError> {
    serde_json::to_value(role)
        .ok()
        .and_then(|r| r.as_str().map(str::to_owned))
        .ok_or(GoogleError::Unavailable)
}

fn decode((role, id, phone, version, subject, email, revision): Row) -> Result<Link, GoogleError> {
    let role = serde_json::from_value(role.into()).map_err(|_| GoogleError::Unavailable)?;
    Ok(Link {
        role,
        id,
        phone,
        version,
        subject,
        email,
        revision,
    })
}

#[async_trait::async_trait]
impl Links for PostgresGoogleLinks {
    async fn for_subject(&self, subject: &str) -> Result<Vec<Link>, GoogleError> {
        sqlx::query_as::<_,Row>("SELECT profile_role,principal_ref,phone,credential_version,google_subject,email,revision
            FROM mini_google_account_links WHERE google_subject=$1 ORDER BY profile_role,principal_ref")
            .bind(subject).fetch_all(&self.0).await.map_err(|_| GoogleError::Unavailable)?
            .into_iter().map(decode).collect()
    }

    async fn for_profile(
        &self,
        role: PrincipalRole,
        id: &str,
    ) -> Result<Option<Link>, GoogleError> {
        sqlx::query_as::<_,Row>("SELECT profile_role,principal_ref,phone,credential_version,google_subject,email,revision
            FROM mini_google_account_links WHERE profile_role=$1 AND principal_ref=$2")
            .bind(role_name(role)?).bind(id).fetch_optional(&self.0).await
            .map_err(|_| GoogleError::Unavailable)?.map(decode).transpose()
    }

    async fn save(&self, link: &Link, expected: Option<&str>) -> Result<bool, GoogleError> {
        // A stale confirmation cannot replace a newer link or recreate a deleted one.
        let mut q = if expected.is_some() {
            sqlx::query(
                "UPDATE mini_google_account_links SET phone=$3,credential_version=$4,
                google_subject=$5,email=$6,revision=$7
                WHERE profile_role=$1 AND principal_ref=$2 AND revision=$8",
            )
        } else {
            sqlx::query(
                "INSERT INTO mini_google_account_links
                (profile_role,principal_ref,phone,credential_version,google_subject,email,revision)
                VALUES ($1,$2,$3,$4,$5,$6,$7) ON CONFLICT DO NOTHING",
            )
        };
        q = q
            .bind(role_name(link.role)?)
            .bind(&link.id)
            .bind(&link.phone)
            .bind(&link.version)
            .bind(&link.subject)
            .bind(&link.email)
            .bind(&link.revision);
        if let Some(revision) = expected {
            q = q.bind(revision);
        }
        Ok(q.execute(&self.0)
            .await
            .map_err(|_| GoogleError::Unavailable)?
            .rows_affected()
            == 1)
    }

    async fn remove(
        &self,
        role: PrincipalRole,
        id: &str,
        revision: &str,
    ) -> Result<bool, GoogleError> {
        Ok(sqlx::query(
            "DELETE FROM mini_google_account_links
            WHERE profile_role=$1 AND principal_ref=$2 AND revision=$3",
        )
        .bind(role_name(role)?)
        .bind(id)
        .bind(revision)
        .execute(&self.0)
        .await
        .map_err(|_| GoogleError::Unavailable)?
        .rows_affected()
            == 1)
    }
}
