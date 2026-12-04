use crate::error::CliError;
use std::path::Path;

use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum AudioCommand {
    Fetch {
        #[arg(long)]
        revision: Option<String>,
    },
    Build,
    Install,
}


pub fn run(root: &Path, command: AudioCommand) -> Result<(), CliError> {
    match command {
        AudioCommand::Fetch { revision } => {
            zipeek_assets::audio::fetch(root, revision.as_deref())
        }
        AudioCommand::Build => zipeek_assets::audio::build(root),
        AudioCommand::Install => zipeek_assets::audio::install(root),
    }
    .map_err(|error| CliError::command("audio", error))
}
