use std::collections::BTreeMap;

use sqlx::{Postgres, Transaction};

use crate::core::apparatus_standard::ApparatusId;
use crate::core::production_map::{
    ApparatusQueueActionEvent, OrderRunInputSourceKind, OrderRunInputStatus, OrderRunSession,
    ProductionMapError, order_run_input_links_from_payload, queue_state::ApparatusQueueAction,
};

use super::transaction_locks::lock_apparatus_tx;

pub(super) async fn queue_action_event_replay_tx(
    tx: &mut Transaction<'_, Postgres>,
    event: &ApparatusQueueActionEvent,
) -> Result<bool, ProductionMapError> {
    let event_id = event.event_id.trim();
    if event_id.is_empty() {
        return Err(ProductionMapError::QueueActionNotAllowed);
    }
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!("mini-rs-erp:queue-event:{event_id}"))
        .execute(&mut **tx)
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    let apparatus_id = ApparatusId::new(event.apparatus.trim().to_string())
        .map_err(|_| ProductionMapError::ScheduleInputInvalid)?;
    let assigned_apparatus = normalized_assigned_apparatus(event)?;
    let existing = sqlx::query_as::<
        _,
        (
            Option<String>,
            String,
            String,
            String,
            String,
            String,
            String,
            String,
            String,
            String,
            serde_json::Value,
            serde_json::Value,
        ),
    >(
        "SELECT canonical_apparatus_id, order_id, stage_node_id, action, from_state, to_state, policy,
                actor_role, actor_ref, actor_display_name, assigned_apparatus, payload_json
         FROM mini_queue_action_events
         WHERE event_id = $1
         FOR UPDATE",
    )
    .bind(event_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    let Some((
        existing_apparatus,
        existing_order_id,
        existing_stage_node_id,
        existing_action,
        existing_from_state,
        existing_to_state,
        existing_policy,
        existing_actor_role,
        existing_actor_ref,
        existing_actor_display_name,
        existing_assigned_apparatus,
        existing_payload,
    )) = existing
    else {
        return Ok(false);
    };

    let existing = StoredQueueEventIdentity {
        apparatus: existing_apparatus.as_deref(),
        order_id: &existing_order_id,
        stage_node_id: &existing_stage_node_id,
        action: &existing_action,
        from_state: &existing_from_state,
        to_state: &existing_to_state,
        policy: &existing_policy,
        actor_role: &existing_actor_role,
        actor_ref: &existing_actor_ref,
        actor_display_name: &existing_actor_display_name,
        assigned_apparatus: &existing_assigned_apparatus,
        payload: &existing_payload,
    };
    let same_request = queue_event_identity_matches(
        &existing,
        &apparatus_id,
        event,
        &assigned_apparatus,
    )?;
    if !same_request {
        return Err(ProductionMapError::QueueActionNotAllowed);
    }
    Ok(true)
}

pub(super) async fn validate_queue_action_event_transition_tx(
    tx: &mut Transaction<'_, Postgres>,
    event: &ApparatusQueueActionEvent,
) -> Result<(), ProductionMapError> {
    let apparatus_id = ApparatusId::new(event.apparatus.trim().to_string())
        .map_err(|_| ProductionMapError::ScheduleInputInvalid)?;
    let current_state = sqlx::query_scalar::<_, String>(
        "SELECT state
         FROM mini_queue_states
         WHERE canonical_apparatus_id = $1 AND order_id = $2
         FOR UPDATE",
    )
    .bind(apparatus_id.as_str())
    .bind(event.order_id.trim())
    .fetch_optional(&mut **tx)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?
    .unwrap_or_else(|| "pending".to_string());
    if current_state.trim() != event.from_state.as_str() {
        return Err(ProductionMapError::QueueActionNotAllowed);
    }
    if let Some(expected) = event.payload_json.get("bosma_expected_sequence") {
        // The apparatus lock is already held: do not start from a stale
        // neighbour exception after a reorder or another worker action.
        let sequence = sqlx::query_scalar::<_, serde_json::Value>(
            "SELECT order_ids FROM mini_queue_sequences WHERE canonical_apparatus_id = $1 FOR UPDATE",
        ).bind(apparatus_id.as_str()).fetch_optional(&mut **tx).await
            .map_err(|_| ProductionMapError::StoreFailed)?
            .unwrap_or_else(|| serde_json::json!([]));
        let states = sqlx::query_as::<_, (String, String)>(
            "SELECT order_id, state FROM mini_queue_states WHERE canonical_apparatus_id = $1 FOR UPDATE",
        ).bind(apparatus_id.as_str()).fetch_all(&mut **tx).await
            .map_err(|_| ProductionMapError::StoreFailed)?
            .into_iter().collect::<BTreeMap<_, _>>();
        if sequence != *expected
            || Some(&serde_json::json!(states)) != event.payload_json.get("bosma_expected_queue_states")
        {
            return Err(ProductionMapError::QueueActionNotAllowed);
        }
    }
    Ok(())
}

