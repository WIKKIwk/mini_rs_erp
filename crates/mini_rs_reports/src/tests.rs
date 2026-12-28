use super::*;
use std::{
    io::{Cursor, Read},
    time::Duration,
};
use zip::ZipArchive;

fn fixture() -> V {
    serde_json::from_str(include_str!("../tests/reference.json")).unwrap()
}
fn run(raw: V, c: &[Criteria], fmt: Format) -> Vec<Artifact> {
    render(
        raw,
        vec![],
        c,
        fmt,
        "2026-10-13",
        0,
        Instant::now() + Duration::from_secs(60),
    )
    .unwrap()
}
#[test]
fn waste_split_columns_do_not_create_a_combined_total() {
    let mut raw = fixture()["raw"].take();
    let b = &mut raw["batches"][0];
    b["waste"] = V::Null;
    b["waste_split"] = json!({"clean_kg": 1.5, "film_kg": 2.75});
    let report = filter::Report::new(&mut raw, vec![], &[], true);
    let sheets = tables::build(&report, None, "2026-10-13", "Barchasi");
    for i in [6, 8, 10] {
        let sheet = &sheets[i];
        assert!(sheet.columns.ends_with(&["Toza atxot, kg", "Plyonka atxot, kg"]));
        assert!(sheet.body.iter().all(|r| r.len() == sheet.columns.len()));
        assert!(sheet.body.iter().any(|r| r.ends_with(&[json!(1.5), json!(2.75)])));
    }
    assert!(sheets[8].body[0][8].is_null());
}

// Frozen output of V2's original 18 tables, including two workers on one session,
// a midnight split, a correction, detach, pause and two inputs for one batch.
#[test]
fn all_cells_match_mobile_reference() {
    let mut sample = fixture();
    let mut raw = sample["raw"].take();
    let report = filter::Report::new(&mut raw, vec![], &[], true);
    for worker in [None, Some("1")] {
        let tables = tables::build(&report, worker, "2026-10-13", "Barchasi");
        let reference = rows(&sample, worker.unwrap_or("all"));
        assert_eq!(reference.len(), tables.len());
        for (t, expected) in tables.iter().zip(reference) {
            assert_eq!(t.title, expected[0]);
            assert_eq!(json!(t.columns), expected[1]);
            assert_eq!(
                t.body.len(),
                expected[2].as_array().unwrap().len(),
                "{}",
                t.title
            );
            for (i, row) in t.body.iter().enumerate() {
                assert_eq!(row.len(), t.columns.len(), "{}", t.title);
                for (j, v) in row.iter().enumerate() {
                    let x = &expected[2][i][j];
                    if v.is_number() && x.is_number() {
                        assert_eq!(v.as_f64(), x.as_f64(), "{} {i}/{j}", t.title)
                    } else {
                        assert_eq!(v, x, "{} {i}/{j}", t.title)
                    }
                }
            }
        }
    }
}
fn read(data: &[u8], name: &str) -> String {
    let mut out = String::new();
    ZipArchive::new(Cursor::new(data))
        .unwrap()
        .by_name(name)
        .unwrap()
        .read_to_string(&mut out)
        .unwrap();
    out
}
#[test]
fn alternative_stage_filters_ignore_unused_peers_in_every_family() {
    for family in ["pechat", "laminatsiya", "rezka", "paket", "kley", "other"] {
        let catalog = || {
            ["a", "b", "c"]
                .into_iter()
                .map(|id| Machine {
                    id: id.into(),
                    name: id.into(),
                    family: family.into(),
                })
                .collect()
        };
        for (state, expected) in [
            ("completed", "completed"),
            ("in_progress", "running"),
            ("paused", "paused"),
            ("roll_detached", "paused"),
            ("frozen", "frozen"),
        ] {
            let mut raw = json!({
                "orders": [{"oid":"o","stages":[
                    {"node":"1","machine":"a","alternative_group_id":"g"},
                    {"node":"2","machine":"b","alternative_group_id":"g"},
                    {"node":"3","machine":"c","alternative_group_id":"g"}
                ]}],
                "states": [
                    {"oid":"o","node":"2","machine":"b","state":state},
                    {"oid":"o","node":"3","machine":"c","state":"pending"}
                ]
            });
            let criteria = |statuses: &[&str], machines: &[&str]| -> Vec<Criteria> {
                serde_json::from_value(json!([{
                    "family":family, "statuses":statuses, "machines":machines
                }]))
                .unwrap()
            };
            let pending = criteria(&["pending"], &[]);
            assert!(
                matching_ids(raw.clone(), catalog(), &pending).is_empty(),
                "{family} {state}"
            );
            assert!(
                filter::Report::new(&mut raw, catalog(), &pending, true)
                    .orders
                    .is_empty()
            );
            assert_eq!(
                matching_ids(raw.clone(), catalog(), &criteria(&[expected], &["b"])),
                ["o"]
            );
            assert!(
                matching_ids(raw.clone(), catalog(), &criteria(&[expected], &["a"])).is_empty()
            );
            assert!(matching_ids(raw, catalog(), &criteria(&["pending"], &["c"])).is_empty());
        }
    }
}

