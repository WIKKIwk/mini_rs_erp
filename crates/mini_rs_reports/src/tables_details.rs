use super::*;

fn snapshot(v: &V) -> V {
    if let Some(t) = v.as_str() {
        serde_json::from_str(t).unwrap_or_default()
    } else {
        v.clone()
    }
}
pub(super) fn details(
    report: &Report,
    scope: &Scope,
    sheets: &mut [Sheet; 18],
    daily_count: usize,
    split: bool,
) {
    let no = |r: &V| s(report.orders[s(r, "oid")], "number");
    let batches = scope.get("batches");
    let mut unknown = 0;
    for b in batches {
        let stage = &report.stages[&key(b)]["final"];
        if stage.is_null() {
            unknown += 1;
        }
        let end = local(&b["finished"]);
        let mut row = row![
            no(b),
            report.machine(s(b, "machine")),
            b["person"],
            b["batch"],
            b["item"],
            local(&b["started"]),
            end,
            b["meters"],
            b["gross"],
            b["tare"],
            b["net"],
            b["diameter"],
            b["frames"],
            b["plate"],
            label(s(b, "wip")),
            b["location"],
            report.machine(s(b, "current_machine")),
            report.machine(s(b, "destination")),
            b["parent"],
            b["session"],
            b["qr"],
            b["note"],
            b["oid"],
            b["machine"],
            b["node"],
            b["worker"],
            b["role"],
            b["item_name"],
            b["action"],
            b["status"],
            b["revision"],
            flag(&b["with_tare"]),
            b["timing"],
            flag(stage),
            rows(b, "inputs").len(),
            b["waste"],
            b["unit"]
        ];
        if split {
            row.extend(SPLIT_WASTE.map(|(kind, _)| b["waste_split"][kind].clone()));
        }
        sheets[6].body.push(row);
        for link in rows(b, "inputs") {
            sheets[11].body.push(row![
                no(b),
                b["batch"],
                link["input_batch_id"],
                link["sequence_no"],
                link["source_kind"],
                link["source_apparatus"],
                link["input_qr_payload"],
                b["session"],
                b["oid"],
                b["machine"],
                b["node"],
                b["worker"],
                end
            ]);
        }
    }
    let mut used = IndexMap::new();
    for kind in ["materials", "paint", "plates"] {
        for r in scope.get(kind) {
            let mut row = row![
                no(r),
                report.machine(s(r, "machine")),
                r["person"],
                local(&r["at_time"])
            ];
            let date = day(&r["at_time"]);
            match kind {
                "materials" => {
                    let qty = number(&r["delta"])
                        .filter(|_| {
                            matches!(s(r, "kind"), "consumption_posted" | "consumption_reversed")
                        })
                        .map(|x| -x);
                    if let Some(n) = qty {
                        *used.entry(s(r, "unit")).or_insert(0.) += n;
                    }
                    row.extend(row![
                        label(s(r, "kind")),
                        r["warehouse"],
                        r["item"],
                        r["name"],
                        r["barcode"],
                        r["delta"],
                        r["unit"],
                        r["status"]
                    ]);
                    row.resize(23, V::Null);
                    row.extend(row![
                        r["owner"],
                        r["oid"],
                        r["machine"],
                        r["worker"],
                        r["event_id"],
                        r["kind"],
                        r["previous"],
                        r["source_type"],
                        r["source_id"],
                        qty,
                        date,
                        r["role"],
                        r["owner_role"],
                        r["producer"]
                    ]);
                }
                "paint" => {
                    row.push("Bo‘yoq, kg".into());
                    row.resize(11, V::Null);
                    row.extend(row![
                        r["status"],
                        r["rasxot_mix_total"],
                        r["astatka_mix_total"],
                        r["rasxot_alcohol"],
                        r["astatka_alcohol"],
                        r["final_used_alcohol"],
                        r["rasxot_pure_paint"],
                        r["astatka_pure_paint"],
                        r["final_used_paint"]
                    ]);
                    row.resize(24, V::Null);
                    row.extend(row![r["oid"], r["machine"], r["worker"], r["id"], "paint"]);
                    row.resize(33, V::Null);
                    row.extend(row![date, r["role"], V::Null, r["person"]]);
                }
                _ => {
                    row.push("Qolip".into());
                    row.resize(20, V::Null);
                    row.extend(row![
                        r["code"],
                        r["meters"],
                        r["batch"],
                        V::Null,
                        r["oid"],
                        r["machine"],
                        r["worker"],
                        r["cycle_id"],
                        "plate"
                    ]);
                    row.resize(33, V::Null);
                    row.extend(row![date, V::Null, V::Null, r["person"]]);
                }
            }
            sheets[7].body.push(row);
        }
    }
    for r in batches.iter().chain(scope.get("leftovers")) {
        if r["kind"].is_null() && !r["waste_split"].is_object()
            && s(r, "issues").is_empty()
            && [
                "waste",
                "printing",
                "laminate",
                "edge",
                "ink",
                "film_left",
                "printed_left",
            ]
            .iter()
            .all(|k| number(&r[*k]).unwrap_or_default() == 0.)
        {
            continue;
        }
        let mut row = row![
            no(r),
            report.machine(s(r, "machine")),
            r["person"],
            local(
                &r[if r["finished"].is_null() {
                    "at_time"
                } else {
                    "finished"
                }]
            ),
            r[if r["batch"].is_null() {
                "kind"
            } else {
                "batch"
            }],
            r["printing"],
            r["laminate"],
            r["edge"],
            r["waste"],
            r["unit"],
            r["printed_left"],
            r["film_left"],
            r["ink"],
            r["issues"],
            r["note"],
            r["oid"],
            r["machine"],
            r["worker"],
            r["report_id"],
            local(&r["started"])
        ];
        if split {
            row.extend(SPLIT_WASTE.map(|(kind, _)| r["waste_split"][kind].clone()));
        }
        sheets[8].body.push(row);
    }
    let history = scope.get("history");
    for h in history {
        let time = local(&h["at_time"]);
        sheets[9].body.push(row![
            no(h),
            time,
            h["kind"],
            report.machine(s(h, "machine")),
            h["producer"],
            h["batch"],
            h["pallet"],
            h["warehouse"],
            h["item"],
            h["qty"],
            h["unit"],
            h["person"],
            h["old_value"],
            h["new_value"],
            h["reason"],
            h["oid"],
            h["machine"],
            h["node"],
            h["worker"],
            h["event_id"],
            h["stock_id"]
        ]);
        if h["kind"] == "Tuzatish" {
            let (a, b) = (snapshot(&h["old_value"]), snapshot(&h["new_value"]));
            let keys: BTreeSet<_> = [&a, &b]
                .into_iter()
                .filter_map(V::as_object)
                .flat_map(|m| m.keys())
                .collect();
            for k in keys {
                if k == "payload_json" || a[k] == b[k] {
                    continue;
                }
                let diff = b[k]
                    .as_f64()
                    .zip(a[k].as_f64())
                    .map(|(new, old)| round(new - old));
                sheets[16].body.push(row![
                    no(h),
                    h["batch"],
                    time,
                    k,
                    a[k],
                    b[k],
                    diff,
                    h["person"],
                    h["reason"],
                    h["event_id"],
                    h["oid"],
                    h["worker"]
                ]);
            }
        }
    }
    for r in scope.get("sessions") {
        sheets[12].body.push(row![
            no(r),
            r["session"],
            report.machine(s(r, "machine")),
            r["person"],
            r["role"],
            label(s(r, "status")),
            local(&r["started"]),
            local(&r["updated"]),
            r["last_action"],
            flag(&r["no_output"]),
            r["note"],
            r["issue"],
            r["oid"],
            r["machine"],
            r["node"],
            r["worker"]
        ]);
    }
    for r in scope.get("pallets") {
        sheets[13].body.push(row![
            no(r),
            local(&r["at_time"]),
            r["kind"],
            r["pallet"],
            r["location"],
            r["batch"],
            report.machine(s(r, "machine")),
            r["producer"],
            r["person"],
            r["oid"],
            r["machine"],
            r["node"],
            r["worker"],
            r["paddon_id"],
            r["movement_id"]
        ]);
    }
    let bins = scope.get("waste_bins");
    for r in bins {
        sheets[14].body.push(row![
            no(r),
            local(&r["at_time"]),
            report.machine(s(r, "machine")),
            r["person"],
            r["origin"],
            r["reported_kg"],
            r["recorded_kg"],
            r["reason"],
            r["session"],
            r["cycle_id"],
            r["oid"],
            r["machine"],
            r["node"],
            r["worker"],
            r["id"],
            r["role"]
        ]);
    }
    for r in scope.get("scans") {
        sheets[15].body.push(row![
            no(r),
            local(&r["linked"]),
            local(&r["returned"]),
            report.machine(s(r, "machine")),
            r["person"],
            r["batch"],
            r["source_kind"],
            r["source_apparatus"],
            r["qr"],
            r["session"],
            r["oid"],
            r["machine"],
            r["node"],
            r["worker"],
            r["claim_id"]
        ]);
    }
    let distinct = batches
        .iter()
        .map(|b| s(b, "batch"))
        .collect::<HashSet<_>>()
        .len();
    let links = sheets[11].body.len();
    let qa = &mut sheets[17].body;
    qa.push(row![
        "Rulonlar",
        batches.len(),
        "Tanlangan davr va filtr bo‘yicha"
    ]);
    qa.push(row![
        "Takroriy rulon ID",
        batches.len() - distinct,
        "Kutilgan qiymat 0"
    ]);
    qa.push(row![
        "Kunlik tahlildagi farq",
        batches.len() - daily_count,
        "Rulon soni bo‘yicha kutilgan farq 0"
    ]);
    qa.push(row![
        "Ishchi ID yo‘q",
        batches.iter().filter(|b| s(b, "worker").is_empty()).count(),
        "Faqat umumiy hisobotda"
    ]);
    qa.push(row![
        "Bosqich aniqlanmagan",
        unknown,
        "Tayyor mahsulotga kiritilmagan rulonlar"
    ]);
    qa.push(row!["Metr yo‘q", missing(batches, "meters"), "Rulon"]);
    qa.push(row!["Netto yo‘q", missing(batches, "net"), "Rulon"]);
    qa.push(row![
        "Ma’lum metr",
        known(batches, "meters"),
        "Faqat o‘lchangan rulonlar"
    ]);
    qa.push(row![
        "Ma’lum netto, kg",
        known(batches, "net"),
        "Faqat o‘lchangan rulonlar"
    ]);
    qa.push(row![
        "Manba bog‘lanishlari",
        links,
        "Kirish va chiqish juftliklari"
    ]);
    qa.push(row![
        "Sessiyalar",
        scope.get("sessions").len(),
        "Joriy mas’ul rulon ijrochisidan farq qilishi mumkin"
    ]);
    qa.push(row![
        "Davrdagi amallar",
        scope
            .get("events")
            .iter()
            .filter(|r| r["carried"] != true)
            .count(),
        "Davrdan oldingi holatlar chiqarildi"
    ]);
    qa.push(row![
        "Paddon harakatlari",
        scope.get("pallets").len(),
        "Joylash va olish"
    ]);
    qa.push(row![
        "Ombor qabuli",
        history
            .iter()
            .filter(|h| h["kind"] == "Ombor qabuli")
            .count(),
        "Qabul satrlari"
    ]);
    qa.push(row![
        "Tuzatishlar",
        history.iter().filter(|h| h["kind"] == "Tuzatish").count(),
        "O‘zgargan maydonlar alohida jadvalda"
    ]);
    for (kind, label) in [
        ("", "Qutiga yozildi, kg"),
        ("clean", "Toza atxot, kg"),
        ("film", "Plyonka atxot, kg"),
    ] {
        let matching: Vec<_> = bins.iter().copied().filter(|r| s(r, "waste_kind") == kind).collect();
        if !matching.is_empty() || bins.is_empty() && kind.is_empty() {
            qa.push(row![label, total(&matching, "recorded_kg"), "Rulon chiqindisiga qo‘shilmaydi"]);
        }
    }
    for (unit, n) in used {
        qa.push(row![
            format!("Sof sarf, {unit}"),
            round(n),
            "Sarf minus bekor qilingan sarf"
        ]);
    }
}
