use std::{
    env, fs,
    path::{Path, PathBuf},
    process::id,
    sync::atomic::{AtomicU64, Ordering},
};
use zipeek_db::native::*;
use zipeek_db::resource_settings::ResourceBudget;

static NEXT_CONNECTION: AtomicU64 = AtomicU64::new(0);
pub fn configure(
    connection: &Connection,
    temporary_directory: Option<&Path>,
    budget: ResourceBudget,
) -> Result<(), String> {
    budget.validate()?;
    let root = temporary_directory
        .map(Path::to_path_buf)
        .or_else(|| env::var_os("ZIPEEK_DUCKDB_TEMP_DIR").map(PathBuf::from))
        .unwrap_or_else(|| env::temp_dir().join("zipeek").join("duckdb"));
    let root = if root.is_absolute() {
        root
    } else {
        return Err("ZIPEEK_DUCKDB_TEMP_DIR must be an absolute path".into());
    };
    let ResourceBudget {
        memory_mib,
        spill_mib,
        threads,
    } = budget;
    let sequence = NEXT_CONNECTION.fetch_add(1, Ordering::Relaxed);
    let directory = root.join(format!("{}-{sequence}", id()));
    fs::create_dir_all(&directory)
        .map_err(|error| format!("Create DuckDB temporary directory: {error}"))?;
    let path = directory
        .to_str()
        .ok_or("DuckDB temporary directory is not UTF-8")?;
    let path = path.replace('\\', "/").replace('\'', "''");
    let statements = [
        format!("SET temp_directory = '{path}'"),
        format!("SET max_temp_directory_size = '{spill_mib} MiB'"),
        format!("SET memory_limit = '{memory_mib} MiB'"),
        format!("SET threads = {threads}"),
    ];
    for statement in statements {
        connection
            .execute(&statement, Parameters::None)
            .map_err(|error| format!("Configure DuckDB resources: {error}"))?;
    }
    let mut result = connection.query(
        "SELECT CAST(current_setting('memory_limit') AS VARCHAR) || ', threads=' || CAST(current_setting('threads') AS VARCHAR) || ', spill=' || CAST(current_setting('max_temp_directory_size') AS VARCHAR)",
        Parameters::None,
    ).map_err(|error| format!("Read effective DuckDB resources: {error}"))?;
    let chunk = result
        .next_chunk()
        .map_err(|error| error.to_string())?
        .ok_or("DuckDB resource settings result missing")?;
    let vector = chunk
        .get_vector_at::<String>(0)
        .map_err(|error| error.to_string())?;
    let reader = vector.reader().map_err(|error| error.to_string())?;
    let actual = reader
        .iter()
        .next()
        .flatten()
        .ok_or("DuckDB resource settings value missing")?;
    eprintln!("INFO DuckDB effective resources memory={actual}");
    eprintln!(
        "INFO DuckDB resource configuration spill_mib={spill_mib} memory_mib={memory_mib} threads={threads} temp_directory={}",
        directory.display(),
    );
    Ok(())
}
