use super::*;

#[derive(sqlx::FromRow)]
pub(super) struct Allocation {
    material: String,
    micron: i32,
    mixed: bool,
    planned: f64,
    running: bool,
    ready: f64,
    wide: f64,
    job_id: i64,
}

#[derive(Clone, PartialEq, serde::Serialize)]
pub(crate) struct LayerProgress {
    pub status: &'static str,
    pub ready_m: f64,
    pub queued_m: f64,
    pub remaining_m: f64,
}

#[derive(Default)]
pub(crate) struct Progress {
    pub layers: Vec<LayerProgress>,
    pub phase: &'static str,
    pub remaining: BTreeMap<u32, f64>,
    pub partial_microns: std::collections::BTreeSet<u32>,
    pub last_job: i64,
}

pub(super) async fn allocations(
    tx: &mut Transaction<'_, Postgres>,
    owner: &str,
    ids: &[&str],
    excluding: Option<i64>,
) -> Result<BTreeMap<String, Vec<Allocation>>, PreparationError> {
    #[derive(sqlx::FromRow)]
    struct Entry {
        order_id: String,
        #[sqlx(flatten)]
        allocation: Allocation,
    }
    let mut result = BTreeMap::<String, Vec<Allocation>>::new();
    if !ids.is_empty() {
        let sql = format!(
            "{} {} {}",
            include_str!("order_progress_scope.sql"),
            super::production_journal::BASE.strip_prefix("WITH ").expect("journal CTEs"),
            include_str!("order_progress.sql")
        );
        for row in sqlx::query_as::<_, Entry>(&sql)
            .bind(owner)
            .bind(ids)
            .bind(excluding)
            .fetch_all(&mut **tx)
            .await?
        {
            result.entry(row.order_id).or_default().push(row.allocation);
        }
    }
    Ok(result)
}

pub(super) fn calculate(
    layers: &[(String, u32)],
    length: Option<f64>,
    jobs: &[Allocation],
    selected: Option<&str>,
) -> Progress {
    let base = length.unwrap_or_default();
    let mut demand = BTreeMap::new();
    for layer in layers {
        *demand.entry(layer.clone()).or_insert(0.) += base;
    }
    let mut active = false;
    let mut covered = BTreeMap::<(String, u32), f64>::new();
    let mut ready = BTreeMap::<(String, u32), f64>::new();
    let mut pending = BTreeMap::new();
    // Reserve exact materials before distributing mixed CPP runs of the same
    // thickness. Each metre belongs to one layer, including on partial runs.
    let mut jobs = jobs.iter().collect::<Vec<_>>();
    jobs.sort_by_key(|job| (job.mixed, job.job_id));
    for job in &jobs {
        let mut reserved = job.planned.max(job.ready + job.wide);
        active |= reserved > 0.;
        let mut finished = job.ready;
        let mut wide = job.wide;
        let mut targets = demand
            .keys()
            .filter(|(id, micron)| {
                *micron == job.micron as u32
                    && (job.mixed || id.eq_ignore_ascii_case(&job.material))
            })
            .collect::<Vec<_>>();
        targets.sort_by_key(|(id, _)| !id.eq_ignore_ascii_case(&job.material));
        for layer in targets {
            let used = covered.entry(layer.clone()).or_default();
            let amount = reserved.min((demand[layer] - *used).max(0.));
            *used += amount;
            reserved -= amount;
            let output = finished.min(amount);
            *ready.entry(layer.clone()).or_default() += output;
            finished -= output;
            let in_cut = wide.min(amount - output);
            wide -= in_cut;
            if amount > output {
                let stage = pending.entry(layer.clone()).or_insert("queued");
                if in_cut > 0. {
                    *stage = "cutting";
                } else if job.running && *stage == "queued" {
                    *stage = "running";
                }
            }
        }
    }
    let mut complete = !demand.is_empty() && base > 0.;
    let mut remaining = BTreeMap::<u32, f64>::new();
    let mut partial_microns = std::collections::BTreeSet::new();
    for (layer, total) in &demand {
        complete &= ready.get(layer).copied().unwrap_or_default() + 1e-7 >= *total;
        if selected.is_some_and(|id| id != layer.0) {
            continue;
        }
        let left = total - covered.get(layer).copied().unwrap_or_default();
        if layer.1 > 0 && left > 1e-7 && left < *total {
            partial_microns.insert(layer.1);
        }
        // A mixed plan has one order entry per micron. Do not merge distinct
        // materials into a single film run.
        let value = remaining.entry(layer.1).or_default();
        *value = value.max(if left > 1e-7 { left } else { 0. });
    }
    // Identical films share a cutting budget. Consume each metre just once,
    // in specification order, showing finished metres before pending ones.
    let mut details = Vec::new();
    if base > 0. {
        for layer in layers {
            let finished = ready.entry(layer.clone()).or_default();
            let used = covered.entry(layer.clone()).or_default();
            let ready_m = finished.min(base);
            let allocated = used.min(base);
            *finished -= ready_m;
            *used -= allocated;
            let queued_m = (allocated - ready_m).max(0.);
            let remaining_m = (base - allocated).max(0.);
            let status = if ready_m + 1e-7 >= base {
                "ready"
            } else if ready_m > 0. {
                "partial"
            } else if queued_m > 0. {
                pending.get(layer).copied().unwrap_or("queued")
            } else {
                "free"
            };
            details.push(LayerProgress {
                status,
                ready_m,
                queued_m,
                remaining_m,
            });
        }
    }
    Progress {
        layers: details,
        phase: if complete {
            "ready"
        } else if active {
            "active"
        } else {
            "free"
        },
        remaining,
        partial_microns,
        last_job: jobs.iter().map(|j| j.job_id).max().unwrap_or_default(),
    }
}

