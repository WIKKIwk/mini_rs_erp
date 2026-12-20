use super::*;
use crate::core::apparatus_standard::{ExecutionOperation, RuntimeApparatusConfiguration};
use std::sync::Arc;

impl ProductionMapService {
    /// A single sorted report serves every audit page at the same live revision.
    pub(crate) async fn audit_report_for_page(
        &self,
        revision: u64,
    ) -> Result<Arc<ProductionWorkflowAuditReport>, ProductionMapError> {
        let mut cache = self.snapshot_cache.audit_page.lock().await;
        if let Some((cached_revision, report)) = cache.as_ref()
            && *cached_revision == revision
        {
            return Ok(Arc::clone(report));
        }
        let mut report = self.audit_production_workflow().await?;
        report.violations.sort_by(|a, b| {
            (&a.order_id, &a.code, &a.subject, &a.detail)
                .cmp(&(&b.order_id, &b.code, &b.subject, &b.detail))
        });
        let report = Arc::new(report);
        // A notification during the read makes the caller retry its original cursor.
        if self.snapshot_revision() == revision {
            *cache = Some((revision, Arc::clone(&report)));
        }
        Ok(report)
    }

    /// Lightweight list readers pass metadata and stripped topology, never a
    /// compiled map or a production snapshot. Keep candidate/sequence semantics
    /// in the same helpers as canonical queue reads.
    pub(crate) fn preparation_catalog_sequence(
        maps: &[ProductionMapDefinition],
        stored: &[String],
        apparatus: &RuntimeApparatusConfiguration,
        frozen: &BTreeSet<String>,
    ) -> Vec<String> {
        let visible = super::super::apparatus::selected_order_ids_for_apparatus(maps, apparatus);
        let scheduled = queue_state::effective_apparatus_sequence_excluding(stored, &visible, frozen);
        queue_state::effective_apparatus_sequence(&scheduled, &visible)
    }

    /// Preserve the catalogue's ordering without building every order's live
    /// controls, WIP or compiled program just to select a page.
    pub async fn admin_order_catalog(
        &self,
        unassigned_for: Option<&str>,
    ) -> Result<(Vec<ProductionMapDefinition>, BTreeSet<String>), ProductionMapError> {
        let mut maps = if let Some(apparatus) = unassigned_for {
            // Unassigned print alternatives are deliberately absent from the
            // worker queue. Read their map candidates before applying filters.
            self.store
                .maps_for_snapshot_scope(&[apparatus.to_string()], &[])
                .await?
        } else {
            self.store.order_catalog_maps().await?
        };
        maps.retain(|map| map.id.starts_with("zakaz-"));
        let ids = maps.iter().map(|map| map.id.clone()).collect::<Vec<_>>();
        let lifecycles = self.store.production_order_lifecycles(&ids).await?;
        maps.retain(|map| {
            lifecycles.get(&map.id).is_none_or(|record| {
                unassigned_for.is_some() || !record.status.is_terminal_for_material_assignment()
            }) && compile_map(map).is_ok()
        });
        Ok((maps, ids.into_iter().collect()))
    }

    /// Only the common catalogue belongs to this cache. Paging, search and
    /// principal-bound responses are computed for each caller.
    pub(crate) async fn shared_order_catalog(
        &self,
        apparatus: Option<&str>,
    ) -> Result<Arc<OrderCatalog>, ProductionMapError> {
        if let (Some(cell), None) = (&self.snapshot_cache.order_catalog, apparatus) {
            return cell
                .get_or_try_init(|| async { self.admin_order_catalog(None).await.map(Arc::new) })
                .await
                .cloned();
        }
        self.admin_order_catalog(apparatus).await.map(Arc::new)
    }

    pub(crate) async fn order_page_stamp(
        &self,
    ) -> Result<Option<(String, u64)>, ProductionMapError> {
        self.store.order_page_stamp().await
    }

