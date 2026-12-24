use std::collections::HashSet;

use super::*;

const MAX_PADDON_BATCH_ITEMS: usize = 500;

fn normalize_paddon_batch_ids(
    progress_batch_ids: &[String],
) -> Result<Vec<String>, ProductionMapError> {
    let mut seen = HashSet::with_capacity(progress_batch_ids.len());
    let mut normalized = Vec::with_capacity(progress_batch_ids.len());
    for progress_batch_id in progress_batch_ids {
        let progress_batch_id = progress_batch_id.trim();
        if progress_batch_id.is_empty() || !seen.insert(progress_batch_id.to_string()) {
            if progress_batch_id.is_empty() {
                return Err(ProductionMapError::PaddonInvalidInput);
            }
            continue;
        }
        normalized.push(progress_batch_id.to_string());
    }
    if normalized.is_empty() || normalized.len() > MAX_PADDON_BATCH_ITEMS {
        return Err(ProductionMapError::PaddonInvalidInput);
    }
    Ok(normalized)
}

impl ProductionMapService {
    pub async fn transfer_paddon_items(
        &self,
        input: PaddonTransferInput,
        actor: &QueueActionActor,
    ) -> Result<PaddonTransferInput, ProductionMapError> {
        self.transfer_paddon_items_with_scope(input, actor, None).await
    }

    pub async fn transfer_paddon_items_for_apparatuses(
        &self, input: PaddonTransferInput, actor: &QueueActionActor, allowed: &[String],
    ) -> Result<PaddonTransferInput, ProductionMapError> {
        self.transfer_paddon_items_with_scope(input, actor, Some(allowed)).await
    }

    async fn transfer_paddon_items_with_scope(
        &self, input: PaddonTransferInput, actor: &QueueActionActor, allowed: Option<&[String]>,
    ) -> Result<PaddonTransferInput, ProductionMapError> {
        let source_code = input.source_code.trim();
        let target_code = input.target_code.trim();
        if source_code.is_empty()
            || target_code.is_empty()
            || source_code == target_code
            || source_code.len() > 128
            || target_code.len() > 128
            || actor.ref_.trim().is_empty()
            || !matches!(actor.workspace_role(), "admin" | "brigader" | "aparatchi" | "rezka_master")
        {
            return Err(ProductionMapError::PaddonInvalidInput);
        }
        let input = PaddonTransferInput {
            source_code: source_code.to_string(),
            target_code: target_code.to_string(),
            progress_batch_ids: normalize_paddon_batch_ids(&input.progress_batch_ids)?,
        };
        if let Some(allowed) = allowed {
            self.store.transfer_paddon_items_for_apparatuses(&input, actor, allowed).await?;
        } else {
            self.store.transfer_paddon_items(&input, actor).await?;
        }
        self.notify_live();
        Ok(input)
    }

    pub async fn paddon_management_settings(&self) -> Result<PaddonManagementSettings, ProductionMapError> {
        self.store.paddon_management_settings().await
    }

    pub async fn update_paddon_management_settings(&self, enabled: bool, actor: &QueueActionActor) -> Result<PaddonManagementSettings, ProductionMapError> {
        self.update_paddon_settings(Some(enabled), None, actor).await
    }

    pub async fn update_paddon_settings(&self, free_movement_enabled: Option<bool>, worker_visibility_enabled: Option<bool>, actor: &QueueActionActor) -> Result<PaddonManagementSettings, ProductionMapError> {
        if !matches!(actor.workspace_role(), "admin" | "brigader" | "rezka_master") || actor.ref_.trim().is_empty()
            || (free_movement_enabled.is_none() && worker_visibility_enabled.is_none()) {
            return Err(ProductionMapError::PaddonInvalidInput);
        }
        let settings = self.store.update_paddon_management_settings(free_movement_enabled, worker_visibility_enabled, actor).await?;
        self.notify_live();
        Ok(settings)
    }

