use super::*;
use crate::{
    filter::{Key, Report, Scope, key},
    layout::{SHEETS, label},
};
use chrono::{DateTime, Duration, NaiveDateTime};

pub struct Sheet {
    pub title: &'static str,
    pub columns: Vec<&'static str>,
    pub body: Vec<Vec<V>>,
}
macro_rules! row { ($($x:expr),* $(,)?) => {vec![$(json!($x)),*]}; }
#[path = "tables_details.rs"]
mod detail;
use detail::details;
fn number(v: &V) -> Option<f64> {
    v.as_f64()
        .or_else(|| v.as_str()?.parse().ok())
        .filter(|x| x.is_finite())
}
fn round(n: f64) -> f64 {
    (n * 1e6).round() / 1e6
}
fn total(list: &[&V], k: &str) -> Option<f64> {
    list.iter()
        .map(|b| number(&b[k]))
        .sum::<Option<f64>>()
        .map(round)
}
fn missing(list: &[&V], k: &str) -> usize {
    list.iter().filter(|b| number(&b[k]).is_none()).count()
}
fn known(list: &[&V], k: &str) -> Option<f64> {
    let mut values = list.iter().filter_map(|b| number(&b[k])).peekable();
    if !list.is_empty() && values.peek().is_none() {
        None
    } else {
        Some(round(values.sum()))
    }
}
const SPLIT_WASTE: [(&str, &str); 2] = [("clean_kg", "Toza atxot"), ("film_kg", "Plyonka atxot")];

fn split_kg(list: &[&V], kind: &str) -> Option<f64> {
    list.iter().filter_map(|r| number(&r["waste_split"][kind]))
        .reduce(|a, b| a + b).map(round)
}

fn waste(list: &[&V]) -> String {
    let mut sums = IndexMap::new();
    for r in list {
        if let Some(n) = number(&r["waste"]) {
            *sums.entry(s(r, "unit")).or_insert(0.) += n
        }
    }
    sums.into_iter()
        .map(|(u, n)| format!("{:?} {u}", round(n)).trim().to_owned())
        .chain(SPLIT_WASTE.into_iter().filter_map(|(kind, name)| {
            split_kg(list, kind).map(|kg| format!("{name} {kg} kg"))
        }))
        .collect::<Vec<_>>()
        .join(", ")
}
pub(super) fn stamp(v: &V) -> Option<NaiveDateTime> {
    DateTime::parse_from_rfc3339(v.as_str()?)
        .ok()?
        .naive_utc()
        .checked_add_signed(Duration::hours(5))
}
fn local(v: &V) -> String {
    stamp(v)
        .map(|d| d.format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_default()
}
fn day(v: &V) -> String {
    stamp(v).map(|d| d.date().to_string()).unwrap_or_default()
}
fn flag(v: &V) -> Option<&'static str> {
    v.as_bool().map(|b| if b { "Ha" } else { "Yo‘q" })
}
fn ratio(done: Option<f64>, plan: Option<f64>) -> Option<f64> {
    Some(round(100. * done? / plan.filter(|x| *x > 0.)?))
}
#[derive(Default)]
struct Stats<'a> {
    output: Vec<&'a V>,
    people: HashSet<&'a str>,
    orders: HashSet<&'a str>,
    active: i64,
    paused: i64,
    frozen: i64,
    pauses: usize,
    detached: usize,
    detach_seconds: i64,
    person: &'a str,
    role: &'a str,
}
impl<'a> Stats<'a> {
    fn add(&mut self, r: &'a V, batch: bool) {
        self.orders.insert(s(r, "oid"));
        if !s(r, "worker").is_empty() && (batch || operator(r)) {
            self.people.insert(s(r, "worker"));
        }
        self.person = s(r, "person");
        self.role = label(s(r, "role"));
        if batch {
            self.output.push(r)
        }
    }
    fn interval(&mut self, r: &'a V, secs: i64, first: bool) {
        self.add(r, false);
        let count = first && r["carried"] != true;
        match s(r, "state") {
            "in_progress" => self.active += secs,
            "frozen" => self.frozen += secs,
            "paused" if r["action"] == "detach_roll" => {
                self.detach_seconds += secs;
                self.detached += usize::from(count)
            }
            "paused" => {
                self.paused += secs;
                self.pauses += usize::from(count && r["action"] == "pause")
            }
            _ => {}
        }
    }
    fn rate(&self, n: Option<f64>) -> Option<f64> {
        n.filter(|_| self.active > 0)
            .map(|v| round(v * 3600. / self.active as f64))
    }
    fn metrics(&self) -> Vec<V> {
        let m = total(&self.output, "meters");
        row![
            self.output.len(),
            m,
            total(&self.output, "net"),
            waste(&self.output),
            round(self.active as f64 / 3600.),
            self.pauses,
            round(self.paused as f64 / 60.),
            round(self.frozen as f64 / 60.),
            self.rate(m),
            self.detached,
            round(self.detach_seconds as f64 / 60.)
        ]
    }
}
fn daily_key(r: &V, day: String) -> (String, String, Key) {
    (day, s(r, "worker").to_string(), key(r))
}

