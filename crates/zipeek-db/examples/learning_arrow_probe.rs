use serde_json::{Value, json};
use std::error::Error as ErrorError;
use std::time::Instant;
use std::{fs, path::PathBuf};
use zipeek_db::learning::{
    arrow::{Layout, encode},
    schema,
    simulation::BatchInsert,
};

fn main() -> Result<(), Box<dyn ErrorError>> {
    let evidence = "猫\"\\\n".repeat(349_525) + "xx";
    let raw_bytes = evidence.len();
    let first = BatchInsert {
        sql: schema::INSERT_ATTEMPT.into(),
        operation: "Arrow probe",
        parameters: vec![
            json!("attempt-1"),
            json!("event-1"),
            json!(2_147_483_647),
            json!("probe"),
            json!(9_007_199_254_740_993i64),
            json!("2026-12-06"),
            json!(true),
            json!(true),
            json!(false),
            json!(evidence),
            json!("{}"),
        ],
    };
    let second = BatchInsert {
        sql: schema::INSERT_ATTEMPT.into(),
        operation: "Arrow probe",
        parameters: vec![
            json!("attempt-2"),
            json!("event-2"),
            json!(-2_147_483_648i32),
            json!("probe"),
            json!(-9_007_199_254_740_993i64),
            json!("2026-12-07"),
            json!(false),
            Value::Null,
            json!(false),
            json!(""),
            json!("{}"),
        ],
    };
    let started = Instant::now();
    let ipc = encode(Layout::Attempt, &[first, second])?;
    let elapsed = started.elapsed();
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/learning-arrow-probe.arrow");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, &ipc)?;
    println!(
        "raw_bytes={raw_bytes} ipc_bytes={} native_encoding_ms={:.3} path={}",
        ipc.len(),
        elapsed.as_secs_f64() * 1_000.0,
        path.display()
    );
    Ok(())
}