    pub async fn visible_paddons(&self, limit: usize, selectable_only: bool, actor: &QueueActionActor) -> Result<Vec<PaddonSummary>, ProductionMapError> {
        self.visible_paddons_for_apparatus(limit, selectable_only, None, actor).await
    }

    pub async fn visible_paddons_for_apparatus(&self, limit: usize, selectable_only: bool, apparatus: Option<&str>, actor: &QueueActionActor) -> Result<Vec<PaddonSummary>, ProductionMapError> {
        if let Some(apparatus) = apparatus { self.validate_active_paddon_scope(apparatus, actor).await?; }
        let creator_ref = if actor.role == "aparatchi" && !self.store.paddon_management_settings().await?.worker_visibility_enabled {
            if actor.ref_.trim().is_empty() { return Err(ProductionMapError::PaddonInvalidInput); }
            Some(actor.ref_.trim())
        } else { None };
        self.store.paddons_for_apparatus(limit.clamp(1, 200), selectable_only, creator_ref, apparatus).await
    }

    pub(crate) async fn ensure_paddon_visible(&self, paddon: &PaddonSummary, actor: &QueueActionActor) -> Result<(), ProductionMapError> {
        if actor.role == "aparatchi"
            && (actor.ref_.trim().is_empty() || paddon.created_by_ref.trim() != actor.ref_.trim())
            && !self.store.paddon_management_settings().await?.worker_visibility_enabled {
            return Err(ProductionMapError::PaddonNotFound);
        }
        Ok(())
    }

    async fn validate_active_paddon_scope(&self, apparatus: &str, actor: &QueueActionActor) -> Result<(), ProductionMapError> {
        if actor.ref_.trim().is_empty() || actor.role.trim().is_empty() {
            return Err(ProductionMapError::PaddonInvalidInput);
        }
        let canonical = self.resolve_canonical_apparatus_text(apparatus).await?;
        if canonical.runtime.execution_profile.operation != crate::core::apparatus_standard::ExecutionOperation::Cut {
            return Err(ProductionMapError::PaddonInvalidInput);
        }
        Ok(())
    }

    pub async fn active_rezka_paddon(&self, apparatus: &str, actor: &QueueActionActor) -> Result<Option<String>, ProductionMapError> {
        self.validate_active_paddon_scope(apparatus, actor).await?;
        self.store.active_rezka_paddon(apparatus.trim(), actor).await
    }

    pub async fn set_active_rezka_paddon(&self, apparatus: &str, actor: &QueueActionActor, code: &str) -> Result<Option<String>, ProductionMapError> {
        self.validate_active_paddon_scope(apparatus, actor).await?;
        let code = code.trim();
        if code.len() > 128 { return Err(ProductionMapError::PaddonInvalidInput); }
        let code = (!code.is_empty()).then_some(code);
        if let Some(code) = code {
            let paddon = self.paddon_summary(code).await?;
            self.ensure_paddon_visible(&paddon, actor).await?;
            if paddon.apparatus_id != apparatus.trim() { return Err(ProductionMapError::PaddonInvalidInput); }
        }
        self.store.set_active_rezka_paddon(apparatus.trim(), actor, code).await?;
        // Actor-scoped selection is absent from production snapshots/controls.
        // Its GET reads the store; output assignment re-reads it in its transaction.
        Ok(code.map(str::to_string))
    }

    pub async fn paddons(&self, limit: usize) -> Result<Vec<PaddonSummary>, ProductionMapError> {
        self.store.paddons(limit.clamp(1, 200)).await
    }

    pub async fn selectable_rezka_paddons(&self, limit: usize) -> Result<Vec<PaddonSummary>, ProductionMapError> {
        self.store.selectable_rezka_paddons(limit.clamp(1, 200)).await
    }

    pub async fn paddon_summary(&self, code: &str) -> Result<PaddonSummary, ProductionMapError> {
        let code = code.trim();
        if code.is_empty() {
            return Err(ProductionMapError::PaddonInvalidInput);
        }
        self.store
            .paddon_summary(code)
            .await?
            .ok_or(ProductionMapError::PaddonNotFound)
    }