pub(super) async fn validate_merge_session_transition_tx(
    tx: &mut Transaction<'_, Postgres>,
    event: &ApparatusQueueActionEvent,
    proposed_session: Option<&OrderRunSession>,
) -> Result<(), ProductionMapError> {
    if event.action != ApparatusQueueAction::Merge {
        return Ok(());
    }
    let proposed_session = proposed_session.ok_or(ProductionMapError::MergeInputNotAccepted)?;
    let apparatus_id = ApparatusId::new(event.apparatus.trim().to_string())
        .map_err(|_| ProductionMapError::MergeInputNotAccepted)?;
    let current = sqlx::query_as::<_, (String, serde_json::Value)>(
        "SELECT status, payload_json
         FROM mini_order_run_sessions
         WHERE session_id = $1
           AND order_id = $2
           AND canonical_apparatus_id = $3
         FOR UPDATE",
    )
    .bind(proposed_session.session_id.trim())
    .bind(event.order_id.trim())
    .bind(apparatus_id.as_str())
    .fetch_optional(&mut **tx)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    let Some((status, current_payload)) = current else {
        return Err(ProductionMapError::MergeInputNotAccepted);
    };
    if status.trim() != "active"
        || !merge_session_transition_matches(&current_payload, proposed_session)
    {
        return Err(ProductionMapError::MergeInputNotAccepted);
    }
    let current_links = order_run_input_links_from_payload(&current_payload)
        .map_err(|_| ProductionMapError::MergeInputNotAccepted)?;
    let (current_input_batch_id, current_source_kind) = if let Some(current_input) =
        current_links
            .iter()
            .find(|link| link.status == OrderRunInputStatus::InUse)
    {
        (
            current_input.input_batch_id.trim(),
            current_input.source_kind,
        )
    } else {
        let batch_id = current_payload
            .get("input_progress_batch_id")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .trim();
        let source_kind = current_payload
            .get("input_wip_source_kind")
            .and_then(serde_json::Value::as_str)
            .and_then(OrderRunInputSourceKind::parse)
            .ok_or(ProductionMapError::MergeInputNotAccepted)?;
        (batch_id, source_kind)
    };
    if current_input_batch_id.is_empty() {
        return Err(ProductionMapError::MergeInputNotAccepted);
    }
    let current_input = match current_source_kind {
        OrderRunInputSourceKind::ProgressBatch => {
            sqlx::query_as::<_, (String, String, String, String)>(
                "SELECT order_id, wip_status, used_by_session_id,
                        COALESCE(canonical_used_by_apparatus_id, used_by_apparatus, '')
                 FROM mini_progress_batches
                 WHERE batch_id = $1
                 FOR UPDATE",
            )
            .bind(current_input_batch_id)
            .fetch_optional(&mut **tx)
            .await
        }
        OrderRunInputSourceKind::OpeningWip => {
            sqlx::query_as::<_, (String, String, String, String)>(
                "SELECT order_id, wip_status, used_by_session_id, used_by_apparatus
                 FROM mini_opening_wip_batches
                 WHERE batch_id = $1
                 FOR UPDATE",
            )
            .bind(current_input_batch_id)
            .fetch_optional(&mut **tx)
            .await
        }
    }
    .map_err(|_| ProductionMapError::StoreFailed)?;
    let Some((current_order_id, current_status, used_by_session_id, used_by_apparatus)) =
        current_input
    else {
        return Err(ProductionMapError::MergeInputNotAccepted);
    };
    if current_order_id.trim() != event.order_id.trim()
        || current_status.trim() != "in_use"
        || used_by_session_id.trim() != proposed_session.session_id.trim()
        || used_by_apparatus.trim() != apparatus_id.as_str()
    {
        return Err(ProductionMapError::MergeInputNotAccepted);
    }
    let proposed_links = order_run_input_links_from_payload(&proposed_session.payload_json)
        .map_err(|_| ProductionMapError::MergeInputNotAccepted)?;
    let next_input = proposed_links
        .iter()
        .find(|link| link.status == OrderRunInputStatus::InUse)
        .ok_or(ProductionMapError::MergeInputNotAccepted)?;
    let candidate = match next_input.source_kind {
        OrderRunInputSourceKind::ProgressBatch => {
            sqlx::query_as::<_, (String, String)>(
                "SELECT order_id, wip_status
                 FROM mini_progress_batches
                 WHERE batch_id = $1
                 FOR UPDATE",
            )
            .bind(next_input.input_batch_id.trim())
            .fetch_optional(&mut **tx)
            .await
        }
        OrderRunInputSourceKind::OpeningWip => {
            sqlx::query_as::<_, (String, String)>(
                "SELECT order_id, wip_status
                 FROM mini_opening_wip_batches
                 WHERE batch_id = $1
                 FOR UPDATE",
            )
            .bind(next_input.input_batch_id.trim())
            .fetch_optional(&mut **tx)
            .await
        }
    }
    .map_err(|_| ProductionMapError::StoreFailed)?;
    let Some((candidate_order_id, candidate_status)) = candidate else {
        return Err(ProductionMapError::MergeInputNotAccepted);
    };
    if candidate_order_id.trim() != event.order_id.trim() {
        return Err(ProductionMapError::MergeInputNotAccepted);
    }
    if candidate_status.trim() != "waiting" {
        return Err(ProductionMapError::MergeInputAlreadyUsed);
    }
    Ok(())
}

