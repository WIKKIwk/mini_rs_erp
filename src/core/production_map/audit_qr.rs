use super::{OrderProgressBatch, ProductionMapService, ProductionWorkflowAuditViolation};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

struct Member {
    qr: String,
    key: String,
    owner: String,
}

#[derive(Default)]
pub(super) struct AuditQrGroups {
    members: HashMap<String, Member>,
    // One ordered index across all groups keeps singleton QRs small and the
    // duplicate IDs in the exact order required by the existing report.
    by_qr: BTreeSet<(String, String)>,
    duplicates: BTreeMap<String, ProductionWorkflowAuditViolation>,
}

impl ProductionMapService {
    pub(crate) async fn audit_duplicate_qr_groups(
        &self,
        batches: &BTreeMap<String, OrderProgressBatch>,
    ) -> Vec<ProductionWorkflowAuditViolation> {
        self.snapshot_cache.audit_qr.lock().await.refresh(batches)
    }
}

impl AuditQrGroups {
    // Compare the winning rows after the canonical blank/duplicate batch-ID
    // rules. Each caller gets the findings for its snapshot, even out of order.
    fn refresh(
        &mut self,
        batches: &BTreeMap<String, OrderProgressBatch>,
    ) -> Vec<ProductionWorkflowAuditViolation> {
        let mut dirty = HashSet::new();
        let mut populated = 0;
        for (id, batch) in batches {
            let qr = batch.qr_payload.trim();
            if qr.is_empty() {
                continue;
            }
            populated += 1;
            let owner = batch.order_id.trim();
            if self
                .members
                .get(id)
                .is_some_and(|old| old.qr == qr && old.owner == owner)
            {
                continue;
            }
            let key = qr.to_ascii_lowercase();
            let member = Member {
                qr: qr.to_owned(),
                key: key.clone(),
                owner: owner.to_owned(),
            };
            if let Some(old) = self.members.insert(id.clone(), member) {
                self.by_qr.remove(&(old.key.clone(), id.clone()));
                dirty.insert(old.key);
            }
            self.by_qr.insert((key.clone(), id.clone()));
            dirty.insert(key);
        }
        if self.members.len() != populated {
            self.members.retain(|id, old| {
                let keep = batches
                    .get(id)
                    .is_some_and(|b| !b.qr_payload.trim().is_empty());
                if !keep {
                    self.by_qr.remove(&(old.key.clone(), id.clone()));
                    dirty.insert(old.key.clone());
                }
                keep
            });
        }
        for key in dirty {
            match self.finding(&key) {
                Some(finding) => {
                    self.duplicates.insert(key, finding);
                }
                None => {
                    self.duplicates.remove(&key);
                }
            }
        }
        self.duplicates.values().cloned().collect()
    }

    fn finding(&self, key: &str) -> Option<ProductionWorkflowAuditViolation> {
        let mut matching = self
            .by_qr
            .range((key.to_owned(), String::new())..)
            .take_while(|(group, _)| group == key)
            .map(|(_, id)| id.as_str());
        let first = matching.next()?;
        let second = matching.next()?;
        let ids: Vec<_> = [first, second].into_iter().chain(matching).collect();
        let owners: BTreeSet<_> = ids
            .iter()
            .map(|id| self.members[*id].owner.as_str())
            .collect();
        Some(ProductionWorkflowAuditViolation::new(
            "duplicate_qr_payload",
            &owners.into_iter().collect::<Vec<_>>().join(","),
            &self.members[first].qr,
            &format!(
                "duplicate progress QR is used by batches: {}",
                ids.join(",")
            ),
        ))
    }
}
