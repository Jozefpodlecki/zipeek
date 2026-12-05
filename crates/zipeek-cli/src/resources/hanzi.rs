use crate::error::CliError;
use std::path::Path;

use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum HanziCommand {
    PrepareDecompositions {
        #[arg(long)]
        revision: Option<String>,
    },
    Prepare,
}

pub fn run(root: &Path, command: HanziCommand) -> Result<(), CliError> {
    match command {
        HanziCommand::PrepareDecompositions { revision } => {
            let summary =
                zipeek_assets::decomposition_source::prepare(root, revision.as_deref())
                    .map_err(|error| CliError::command("hanzi prepare-decompositions", error))?;
            println!("Ready: {summary:?}");
            Ok(())
        }
        HanziCommand::Prepare => {
            let count = zipeek_assets::strokes::prepare_source(
                &root.join("crates/zipeek-db-gen/data/MANIFEST.toml"),
            )
            .map_err(|error| CliError::command("hanzi prepare", error.into()))?;
            println!("Ready: {count} verified Hanzi Writer character blobs");
            Ok(())
        }
    }
}
