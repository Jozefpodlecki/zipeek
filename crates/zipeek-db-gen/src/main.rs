use std::error::Error as StdError;
use std::path;
use std::{
    env::{self, VarError},
    ffi::OsString,
    path::{Path, PathBuf},
    process::ExitCode,
};
use tracing_subscriber::EnvFilter;
use zipeek_db_gen::{artifact::generate, import_primary, prepare};

enum Command {
    Check {
        dictionary: PathBuf,
    },
    Generate {
        dictionary: PathBuf,
        output: PathBuf,
    },
}

fn parse_command(mut args: impl Iterator<Item = OsString>) -> Result<Command, String> {
    let operation = args.next().ok_or("Expected check or generate")?;
    let mut dictionary = None;
    let mut output = None;
    while let Some(flag) = args.next() {
        let slot = match flag.to_str() {
            Some("--dictionary") => &mut dictionary,
            Some("--output" | "-o") if operation == "generate" => &mut output,
            _ => {
                return Err(format!(
                    "Unexpected generator argument: {}",
                    flag.to_string_lossy()
                ));
            }
        };
        if slot.is_some() {
            return Err(format!(
                "Duplicate generator argument: {}",
                flag.to_string_lossy()
            ));
        }
        let path = args
            .next()
            .ok_or_else(|| format!("Missing path for {}", flag.to_string_lossy()))?;
        if path == "--dictionary" || path == "--output" || path == "-o" {
            return Err(format!("Missing path for {}", flag.to_string_lossy()));
        }
        *slot = Some(PathBuf::from(path));
    }
    let dictionary = dictionary.unwrap_or_else(default_dictionary);
    match operation.to_str() {
        Some("check") => Ok(Command::Check { dictionary }),
        Some("generate") => Ok(Command::Generate {
            dictionary,
            output: output.unwrap_or_else(default_output),
        }),
        _ => Err("Expected check or generate".to_owned()),
    }
}

fn default_dictionary() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/dictionary-wip.pb")
}

fn default_output() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/dictionary-bundle")
}

async fn run_cli(command: Command) -> ExitCode {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/MANIFEST.toml");
    let result: Result<(), Box<dyn StdError>> = async {
        match command {
            Command::Check { dictionary } => {
                let prepared = prepare(&manifest)?;
                let summary = import_primary(&prepared, &dictionary).await?;
                println!(
                    "Validated {} entries, {} senses ({} pending). No database written.",
                    summary.entries, summary.senses, summary.pending
                );
            }
            Command::Generate { dictionary, output } => {
                let output = path::absolute(output)?;
                let report = generate(&manifest, &dictionary, &output).await?;
                println!(
                    "Database written: {}\nEntries: {}\nDictionary SHA-256: {}",
                    output.join("hanzi.duckdb").display(),
                    report.rows,
                    report.dictionary_sha256
                );
            }
        }
        Ok(())
    }
    .await;
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Generation failed: {error}");
            ExitCode::FAILURE
        }
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let filter = match env::var("RUST_LOG") {
        Ok(value) => match EnvFilter::try_new(value) {
            Ok(filter) => filter,
            Err(error) => {
                eprintln!("Invalid RUST_LOG filter: {error}");
                return ExitCode::FAILURE;
            }
        },
        Err(VarError::NotPresent) => EnvFilter::new("info"),
        Err(error) => {
            eprintln!("Invalid RUST_LOG filter: {error}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(error) = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .with_ansi(false)
        .try_init()
    {
        eprintln!("Unable to initialize logging: {error}");
        return ExitCode::FAILURE;
    }
    match parse_command(env::args_os().skip(1)) {
        Ok(command) => run_cli(command).await,
        Err(error) => {
            eprintln!("zipeek-db-gen: {error}");
            ExitCode::FAILURE
        }
    }
}
