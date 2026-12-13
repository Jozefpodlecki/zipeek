use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use zipeek_db::native::{Connection, Parameters};

static NEXT_CONNECTION: AtomicU64 = AtomicU64::new(0);
const DEFAULT_SPILL_MIB: u64 = 4096;

fn budget_mib(name: &str, minimum: u64) -> Result<Option<u64>, String> {
    match env::var(name) {
        Ok(value) => value
            .parse::<u64>()
            .ok()
            .filter(|value| (minimum..=1_048_576).contains(value))
            .map(Some)
            .ok_or_else(|| format!("Invalid {name}: expected {minimum}–1048576 MiB")),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(error) => Err(format!("Invalid {name}: {error}")),
    }
}

pub fn configure(connection: &Connection, temporary_directory: Option<&Path>) -> Result<(), String> {
    let root = temporary_directory.map(Path::to_path_buf)
        .or_else(|| env::var_os("ZIPEEK_DUCKDB_TEMP_DIR").map(PathBuf::from))
        .unwrap_or_else(|| env::temp_dir().join("zipeek").join("duckdb"));
    let root = if root.is_absolute() {
        root
    } else {
        return Err("ZIPEEK_DUCKDB_TEMP_DIR must be an absolute path".into());
    };
    let spill_mib = budget_mib("ZIPEEK_DUCKDB_SPILL_MIB", 0)?.unwrap_or(DEFAULT_SPILL_MIB);
    let memory_mib = budget_mib("ZIPEEK_DUCKDB_MEMORY_MIB", 128)?;
    let sequence = NEXT_CONNECTION.fetch_add(1, Ordering::Relaxed);
    let directory = root.join(format!("{}-{sequence}", std::process::id()));
    fs::create_dir_all(&directory)
        .map_err(|error| format!("Create DuckDB temporary directory: {error}"))?;
    let path = directory
        .to_str()
        .ok_or("DuckDB temporary directory is not UTF-8")?;
    let path = path.replace('\\', "/").replace('\'', "''");
    let mut statements = vec![
        format!("SET temp_directory = '{path}'"),
        format!("SET max_temp_directory_size = '{spill_mib} MiB'"),
    ];
    if let Some(memory_mib) = memory_mib {
        statements.push(format!("SET memory_limit = '{memory_mib} MiB'"));
    }
    for statement in statements {
        connection
            .execute(&statement, Parameters::None)
            .map_err(|error| format!("Configure DuckDB resources: {error}"))?;
    }
    eprintln!(
        "INFO DuckDB resource configuration spill_mib={spill_mib} memory_mib={memory_mib:?} temp_directory={}",
        directory.display(),
    );
    Ok(())
}