    pub async fn create_paddon(
        &self,
        location: &str,
        note: &str,
        actor: &QueueActionActor,
    ) -> Result<PaddonSummary, ProductionMapError> {
        self.create_paddon_for_apparatus(None, location, note, actor).await
    }

    pub async fn create_paddon_for_apparatus(
        &self, apparatus: Option<&str>, location: &str, note: &str, actor: &QueueActionActor,
    ) -> Result<PaddonSummary, ProductionMapError> {
        if let Some(apparatus) = apparatus { self.validate_active_paddon_scope(apparatus, actor).await?; }
        let location = location.trim();
        let note = note.trim();
        if location.len() > 160 || note.len() > 500 {
            return Err(ProductionMapError::PaddonInvalidInput);
        }
        let input = PaddonCreateInput {
            apparatus_id: apparatus.unwrap_or_default().trim().to_string(),
            location: location.to_string(),
            note: note.to_string(),
            actor_ref: actor.ref_.trim().to_string(),
            actor_display_name: actor.display_name.trim().to_string(),
        };
        self.store.create_paddon(input).await
    }

    pub async fn confirm_paddon_print(&self, code: &str, actor: &QueueActionActor) -> Result<PaddonPrintConfirmation, ProductionMapError> {
        let code = code.trim();
        if code.is_empty() || code.len() > 128 { return Err(ProductionMapError::PaddonInvalidInput); }
        let result = self.store.confirm_paddon_print(code, actor).await?;
        self.notify_live();
        Ok(result)
    }

    pub async fn can_unlock_paddon(&self, code: &str, actor: &QueueActionActor) -> Result<bool, ProductionMapError> {
        let code = code.trim();
        if code.is_empty() || code.len() > 128 || actor.ref_.trim().is_empty() {
            return Err(ProductionMapError::PaddonInvalidInput);
        }
        self.store.can_unlock_paddon(code, actor).await
    }

    pub async fn unlock_paddon(&self, code: &str, actor: &QueueActionActor) -> Result<PaddonSummary, ProductionMapError> {
        let code = code.trim();
        if code.is_empty() || code.len() > 128 || actor.ref_.trim().is_empty() {
            return Err(ProductionMapError::PaddonInvalidInput);
        }
        let paddon = self.store.unlock_paddon(code, actor).await?;
        self.notify_live();
        Ok(paddon)
    }

    pub async fn create_active_paddon_successor(&self, code: &str, apparatus: &str, actor: &QueueActionActor) -> Result<PaddonSummary, ProductionMapError> {
        self.validate_active_paddon_scope(apparatus, actor).await?;
        let code = code.trim();
        if code.is_empty() || code.len() > 128 { return Err(ProductionMapError::PaddonInvalidInput); }
        self.store.create_active_paddon_successor(code, apparatus.trim(), actor).await
    }

    pub async fn delete_paddon(&self, code: &str) -> Result<(), ProductionMapError> {
        let code = code.trim();
        if code.is_empty() || code.len() > 128 {
            return Err(ProductionMapError::PaddonInvalidInput);
        }
        self.store.delete_paddon(code).await?;
        self.notify_live();
        Ok(())
    }

    pub async fn paddon_snapshot(&self, code: &str) -> Result<PaddonSnapshot, ProductionMapError> {
        let code = code.trim();
        if code.is_empty() {
            return Err(ProductionMapError::PaddonInvalidInput);
        }
        self.store
            .paddon_snapshot(code)
            .await?
            .ok_or(ProductionMapError::PaddonNotFound)
    }

    pub async fn paddon_scan_snapshot(
        &self,
        code: &str,
    ) -> Result<PaddonSnapshot, ProductionMapError> {
        let code = code.trim();
        if code.is_empty() {
            return Err(ProductionMapError::PaddonInvalidInput);
        }
        self.store
            .paddon_scan_snapshot(code)
            .await?
            .ok_or(ProductionMapError::PaddonNotFound)
    }

