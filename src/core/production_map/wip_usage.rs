//! Read-only QR details for the consuming run. Never use the label producer.
use super::progress::non_empty_or;
use super::*;

#[derive(Debug, serde::Serialize)]
pub(crate) struct WipUsage {
    status: &'static str,
    diagnostic_code: &'static str,
    worker_name: String,
    apparatus_name: String,
    at_unix: Option<i64>,
}

struct Claim<'a> {
    order: &'a str,
    batch: &'a str,
    qr: &'a str,
    session: String,
    apparatus: String,
    processed: bool,
    at: Option<i64>,
}

impl ProductionMapService {
    pub(crate) async fn progress_wip_usage(
        &self,
        b: &OrderProgressBatch,
        viewer: &QueueActionActor,
    ) -> Option<WipUsage> {
        let processed = match b.wip_status {
            OrderProgressBatchWipStatus::InUse => false,
            OrderProgressBatchWipStatus::Processed => true,
            _ => return None,
        };
        let mut session = b.used_by_session_id.trim().to_owned();
        let mut apparatus = non_empty_or(&b.used_by_apparatus, &b.current_apparatus);
        if processed {
            session = non_empty_or(&b.processed_by_session_id, &session);
            apparatus = non_empty_or(&b.processed_by_apparatus, &apparatus);
        }
        let key = if processed {
            "wip_processed_at_unix"
        } else {
            "wip_in_use_at_unix"
        };
        self.wip_usage(Some(viewer), Claim {
            order: &b.order_id,
            batch: &b.batch_id,
            qr: &b.qr_payload,
            session,
            apparatus,
            processed,
            at: b.payload_json[key].as_i64(),
        })
        .await
    }

    pub(crate) async fn opening_wip_usage(&self, b: &OpeningWipBatch) -> Option<WipUsage> {
        let processed = match b.wip_status {
            OpeningWipBatchStatus::InUse => false,
            OpeningWipBatchStatus::Processed => true,
            _ => return None,
        };
        let (session, apparatus) = if processed {
            (
                non_empty_or(&b.processed_by_session_id, &b.used_by_session_id),
                non_empty_or(&b.processed_by_apparatus, &b.used_by_apparatus),
            )
        } else {
            (b.used_by_session_id.clone(), b.used_by_apparatus.clone())
        };
        self.wip_usage(None, Claim {
            order: &b.order_id,
            batch: &b.batch_id,
            qr: &b.qr_payload,
            session,
            apparatus,
            processed,
            at: Some(b.updated_at_unix),
        })
        .await
    }

    async fn wip_usage(&self, viewer: Option<&QueueActionActor>, claim: Claim<'_>) -> Option<WipUsage> {
        let mut usage = WipUsage {
            status: if claim.processed {
                "processed"
            } else {
                "in_use"
            },
            diagnostic_code: if claim.processed {
                "progress_batch_already_used"
            } else {
                "progress_batch_in_use"
            },
            worker_name: String::new(),
            apparatus_name: String::new(),
            at_unix: claim.at.filter(|t| *t > 0),
        };
        let run = if claim.session.is_empty() {
            None
        } else {
            self.store
                .order_run_session(&claim.session)
                .await
                .ok()
                .flatten()
                .filter(|s| {
                    s.order_id == claim.order
                        && s.session_id == claim.session
                        && (claim.apparatus.is_empty() || s.apparatus == claim.apparatus)
                })
        };
        let station = run
            .as_ref()
            .map_or(claim.apparatus.as_str(), |s| s.apparatus.as_str());
        if !station.is_empty()
            && let Ok(canonical) = self.resolve_canonical_apparatus_text(station).await
        {
            usage.apparatus_name = canonical.runtime.display.display_name.trim().to_owned();
        }
        if let Some(run) = run {
            let current = run.payload_json["input_progress_batch_id"] == claim.batch;
            let link = scanned_wip::scanned_input_links(&run)
                .unwrap_or_default()
                .into_iter()
                .find(|l| {
                    l.input_batch_id == claim.batch
                        && (l.input_qr_payload.is_empty()
                            || l.input_qr_payload.eq_ignore_ascii_case(claim.qr))
                });
            if let Some(link) = link {
                let time = if claim.processed {
                    link.processed_at_unix
                } else {
                    Some(link.linked_at_unix)
                };
                usage.at_unix = time.filter(|t| *t > 0).or(usage.at_unix);
                if current && (claim.processed || run.status.is_open()) {
                    usage.worker_name = run.worker_display_name.trim().to_owned();
                    // Keep the claim status stable for older clients. Only a
                    // matched consuming run can identify the current operator.
                    if !claim.processed {
                        if run.status == OrderRunStatus::Paused {
                            usage.diagnostic_code = "progress_batch_paused";
                        } else if viewer.is_some_and(|actor| {
                            !actor.ref_.trim().is_empty()
                                && !run.worker_ref.trim().is_empty()
                                && (actor.ref_.trim() != run.worker_ref.trim()
                                    || actor.role.trim() != run.worker_role.trim())
                        }) {
                            usage.diagnostic_code = "progress_batch_other_worker";
                        }
                    }
                }
            }
            // Spliced inputs can belong to an earlier worker in the same run.
            if claim.processed && !current {
                usage.worker_name = self
                    .store
                    .wip_merge_worker(&claim.session, claim.batch)
                    .await
                    .ok()
                    .flatten()
                    .unwrap_or_default();
            }
        }
        Some(usage)
    }
}
