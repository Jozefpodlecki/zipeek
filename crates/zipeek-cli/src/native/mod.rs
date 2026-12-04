pub mod duckdb;

use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum NativeDuckdbCommand {
    Prepare,
}

