//! Run with cargo run --release -p mini_rs_reports --example export_load.
//! Synthetic data only. Measures table, file and per-worker ZIP generation, not SQL.
use mini_rs_reports::{Format, render};
use serde_json::json;
use std::time::{Duration, Instant};

fn main() {
    for (count, workers, orders, links) in [(941, 17, 15, 1746), (6529, 23, 110, 13056)] {
        let mut data = json!({"generated":"2026-10-15T12:00:00Z","author":"Test"});
        data["orders"]=json!((0..orders).map(|i|json!({
            "oid":format!("o{i}"),"number":format!("{i:04}"),"product":"Mahsulot","customer":"Sinov",
            "stages":[{"machine":"m","node":"n","title":"Bosma","final":true}]
        })).collect::<Vec<_>>());
        let mut remaining = links;
        let mut batches = vec![];
        let mut events = vec![];
        let mut pallets = vec![];
        for i in 0..count {
            let worker = (i % orders + i / orders % 2 * orders) % workers;
            let input_count = remaining.min(2);
            remaining -= input_count;
            let mut b = json!({"worker":format!("w{worker}"),"person":format!("Operator {worker}"),"role":"aparatchi",
              "oid":format!("o{}",i%orders),"node":"n","machine":"m","batch":format!("roll-{i}"),"session":format!("session-{}",i%orders),
              "started":"2026-10-13T05:00:00Z","finished":"2026-10-13T05:10:00Z","meters":520,"gross":50.5,"tare":1,"net":49.5,
              "item":"item-code","qr":format!("QR-roll-{i}"),"action":"roll_complete","wip":"processed",
              "inputs":(0..input_count).map(|j|json!({"input_batch_id":format!("source-{i}-{j}"),"sequence_no":j,"source_kind":"progress_batch","input_qr_payload":"source-qr"})).collect::<Vec<_>>()});
            batches.push(b.clone());
            b["at_time"] = b["finished"].clone();
            b["kind"] = json!("Joylandi");
            pallets.push(b.clone());
            b["since"] = b["started"].clone();
            b["until"] = b["finished"].clone();
            b["state"] = json!("in_progress");
            events.push(b);
        }
        data["batches"] = batches.into();
        data["pallets"] = pallets.into();
        data["events"] = events.into();
        for format in [Format::CSV, Format::Excel, Format::PDF] {
            let input = data.clone();
            let start = Instant::now();
            let files = render(
                input,
                vec![],
                &[],
                format,
                "2026-10-13",
                0,
                start + Duration::from_secs(180),
            )
            .unwrap();
            println!(
                "{count} rolls, {workers} workers, {format:?}: {:?} / {} bytes",
                start.elapsed(),
                files.iter().map(|f| f.bytes.len()).sum::<usize>()
            );
            if let Some(dir) = std::env::var_os("REPORT_SAMPLE_DIR") {
                for f in files {
                    std::fs::write(
                        std::path::Path::new(&dir).join(format!("{count}-{}", f.name)),
                        f.bytes,
                    )
                    .unwrap();
                }
            }
        }
    }
}
