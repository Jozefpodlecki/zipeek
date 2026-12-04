use crate::error::CliError;
use std::path::Path;
use crate::{web, pedagogy, docs};

use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum BuildCommand {
    PedagogyWorker,
    WebFrontend,
    Docs,

    VerifyAssets {
        #[arg(long)]
        require_worker: bool,
    },
}


pub fn run(root: &Path, command: BuildCommand) -> Result<(), CliError> {
    match command {
        BuildCommand::WebFrontend => web::frontend::web_frontend(root)
            .map_err(|error| CliError::command("build web-frontend", error)),
        BuildCommand::PedagogyWorker => pedagogy::build::pedagogy_worker(root)
            .map_err(|error| CliError::command("build pedagogy-worker", error)),
        BuildCommand::VerifyAssets { require_worker } => {
            web::preflight::verify(root, require_worker)
                .map(|summary| {
                    println!(
                        "Verified {} docs and worker assets ({})",
                        summary.docs_count,
                        if require_worker { "deploy" } else { "source" }
                    )
                })
                .map_err(|error| CliError::command("build verify-assets", error.into()))
        }
        BuildCommand::Docs => docs::build(root)
            .map(|count| println!("Indexed {count} documentation files for Trunk copy-dir"))
            .map_err(|error| CliError::command("build docs", error.into())),
    }
}