    /// The per-generation reader owns both its projection and apparatus caches.
    /// Readers in flight keep their generation until their final database check.
    pub(crate) async fn order_page_reader(
        &self,
        epoch: &str,
        revision: u64,
        apparatus: &crate::core::apparatus_standard::CanonicalApparatusService,
    ) -> Self {
        let mut slot = self.snapshot_cache.order_reader.lock().await;
        if let Some(reader) = slot.as_ref()
            && reader.snapshot_epoch() == epoch
            && reader.snapshot_revision() == revision
        {
            return reader.clone();
        }

        let mut reader = self.clone();
        reader.apparatus_resolver = Arc::new(CanonicalServiceApparatusResolver::new(
            apparatus.independent_reader(),
        ));
        // Only input-validated reductions can cross committed revisions.
        // Catalogs, resolved sources and published snapshots stay generation-local.
        let prior = slot.as_ref().filter(|old| old.snapshot_epoch() == epoch);
        reader.snapshot_cache = Arc::new(ProductionSnapshotCache {
            stage_work: prior.map(|old| old.snapshot_cache.stage_work.clone()).unwrap_or_default(),
            controls: prior.map(|old| old.snapshot_cache.controls.clone()).unwrap_or_default(),
            epoch: epoch.to_owned(),
            revision: AtomicU64::new(revision),
            order_catalog: Some(Default::default()),
            ..Default::default()
        });
        // An older request can reach this lock after a newer one.
        if slot.as_ref().is_none_or(|latest| {
            latest.snapshot_epoch() != epoch || latest.snapshot_revision() < revision
        }) {
            *slot = Some(reader.clone());
        }
        reader
    }

    /// Bind the current PostgreSQL read session while keeping the shared
    /// immutable projections for this exact committed database generation.
    pub(crate) fn with_page_sources(
        mut self,
        store: Arc<dyn ProductionMapStorePort>,
        apparatus: crate::core::apparatus_standard::CanonicalApparatusService,
    ) -> Self {
        self.store = store;
        self.apparatus_resolver = Arc::new(CanonicalServiceApparatusResolver::new(apparatus));
        self
    }

    pub async fn admin_move_page_configurations(
        &self,
    ) -> Result<Vec<Arc<RuntimeApparatusConfiguration>>, ProductionMapError> {
        Ok(self.snapshot_canonical_apparatuses().await)
    }

    /// Read eligibility mirrors the two transfer panes. Actual writes still
    /// run the existing transactional move/transfer validation.
    pub fn admin_move_page_matches(
        &self,
        map: &ProductionMapDefinition,
        source: &str,
        target: &str,
        configurations: &[Arc<RuntimeApparatusConfiguration>],
    ) -> bool {
        let nodes = map
            .nodes
            .iter()
            .filter(|n| n.kind == ProductionMapNodeKind::Apparatus)
            .collect::<Vec<_>>();
        let unassigned = |apparatus: &str| {
            nodes.iter().any(|node| {
                node.apparatus_id == apparatus
                    && !node.alternative_group_id.is_empty()
                    && nodes
                        .iter()
                        .filter(|other| other.alternative_group_id == node.alternative_group_id)
                        .all(|other| other.alternative_assigned_apparatus_id.is_empty())
            })
        };
        if source == "unassigned" {
            return unassigned(target);
        }
        let assigned = nodes
            .iter()
            .filter(|node| {
                !node.alternative_group_id.is_empty()
                    && node.alternative_assigned_apparatus_id == source
            })
            .map(|node| node.alternative_group_id.as_str())
            .collect::<BTreeSet<_>>();
        if target == "unassigned" {
            return !assigned.is_empty() || unassigned(source);
        }
        let source_nodes = nodes
            .iter()
            .filter(|node| {
                node.apparatus_id == source || node.alternative_assigned_apparatus_id == source
            })
            .collect::<Vec<_>>();
        if source_nodes.is_empty() {
            return false;
        }
        let Some(from) = configurations
            .iter()
            .find(|c| c.runtime.apparatus_id.as_str() == source)
        else {
            return false;
        };
        let Some(to) = configurations
            .iter()
            .find(|c| c.runtime.apparatus_id.as_str() == target)
        else {
            return false;
        };
        let from_profile = &from.runtime.execution_profile;
        let to_profile = &to.runtime.execution_profile;
        if from_profile.operation != to_profile.operation
            || (from_profile.operation != ExecutionOperation::Print
                && from_profile.technology != to_profile.technology)
        {
            return false;
        }
        if source_nodes
            .iter()
            .any(|node| !node.alternative_group_id.is_empty())
        {
            // Preserve the existing UI's assigned/unassigned alternative rules.
            return assigned.is_empty()
                || nodes.iter().any(|node| {
                    node.apparatus_id == target
                        && assigned.contains(node.alternative_group_id.as_str())
                })
                || (unassigned(source)
                    && nodes.iter().any(|node| {
                        node.apparatus_id == target
                            && source_nodes.iter().any(|source| {
                                !source.alternative_group_id.is_empty()
                                    && source.alternative_group_id == node.alternative_group_id
                            })
                    }));
        }
        pechat::pechat_color_stations(to).is_none_or(|colors| {
            pechat::pechat_can_move_order(
                colors,
                map.roll_count,
                map.print_compatibility_width_mm(),
                pechat::pechat_color_stations(from),
            )
        })
    }
}