pub fn build(report: &Report, worker: Option<&str>, period: &str, filters: &str) -> [Sheet; 18] {
    let mut sheets = SHEETS.map(|(title, cols)| Sheet {
        title,
        columns: cols.split('|').collect(),
        body: vec![],
    });
    let scope = worker.map_or(&report.all, |w| &report.individuals[w]);
    let personal = worker.is_some() || report.requested > 0;
    let orders: Vec<_> = report
        .orders
        .values()
        .copied()
        .filter(|o| !personal || scope.orders.contains(s(o, "oid")))
        .collect();
    let batches = scope.get("batches");
    let split = batches.iter().chain(scope.get("leftovers")).any(|r| r["waste_split"].is_object());
    if split {
        for id in [6, 8, 10] {
            sheets[id].columns.extend(["Toza atxot, kg", "Plyonka atxot, kg"]);
        }
    }
    let events = scope.get("events");
    let mut machines: IndexMap<&str, Stats> = IndexMap::new();
    let mut daily: IndexMap<_, Stats> = IndexMap::new();
    let mut processed: HashMap<&str, Vec<&V>> = HashMap::new();
    let mut finals: IndexMap<&str, Vec<&V>> = IndexMap::new();
    for &b in batches {
        let id = s(b, "oid");
        processed.entry(id).or_default().push(b);
        if report
            .stages
            .get(&key(b))
            .is_some_and(|v| v["final"] == true)
        {
            finals.entry(id).or_default().push(b)
        }
        machines.entry(s(b, "machine")).or_default().add(b, true);
        daily
            .entry(daily_key(b, day(&b["finished"])))
            .or_default()
            .add(b, true);
    }
    for &e in events {
        if !matches!(s(e, "state"), "in_progress" | "paused" | "frozen") {
            continue;
        }
        let (Some(mut start), Some(end)) = (stamp(&e["since"]), stamp(&e["until"])) else {
            continue;
        };
        machines
            .entry(s(e, "machine"))
            .or_default()
            .interval(e, (end - start).num_seconds(), true);
        if !operator(e) {
            continue;
        }
        let mut first = true;
        loop {
            let stop = end.min(
                start
                    .date()
                    .succ_opt()
                    .unwrap()
                    .and_hms_opt(0, 0, 0)
                    .unwrap(),
            );
            daily
                .entry(daily_key(e, start.date().to_string()))
                .or_default()
                .interval(e, (stop - start).num_seconds(), first);
            if stop >= end {
                break;
            }
            start = stop;
            first = false;
        }
    }
    let finished: Vec<_> = finals.values().flatten().copied().collect();
    let plan = total(&orders, "kg");
    let ready = total(&finished, "net");
    let target = worker.map_or("Umumiy", |w| report.workers[w]);
    let summary = &mut sheets[0].body;
    summary.push(row!["Hisobot", target, "ACCORD  /  Ishlab chiqarish"]);
    summary.push(row!["Davr", period, "Toshkent vaqti (UTC+5)"]);
    summary.push(row![
        "Tayyorladi",
        report.raw["author"],
        local(&report.raw["generated"])
    ]);
    summary.push(row!["Filtr", filters, "Bosqich holati davr oxiriga"]);
    summary.push(row!["Buyurtmalar", orders.len(), "Davrga mos"]);
    summary.push(row![
        "Ishchilar",
        if worker.is_some() {
            1
        } else {
            report.workers.len()
        },
        "Ijrochi bo‘yicha"
    ]);
    summary.push(row!["Apparatlar", machines.len(), "Faoliyat qayd etilgan"]);
    summary.push(row![
        "Rulonlar",
        batches.len(),
        "Barcha tanlangan bosqichlar"
    ]);
    summary.push(row![
        "Ishlov, metr",
        total(batches, "meters"),
        "Bosqichlar yig‘indisi"
    ]);
    summary.push(row![
        "Ishlov, netto kg",
        total(batches, "net"),
        "Bosqichlar yig‘indisi"
    ]);
    summary.push(row![
        "Tayyor mahsulot, metr",
        total(&finished, "meters"),
        "Oxirgi bosqich"
    ]);
    summary.push(row!["Tayyor mahsulot, kg", ready, "Oxirgi bosqich"]);
    summary.push(row!["Reja, kg", plan, "Buyurtmalar bo‘yicha"]);
    summary.push(row![
        "Bajarilish, %",
        ratio(ready, plan),
        "Davrda tayyorlangan / buyurtmalar rejasi"
    ]);
    summary.push(row!["Chiqindi", waste(batches), "Rulonlarga yozilgan"]);
    summary.push(row![
        "O‘lchov yetishmaydi",
        batches
            .iter()
            .filter(|b| b["net"].is_null() || b["meters"].is_null())
            .count(),
        "Shu ko‘rsatkich jami hisoblanmaydi"
    ]);
    summary.push(row![
        "Vaqt",
        "Navbat tarixi",
        "Buyurtma va bosqichlar bo‘yicha faol vaqt yig‘indisi. Parallel ishlar alohida hisoblanadi."
    ]);
    summary.push(row![
        "Belgilar",
        "Bo‘sh yoki —",
        "Ma’lumot mavjud emas. Nol o‘lchangan qiymat bo‘lishi mumkin."
    ]);
    summary.push(row![
        "Ishchi va vaqt",
        "Holatni boshlagan ijrochi",
        "Rulon uni ishlab chiqargan ishchiga yoziladi. Holat vaqti tabel emas."
    ]);
    summary.push(row![
        "Tahlil",
        "Kunlik tahlil",
        "Sana, ishchi, buyurtma, apparat va bosqich bo‘yicha. Rulon tugagan kuni hisoblanadi."
    ]);
    summary.push(row!["Manbalar","Rulon manbalari","Bir rulonga bir nechta manba bog‘lanishi mumkin. Miqdorlarni faqat Rulonlar jadvalidan jamlang."]);
    summary.push(row![
        "Chiqindi",
        "Alohida manbalar",
        "Rulon, qoldiq hisoboti va chiqindi qutisi miqdorlarini o‘zaro qo‘shmang."
    ]);
    summary.push(row![
        "Nazorat",
        "Ma’lumot sifati",
        "To‘liqlik va moslik tekshiruvlari oxirgi jadvalda."
    ]);
    for (id, stats) in &machines {
        summary.push(row![
            "Ishlov, metr",
            total(&stats.output, "meters"),
            report.machine(id)
        ]);
    }
    for o in orders {
        let id = s(o, "oid");
        let plan = number(&o["kg"]);
        let done = total(finals.get(id).map_or(&[], Vec::as_slice), "net");
        let all = processed.get(id).map_or(&[][..], Vec::as_slice);
        sheets[1].body.push(row![
            s(o, "number"),
            o["customer"],
            o["product"],
            o["item"],
            local(&o["created"]),
            label(s(o, "status")),
            plan,
            o["width"],
            o["rolls"],
            total(all, "meters"),
            total(all, "net"),
            done,
            ratio(done, plan),
            plan.zip(done).map(|(p, d)| round(p - d)),
            id,
            o["code"],
            o["lifecycle"],
            o["flow_status"],
            o["stock_status"],
            local(&o["completed"]),
            local(&o["closed_at"]),
            o["completion_outcome"]
        ]);
        for p in report
            .products
            .get(id)
            .map_or(std::slice::from_ref(&o), Vec::as_slice)
        {
            let layers = rows(p, "layers")
                .iter()
                .map(|x| format!("{} · {} µm", display(&x["material"]), display(&x["micron"])))
                .collect::<Vec<_>>()
                .join(" / ");
            sheets[2].body.push(row![
                s(o, "number"),
                p["item"],
                p["product"],
                p["material"],
                layers,
                p["color"],
                o["method"],
                number(&o["cylinder"]),
                number(&o["frames"]),
                o["frame_size"],
                number(&o["allowance"]),
                number(&o["waste_percent"]),
                o["side"],
                p["note"],
                id
            ]);
        }
    }
    for ((date, id, k), stats) in &daily {
        let o = report.orders[k.0.as_str()];
        let mut row = row![
            date,
            stats.person,
            stats.role,
            o["number"],
            report.machine(&k.1)
        ];
        row.extend(stats.metrics());
        row.extend(row![k.2, id, k.0, k.1]);
        sheets[3].body.push(row);
    }
    for (id, stats) in &machines {
        let mut row = row![
            report.machine(id),
            report.family(id),
            stats.orders.len(),
            stats.people.len()
        ];
        row.extend(stats.metrics());
        row.push(json!(id));
        sheets[4].body.push(row);
    }
    daily.sort_by(|a, _, b, _| a.0.cmp(&b.0));
    let mut count = 0;
    for ((date, id, k), stats) in daily {
        let o = report.orders[k.0.as_str()];
        let last = &report.stages[&k]["final"];
        let list = &stats.output;
        count += list.len();
        let m = total(list, "meters");
        let kg = total(list, "net");
        let waste: Vec<_> = list
            .iter()
            .copied()
            .filter(|r| s(r, "unit").eq_ignore_ascii_case("kg") && !r["waste"].is_null())
            .collect();
        let mut row = row![
            date,
            id,
            stats.person,
            stats.role,
            k.1,
            report.machine(&k.1),
            report.family(&k.1),
            k.0,
            o["number"],
            o["customer"],
            o["product"],
            o["item"],
            k.2,
            flag(last),
            list.len(),
            m,
            total(list, "gross"),
            total(list, "tare"),
            kg,
            if last == true { m } else { None },
            if last == true { kg } else { None },
            known(list, "meters"),
            known(list, "net"),
            missing(list, "meters"),
            missing(list, "net"),
            if waste.is_empty() {
                None
            } else {
                total(&waste, "waste")
            },
            stats.active,
            stats.pauses,
            stats.paused,
            stats.detached,
            stats.detach_seconds,
            stats.frozen,
            stats.rate(m),
            stats.rate(kg),
            list.first().map(|x| local(&x["finished"])),
            list.last().map(|x| local(&x["finished"]))
        ];
        if split {
            row.extend(SPLIT_WASTE.map(|(kind, _)| json!(split_kg(list, kind))));
        }
        sheets[10].body.push(row);
    }
    route(report, scope, personal, &mut sheets[5].body);
    details(report, scope, &mut sheets, count, split);
    sheets
}

