use super::*;
use sqlx::{Postgres, Transaction};

#[derive(Clone, Copy)]
pub(crate) struct WasteEntry<'a> {
    pub request_id: &'a str,
    pub apparatus_id: &'a str,
    pub order_id: &'a str,
    pub session_id: Option<&'a str>,
    pub kg: f64,
    pub waste_kind: Option<&'static str>,
    pub reason: &'a str,
    pub actor: &'a QueueActionActor,
    pub reconcile_manual: bool,
}

impl<'a> WasteEntry<'a> {
    fn normalized(self) -> Result<Self, WasteBinError> {
        let reason = self.reason.trim();
        if reason.is_empty() || reason.len() > 240 || units(self.kg)? == 0 {
            return Err(WasteBinError::InvalidInput);
        }
        identity(&self.actor.role)?;
        identity(&self.actor.ref_)?;
        Ok(Self {
            request_id: identity(self.request_id)?,
            apparatus_id: identity(self.apparatus_id)?,
            order_id: identity(self.order_id)?,
            session_id: self.session_id.map(identity).transpose()?,
            reason,
            ..self
        })
    }
}

#[derive(sqlx::FromRow)]
struct RecordedRequest {
    apparatus_id: String,
    order_id: Option<String>,
    session_id: Option<String>,
    reported_units: i64,
    waste_kind: Option<String>,
    reconcile_manual: bool,
    reason: String,
}

async fn previously_recorded(
    db: &mut PgConnection,
    entry: WasteEntry<'_>,
    reported: i64,
) -> Result<bool, WasteBinError> {
    let existing: Option<RecordedRequest> = sqlx::query_as(
        "SELECT apparatus_id, order_id, session_id, reported_units, waste_kind, reconcile_manual, reason
         FROM mini_waste_bin_entries
         WHERE origin='production' AND actor_role=$1 AND actor_ref=$2 AND request_id=$3",
    )
    .bind(&entry.actor.role)
    .bind(&entry.actor.ref_)
    .bind(entry.request_id)
    .fetch_optional(db)
    .await?;
    let Some(stored) = existing else {
        return Ok(false);
    };
    if stored.apparatus_id != entry.apparatus_id
        || stored.order_id.as_deref() != Some(entry.order_id)
        || stored.session_id.as_deref() != entry.session_id
        || stored.waste_kind.as_deref() != entry.waste_kind
        || stored.reported_units != reported
        || stored.reconcile_manual != entry.reconcile_manual
        || stored.reason != entry.reason
    {
        return Err(WasteBinError::Conflict);
    }
    Ok(true)
}

/// Called in the same transaction as the authoritative production event. A
/// retry of that event cannot move an entry to a later active bin.
pub(crate) async fn record_production_waste(
    tx: &mut Transaction<'_, Postgres>,
    entry: &WasteEntry<'_>,
) -> Result<(), WasteBinError> {
    let db = &mut **tx;
    let entry = entry.normalized()?;
    let reported = units(entry.kg)?;
    lock_apparatus(db, entry.apparatus_id).await?;
    if previously_recorded(db, entry, reported).await? {
        return Ok(());
    }

    let cycle_id = access::open_cycle(db, entry.apparatus_id, entry.waste_kind).await?;
    let entry_id = new_id();
    let created = sqlx::query(
        "INSERT INTO mini_waste_bin_entries
          (id, origin, request_id, apparatus_id, order_id, session_id, reported_units,
           units, reconcile_manual, reason, actor_role, actor_ref, actor_display_name, waste_kind)
         VALUES ($1,'production',$2,$3,$4,$5,$6,0,$7,$8,$9,$10,$11,$12)
         ON CONFLICT (origin, actor_role, actor_ref, request_id) DO NOTHING",
    )
    .bind(&entry_id)
    .bind(entry.request_id)
    .bind(entry.apparatus_id)
    .bind(entry.order_id)
    .bind(entry.session_id)
    .bind(reported)
    .bind(entry.reconcile_manual)
    .bind(entry.reason)
    .bind(&entry.actor.role)
    .bind(&entry.actor.ref_)
    .bind(&entry.actor.display_name)
    .bind(entry.waste_kind)
    .execute(&mut *db)
    .await?
    .rows_affected();

    if created == 0 {
        return if previously_recorded(db, entry, reported).await? {
            Ok(())
        } else {
            Err(WasteBinError::Conflict)
        };
    }

    let unrecorded = if entry.reconcile_manual {
        cover_manual(db, &entry_id, entry, reported, false).await?
    } else {
        reported
    };
    let assigned_cycle = cycle_id.filter(|_| unrecorded > 0);
    sqlx::query(
        "UPDATE mini_waste_bin_entries SET units=$2, cycle_id=$3,
            assigned_at=CASE WHEN $3::text IS NULL THEN NULL ELSE now() END,
            assigned_by_ref=CASE WHEN $3::text IS NULL THEN NULL ELSE $4 END WHERE id=$1",
    )
    .bind(entry_id)
    .bind(unrecorded)
    .bind(assigned_cycle)
    .bind(&entry.actor.ref_)
    .execute(db)
    .await?;
    Ok(())
}