#[cfg(test)]
pub(crate) async fn check_guided_progress(pool: &PgPool, ready: bool) {
    let mut tx = pool.begin().await.unwrap();
    let rows = allocations(&mut tx, "cut-master", &["zakaz-600"], None)
        .await
        .unwrap();
    let progress = calculate(
        &[("CUT-FILM".into(), 20)],
        Some(600.),
        &rows["zakaz-600"],
        None,
    );
    assert_eq!(progress.phase, if ready { "ready" } else { "active" });
    assert_eq!(progress.remaining[&20], 0.);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(material: &str, planned: f64, ready: f64, wide: f64) -> Allocation {
        Allocation {
            material: material.into(),
            micron: 20,
            mixed: false,
            planned,
            running: false,
            ready,
            wide,
            job_id: 1,
        }
    }

    #[test]
    fn order_progress_keeps_only_partially_allocated_microns_available_for_replanning() {
        let layers = [("pe".into(), 20), ("cpp".into(), 30)];
        let partial = [job("pe", 1200., 0., 0.)];
        let progress = calculate(&layers, Some(2000.), &partial, None);
        assert_eq!(progress.phase, "active");
        assert_eq!(progress.remaining[&20], 800.);
        assert_eq!(progress.partial_microns, [20].into());
        assert!(calculate(&layers, Some(2000.), &partial, Some("cpp")).partial_microns.is_empty());
        let full = [job("pe", 1200., 0., 0.), job("pe", 800., 0., 0.)];
        assert!(calculate(&layers, Some(2000.), &full, None).partial_microns.is_empty());
    }

    #[test]
    fn order_progress_counts_reserved_metres_once_and_requires_every_layer() {
        let layers = vec![("pe".to_owned(), 20), ("cpp".to_owned(), 20)];
        let plan = |jobs: &[Allocation], material| calculate(&layers, Some(10000.), jobs, material);
        let free = plan(&[], None);
        assert_eq!(free.phase, "free");
        assert_eq!(free.remaining[&20], 10000.);
        let partial = [job("pe", 7000., 4000., 1000.)];
        assert_eq!(plan(&partial, Some("pe")).remaining[&20], 3000.);
        assert_eq!(plan(&partial, Some("cpp")).remaining[&20], 10000.);
        assert_eq!(plan(&partial, None).phase, "active");
        let cutting = [job("pe", 0., 4000., 6000.), job("cpp", 0., 10000., 0.)];
        assert_eq!(plan(&cutting, None).remaining[&20], 0.);
        assert_eq!(plan(&cutting, None).phase, "active");
        let ready = [job("pe", 0., 10000., 0.), job("cpp", 0., 10000., 0.)];
        assert_eq!(plan(&ready, None).phase, "ready");
    }

    #[test]
    fn layer_progress_is_per_material_even_in_a_filtered_tab() {
        let layers = vec![("pe".into(), 20), ("cpp".into(), 20), ("pe".into(), 30)];
        let progress = calculate(
            &layers,
            Some(10000.),
            &[job("pe", 7000., 4000., 1000.), job("cpp", 0., 10000., 0.)],
            Some("cpp"),
        );
        let rows = progress.layers;
        assert_eq!(rows.len(), 3);
        assert_eq!(
            (rows[0].ready_m, rows[0].queued_m, rows[0].remaining_m),
            (4000., 3000., 3000.)
        );
        assert_eq!(rows[0].status, "partial");
        assert_eq!(rows[1].status, "ready");
        assert_eq!(rows[2].status, "free");
        assert_eq!(rows[2].remaining_m, 10000.);
        assert_eq!(progress.remaining[&20], 0.);
    }

    #[test]
    fn repeated_layers_never_duplicate_a_roll_or_reservation() {
        let layers = vec![("pe".into(), 20); 2];
        let rows = calculate(&layers, Some(100.), &[job("pe", 160., 120., 30.)], None).layers;
        assert_eq!(
            (rows[0].ready_m, rows[0].queued_m, rows[0].remaining_m),
            (100., 0., 0.)
        );
        assert_eq!(
            (rows[1].ready_m, rows[1].queued_m, rows[1].remaining_m),
            (20., 40., 40.)
        );
        let wide = calculate(&layers, Some(100.), &[job("pe", 0., 0., 100.)], None);
        assert_eq!(wide.layers[0].status, "cutting");
        assert_eq!(wide.layers[1].status, "free");
        assert!(calculate(&layers, None, &[], None).layers.is_empty());
    }

    #[test]
    fn order_progress_cancel_and_mixed_cut_do_not_hide_unfinished_work() {
        let layers = vec![("pe".to_owned(), 20), ("pe".to_owned(), 30)];
        let cancelled = job("pe", 0., 0., 0.);
        let free = calculate(&layers, Some(100.), &[cancelled], None);
        assert_eq!(free.phase, "free");
        assert_eq!(free.remaining[&20], 100.);
        let mut mixed = job("cpp", 0., 70., 0.);
        mixed.mixed = true;
        let partial = calculate(&layers, Some(100.), &[mixed], Some("pe"));
        assert_eq!(partial.phase, "active");
        assert_eq!(partial.remaining[&20], 30.);
        assert_eq!(partial.remaining[&30], 100.);
    }
}
