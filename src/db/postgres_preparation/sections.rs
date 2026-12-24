use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SectionInput {
    #[serde(default)]
    id: String,
    #[serde(default)]
    revision: i64,
    name: String,
    masters: Vec<String>,
    materials: Vec<String>,
    locked: bool,
    archived: bool,
}

impl SectionInput {
    pub(crate) fn validate(&mut self) -> Result<(), PreparationError> {
        self.name = self.name.trim().to_owned();
        if self.name.is_empty()
            || self.name.chars().count() > 100
            || self.name.chars().any(char::is_control)
            || (self.id.is_empty() && (self.revision != 0 || self.archived))
            || (!self.id.is_empty() && self.revision < 1)
        {
            return Err(PreparationError::Invalid(
                "Bo‘lim nomi yoki versiyasi noto‘g‘ri",
            ));
        }
        for ids in [&mut self.masters, &mut self.materials] {
            ids.sort();
            ids.dedup();
            if ids.len() > 500 || ids.iter().any(|id| id.trim().is_empty() || id.len() > 256) {
                return Err(PreparationError::Invalid("Tanlov noto‘g‘ri"));
            }
        }
        Ok(())
    }
}

// Section changes and settings writes use the same transaction lock. A stale
// master form cannot commit after the director's lock takes effect.
pub(super) async fn lock_sections(
    tx: &mut Transaction<'_, Postgres>,
    exclusive: bool,
) -> Result<(), PreparationError> {
    let sql = if exclusive {
        "SELECT pg_advisory_xact_lock(264,1)"
    } else {
        "SELECT pg_advisory_xact_lock_shared(264,1)"
    };
    sqlx::query(sql).execute(&mut **tx).await?;
    Ok(())
}

pub(super) async fn check_write(
    tx: &mut Transaction<'_, Postgres>,
    owner: &str,
    section: Option<&str>,
) -> Result<(), PreparationError> {
    lock_sections(tx, false).await?;
    let allowed:bool=sqlx::query_scalar(
        "SELECT CASE WHEN $2::text IS NULL THEN NOT EXISTS (
          SELECT 1 FROM mini_production_sections WHERE NOT archived AND locked AND masters ? $1)
         ELSE EXISTS (SELECT 1 FROM mini_production_sections WHERE NOT archived AND id=$2 AND masters ? $1)
         END").bind(owner).bind(section).fetch_one(&mut **tx).await?;
    if !allowed {
        return Err(PreparationError::Forbidden);
    }
    Ok(())
}

impl PostgresPreparationStore {
    pub(crate) async fn section_access(
        &self,
        owner: &str,
        section: Option<&str>,
    ) -> Result<bool, PreparationError> {
        let (locked, member): (bool, bool) = sqlx::query_as(
            "SELECT coalesce(bool_or(locked),false),coalesce(bool_or(id=$2),false)
             FROM mini_production_sections WHERE NOT archived AND masters ? $1",
        )
        .bind(owner)
        .bind(section)
        .fetch_one(&self.pool)
        .await?;
        if section.is_some() && !member {
            return Err(PreparationError::Forbidden);
        }
        Ok(locked)
    }

