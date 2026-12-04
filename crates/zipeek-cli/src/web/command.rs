use std::path::Path;
use crate::{error::CliError, web};
use clap::Subcommand;
use super::certificates::{self, CertificateCommand};

#[derive(Debug, Subcommand)]
pub enum WebCommand {
    Install,
    Prepare,
    Verify,
    PrepareDuckdb,
    PrepareSummary,
    PrepareBackgrounds,
    Certificates {
        #[command(subcommand)]
        command: CertificateCommand,
    },
}


pub fn run(root: &Path, command: WebCommand) -> Result<(), CliError> {
    match command {
        WebCommand::Certificates { command } => certificates::run(root, command)
            .map_err(|error| CliError::command("web certificates", error)),
        WebCommand::Install => {
            web::install(root).map_err(|error| CliError::command("web install", error))
        }
        WebCommand::Prepare => {
            web::prepare_all(root).map_err(|error| CliError::command("web prepare", error))
        }
        WebCommand::Verify => {
            web::verify_all(root).map_err(|error| CliError::command("web verify", error))
        }
        WebCommand::PrepareDuckdb => web::prepare(root, web::Asset::Duckdb)
            .map_err(|error| CliError::command("web prepare-duckdb", error)),
        WebCommand::PrepareSummary => web::prepare(root, web::Asset::Summary)
            .map_err(|error| CliError::command("web prepare-summary", error)),
        WebCommand::PrepareBackgrounds => web::backgrounds_prepare(root)
            .map_err(|error| CliError::command("web prepare-backgrounds", error)),
    }
}