// Called only after the optimistic batch update succeeded, in the same transaction.
// Event rows are immutable. Their identity and timestamp anchor both corrected entries.
pub(crate) async fn correct_split(
    tx: &mut Transaction<'_, Postgres>,
    batch: &crate::core::production_map::OrderProgressBatch,
    split: crate::core::production_map::WasteSplit,
) -> Result<(), WasteBinError> {
    let db = &mut **tx;
    lock_apparatus(db, &batch.apparatus).await?;
    let events: Vec<(String, String, String, String)> = sqlx::query_as(
        "SELECT event_id, worker_role, worker_ref, worker_display_name
         FROM mini_order_progress_events
         WHERE batch_id=$1 AND order_id=$2 AND session_id=$3 AND canonical_apparatus_id=$4
           AND jsonb_typeof(payload_json->'waste_split')='object' LIMIT 2",
    )
    .bind(&batch.batch_id).bind(&batch.order_id).bind(&batch.session_id).bind(&batch.apparatus)
    .fetch_all(&mut *db).await?;
    let [(event_id, role, worker, name)] = events.as_slice() else {
        return Err(WasteBinError::Conflict);
    };
    let actor = QueueActionActor { role: role.clone(), ref_: worker.clone(), display_name: name.clone() };
    let previous: crate::core::production_map::WasteSplit =
        serde_json::from_value(batch.payload_json["waste_split"].clone())
            .map_err(|_| WasteBinError::Conflict)?;
    let mut changes = Vec::new();
    let mut report_cycles = Vec::new();
    for (kind, label, old, kg) in [
        ("clean", "Toza atxot", previous.clean_kg, split.clean_kg),
        ("film", "Plyonka atxot", previous.film_kg, split.film_kg),
    ] {
        let request = format!("{kind}:progress:{event_id}");
        let existing: Option<(String, i64, Option<String>, bool)> = sqlx::query_as(
            "SELECT e.id, e.reported_units, e.cycle_id,
                    c.sealed_at IS NOT NULL OR EXISTS (
                        SELECT 1 FROM mini_waste_bin_manual_coverage mc
                        JOIN mini_waste_bin_entries m ON m.id=mc.manual_entry_id
                        JOIN mini_waste_bin_cycles physical ON physical.id=m.cycle_id
                        WHERE mc.report_id=e.id AND physical.sealed_at IS NOT NULL
                    ) AS sealed
             FROM mini_waste_bin_entries e LEFT JOIN mini_waste_bin_cycles c ON c.id=e.cycle_id
             WHERE e.origin='production' AND e.actor_role=$1 AND e.actor_ref=$2
               AND e.request_id=$3 AND e.waste_kind=$4 AND e.order_id=$5 AND e.apparatus_id=$6
             FOR UPDATE OF e",
        )
        .bind(role).bind(worker).bind(&request).bind(kind).bind(&batch.order_id).bind(&batch.apparatus)
        .fetch_optional(&mut *db).await?;
        if existing.as_ref().is_some_and(|r| r.3) {
            return Err(WasteBinError::Forbidden);
        }
        if existing.as_ref().map_or(0, |r| r.1) != units(old)? {
            return Err(WasteBinError::Conflict);
        }
        if let Some((_, _, Some(cycle), _)) = &existing {
            report_cycles.push(cycle.clone());
        }
        changes.push((kind, label, kg, request, existing));
    }
    // Validate both entries first. Release their allocations before claiming deposits again.
    for (_, _, _, _, existing) in &changes {
        if let Some((id, ..)) = existing {
            sqlx::query("DELETE FROM mini_waste_bin_manual_coverage WHERE report_id=$1")
                .bind(id).execute(&mut *db).await?;
        }
    }
    for (kind, label, kg, request, existing) in changes {
        let reported = units(kg)?;
        let reason = format!("{label} · Ishlab chiqarish hisoboti");
        let id = if let Some((id, ..)) = existing {
            id
        } else {
            if reported == 0 { continue; }
            let id = new_id();
            sqlx::query(
                "INSERT INTO mini_waste_bin_entries
                    (id, origin, request_id, apparatus_id, order_id, session_id, reported_units, units,
                     reconcile_manual, reason, actor_role, actor_ref, actor_display_name, waste_kind, created_at)
                 SELECT $1,'production',$2,canonical_apparatus_id,order_id,session_id,$3,0,
                        true,$4,worker_role,worker_ref,worker_display_name,$5,created_at
                 FROM mini_order_progress_events WHERE event_id=$6",
            )
            .bind(&id).bind(&request).bind(reported).bind(&reason).bind(kind).bind(event_id)
            .execute(&mut *db).await?;
            id
        };
        let entry = WasteEntry {
            request_id: &request, apparatus_id: &batch.apparatus, order_id: &batch.order_id,
            session_id: Some(&batch.session_id), kg, waste_kind: Some(kind),
            reason: &reason, actor: &actor, reconcile_manual: true,
        };
        let remaining = if reported == 0 { 0 } else {
            cover_manual(db, &id, entry, reported, true).await?
        };
        // A zero amount had no entry. Its matching bin must already have been open
        // at report time, unless the operator explicitly linked this report later.
        let cycle = if remaining > 0 {
            match access::open_cycle(db, &batch.apparatus, Some(kind)).await? {
                Some(target) if !report_cycles.contains(&target) => sqlx::query_scalar(
                    "SELECT c.id FROM mini_waste_bin_cycles c
                     JOIN mini_waste_bin_entries e ON e.id=$2
                     WHERE c.id=$1 AND c.opened_at <= e.created_at",
                )
                .bind(target)
                .bind(&id)
                .fetch_optional(&mut *db)
                .await?,
                linked => linked,
            }
        } else {
            None
        };
        sqlx::query(
            "UPDATE mini_waste_bin_entries SET reported_units=$2, units=$3, cycle_id=$4,
                    reconcile_manual=true, assigned_at=CASE WHEN $4::text IS NULL THEN NULL ELSE COALESCE(assigned_at, now()) END,
                    assigned_by_ref=CASE WHEN $4::text IS NULL THEN NULL ELSE COALESCE(assigned_by_ref,actor_ref) END
             WHERE id=$1",
        )
        .bind(id).bind(reported).bind(remaining).bind(cycle).execute(&mut *db).await?;
    }
    Ok(())
}

