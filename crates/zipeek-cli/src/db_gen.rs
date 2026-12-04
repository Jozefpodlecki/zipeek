use clap::Subcommand;
use std::{
    path::{Path, PathBuf},
    process::ExitCode,
};
use zipeek_db_gen::{artifact::generate, import_primary, prepare};

#[derive(Debug, Subcommand)]
pub enum Command {
    #[command(about = "Validate curated Protobuf and other inputs in memory")]
    Check {
        #[arg(long, value_name = "FILE", default_value_os_t = default_dictionary())]
        dictionary: PathBuf,
    },
    #[command(about = "Generate a DuckDB bundle from the compiled lexical dictionary")]
    Generate {
        #[arg(long, value_name = "FILE", default_value_os_t = default_dictionary())]
        dictionary: PathBuf,
        #[arg(short, long, value_name = "DIRECTORY", default_value_os_t = default_output())]
        output: PathBuf,
    },
}

fn default_dictionary() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/dictionary-wip.pb")
}

fn default_output() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/dictionary-bundle")
}

pub async fn run_cli(command: Command) -> ExitCode {
    let manifest =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../zipeek-db-gen/data/MANIFEST.toml");
    let result: Result<(), Box<dyn std::error::Error>> = async {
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
                let output = std::path::absolute(output)?;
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
