//! Measures the PostgreSQL work after a successful barcode Start.
//! SCAN_PLAN_BENCH_URL must identify a disposable, migrated roll_bench* database.
use mini_rs_erp::{
    core::{mini_orders::MiniOrderSink, production_map::QueueActionActor},
    db::{postgres, postgres_mini_order::PostgresMiniOrderSink},
};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::{env, error::Error, time::Instant};

const MACHINE: &str = "apparatus:default:bosma_7";
const CASES: [&str; 5] = ["progress", "plain", "unknown", "same", "change"];

async fn prepare(pool: &PgPool) -> Result<(), Box<dyn Error>> {
    postgres::canonical_apparatus_service(pool.clone())
        .bootstrap_factory_defaults()
        .await?;
    sqlx::raw_sql(include_str!(
        "../tools/benchmarks/scanned_roll_plan_fixture.sql"
    ))
    .execute(pool)
    .await?;
    Ok(())
}

async fn catalog_reads(pool: &PgPool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT COALESCE(sum(calls),0)::bigint FROM pg_stat_statements
         WHERE dbid = (SELECT oid FROM pg_database WHERE datname = current_database())
           AND query LIKE 'SELECT id, payload_json%FROM mini_calculate_materials%ORDER BY lower_name%'",
    )
    .fetch_one(pool)
    .await
}

async fn run(pool: &PgPool) -> Result<(), Box<dyn Error>> {
    let orders = PostgresMiniOrderSink::new(pool.clone());
    let actor = QueueActionActor {
        role: "aparatchi".into(),
        ref_: "bench".into(),
        display_name: "Benchmark".into(),
    };
    let warmup = 16;
    let samples = 200;
    for case in CASES {
        let order_id = format!("bench-{case}");
        let mut elapsed = Vec::with_capacity(samples);
        let mut initial_reads = 0;
        for i in 0..warmup + samples {
            if i == warmup {
                initial_reads = catalog_reads(pool).await?;
            }
            let barcode = match case {
                "unknown" => "no-such-roll",
                "change" if i % 2 == 0 => "roll-pet",
                _ => "roll-opp",
            };
            let barcodes = [barcode.to_string()];
            let start = Instant::now();
            let changed = orders
                .apply_scanned_roll_plan(&order_id, MACHINE, &barcodes, true, &actor)
                .await?;
            let micros = start.elapsed().as_micros();
            assert_eq!(changed, case == "change", "{case} at iteration {i}");
            if i >= warmup {
                elapsed.push(micros);
            }
            if case == "change" && i < 2 {
                let row: (f64, i32, String, String) = sqlx::query_as(
                    "SELECT (m.map_json->>'base_length')::float8, o.calculation_revision::int,
                         o.calculation_edit_log->-1->>'source',
                         coalesce(o.calculation_json#>>'{layers,0,planned_alternative,material_id}',
                                  o.calculation_json#>>'{layers,0,material_id}')
                     FROM mini_orders o JOIN mini_production_maps m ON m.id=o.id WHERE o.id=$1",
                )
                .bind(&order_id)
                .fetch_one(pool)
                .await?;
                let (length, material) = if barcode == "roll-pet" {
                    (15_500.0, "builtin-pet")
                } else {
                    (16_000.0, "builtin-opp")
                };
                assert_eq!((row.0, row.1), (length, i as i32 + 1));
                assert_eq!(
                    (row.2.as_str(), row.3.as_str()),
                    ("apparatus_material_scan", material)
                );
                println!("proof,{barcode},{},{},{}", row.0, row.1, row.2);
            }
        }
        elapsed.sort_unstable();
        let reads = catalog_reads(pool).await? - initial_reads;
        let expected_reads = if matches!(case, "same" | "change") {
            samples as i64
        } else {
            0
        };
        assert_eq!(reads, expected_reads, "catalog reads for {case}");
        println!(
            "result,{case},{samples},{reads},{},{}",
            elapsed[samples / 2 - 1],
            elapsed[(samples * 95).div_ceil(100) - 1]
        );
    }
    Ok(())
}

// Run on a freshly prepared clone. Report the actual persisted state after each pair.
async fn mixed(pool: &PgPool) -> Result<(), Box<dyn Error>> {
    let actor = QueueActionActor {
        role: "aparatchi".into(),
        ref_: "bench".into(),
        display_name: "Bench".into(),
    };
    let store = PostgresMiniOrderSink::new(pool.clone());
    for (material, micron) in [("PET", 18), ("OPP", 12)] {
        for reverse in [false, true] {
            let mut times = Vec::new();
            for i in 0..88 {
                sqlx::query("UPDATE mini_orders SET calculation_json=jsonb_set(calculation_json,'{layers}',jsonb_build_array(jsonb_build_object(
                'material','PET','material_id','builtin-pet','micron','12','alternatives',
                jsonb_build_array(jsonb_build_object('material',$1::text,'material_id','builtin-'||lower($1),'micron',$2::int))))),
                calculation_revision=0, calculation_edit_log='[]' WHERE id='bench-change'")
                .bind(material).bind(micron).execute(pool).await?;
                sqlx::query("UPDATE mini_production_maps SET map_json=jsonb_set(map_json,'{base_length}','15500') WHERE id='bench-change'")
                .execute(pool).await?;
                sqlx::query("UPDATE mini_raw_material_stock SET item_code=$1,item_name=$1,micron=$2 WHERE id='bench-opp'")
                .bind(material).bind(micron).execute(pool).await?;
                let mut rolls = ["roll-pet".to_string(), "roll-opp".to_string()];
                if reverse {
                    rolls.reverse();
                }
                let start = Instant::now();
                let changed = store
                    .apply_scanned_roll_plan("bench-change", MACHINE, &rolls, true, &actor)
                    .await?;
                if i >= 8 {
                    times.push(start.elapsed().as_micros());
                }
                if i != 87 {
                    continue;
                }
                let row: (String, String, f64, i64, i32) = sqlx::query_as(
                "SELECT coalesce(calculation_json#>>'{layers,0,planned_alternative,material}',calculation_json#>>'{layers,0,material}'),
                        coalesce(calculation_json#>>'{layers,0,planned_alternative,micron}',calculation_json#>>'{layers,0,planned_micron}',calculation_json#>>'{layers,0,micron}'),
                        (map_json->>'base_length')::float8,calculation_revision::bigint,jsonb_array_length(calculation_edit_log)
                 FROM mini_orders o JOIN mini_production_maps m ON m.id=o.id WHERE o.id='bench-change'")
                .fetch_one(pool).await?;
                times.sort_unstable();
                println!(
                    "mixed,{material}{micron},reverse={reverse},changed={changed},{row:?},p50_us={},p95_us={}",
                    times[39], times[75]
                );
            }
        }
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let url = env::var("SCAN_PLAN_BENCH_URL")?;
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect(&url)
        .await?;
    let name: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(&pool)
        .await?;
    assert!(
        name.starts_with("roll_bench"),
        "expected a disposable benchmark database"
    );
    match env::args().nth(1).as_deref() {
        Some("prepare") => prepare(&pool).await,
        Some("run") => run(&pool).await,
        Some("mixed") => mixed(&pool).await,
        _ => Err("use prepare, run or mixed".into()),
    }
}