    pub(crate) async fn sections(&self) -> Result<Value, PreparationError> {
        let items: Vec<Value> = sqlx::query_scalar(
            "SELECT to_jsonb(s) FROM mini_production_sections s ORDER BY archived,lower(name),id",
        )
        .fetch_all(&self.pool)
        .await?;
        let masters: Vec<Value> = sqlx::query_scalar(
            "SELECT jsonb_build_object('id',id,'name',name)
            FROM mini_system_users WHERE role='tayyorlov_masteri' ORDER BY lower(name),id",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(json!({"items":items,"masters":masters}))
    }

    pub(crate) async fn save_section(
        &self,
        input: SectionInput,
        editor: &str,
        catalog: &BTreeMap<String, String>,
    ) -> Result<Value, PreparationError> {
        let mut tx = self.pool.begin().await?;
        lock_sections(&mut tx, true).await?;
        let conflict = PreparationError::Conflict("Bo‘lim o‘zgargan. Ro‘yxatni yangilang.");
        let saved: Value = if input.archived {
            sqlx::query_scalar("UPDATE mini_production_sections s SET archived=true, revision=revision+1,editor=$3,updated_at=clock_timestamp()
                WHERE id=$1 AND revision=$2 AND NOT archived RETURNING to_jsonb(s)")
                .bind(input.id).bind(input.revision).bind(editor).fetch_optional(&mut *tx).await?.ok_or(conflict)?
        } else {
            let valid:Vec<String>=sqlx::query_scalar("SELECT id FROM mini_system_users WHERE id=ANY($1) AND role='tayyorlov_masteri' FOR SHARE")
                .bind(&input.masters).fetch_all(&mut *tx).await?;
            if valid.len() != input.masters.len() {
                return Err(PreparationError::Invalid("Tayyorlov masteri topilmadi"));
            }
            let mut materials = BTreeMap::new();
            for id in &input.materials {
                materials.insert(
                    id,
                    catalog
                        .get(id)
                        .ok_or(PreparationError::Invalid("Faol xomashyoni tanlang"))?,
                );
            }
            let duplicate: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM mini_production_sections
                WHERE NOT archived AND id<>$1 AND lower(name)=lower($2))",
            )
            .bind(&input.id)
            .bind(&input.name)
            .fetch_one(&mut *tx)
            .await?;
            if duplicate {
                return Err(PreparationError::Invalid(
                    "Bu nomdagi bo‘lim allaqachon mavjud",
                ));
            }
            let overlap: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM mini_production_sections
                WHERE NOT archived AND id<>$1 AND masters ?| $2 AND materials ?| $3)",
            )
            .bind(&input.id)
            .bind(&input.masters)
            .bind(&input.materials)
            .fetch_one(&mut *tx)
            .await?;
            if overlap {
                return Err(PreparationError::Invalid(
                    "Masterga bu xomashyo boshqa bo‘limda biriktirilgan",
                ));
            }
            let sql = if input.id.is_empty() {
                "INSERT INTO mini_production_sections AS s (name,masters,materials,locked,editor)
                 VALUES($1,$2,$3,$4,$5) RETURNING to_jsonb(s)"
            } else {
                "UPDATE mini_production_sections s SET name=$1,masters=$2,materials=$3,locked=$4,editor=$5,
                    archived=false,revision=revision+1, updated_at=clock_timestamp()
                 WHERE id=$6 AND revision=$7 RETURNING to_jsonb(s)"
            };
            let mut query = sqlx::query_scalar(sql)
                .bind(input.name)
                .bind(json!(input.masters))
                .bind(json!(materials))
                .bind(input.locked)
                .bind(editor);
            if !input.id.is_empty() {
                query = query.bind(input.id).bind(input.revision);
            }
            query.fetch_optional(&mut *tx).await?.ok_or(conflict)?
        };
        let id = saved["id"].as_str().ok_or(PreparationError::StoreFailed)?;
        sqlx::query(
            "INSERT INTO mini_production_section_history SELECT id,revision,updated_at,to_jsonb(s)
            FROM mini_production_sections s WHERE id=$1",
        )
        .bind(id)
        .execute(&mut *tx)
        .await?;
        // Keep pre-existing admin assignments intact when a section is edited or archived.
        sqlx::query(
            "DELETE FROM mini_preparation_material_responsibilities r WHERE section_managed
             AND NOT EXISTS (SELECT 1 FROM mini_production_sections s WHERE NOT archived
                AND s.masters ? r.principal_ref AND s.materials ? r.material_id)",
        )
        .execute(&mut *tx)
        .await?;
        sqlx::query("INSERT INTO mini_preparation_material_responsibilities
            (principal_role,principal_ref,material_id,material_name,section_managed)
            SELECT 'tayyorlov_masteri',m.master_id,c.key,c.value,true FROM mini_production_sections s
            CROSS JOIN LATERAL jsonb_array_elements_text(s.masters) m(master_id)
            CROSS JOIN LATERAL jsonb_each_text(s.materials) c
            WHERE NOT archived AND id=$1
            ON CONFLICT(principal_role,principal_ref,material_id) DO UPDATE SET material_name=excluded.material_name")
            .bind(id).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(saved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn section_input_validates_identity_and_normalizes_members() {
        let mut data = json!({"name":"  3-sex  ","masters":["a","a"],"materials":["m"],"locked":true,"archived":false});
        let mut input: SectionInput = serde_json::from_value(data.clone()).unwrap();
        input.validate().unwrap();
        assert_eq!(input.name, "3-sex");
        assert_eq!(input.masters, ["a"]);
        for (key, value) in [
            ("name", json!(" ")),
            ("id", json!("stale")),
            ("revision", json!(3)),
            ("archived", json!(true)),
            ("masters", json!([""])),
        ] {
            let mut bad = data.clone();
            bad[key] = value;
            assert!(
                serde_json::from_value::<SectionInput>(bad)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        data["editor"] = json!("fake");
        assert!(serde_json::from_value::<SectionInput>(data).is_err());
    }
}