// Match legacy manual deposits to the report so their weight is counted once.
async fn cover_manual(
    db: &mut PgConnection,
    report_id: &str,
    entry: WasteEntry<'_>,
    reported: i64,
    is_correction: bool,
) -> Result<i64, WasteBinError> {
    let manual: Vec<(String, i64, bool)> = sqlx::query_as(
        "SELECT e.id, e.units - COALESCE((SELECT sum(c.units)::bigint FROM mini_waste_bin_manual_coverage c
            WHERE c.manual_entry_id=e.id), 0) AS uncovered, b.sealed_at IS NOT NULL
         FROM mini_waste_bin_entries e LEFT JOIN mini_waste_bin_cycles b ON b.id=e.cycle_id
         WHERE e.origin='manual' AND e.apparatus_id=$1 AND e.order_id=$2
            AND e.actor_role=$3 AND e.actor_ref=$4 AND (e.session_id IS NULL OR e.session_id=$5)
         ORDER BY e.created_at, e.id",
    )
    .bind(entry.apparatus_id)
    .bind(entry.order_id)
    .bind(&entry.actor.role)
    .bind(&entry.actor.ref_)
    .bind(entry.session_id)
    .fetch_all(&mut *db)
    .await?;
    let mut remaining = reported;
    for (id, uncovered, sealed) in manual.into_iter().filter(|(_, n, _)| *n > 0) {
        // A correction must not claim previously unallocated weight in a closed bin either.
        if is_correction && sealed {
            return Err(WasteBinError::Forbidden);
        }
        let claimed = uncovered.min(remaining);
        sqlx::query("INSERT INTO mini_waste_bin_manual_coverage(report_id, manual_entry_id, units) VALUES ($1,$2,$3)")
            .bind(report_id)
            .bind(id)
            .bind(claimed)
            .execute(&mut *db)
            .await?;
        remaining -= claimed;
        if remaining == 0 {
            break;
        }
    }
    Ok(remaining)
}

