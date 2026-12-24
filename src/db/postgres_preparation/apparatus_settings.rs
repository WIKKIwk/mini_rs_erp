use super::PostgresPreparationStore;
use crate::core::preparation::{
    PreparationApparatusSettings, PreparationApparatusSettingsPatch, PreparationError, QueuePolicyChange, queue_policy,
};
use serde_json::Value;
use sqlx::types::Json;

fn policy_patch(current: &Value, change: QueuePolicyChange) -> Result<Value, PreparationError> {
    use crate::core::raw_material_split::machines;
    let id = change.apparatus_id.as_str();
    let valid = id == "preparation"
        || machines::assigned_metalayzer(current, Some(id)).is_some()
        || super::workers::configured_rezka(current).is_some_and(|setup| {
            machines::machines(current, &setup).iter().any(|m| m.active && m.apparatus_id == id)
        });
    if !valid {
        return Err(PreparationError::Invalid("Faol apparatni tanlang"));
    }
    let policy = queue_policy(current, id);
    if policy != change.expected && policy != change.policy {
        return Err(PreparationError::Conflict("Navbat sozlamasi o‘zgardi. Qayta yuklang."));
    }
    let mut policies = current["queue_policies"].clone();
    policies[id] = serde_json::json!(change.policy);
    Ok(serde_json::json!({"queue_policies":policies}))
}

#[cfg(test)]
mod queue_policy_tests {
    use super::*;
    use crate::core::production_map::ApparatusQueuePolicy::{StrictSequence, FreePick};
    use serde_json::json;

    #[test]
    fn queue_policy_is_per_active_machine_and_preserves_legacy_modes() {
        let mut settings = json!({"rezka_apparatus_enabled":true,
          "rezka_setup":{"large":{"max_width_mm":2500},"small":{"max_width_mm":1600}},
          "metalayzer_machines":[{"name":"Metal","stage":"metalayzer","apparatus_id":"m","active":true}]});
        let change = |id:&str| QueuePolicyChange { apparatus_id:id.into(),expected:FreePick,policy:StrictSequence };
        assert_eq!(queue_policy(&settings,"preparation"),StrictSequence);
        let small = "preparation:rezka:small";
        assert_eq!(queue_policy(&settings,small),FreePick);
        for id in [small, "m"] {
            let patch = policy_patch(&settings,change(id)).unwrap();
            settings["queue_policies"] = patch["queue_policies"].clone();
        }
        assert_eq!(queue_policy(&settings,small),StrictSequence);
        assert_eq!(queue_policy(&settings,"preparation:rezka:large"),FreePick);
        assert_eq!(queue_policy(&settings,"m"),StrictSequence);
        assert!(policy_patch(&settings,change("other")).is_err());
        settings["metalayzer_machines"][0]["active"] = json!(false);
        assert!(policy_patch(&settings,change("m")).is_err());
    }
}

impl PostgresPreparationStore {
    pub(crate) async fn apparatus_settings(
        &self,
        owner_ref: &str,
    ) -> Result<Option<Value>, PreparationError> {
        let settings = sqlx::query_scalar::<_, Value>(
            "SELECT settings_json FROM mini_preparation_apparatus_settings WHERE owner_ref = $1",
        )
        .bind(owner_ref)
        .fetch_optional(&self.pool)
        .await?;
        Ok(settings)
    }

    pub(crate) async fn save_apparatus_settings(
        &self,
        owner_ref: &str,
        mut settings: PreparationApparatusSettings,
        section: Option<&str>,
    ) -> Result<(), PreparationError> {
        settings.validate_and_normalize()?;
        let mut tx = self.pool.begin().await?;
        super::sections::check_write(&mut tx, owner_ref, section).await?;
        let saved = sqlx::query(
            "INSERT INTO mini_preparation_apparatus_settings (owner_ref, settings_json)
             VALUES ($1, $2)
             ON CONFLICT (owner_ref) DO UPDATE SET
                 settings_json = mini_preparation_apparatus_settings.settings_json || EXCLUDED.settings_json
             WHERE EXCLUDED.settings_json ? 'mouth_width_min_m'
                OR NOT (mini_preparation_apparatus_settings.settings_json ? 'mouth_width_min_m')
                OR mini_preparation_apparatus_settings.settings_json->'mouth_width_mm'
                    = EXCLUDED.settings_json->'mouth_width_mm'",
        )
        .bind(owner_ref)
        .bind(Json(settings))
        .execute(&mut *tx)
        .await?;
        if saved.rows_affected() == 0 {
            return Err(PreparationError::Conflict(
                "Apparat og‘zi oralig‘ini o‘zgartirish uchun ilovani yangilang",
            ));
        }
        tx.commit().await?;
        Ok(())
    }

    #[cfg(test)]
    pub(crate) async fn patch_apparatus_settings(
        &self,
        owner_ref: &str,
        settings: PreparationApparatusSettingsPatch,
    ) -> Result<(), PreparationError> {
        self.patch_scoped_settings(owner_ref, settings, None).await
    }

