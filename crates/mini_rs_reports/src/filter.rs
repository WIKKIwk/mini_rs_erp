use super::*;

#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Criteria {
    pub family: Option<String>,
    pub machines: BTreeSet<String>,
    pub statuses: BTreeSet<String>,
    pub workers: BTreeSet<String>,
}
impl Criteria {
    pub fn valid(&self) -> bool {
        self.machines.len() <= 500
            && self.workers.len() <= 1000
            && self
                .machines
                .iter()
                .chain(&self.workers)
                .all(|x| !x.trim().is_empty() && x.len() <= 256)
            && self.family.as_deref().is_none_or(|x| {
                matches!(
                    x,
                    "pechat" | "laminatsiya" | "rezka" | "paket" | "kley" | "other"
                )
            })
            && self.statuses.iter().all(|x| {
                matches!(
                    x.as_str(),
                    "running" | "paused" | "frozen" | "completed" | "pending"
                )
            })
    }
    fn stage_filter(&self) -> bool {
        self.family.is_some() || !self.machines.is_empty() || !self.statuses.is_empty()
    }
    fn accepts(&self, r: &V) -> bool {
        self.workers.is_empty() || self.workers.contains(s(r, "worker"))
    }
}

pub struct Machine {
    pub id: String,
    pub name: String,
    pub family: String,
}
pub type Key = (String, String, String);
pub fn key(r: &V) -> Key {
    (
        s(r, "oid").into(),
        s(r, "machine").into(),
        s(r, "node").into(),
    )
}
fn status(r: &V) -> &'static str {
    match s(r, "state") {
        "in_progress" | "running" | "active" => "running",
        "paused" | "roll_detached" => "paused",
        "frozen" => "frozen",
        "completed" => "completed",
        _ => "pending",
    }
}
const SOURCES: [&str; 11] = [
    "batches",
    "events",
    "leftovers",
    "plates",
    "history",
    "materials",
    "paint",
    "sessions",
    "pallets",
    "waste_bins",
    "scans",
];
fn participant(kind: &str, r: &V) -> bool {
    !matches!(kind, "events" | "paint" | "waste_bins" | "sessions")
        || s(r, "role").is_empty()
        || operator(r)
}

#[derive(Default)]
pub struct Scope<'a> {
    pub records: HashMap<&'static str, Vec<&'a V>>,
    pub orders: HashSet<&'a str>,
    pub stages: HashSet<Key>,
}
impl<'a> Scope<'a> {
    pub fn get(&self, k: &str) -> &[&'a V] {
        self.records.get(k).map(Vec::as_slice).unwrap_or_default()
    }
    fn add(&mut self, name: &'static str, r: &'a V, k: Key) {
        self.records.entry(name).or_default().push(r);
        self.orders.insert(s(r, "oid"));
        self.stages.insert(k);
    }
}