impl PostgresWasteBinStore {
    pub async fn reconcile(
        &self,
        raw_code: &str,
        cycle_id: &str,
        entry_ids: &[String],
        actor: &QueueActionActor,
    ) -> Result<Value, WasteBinError> {
        if entry_ids.is_empty() || entry_ids.len() > 200 {
            return Err(WasteBinError::InvalidInput);
        }
        let code = code(raw_code)?;
        let ids = entry_ids
            .iter()
            .map(|id| identity(id))
            .collect::<Result<Vec<_>, _>>()?;
        let distinct: std::collections::HashSet<_> = ids.iter().copied().collect();
        if ids.len() != distinct.len() {
            return Err(WasteBinError::InvalidInput);
        }
        let mut tx = self.pool.begin().await?;
        let apparatus = cycle_apparatus(&mut tx, &code, cycle_id).await?;
        lock_apparatus(&mut tx, &apparatus).await?;
        let bins = lock_bins(&mut tx, std::slice::from_ref(&code)).await?;
        if !read::load_cycle(&mut tx, cycle_id)
            .await?
            .allows(&bins[0])
        {
            return Err(WasteBinError::Forbidden);
        }
        let rows: Vec<(String, Option<String>)> = sqlx::query_as(
            "SELECT id, cycle_id FROM mini_waste_bin_entries
             WHERE id=ANY($1) AND apparatus_id=$2 AND units>0
                AND ($3='admin' OR (actor_role=$3 AND actor_ref=$4))
                AND ($5::text IS NULL OR $5='mixed' OR waste_kind=$5)",
        )
        .bind(ids)
        .bind(&apparatus)
        .bind(&actor.role)
        .bind(&actor.ref_)
        .bind(&bins[0].waste_mode)
        .fetch_all(&mut *tx)
        .await?;
        if rows.len() != distinct.len() {
            return Err(WasteBinError::NotFound);
        }
        if rows
            .iter()
            .any(|(_, assigned)| assigned.as_deref().is_some_and(|id| id != cycle_id))
        {
            return Err(WasteBinError::Conflict);
        }
        let pending: Vec<_> = rows
            .iter()
            .filter_map(|(id, assigned)| assigned.is_none().then_some(id.as_str()))
            .collect();
        if !pending.is_empty() {
            if access::open_cycle(&mut tx, &apparatus, bins[0].waste_mode.as_deref()).await?.as_deref() != Some(cycle_id) {
                return Err(WasteBinError::Conflict);
            }
            sqlx::query(
                "UPDATE mini_waste_bin_entries SET cycle_id=$1, assigned_at=now(), assigned_by_ref=$2
                 WHERE id=ANY($3)",
            )
            .bind(cycle_id)
            .bind(&actor.ref_)
            .bind(pending)
            .execute(&mut *tx)
            .await?;
        }
        let result = read::bin_snapshot(&mut tx, &code, Some(cycle_id)).await?;
        tx.commit().await?;
        Ok(operator_snapshot(result))
    }
}