    pub(crate) async fn patch_scoped_settings(
        &self,
        owner_ref: &str,
        settings: PreparationApparatusSettingsPatch,
        section: Option<&str>,
    ) -> Result<(), PreparationError> {
        use crate::core::raw_material_split::machines;
        use serde_json::json;
        let mut patch = json!(settings);
        let mut tx = self.pool.begin().await?;
        super::sections::check_write(&mut tx, owner_ref, section).await?;
        sqlx::query(
            "INSERT INTO mini_preparation_apparatus_settings (owner_ref, settings_json)
             VALUES ($1, '{}'::jsonb) ON CONFLICT (owner_ref) DO NOTHING",
        )
        .bind(owner_ref)
        .execute(&mut *tx)
        .await?;
        let current: Value = sqlx::query_scalar(
            "SELECT settings_json FROM mini_preparation_apparatus_settings
            WHERE owner_ref=$1 FOR UPDATE",
        )
        .bind(owner_ref)
        .fetch_one(&mut *tx)
        .await?;
        if let Some(change) = settings.queue_policy {
            if patch.as_object().is_none_or(|p| p.len() != 1) {
                return Err(PreparationError::Invalid("Apparatni alohida saqlang"));
            }
            patch = policy_patch(&current, change)?;
        } else if let Some(machine) = settings.metalayzer_machine {
            if patch.as_object().is_none_or(|p| p.len() != 1) {
                return Err(PreparationError::Invalid("Apparatni alohida saqlang"));
            }
            let mut list = match current.get("metalayzer_machines") {
                None => Vec::new(),
                Some(rows) => serde_json::from_value(rows.clone()).map_err(|_| PreparationError::StoreFailed)?,
            };
            machines::save_metalayzer(&mut list, machine)?;
            patch = json!({"metalayzer_machines":list});
        } else if let Some(machine) = settings.rezka_machine {
            if patch.as_object().is_none_or(|p| p.len() != 1) {
                return Err(PreparationError::Invalid("Apparatni alohida saqlang"));
            }
            let mut setup = super::workers::configured_rezka(&current).ok_or(
                PreparationError::Invalid("Avval rezka apparatlarini sozlang"),
            )?;
            let mut list = machines::machines(&current, &setup);
            if let Some(old) = list.iter().find(|m| m.apparatus_id == machine.apparatus_id)
                && (machine.active != old.active
                    || machine.diameter_enabled != old.diameter_enabled
                    || machine.max_width_mm != old.max_width_mm)
            {
                // Starts include paused rolls. A pinned roll must remain routable.
                let busy: bool = sqlx::query_scalar(
                    "SELECT EXISTS(SELECT 1 FROM mini_raw_material_stock s
                     JOIN mini_gscale_receipts r ON r.name=s.source_receipt_id
                     LEFT JOIN mini_preparation_split_starts a ON a.stock_id=s.id
                       AND a.revision=extract(epoch FROM s.updated_at)::text
                     WHERE r.payload_json->>'actor_ref'=$1 AND (a.apparatus_id=$2 OR
                       (s.payload_json->>'rezka_machine_id'=$2 AND s.status IN ('available','on_paddon')
                        AND (NOT $3 OR s.width_mm>$4))))")
                    .bind(owner_ref).bind(&machine.apparatus_id).bind(machine.active)
                    .bind(i64::from(machine.max_width_mm)).fetch_one(&mut *tx).await?;
                if busy {
                    return Err(PreparationError::Conflict(
                        "Avval apparatdagi ishni tugating yoki biriktirilgan rulonni boshqa apparatga o‘tkazing",
                    ));
                }
            }
            let small_limit = |list: &[machines::Machine]| {
                list.iter()
                    .filter(|m| m.active && m.stage == "small")
                    .map(|m| m.max_width_mm)
                    .max()
            };
            let previous = small_limit(&list);
            machines::save_machine(&mut list, &mut setup, machine)?;
            // A changed small-machine limit can change the cut of a large roll.
            if previous != small_limit(&list) && sqlx::query_scalar::<_,bool>(
                "SELECT EXISTS(SELECT 1 FROM mini_preparation_split_starts a
                 JOIN mini_raw_material_stock s ON a.stock_id=s.id
                   AND a.revision=extract(epoch FROM s.updated_at)::text
                 JOIN mini_gscale_receipts r ON r.name=s.source_receipt_id
                 WHERE r.payload_json->>'actor_ref'=$1 AND (a.cut_mode='halves' OR a.cut_mode IS NULL))")
                .bind(owner_ref).fetch_one(&mut *tx).await? {
                return Err(PreparationError::Conflict("Avval boshlangan ikkiga bo‘lish ishini tugating"));
            }
            patch = json!({"rezka_setup":setup,"rezka_machines":list});
        } else if current["rezka_machines"].is_array()
            && (settings.rezka_setup.is_some() || settings.rezka_diameter_enabled.is_some())
        {
            return Err(PreparationError::Conflict(
                "Har bir rezka apparatini alohida sozlang",
            ));
        }
        sqlx::query("UPDATE mini_preparation_apparatus_settings SET settings_json=settings_json || $2 WHERE owner_ref=$1")
            .bind(owner_ref).bind(patch).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(())
    }
}
