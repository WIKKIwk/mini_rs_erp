struct ListWindow<'a> {
    rows: &'a [OrderRow],
    total: usize,
    version: &'a str,
    epoch: &'a str,
    revision: u64,
    next_cursor: Option<String>,
    watched:
        Option<&'a Vec<crate::db::postgres_preparation::orders::PreparationOrderMaterialLayer>>,
    micron_counts: &'a BTreeMap<u32, usize>,
}

impl ListWindow<'_> {
    fn payload(self, scope: &ReadScope, query: &OrderListQuery) -> Value {
        let Self {
            rows,
            total,
            version,
            epoch,
            revision,
            next_cursor,
            watched,
            micron_counts,
        } = self;
        let mut payload = json!({"ok":true,"projection":PROJECTION,"scope":scope.key,"epoch":epoch,
            "rev":revision,"version":version,"apparatus_id":scope.apparatus_id,
            "apparatus":scope.apparatus,"search":query.search,"limit":query.limit,
            "rows":rows,"total":total,
            "next_cursor":next_cursor});
        if let Some(id) = &query.watch_order_id {
            payload["watch_order_id"] = json!(id);
            payload["watched_layers"] = json!(watched);
        }
        if let Some(phase) = &query.phase {
            payload["phase"] = json!(phase);
        }
        if let Some(requested) = &query.material_id {
            payload["material_id"] = json!(requested);
            payload["selected_material_id"] = json!(scope.selected_material);
        }
        if scope.mixed_cutting {
            payload["mixed_cutting"] = true.into();
        }
        if scope.with_cutting() {
            payload["micron"] = json!(query.micron);
            payload["micron_counts"] = json!(micron_counts);
        }
        if scope.all_apparatus {
            payload["all_apparatus"] = true.into();
            payload["materials"] = scope.materials.clone();
        }
        payload
    }
}

type Rank = (std::cmp::Reverse<i64>, String);
static PHASE_CACHE: RowCache<PhaseIndex> = OnceLock::new();

struct IndexedOrder {
    row: OrderRow,
    fingerprint: String,
    visible: Option<bool>,
    phase: &'static str,
    search: String,
    microns: BTreeSet<u32>,
    partial_microns: BTreeSet<u32>,
}

impl IndexedOrder {
    // A partial order retains its production status and cannot be marked as cut.
    fn phase_microns(&self, phase: &str) -> Option<&BTreeSet<u32>> {
        if self.phase == phase {
            Some(&self.microns)
        } else if phase == "free" && self.phase == "active" && !self.partial_microns.is_empty() {
            Some(&self.partial_microns)
        } else {
            None
        }
    }
}

#[derive(Default)]
struct PhaseIndex {
    snapshot: Option<String>,
    ranks: BTreeMap<String, Rank>,
    orders: BTreeMap<Rank, IndexedOrder>,
    legacy_customers: BTreeMap<String, BTreeSet<String>>,
    view: Option<FilteredView>,
}

struct FilteredView {
    scope: String,
    phase: String,
    positions: Vec<(usize, Rank)>,
    counts: BTreeMap<u32, usize>,
    version: String,
}

impl PhaseIndex {
    fn apply(
        &mut self,
        changes: crate::db::postgres_preparation::orders::OrderChanges,
        scope: &ReadScope,
    ) {
        let Some(catalog) = changes.catalog else {
            self.snapshot = Some(changes.snapshot);
            return;
        };
        if let Some(ids) = changes.changed {
            for id in ids {
                if let Some(rank) = self.ranks.remove(&id) {
                    if let Some(old) = self.orders.remove(&rank)
                        && let Some(view) = &mut self.view
                    {
                        view.version.clear();
                        if let Some(microns) = old.phase_microns(&view.phase) {
                            for &micron in microns {
                                if let Some(count) = view.counts.get_mut(&micron) {
                                    *count -= 1;
                                    if *count == 0 {
                                        view.counts.remove(&micron);
                                    }
                                }
                            }
                        }
                    }
                    self.legacy_customers.remove(&id);
                }
            }
        } else {
            *self = Self::default();
        }
        let mut numbers = changes.numbers;
        for candidate in catalog.candidates.into_iter().filter(|c| c.allowed) {
            let mut row = row(&candidate.map, 0);
            row.cut_key = candidate.cut_key();
            row.material_layers = candidate.layers;
            row.document_order_number = numbers.remove(&row.id);
            if scope.with_cutting() {
                row.cutting = Some(CuttingDimensions {
                    remaining_m: Some(candidate.progress.remaining),
                    last_job: Some(candidate.progress.last_job),
                    width_mm: candidate.map.width_mm.filter(|v| *v > 0.0),
                    length_m: candidate.map.base_length.filter(|v| *v > 0.0),
                    microns: candidate.microns.clone(),
                });
            }
            if !candidate.fallback_keys.is_empty() {
                self.legacy_customers
                    .insert(row.id.clone(), candidate.fallback_keys);
            }
            let rank = (std::cmp::Reverse(candidate.created_us), row.id.clone());
            self.ranks.insert(row.id.clone(), rank.clone());
            self.orders.insert(
                rank,
                IndexedOrder {
                    fingerprint: digest(&row),
                    visible: None,
                    search: [
                        &row.id,
                        &row.code,
                        &row.order_number,
                        &row.title,
                        &row.customer_name,
                        &candidate.map.product_code,
                    ]
                    .map(|s| s.to_lowercase())
                    .join(" "),
                    row,
                    phase: candidate.progress.phase,
                    microns: candidate.microns,
                    partial_microns: candidate.progress.partial_microns,
                },
            );
            if let Some(view) = &mut self.view {
                view.version.clear();
            }
        }
        self.snapshot = Some(changes.snapshot);
    }