fn route(report: &Report, scope: &Scope, personal: bool, out: &mut Vec<Vec<V>>) {
    for (k, r) in &report.stages {
        let Some(o) = report.orders.get(k.0.as_str()) else {
            continue;
        };
        if personal && !scope.stages.contains(k) {
            continue;
        }
        let neighbors = |field| {
            rows(r, field)
                .iter()
                .filter_map(V::as_str)
                .map(|n| {
                    report
                        .neighbors
                        .get(&(k.0.clone(), n.to_owned()))
                        .map_or(n, |id| report.machine(id))
                })
                .collect::<Vec<_>>()
                .join(", ")
        };
        let next = rows(r, "next")
            .iter()
            .filter_map(|n| report.starts.get(&(k.0.as_str(), n.as_str()?)))
            .min();
        let wait = stamp(&r["at_time"])
            .zip(next)
            .filter(|(at, t)| r["state"] == "completed" && **t >= *at)
            .map(|(at, t)| round((*t - at).num_seconds() as f64 / 60.));
        let mut row = row![
            s(o, "number"),
            report.machine(&k.1),
            k.2,
            label(r["state"].as_str().unwrap_or("pending")),
            neighbors("previous"),
            neighbors("next"),
            wait,
            "Marshrut",
            V::Null,
            local(&r["at_time"]),
            V::Null,
            V::Null,
            V::Null,
            k.0,
            k.1
        ];
        row.resize(21, V::Null);
        out.push(row);
    }
    for e in scope.get("events") {
        let mins = stamp(&e["until"])
            .zip(stamp(&e["since"]))
            .map(|(end, start)| round((end - start).num_seconds() as f64 / 60.));
        out.push(row![
            s(report.orders[s(e, "oid")], "number"),
            report.machine(s(e, "machine")),
            e["node"],
            label(s(e, "state")),
            V::Null,
            V::Null,
            V::Null,
            if e["carried"] == true {
                "Davrdan oldin"
            } else {
                label(s(e, "action"))
            },
            e["person"],
            local(&e["since"]),
            local(&e["until"]),
            mins,
            e["note"],
            e["oid"],
            e["machine"],
            e["worker"],
            e["role"],
            e["event_id"],
            e["from_state"],
            e["action"],
            local(&e["at_time"])
        ]);
    }
}