pub struct Report<'a> {
    pub raw: &'a V,
    pub catalog: HashMap<String, Machine>,
    pub stages: IndexMap<Key, V>,
    pub orders: IndexMap<&'a str, &'a V>,
    pub workers: IndexMap<&'a str, &'a str>,
    pub all: Scope<'a>,
    pub individuals: HashMap<&'a str, Scope<'a>>,
    pub requested: usize,
    pub products: HashMap<&'a str, Vec<&'a V>>,
    pub starts: HashMap<(&'a str, &'a str), chrono::NaiveDateTime>,
    pub neighbors: HashMap<(String, String), String>,
}
pub fn matching_ids(mut data: V, catalog: Vec<Machine>, conditions: &[Criteria]) -> Vec<String> {
    Report::new(&mut data, catalog, conditions, false)
        .orders
        .keys()
        .map(|k| k.to_string())
        .collect()
}
impl<'a> Report<'a> {
    pub fn machine<'b>(&'b self, id: &'b str) -> &'b str {
        self.catalog.get(id).map_or(id, |a| a.name.as_str())
    }
    pub fn family(&self, id: &str) -> Option<&str> {
        self.catalog
            .get(id)
            .map(|a| a.family.as_str())
            .filter(|f| !f.is_empty())
    }
    pub fn new(
        data: &'a mut V,
        catalog: Vec<Machine>,
        conditions: &[Criteria],
        export: bool,
    ) -> Self {
        let mut machines: HashMap<_, _> = catalog.into_iter().map(|a| (a.id.clone(), a)).collect();
        let mut stages: IndexMap<Key, V> = IndexMap::new();
        // A repeated apparatus cannot disambiguate legacy records without node IDs.
        let mut unique: HashMap<(String, String), Option<String>> = HashMap::new();
        for o in rows(data, "orders") {
            let id = s(o, "oid");
            for r in rows(o, "stages") {
                let m = s(r, "machine");
                let n = s(r, "node");
                machines.entry(m.into()).or_insert_with(|| Machine {
                    id: m.into(),
                    name: s(r, "title").into(),
                    family: String::new(),
                });
                if !n.is_empty() {
                    unique
                        .entry((id.into(), m.into()))
                        .and_modify(|x| *x = None)
                        .or_insert_with(|| Some(n.into()));
                }
                let mut stage = r.clone();
                stage["oid"] = id.into();
                stages.insert(key(&stage), stage);
            }
        }
        for kind in ["states", "batches", "events"] {
            if let Some(list) = data.get_mut(kind).and_then(V::as_array_mut) {
                for r in list {
                    if !participant(kind, r) {
                        continue;
                    }
                    let (id, m, n) = key(r);
                    if n.is_empty()
                        && let Some(Some(node)) = unique.get(&(id, m))
                    {
                        r["node"] = node.clone().into()
                    }
                    let stage = stages.entry(key(r)).or_insert_with(
                        || json!({"oid":r["oid"],"machine":r["machine"],"node":r["node"]}),
                    );
                    if kind == "states" {
                        stage["state"] = r["state"].clone();
                        stage["at_time"] = r["at_time"].clone();
                    }
                }
            }
        }
        let mut routes: HashMap<&str, Vec<(&Key, &V)>> = HashMap::new();
        // Resolve alternatives before machine/worker filters can hide the peer
        // that performed the work. Group IDs are local to one order's map.
        let mut started_groups = HashSet::new();
        for (k, v) in &stages {
            routes.entry(&k.0).or_default().push((k, v));
            let group = s(v, "alternative_group_id");
            if !group.is_empty() && status(v) != "pending" {
                started_groups.insert((k.0.as_str(), group));
            }
        }
        let requested: HashSet<&str> = conditions
            .iter()
            .flat_map(|c| c.workers.iter().map(String::as_str))
            .collect();
        let mut work: HashMap<&str, HashSet<(&str, &str, &str)>> = HashMap::new();
        if !requested.is_empty() {
            for name in SOURCES {
                for r in rows(data, name) {
                    if requested.contains(s(r, "worker")) && participant(name, r) {
                        work.entry(s(r, "oid")).or_default().insert((
                            s(r, "machine"),
                            s(r, "node"),
                            s(r, "worker"),
                        ));
                    }
                }
            }
        }
        let mut orders = IndexMap::new();
        let mut matched: HashMap<Key, Vec<&Criteria>> = HashMap::new();
        let mut by_machine: HashMap<(String, String), Vec<&Criteria>> = HashMap::new();
        'orders: for o in rows(data, "orders") {
            let id = s(o, "oid");
            for c in conditions {
                let worked = |stage: Option<&Key>| {
                    c.workers.is_empty()
                        || work.get(id).is_some_and(|ws| {
                            ws.iter().any(|&(m, n, w)| {
                                c.workers.contains(w)
                                    && stage.is_none_or(|k| k.1 == m && (n.is_empty() || k.2 == n))
                            })
                        })
                };
                if !c.stage_filter() {
                    if !worked(None) {
                        continue 'orders;
                    }
                    continue;
                }
                let mut any = false;
                for &(k, r) in routes.get(id).into_iter().flatten() {
                    if c.family
                        .as_ref()
                        .is_some_and(|f| machines.get(&k.1).is_none_or(|a| a.family != *f))
                        || !c.machines.is_empty() && !c.machines.contains(&k.1)
                        || !worked(Some(k))
                    {
                        continue;
                    }
                    if !c.statuses.is_empty() {
                        let state = status(r);
                        let unused_peer = state == "pending"
                            && started_groups.contains(&(id, s(r, "alternative_group_id")));
                        if unused_peer || !c.statuses.contains(state) {
                            continue;
                        }
                    }
                    any = true;
                    matched.entry(k.clone()).or_default().push(c);
                    by_machine
                        .entry((k.0.clone(), k.1.clone()))
                        .or_default()
                        .push(c);
                }
                if !any {
                    continue 'orders;
                }
            }
            orders.insert(id, o);
        }
        // Shared lookups are constant across the combined and per-worker files.
        let mut products: HashMap<_, Vec<_>> = HashMap::new();
        let mut starts = HashMap::new();
        let mut neighbors = HashMap::new();
        if export {
            for p in rows(data, "products") {
                products.entry(s(p, "oid")).or_default().push(p)
            }
            for e in rows(data, "events") {
                if e["state"] == "in_progress"
                    && let Some(at) = tables::stamp(&e["since"])
                {
                    starts
                        .entry((s(e, "oid"), s(e, "node")))
                        .and_modify(|v: &mut chrono::NaiveDateTime| *v = (*v).min(at))
                        .or_insert(at);
                }
            }
            for k in stages.keys() {
                neighbors.insert((k.0.clone(), k.2.clone()), k.1.clone());
            }
        }
        let mut report = Self {
            raw: data,
            products,
            starts,
            neighbors,
            catalog: machines,
            orders,
            stages,
            workers: IndexMap::new(),
            all: Scope::default(),
            individuals: HashMap::new(),
            requested: requested.len(),
        };
        if !export {
            return report;
        }
        let filtered = conditions
            .iter()
            .any(|c| c.stage_filter() || !c.workers.is_empty());
        for name in SOURCES {
            for r in rows(data, name) {
                let worker = s(r, "worker");
                if !report.orders.contains_key(s(r, "oid"))
                    || !requested.is_empty() && !requested.contains(worker)
                {
                    continue;
                }
                let k = key(r);
                if filtered
                    && !conditions
                        .iter()
                        .any(|c| !c.stage_filter() && !c.workers.is_empty() && c.accepts(r))
                {
                    let choices = if k.2.is_empty() {
                        by_machine.get(&(k.0.clone(), k.1.clone()))
                    } else {
                        matched.get(&k)
                    };
                    if !choices.is_some_and(|list| list.iter().any(|c| c.accepts(r))) {
                        continue;
                    }
                }
                if !worker.is_empty() && participant(name, r) {
                    let person = s(
                        r,
                        if r.get("producer").is_some() {
                            "producer"
                        } else {
                            "person"
                        },
                    );
                    report
                        .workers
                        .entry(worker)
                        .or_insert(if person.is_empty() { worker } else { person });
                    report
                        .individuals
                        .entry(worker)
                        .or_default()
                        .add(name, r, k.clone());
                }
                report.all.add(name, r, k);
            }
        }
        report
    }
}