    // Position and cursor hashes depend on the ordered index. Reuse each
    // unchanged row's membership and fingerprint even when positions shift.
    fn filter(&mut self, scope: &ReadScope, query: &OrderListQuery, phase: &str, epoch: &str) {
        let reset = self
            .view
            .as_ref()
            .is_none_or(|view| view.scope != scope.key);
        if reset {
            self.view = Some(FilteredView {
                scope: scope.key.clone(),
                phase: phase.to_owned(),
                counts: BTreeMap::new(),
                positions: Vec::new(),
                version: String::new(),
            });
        }
        let view = self.view.as_mut().expect("filtered view");
        if !view.version.is_empty() {
            return;
        }
        view.positions.clear();
        let mut hash = Sha256::new();
        for (index, (rank, entry)) in self.orders.iter_mut().enumerate() {
            if reset || entry.visible.is_none() {
                let in_phase = entry.phase_microns(phase);
                if let Some(microns) = in_phase {
                    for micron in microns {
                        *view.counts.entry(*micron).or_default() += 1;
                    }
                }
                entry.visible = Some(
                    in_phase.is_some_and(|microns| query.micron.is_none_or(|m| microns.contains(&m)))
                        && entry.search.contains(&query.search),
                );
            }
            if entry.visible == Some(true) {
                hash.update((index as u64).to_be_bytes());
                hash.update(entry.fingerprint.as_bytes());
                view.positions.push((index + 1, rank.clone()));
            }
        }
        view.version = digest((&scope.key, epoch, &hash.finalize()[..], &view.counts));
    }
}

async fn read_phase_list(
    state: &AppState,
    principal: &Principal,
    query: &OrderListQuery,
    phase: &str,
    previous: Option<&Value>,
) -> Result<Value, ApiError> {
    for _ in 0..3 {
        let scope = read_scope(state, principal, query).await?;
        let epoch = state.production_maps.snapshot_epoch();
        let revision = state.production_maps.snapshot_revision();
        // Manual acknowledgements have a different membership from production.
        let marked = phase == "marked";
        let key = digest((
            epoch,
            &principal.ref_,
            &principal.role,
            &scope.materials,
            &scope.selected_material,
            scope.mixed_cutting,
            marked,
        ));
        let entry = row_cache_entry(&PHASE_CACHE, key).await;
        let mut guard = entry.lock().await;
        let index = guard.get_or_insert_with(PhaseIndex::default);
        let changes = store(state)?
            .preparation_order_changes(
                &principal.ref_,
                scope.selected_material.as_deref(),
                index.snapshot.as_deref(),
                &index.legacy_customers,
                marked,
            )
            .await
            .map_err(error)?;
        if changes
            .catalog
            .as_ref()
            .is_some_and(|c| responsibilities(&c.responsibilities) != scope.responsibilities)
            || read_scope(state, principal, query).await?.key != scope.key
        {
            continue;
        }
        index.apply(changes, &scope);
        index.filter(&scope, query, phase, epoch);
        let view = index.view.as_ref().expect("filtered view");
        let version = &view.version;
        // An unchanged live prefix only needs a revision checkpoint. Do not
        // clone, serialize or diff even the visible rows on idle heartbeats.
        if let Some(before) = previous
            .filter(|v| v["version"] == *version && v["scope"] == scope.key && v["epoch"] == epoch)
        {
            let mut checkpoint = json!({"type":"checkpoint", "scope":scope.key,
                "version":version,"epoch":epoch,"rev":revision});
            if let Some(id) = &query.watch_order_id {
                let layers = json!(
                    index
                        .ranks
                        .get(id)
                        .map(|key| &index.orders[key].row.material_layers)
                );
                if before["watched_layers"] != layers {
                    checkpoint["watch_order_id"] = json!(id);
                    checkpoint["watched_layers"] = layers;
                }
            }
            return Ok(checkpoint);
        }
        let total = view.positions.len();
        let start = offset(&query.cursor, version)?;
        if start > total {
            return Err(api_error(
                StatusCode::CONFLICT,
                "preparation_orders_changed",
            ));
        }
        let length = if query.cursor.is_empty() {
            query.length.unwrap_or(query.limit)
        } else {
            query.limit
        };
        let end = start.saturating_add(length).min(total);
        let rows = view.positions[start..end]
            .iter()
            .map(|(position, key)| {
                let mut row = index.orders[key].row.clone();
                if phase == "free" && index.orders[key].phase == "active"
                    && let Some(cutting) = &mut row.cutting
                {
                    cutting.microns.clone_from(&index.orders[key].partial_microns);
                }
                row.position = *position;
                row
            })
            .collect::<Vec<_>>();
        let watched = query
            .watch_order_id
            .as_ref()
            .and_then(|id| index.ranks.get(id))
            .map(|rank| &index.orders[rank].row.material_layers);
        let next_cursor = (end < total).then(|| {
            URL_SAFE_NO_PAD.encode(serde_json::to_vec(&(version, end)).expect("order list cursor"))
        });
        return Ok(ListWindow {
            rows: &rows,
            version,
            epoch,
            revision,
            total,
            next_cursor,
            watched,
            micron_counts: &view.counts,
        }
        .payload(&scope, query));
    }
    Err(api_error(
        StatusCode::CONFLICT,
        "preparation_orders_changed",
    ))
}
