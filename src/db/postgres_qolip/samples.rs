use crate::core::auth::models::Principal;
use serde::Deserialize;
use serde_json::Value;
use sqlx::PgPool;

#[derive(Clone)]
pub(crate) struct Store(pub PgPool);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Create {
    pub item_code: String,
    pub warehouse: String,
    pub request_id: String,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    #[error("product or sample missing")]
    Missing,
    #[error("request already used for a different sample")]
    Conflict,
    #[error("sample storage")]
    Db(#[from] sqlx::Error),
}

#[derive(sqlx::FromRow, serde::Serialize)]
pub(crate) struct Product {
    pub item_code: String,
    name: String,
    customer: String,
    sample_count: i64,
    last_sample_at: i64,
    can_create: bool,
}

impl Store {
    pub async fn products(
        &self,
        allowed: &[String],
        history: bool,
        query: &str,
        offset: i64,
    ) -> Result<Vec<Product>, Error> {
        Ok(sqlx::query_as(include_str!("samples/products.sql"))
            .bind(allowed)
            .bind(history)
            .bind(query)
            .bind(offset)
            .fetch_all(&self.0)
            .await?)
    }

    pub async fn history(
        &self,
        allowed: &[String],
        code: &str,
        qr: Option<&str>,
        before: i64,
    ) -> Result<Vec<Value>, Error> {
        Ok(sqlx::query_scalar(include_str!("samples/history.sql"))
            .bind(allowed)
            .bind(code)
            .bind(qr)
            .bind(before)
            .fetch_all(&self.0)
            .await?)
    }

    pub async fn create(&self, actor: &Principal, req: &Create) -> Result<Value, Error> {
        let mut tx = self.0.begin().await?;
        let inserted: Option<String> = sqlx::query_scalar(include_str!("samples/create.sql"))
            .bind(&req.item_code)
            .bind(&req.warehouse)
            .bind(&actor.ref_)
            .bind(&req.request_id)
            .bind(&actor.display_name)
            .fetch_optional(&mut *tx)
            .await?;
        // A separate statement sees the winner of a concurrent retry under READ COMMITTED.
        let qr = match inserted {
            Some(qr) => qr,
            None => {
                let (qr,code,warehouse): (String,String,String) = sqlx::query_as(
                    "SELECT qr_code,item_code,warehouse FROM mini_qolip_samples WHERE actor_ref=$1 AND request_id=$2"
                ).bind(&actor.ref_).bind(&req.request_id).fetch_optional(&mut *tx).await?.ok_or(Error::Missing)?;
                if code != req.item_code || warehouse != req.warehouse {
                    return Err(Error::Conflict);
                }
                qr
            }
        };
        let sample = sqlx::query_scalar(include_str!("samples/history.sql"))
            .bind(std::slice::from_ref(&req.warehouse))
            .bind(&req.item_code)
            .bind(qr)
            .bind(0_i64)
            .fetch_one(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(sample)
    }
}