fn merge_session_transition_matches(
    current_payload: &serde_json::Value,
    proposed_session: &OrderRunSession,
) -> bool {
    let Ok(current_links) = order_run_input_links_from_payload(current_payload) else {
        return false;
    };
    let current_active = current_links
        .iter()
        .find(|link| link.status == OrderRunInputStatus::InUse)
        .map(|link| link.input_batch_id.trim())
        .filter(|value| !value.is_empty())
        .or_else(|| {
            current_links.is_empty().then(|| {
                current_payload
                    .get("input_progress_batch_id")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default()
                    .trim()
            })
        })
        .unwrap_or_default();
    let Ok(proposed_links) =
        order_run_input_links_from_payload(&proposed_session.payload_json)
    else {
        return false;
    };
    let proposed_active = proposed_links
        .iter()
        .find(|link| link.status == OrderRunInputStatus::InUse)
        .map(|link| link.input_batch_id.trim())
        .unwrap_or_default();
    let merge_from = proposed_session
        .payload_json
        .get("merge_from_input_batch_id")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .trim();
    let merge_to = proposed_session
        .payload_json
        .get("merge_to_input_batch_id")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .trim();

    if current_active.is_empty() || current_active != merge_from
        || merge_to.is_empty() || merge_to != proposed_active || merge_from == merge_to
    {
        return false;
    }
    let proposed = &proposed_session.payload_json;
    let approval = crate::core::production_map::rezka_weight::closed_group(
        current_payload, &proposed_session.session_id, current_active,
    );
    let Some(approval) = approval else {
        return proposed_links.iter().any(|link| {
            link.input_batch_id.trim() == merge_from
                && link.status == OrderRunInputStatus::Processed
        });
    };
    // Under the session lock verify the entire archived group, not just its ID.
    let Some(history) = proposed["wip_previous_inputs"].as_array() else { return false };
    let Some((group, older)) = history.split_last() else { return false };
    let previous = current_payload["wip_previous_inputs"].as_array()
        .map(Vec::as_slice).unwrap_or_default();
    let mut expected = current_links;
    for link in &mut expected {
        if link.input_batch_id == merge_from {
            link.status = OrderRunInputStatus::Processed;
            link.processed_at_unix = Some(proposed_session.updated_at_unix);
        }
    }
    older == previous
        && group["last_input"] == merge_from
        && group["closure"] == *approval
        && order_run_input_links_from_payload(group).is_ok_and(|links| links == expected)
        && proposed.get("_closed_wip_group").is_none()
        && proposed_links.len() == 1
        && proposed_links[0].sequence_no == 1
        && !expected.iter().any(|link| link.input_batch_id == merge_to)
}

pub(super) async fn put_queue_states_tx(
    tx: &mut Transaction<'_, Postgres>,
    apparatus: &str,
    states: BTreeMap<String, String>,
) -> Result<(), ProductionMapError> {
    let apparatus_id = lock_apparatus_tx(tx, apparatus).await?;
    sqlx::query("DELETE FROM mini_queue_states WHERE canonical_apparatus_id = $1")
        .bind(apparatus_id.as_str())
        .execute(&mut **tx)
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    for (order_id, state) in states {
        sqlx::query(
            "INSERT INTO mini_queue_states
                (apparatus, canonical_apparatus_id, order_id, state, updated_at)
             VALUES (COALESCE((SELECT name FROM mini_apparatus WHERE id = $1), $1), $1, $2, $3, now())",
        )
        .bind(apparatus_id.as_str())
        .bind(order_id.trim())
        .bind(state.trim())
        .execute(&mut **tx)
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    }
    Ok(())
}

