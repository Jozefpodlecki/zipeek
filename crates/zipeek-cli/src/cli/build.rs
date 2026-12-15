use crate::error::CliError;
use crate::{desktop, docs, pedagogy, web};
use std::path::Path;

use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum BuildCommand {
    PedagogyWorker,
    WebFrontend,
    /// Refresh the embedded background and both frontend entry points.
    Frontend {
        #[arg(long, required = true)]
        prepare_only: bool,
    },
    Docs,

    VerifyAssets {
        #[arg(long)]
        require_worker: bool,
    },
}

pub fn run(root: &Path, command: BuildCommand) -> Result<(), CliError> {
    match command {
        BuildCommand::Frontend { prepare_only: _ } => {
            web::backgrounds_prepare(root)
                .map_err(|error| CliError::command("build frontend: backgrounds", error))?;
            web::frontend::web_frontend(root)
                .map_err(|error| CliError::command("build frontend: web", error))?;
            desktop::frontend::prepare(root)
                .map_err(|error| CliError::command("build frontend: desktop", error))
        }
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
