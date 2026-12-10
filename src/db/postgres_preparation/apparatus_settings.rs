use super::PostgresPreparationStore;
use crate::core::preparation::{
    PreparationApparatusSettings, PreparationApparatusSettingsPatch, PreparationError,
};
use serde_json::Value;
use sqlx::types::Json;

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
    ) -> Result<(), PreparationError> {
        settings.validate_and_normalize()?;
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
        .execute(&self.pool)
        .await?;
        if saved.rows_affected() == 0 {
            return Err(PreparationError::Conflict(
                "Apparat og‘zi oralig‘ini o‘zgartirish uchun ilovani yangilang",
            ));
        }
        Ok(())
    }

    pub(crate) async fn patch_apparatus_settings(
        &self,
        owner_ref: &str,
        settings: PreparationApparatusSettingsPatch,
    ) -> Result<(), PreparationError> {
        sqlx::query(
            "INSERT INTO mini_preparation_apparatus_settings (owner_ref, settings_json)
             VALUES ($1, $2)
             ON CONFLICT (owner_ref) DO UPDATE SET
                 settings_json = mini_preparation_apparatus_settings.settings_json || EXCLUDED.settings_json",
        )
        .bind(owner_ref)
        .bind(Json(settings))
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}