pub(super) async fn put_queue_action_state_tx(
    tx: &mut Transaction<'_, Postgres>,
    event: &ApparatusQueueActionEvent,
) -> Result<(), ProductionMapError> {
    lock_apparatus_tx(tx, &event.apparatus).await?;
    put_locked_queue_action_state_tx(tx, event).await
}

/// Caller holds the transaction lock for event.apparatus.
pub(super) async fn put_locked_queue_action_state_tx(
    tx: &mut Transaction<'_, Postgres>,
    event: &ApparatusQueueActionEvent,
) -> Result<(), ProductionMapError> {
    let apparatus_id = ApparatusId::new(event.apparatus.trim().to_string())
        .map_err(|_| ProductionMapError::ScheduleInputInvalid)?;
    let updated = sqlx::query(
        "UPDATE mini_queue_states
         SET state = $3, updated_at = now()
         WHERE canonical_apparatus_id = $1 AND order_id = $2",
    )
    .bind(apparatus_id.as_str())
    .bind(event.order_id.trim())
    .bind(event.to_state.as_str())
    .execute(&mut **tx)
    .await
    .map_err(|_| ProductionMapError::StoreFailed)?;
    if updated.rows_affected() == 0 {
        sqlx::query(
            "INSERT INTO mini_queue_states
                (apparatus, canonical_apparatus_id, order_id, state, updated_at)
             VALUES (COALESCE((SELECT name FROM mini_apparatus WHERE id = $1), $1), $1, $2, $3, now())",
        )
        .bind(apparatus_id.as_str())
        .bind(event.order_id.trim())
        .bind(event.to_state.as_str())
        .execute(&mut **tx)
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;
    }
    Ok(())
}

pub(super) async fn insert_queue_action_event_tx(
    tx: &mut Transaction<'_, Postgres>,
    event: &ApparatusQueueActionEvent,
) -> Result<(), ProductionMapError> {
    let apparatus_id = ApparatusId::new(event.apparatus.trim().to_string())
        .map_err(|_| ProductionMapError::ScheduleInputInvalid)?;
    let assigned_apparatus = normalized_assigned_apparatus(event)?;
    if event.action == ApparatusQueueAction::Complete
        && event
            .payload_json
            .get("completion_request")
            .and_then(serde_json::Value::as_bool)
            == Some(true)
    {
        let pending_exists = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(
                 SELECT 1
                 FROM mini_queue_action_events
                 WHERE canonical_apparatus_id = $1
                   AND order_id = $2
                   AND event_id <> $3
                   AND action = 'complete'
                   AND payload_json->>'completion_request' = 'true'
                   AND COALESCE(payload_json->>'completion_request_status', 'pending') = 'pending'
             )",
        )
        .bind(apparatus_id.as_str())
        .bind(event.order_id.trim())
        .bind(event.event_id.trim())
        .fetch_one(&mut **tx)
        .await
        .map_err(|_| ProductionMapError::StoreFailed)?;
        if pending_exists {
            return Err(ProductionMapError::QueueActionNotAllowed);
        }
    }
    sqlx::query(
        "INSERT INTO mini_queue_action_events
            (event_id, apparatus, canonical_apparatus_id, order_id, stage_node_id, action, from_state, to_state, policy,
             actor_role, actor_ref, actor_display_name, assigned_apparatus, payload_json, created_at)
         VALUES ($1, COALESCE((SELECT name FROM mini_apparatus WHERE id = $2), $2), $2, $3, $4, $5, $6, $7, $8,
                 $9, $10, $11, $12, $13, now())",
    )
    .bind(event.event_id.trim())
    .bind(apparatus_id.as_str())
    .bind(event.order_id.trim())
    .bind(event.stage_node_id.trim())
    .bind(event.action.as_str())
    .bind(event.from_state.as_str())
    .bind(event.to_state.as_str())
    .bind(event.policy.as_str())
    .bind(event.actor.role.trim())
    .bind(event.actor.ref_.trim())
    .bind(event.actor.display_name.trim())
    .bind(
        serde_json::to_value(assigned_apparatus)
            .map_err(|_| ProductionMapError::StoreFailed)?,
    )
    .bind(&event.payload_json)
    .execute(&mut **tx)
    .await
    .map_err(|error| {
        let is_unique_violation = matches!(
            &error,
            sqlx::Error::Database(database) if database.code().as_deref() == Some("23505")
        );
        if is_unique_violation {
            ProductionMapError::QueueActionNotAllowed
        } else {
            ProductionMapError::StoreFailed
        }
    })?;
    Ok(())
}

include!("helpers_parts/normalized_assigned_apparatus.rs");


#[cfg(test)]
#[path = "helpers_tests.rs"]
mod tests;