#[test]
fn alternative_groups_are_scoped_to_each_order_and_occurrence() {
    let stages = json!([
        {"node":"1","machine":"a","alternative_group_id":"first"},
        {"node":"2","machine":"b","alternative_group_id":"first"}
    ]);
    let mut repeated = stages.clone();
    repeated.as_array_mut().unwrap().extend([
        json!({"node":"3","machine":"a","alternative_group_id":"second"}),
        json!({"node":"4","machine":"b","alternative_group_id":"second"}),
    ]);
    let raw = json!({
        "orders":[
            {"oid":"0390","stages":stages},
            {"oid":"0529","stages":repeated},
            {"oid":"untouched","stages":stages},
            {"oid":"separate","stages":[{"node":"1","machine":"a"},{"node":"2","machine":"b"}]}
        ],
        "states":[
            {"oid":"0390","machine":"b","state":"completed"},
            {"oid":"0529","machine":"b","node":"2","state":"completed"},
            {"oid":"separate","machine":"b","node":"2","state":"completed"}
        ]
    });
    let filters: Vec<Criteria> = serde_json::from_value(json!([
        {"statuses":["pending","running","paused"]}, {"statuses":["completed"]}
    ]))
    .unwrap();
    assert_eq!(
        matching_ids(raw.clone(), vec![], &filters[..1]),
        ["0529", "untouched", "separate"]
    );
    assert_eq!(matching_ids(raw, vec![], &filters), ["0529", "separate"]);
}

#[test]
fn personal_export_and_stage_intersection() {
    let mut conditions: Vec<Criteria> = serde_json::from_value(json!([
        {"workers":["1"],"machines":["a"],"statuses":["completed"],"family":"pechat"},
        {"machines":["b"],"statuses":["pending"]}]))
    .unwrap();
    let catalog = || {
        vec![Machine {
            id: "a".into(),
            family: "pechat".into(),
            name: "Bosma".into(),
        }]
    };
    let raw = fixture()["raw"].take();
    assert_eq!(matching_ids(raw.clone(), catalog(), &conditions), ["o"]);
    let files = render(
        raw.clone(),
        catalog(),
        &conditions,
        Format::Excel,
        "2026-10-13",
        1,
        Instant::now() + Duration::from_secs(20),
    )
    .unwrap();
    assert_eq!(files.len(), 1);
    let data = &files[0].bytes;
    let rolls = read(data, "xl/worksheets/sheet7.xml");
    assert!(rolls.contains("ID-r1") && !rolls.contains("ID-r2") && !rolls.contains("ID-r3"));
    assert!(rolls.contains("r=\"AA2\"") && rolls.contains("r=\"G3\" s=\"6\""));
    assert_eq!(read(data, "xl/workbook.xml").matches("<sheet ").count(), 18);
    conditions[1].statuses = BTreeSet::from(["completed".to_owned()]);
    assert!(matching_ids(raw, catalog(), &conditions).is_empty());
}
#[test]
fn csv_injection_and_worker_archives() {
    let mut raw = fixture()["raw"].take();
    raw["materials"] = json!([{"oid":"o","worker":"4","producer":"A/B","kind":"consumption_posted","delta":-15,"unit":"kg"},
        {"oid":"o","worker":"4","producer":"A/B","kind":"consumption_reversed","delta":4,"unit":"kg"}]);
    let files = run(raw.clone(), &[], Format::CSV);
    assert_eq!(files.len(), 2);
    let general = &files[0].bytes;
    assert!(read(general, "02_Buyurtmalar.csv").contains("'=unsafe"));
    assert!(read(general, "18_Nazorat.csv").contains("11.0"));
    let workers = ZipArchive::new(Cursor::new(&files[1].bytes)).unwrap();
    assert_eq!(workers.len(), 4 * 18);
    assert!(workers.file_names().all(|n| n.matches('/').count() == 1));
    let c: Criteria = serde_json::from_value(json!({"workers":["4"]})).unwrap();
    let files = run(raw, &[c], Format::CSV);
    assert_eq!(files.len(), 1);
    assert!(!read(&files[0].bytes, "07_Rulonlar.csv").contains("ID-r1"));
}
#[test]
fn pdf_files_and_deadline() {
    let raw = fixture()["raw"].take();
    let out = run(raw.clone(), &[], Format::PDF);
    assert!(out[0].bytes.starts_with(b"%PDF-"));
    assert_eq!(
        ZipArchive::new(Cursor::new(&out[1].bytes)).unwrap().len(),
        3
    );
    assert!(render(raw, vec![], &[], Format::PDF, "", 0, Instant::now()).is_err());
}

#[test]
fn multi_worker_files_keep_namesakes_and_missing_net_separate() {
    let mut raw = fixture()["raw"].take();
    raw["batches"][0]["net"] = V::Null;
    raw["batches"][1]["person"] = json!("Operator 1");
    let c: Criteria = serde_json::from_value(json!({"workers":["1","2"]})).unwrap();
    let files = run(raw, &[c], Format::CSV);
    assert_eq!(files.len(), 2);
    let summary = read(&files[0].bytes, "07_Rulonlar.csv");
    assert!(summary.contains("ID-r1") && summary.contains("ID-r2") && !summary.contains("ID-r3"));
    let zip = &files[1].bytes;
    let archive = ZipArchive::new(Cursor::new(zip)).unwrap();
    assert_eq!(archive.len(), 36);
    for path in archive
        .file_names()
        .filter(|name| name.ends_with("07_Rulonlar.csv"))
    {
        let data = read(zip, path);
        assert_ne!(data.contains("ID-r1"), data.contains("ID-r2"));
        assert!(!data.contains("ID-r3"));
    }
    let mut missing = fixture()["raw"].take();
    missing["batches"][0]["net"] = V::Null;
    let report = filter::Report::new(&mut missing, vec![], &[], true);
    let tables = tables::build(&report, Some("1"), "2026-10-13", "Barchasi");
    let row = tables[10].body.iter().find(|r| r[14] == 1).unwrap();
    assert!(row[18].is_null());
    assert_eq!(row[24], 1);
}
