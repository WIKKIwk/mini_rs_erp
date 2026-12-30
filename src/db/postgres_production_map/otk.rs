//! OTK owns samples only. Production rows are read under the normal order lock.
use crate::core::{auth::models::Principal, production_map::roll_output};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool, Row};

#[derive(Clone)]
pub(crate) struct Store(pub PgPool);

#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    #[error("invalid sample")]
    Invalid,
    #[error("not found")]
    Missing,
    #[error("sample source changed")]
    Conflict,
    #[error("database")]
    Db(#[from] sqlx::Error),
    #[error("order unavailable")]
    Storage,
}
type Result<T> = std::result::Result<T, Error>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Create {
    pub order_id: String,
    pub stage_node_id: String,
    pub apparatus: String,
    pub request_id: String,
    #[serde(default)]
    pub roll_qr: String,
}

impl Create {
    fn validate(&self) -> Result<()> {
        if !self.order_id.starts_with("zakaz-")
            || self.order_id.len() > 256
            || self.stage_node_id.trim().is_empty()
            || self.stage_node_id.len() > 256
            || !crate::core::production_map::queue_state::is_canonical_apparatus_id(&self.apparatus)
            || !(16..=128).contains(&self.request_id.len())
            || self.roll_qr.len() > 512
        {
            return Err(Error::Invalid);
        }
        Ok(())
    }
    fn matches(&self, sample: &Value) -> bool {
        sample["order_id"] == self.order_id
            && sample["stage_node_id"] == self.stage_node_id
            && sample["apparatus"] == self.apparatus
            && sample["roll_qr"] == self.roll_qr
    }
}

// Limit the mobile response to display fields and the route graph. Recipes,
// material quantities and production controls are not part of this workspace.
fn summary(mut map: Value, number: String) -> Value {
    if let Some(fields) = map.as_object_mut() {
        fields.retain(|k, _| {
            matches!(
                k.as_str(),
                "id" | "title"
                    | "code"
                    | "product_code"
                    | "customer_name"
                    | "order_number"
                    | "nodes"
                    | "edges"
            )
        });
        fields.insert("document_order_number".into(), json!(number));
    }
    if let Some(nodes) = map["nodes"].as_array_mut() {
        for node in nodes {
            if let Some(m) = node.as_object_mut() {
                m.retain(|k, _| {
                    matches!(
                        k.as_str(),
                        "id" | "kind"
                            | "title"
                            | "apparatus_id"
                            | "alternative_group_id"
                            | "alternative_group_label"
                            | "alternative_assigned_apparatus_id"
                            | "alternative_assigned_title"
                            | "flexo_lak"
                    )
                });
            }
        }
    }
    map
}

fn selected_node<'a>(map: &'a Value, req: &Create) -> Result<&'a Value> {
    if map["id"] != req.order_id {
        return Err(Error::Conflict);
    }
    let mut matches = map["nodes"]
        .as_array()
        .ok_or(Error::Conflict)?
        .iter()
        .filter(|n| n["id"] == req.stage_node_id);
    let node = matches.next().ok_or(Error::Conflict)?;
    if matches.next().is_some()
        || node["kind"] != "apparatus"
        || node["apparatus_id"] != req.apparatus
    {
        return Err(Error::Conflict);
    }
    Ok(node)
}

async fn order(db: &mut PgConnection, id: &str) -> Result<Value> {
    let (map, number) = sqlx::query_as::<_, (Value, String)>(
        "SELECT m.map_json,COALESCE(d.number,'') FROM mini_production_maps m
         LEFT JOIN mini_order_document_numbers d ON d.order_id=m.id
         WHERE m.id=$1 AND m.id LIKE 'zakaz-%' AND m.map_json->>'id'=m.id",
    )
    .bind(id)
    .fetch_optional(db)
    .await?
    .ok_or(Error::Missing)?;
    Ok(summary(map, number))
}

async fn roll(db: &mut PgConnection, code: &str) -> Result<Value> {
    let rows = sqlx::query(include_str!("otk/roll.sql"))
        .bind(code)
        .fetch_all(db)
        .await?;
    let [r] = rows.as_slice() else {
        return Err(Error::Missing);
    };
    Ok(
        json!({"order_id":r.get::<String,_>("order_id"),"stage_node_id":r.get::<String,_>("stage"),
        "apparatus":r.get::<String,_>("apparatus"),"session_id":r.get::<String,_>("session_id"),
        "batch_id":r.get::<String,_>("batch_id"),"worker":r.get::<String,_>("worker"),
        "worker_role":r.get::<String,_>("worker_role"),"worker_ref":r.get::<String,_>("worker_ref")}),
    )
}

async fn source(db: &mut PgConnection, req: &Create) -> Result<Value> {
    if !req.roll_qr.is_empty() {
        let item = roll(db, &req.roll_qr).await?;
        if item["order_id"] != req.order_id
            || item["stage_node_id"] != req.stage_node_id
            || item["apparatus"] != req.apparatus
        {
            return Err(Error::Conflict);
        }
        return Ok(item);
    }
    let rows = sqlx::query(include_str!("otk/source.sql"))
        .bind(&req.order_id)
        .bind(&req.stage_node_id)
        .bind(&req.apparatus)
        .fetch_all(db)
        .await?;
    // When a stage has several possible sources, never guess which employee produced a sample.
    let [r] = rows.as_slice() else {
        return Ok(json!({}));
    };
    let session: String = r.get("session_id");
    let mut item = json!({"session_id":session,"hold_id":r.get::<String,_>("hold_id"),
        "worker_ref":r.get::<String,_>("worker_ref"),"worker_role":r.get::<String,_>("worker_role"),
        "worker":r.get::<String,_>("worker"),"status":r.get::<String,_>("status")});
    if item["status"] == "active" {
        item["roll_cycle_id"] = json!(roll_output::cycle(&session, &r.get("payload_json")));
    }
    Ok(item)
}

