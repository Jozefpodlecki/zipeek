use std::{
    env::{self, consts::EXE_SUFFIX},
    fs,
    path::Path,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

use serde_json::json;

#[cfg(any(windows, target_os = "linux"))]
use crate::native::duckdb::configure_runtime;
use crate::{cli::DATABASE_WORKFLOW_ROOT, database, error::Result};

pub fn generate(root: &Path, dictionary: Option<&Path>) -> Result<()> {
    let workflow = root.join(DATABASE_WORKFLOW_ROOT);
    let generated = workflow.join("generated");
    fs::create_dir_all(&generated)?;
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let output = generated.join(format!("candidate-{timestamp}"));
    run_generator(
        root,
        dictionary,
        GeneratorOperation::Generate { output: &output },
    )?;
    database::validate_candidate(root, &output)?;
    let relative = output
        .strip_prefix(root)?
        .to_string_lossy()
        .replace('\\', "/");
    let pointer = workflow.join("latest.json");
    let temporary = workflow.join(format!("latest-{timestamp}.json"));
    fs::write(
        &temporary,
        serde_json::to_vec_pretty(&json!({"directory": relative}))?,
    )?;
    fs::rename(&temporary, &pointer)?;
    println!("Verified candidate: {}", output.display());
    Ok(())
}

enum GeneratorOperation<'a> {
    Check,
    Generate { output: &'a Path },
}

pub fn check(root: &Path, dictionary: Option<&Path>) -> Result<()> {
    run_generator(root, dictionary, GeneratorOperation::Check)
}

fn run_generator(
    root: &Path,
    dictionary: Option<&Path>,
    operation: GeneratorOperation<'_>,
) -> Result<()> {
    let binary = root
        .join("target")
        .join(env::var("CARGO_BUILD_TARGET")?)
        .join("release")
        .join(format!("zipeek-db-gen{EXE_SUFFIX}"));
    if !binary.is_file() {
        return Err("Dictionary generator is not built; run cargo make db-generator-build".into());
    }
    let mut command = Command::new(&binary);
    match operation {
        GeneratorOperation::Check => {
            command.arg("check");
        }
        GeneratorOperation::Generate { output } => {
            command.arg("generate").arg("--output").arg(output);
        }
    }
    if let Some(dictionary) = dictionary {
        command
            .arg("--dictionary")
            .arg(std::path::absolute(dictionary)?);
    }
    #[cfg(any(windows, target_os = "linux"))]
    configure_runtime(&mut command, root)?;
    let status = command.current_dir(root).status()?;
    if !status.success() {
        #[cfg(windows)]
        if status.code() == Some(0xC0000135_u32 as i32) {
            return Err(format!(
                "Dictionary generator could not start: Windows STATUS_DLL_NOT_FOUND (0xc0000135). A native DLL needed by {} was not found. Check its dependencies with 'dumpbin /dependents {}', and verify the matching DuckDB v2.0.0 duckdb.dll is available in target/native/<target-triple>/duckdb or set DUCKDB_LIB_DIR to its directory before retrying. Installed bundle unchanged.",
                binary.display(), binary.display()
            ).into());
        }
        return Err(
            format!("Dictionary generator failed ({status}); installed bundle unchanged").into(),
        );
    }
    Ok(())
}