    pub async fn paddon_snapshot_for_apparatuses(
        &self, code: &str, actor: &QueueActionActor, allowed: &[String],
    ) -> Result<PaddonSnapshot, ProductionMapError> {
        self.store.paddon_snapshot_for_apparatuses(code.trim(), actor, allowed).await?
            .ok_or(ProductionMapError::PaddonNotFound)
    }

    pub async fn add_paddon_items_for_apparatuses(
        &self, code: &str, ids: &[String], actor: &QueueActionActor, allowed: &[String],
    ) -> Result<PaddonSnapshot, ProductionMapError> {
        if code.trim().is_empty() { return Err(ProductionMapError::PaddonInvalidInput); }
        let ids = normalize_paddon_batch_ids(ids)?;
        let snapshot = self.store.add_paddon_items_for_apparatuses(code.trim(), &ids, actor, allowed).await?;
        self.notify_live();
        Ok(snapshot)
    }

    pub async fn add_paddon_item(
        &self,
        code: &str,
        progress_batch_id: &str,
        actor: &QueueActionActor,
    ) -> Result<PaddonSnapshot, ProductionMapError> {
        let code = code.trim();
        let progress_batch_id = progress_batch_id.trim();
        if code.is_empty() || progress_batch_id.is_empty() {
            return Err(ProductionMapError::PaddonInvalidInput);
        }
        self.store
            .add_paddon_item(code, progress_batch_id, actor)
            .await
    }

    pub async fn add_paddon_items(
        &self,
        code: &str,
        progress_batch_ids: &[String],
        actor: &QueueActionActor,
    ) -> Result<PaddonSnapshot, ProductionMapError> {
        let code = code.trim();
        if code.is_empty() {
            return Err(ProductionMapError::PaddonInvalidInput);
        }
        let progress_batch_ids = normalize_paddon_batch_ids(progress_batch_ids)?;
        self.store
            .add_paddon_items(code, &progress_batch_ids, actor)
            .await
    }

    pub async fn remove_paddon_item(
        &self,
        code: &str,
        progress_batch_id: &str,
        actor: &QueueActionActor,
    ) -> Result<PaddonSnapshot, ProductionMapError> {
        let code = code.trim();
        let progress_batch_id = progress_batch_id.trim();
        if code.is_empty() || progress_batch_id.is_empty() {
            return Err(ProductionMapError::PaddonInvalidInput);
        }
        self.store
            .remove_paddon_item(code, progress_batch_id, actor)
            .await
    }

    pub async fn remove_paddon_items(
        &self,
        code: &str,
        progress_batch_ids: &[String],
        actor: &QueueActionActor,
    ) -> Result<PaddonSnapshot, ProductionMapError> {
        let code = code.trim();
        if code.is_empty() {
            return Err(ProductionMapError::PaddonInvalidInput);
        }
        let progress_batch_ids = normalize_paddon_batch_ids(progress_batch_ids)?;
        self.store
            .remove_paddon_items(code, &progress_batch_ids, actor)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_ids_trim_and_deduplicate() {
        let ids = vec![
            " wip-1 ".to_string(),
            "wip-1".to_string(),
            "wip-2".to_string(),
        ];

        assert_eq!(
            normalize_paddon_batch_ids(&ids).expect("normalized ids"),
            vec!["wip-1".to_string(), "wip-2".to_string()]
        );
    }

    #[test]
    fn batch_ids_reject_empty_and_oversized_inputs() {
        assert_eq!(
            normalize_paddon_batch_ids(&[String::new()]),
            Err(ProductionMapError::PaddonInvalidInput)
        );

        let oversized = (0..=MAX_PADDON_BATCH_ITEMS)
            .map(|index| format!("wip-{index}"))
            .collect::<Vec<_>>();
        assert_eq!(
            normalize_paddon_batch_ids(&oversized),
            Err(ProductionMapError::PaddonInvalidInput)
        );
    }
}
