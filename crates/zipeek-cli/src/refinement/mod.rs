use clap::{Args, ValueEnum};
use std::path::{Path, PathBuf};

use crate::error::Result;

#[cfg(debug_assertions)]
mod execution;

#[derive(Clone, Copy, Debug, Default, ValueEnum)]
pub enum Reasoning {
    #[default]
    Auto,
    Disabled,
    Enabled,
}

#[derive(Debug, Args)]
pub struct RefineArgs {
    #[arg(long, value_name = "FILE")]
    pub dictionary: PathBuf,
    #[arg(long, conflicts_with = "entry_id")]
    pub entry: Option<String>,
    #[arg(long)]
    pub entry_id: Option<u32>,
    #[arg(long, help = "Maximum settled attempts (including retries and deferrals)", value_parser = clap::value_parser!(u32).range(1..=1000))]
    pub limit: Option<u32>,
    #[arg(long)]
    pub status: bool,
    #[arg(long)]
    pub dry_run: bool,
    #[arg(long)]
    pub benchmark: bool,
    #[arg(long, default_value = "https://localhost:1430/v1/")]
    pub endpoint: String,
    #[arg(long, default_value = "local-gguf")]
    pub model: String,
    #[arg(long, default_value_t = 20000, value_parser = clap::value_parser!(u32).range(4096..=131072))]
    pub context: u32,
    #[arg(long, default_value_t = 600, value_parser = clap::value_parser!(u32).range(60..=1800))]
    pub timeout: u32,
    #[arg(long, value_enum, default_value_t = Reasoning::Auto)]
    pub reasoning: Reasoning,
    #[arg(long)]
    pub json: bool,
    #[arg(long)]
    pub verbose: bool,
    #[arg(long, value_name = "DIRECTORY")]
    pub capture: Option<PathBuf>,
    #[arg(long, value_name = "DIRECTORY")]
    pub data_root: Option<PathBuf>,
}

pub async fn run(root: &Path, args: RefineArgs) -> Result<()> {
    #[cfg(debug_assertions)]
    {
        execution::run(root, args).await
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = (root, args);
        Err("Dictionary refinement requires a development CLI build (cargo run -p zipeek-cli -- dictionary refine ...)".into())
    }
}