impl Store {
    pub async fn orders(
        &self,
        q: &str,
        apparatus: &str,
        offset: i64,
        with_samples: bool,
    ) -> Result<Value> {
        if q.len() > 256 || offset < 0 {
            return Err(Error::Invalid);
        }
        let sql = if with_samples {
            include_str!("otk/sample_orders.sql")
        } else {
            include_str!("otk/orders.sql")
        };
        let mut orders = sqlx::query_as::<_, (Value, String, i64)>(sql)
            .bind(q.trim())
            .bind(apparatus)
            .bind(offset)
            .fetch_all(&self.0)
            .await?;
        let more = orders.len() > 50;
        orders.truncate(50);
        let machines: Vec<(String, String)> = if offset == 0 {
            sqlx::query_as(
                "SELECT id,name FROM mini_apparatus WHERE id LIKE 'apparatus:%' ORDER BY name,id",
            )
            .fetch_all(&self.0)
            .await?
        } else {
            vec![]
        };
        let orders: Vec<_> = orders
            .into_iter()
            .map(|(map, number, count)| {
                let mut order = summary(map, number);
                if with_samples {
                    order["sample_count"] = json!(count);
                }
                order
            })
            .collect();
        Ok(json!({
            "orders": orders,
            "more": more,
            "machines": machines.into_iter().collect::<std::collections::BTreeMap<_,_>>()
        }))
    }

    pub async fn lookup_roll(&self, qr: &str) -> Result<Value> {
        let mut db = self.0.acquire().await?;
        let item = roll(&mut db, qr).await?;
        let map = order(&mut db, item["order_id"].as_str().ok_or(Error::Missing)?).await?;
        Ok(json!({"order":map,"source":item}))
    }

    pub async fn samples(&self, order: &str, qr: Option<&str>, before: i64) -> Result<Value> {
        let mut samples = sqlx::query_scalar::<_, Value>(include_str!("otk/sample.sql"))
            .bind(order)
            .bind(qr)
            .bind(before)
            .fetch_all(&self.0)
            .await?;
        let more = samples.len() > 50;
        samples.truncate(50);
        Ok(json!({"samples":samples,"more":more}))
    }

    pub async fn create(&self, actor: &Principal, req: Create) -> Result<Value> {
        req.validate()?;
        let mut tx = self.0.begin().await?;
        super::transaction_locks::lock_order_tx(&mut tx, &req.order_id)
            .await
            .map_err(|_| Error::Storage)?;
        let existing: Option<String> = sqlx::query_scalar(
            "SELECT qr_code FROM mini_otk_samples WHERE actor_ref=$1 AND request_id=$2",
        )
        .bind(&actor.ref_)
        .bind(&req.request_id)
        .fetch_optional(&mut *tx)
        .await?;
        let qr = if let Some(qr) = existing {
            qr
        } else {
            let map = order(&mut tx, &req.order_id).await?;
            let node = selected_node(&map, &req)?;
            let name: Option<String> =
                sqlx::query_scalar("SELECT name FROM mini_apparatus WHERE id=$1")
                    .bind(&req.apparatus)
                    .fetch_optional(&mut *tx)
                    .await?;
            let facts = source(&mut tx, &req).await?;
            let snapshot = json!({"title":map["title"],"order_number":map["order_number"],"code":map["code"],
                "document_order_number":map["document_order_number"],"customer_name":map["customer_name"],
                "stage_node_id":req.stage_node_id,"stage":node["title"],"apparatus":req.apparatus,
                "apparatus_name":name,"actor":actor.display_name,"actor_ref":actor.ref_,"source":facts,"roll_qr":req.roll_qr});
            sqlx::query_scalar::<_, String>(
                "INSERT INTO mini_otk_samples(order_id,actor_ref,request_id,snapshot)
                VALUES ($1,$2,$3,$4) ON CONFLICT (actor_ref,request_id) DO NOTHING RETURNING qr_code",
            )
            .bind(&req.order_id)
            .bind(&actor.ref_)
            .bind(&req.request_id)
            .bind(snapshot)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(Error::Conflict)?
        };
        let item = sqlx::query_scalar::<_, Value>(include_str!("otk/sample.sql"))
            .bind("")
            .bind(qr)
            .bind(0_i64)
            .fetch_one(&mut *tx)
            .await?;
        if !req.matches(&item) {
            return Err(Error::Conflict);
        }
        tx.commit().await?;
        Ok(item)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn otk_binds_exact_occurrence_and_rejects_invalid_retries() {
        let mut req = Create {
            order_id: "zakaz-42".into(),
            stage_node_id: "second".into(),
            apparatus: "apparatus:print:1".into(),
            request_id: "1234567890123456".into(),
            roll_qr: String::new(),
        };
        let map = summary(
            json!({"id":"zakaz-42","price":1,"nodes":[
            {"id":"first","kind":"apparatus","apparatus_id":req.apparatus},
            {"id":"second","kind":"apparatus","apparatus_id":req.apparatus,"formula":"private"}]}),
            String::new(),
        );
        assert!(req.validate().is_ok());
        assert!(map.get("price").is_none());
        assert!(selected_node(&map, &req).unwrap().get("formula").is_none());
        let sample = json!({"order_id":req.order_id,"stage_node_id":"second","apparatus":req.apparatus,"roll_qr":""});
        assert!(req.matches(&sample));
        req.stage_node_id = "first".into();
        assert!(!req.matches(&sample));
        req.apparatus = "apparatus:print:2".into();
        assert!(selected_node(&map, &req).is_err());
        req.order_id = "training-1".into();
        assert!(req.validate().is_err());
    }
}
