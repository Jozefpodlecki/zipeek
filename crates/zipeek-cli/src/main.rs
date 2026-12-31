mod android;
mod archive;
mod cli;
mod database;
mod desktop;
mod docs;
mod error;
mod evidence;
mod geo;
mod gateway;
mod integrity;
mod native;
mod pedagogy;
mod refinement;
mod resources;
mod web;

use std::{error::Error, process::ExitCode};

use clap::Parser;

use crate::cli::{Cli, run};

#[tokio::main]
async fn main() -> ExitCode {
    let _logging = match zipeek_logging::init("info") {
        Ok(guard) => guard,
        Err(error) => {
            eprintln!("Unable to initialize logging: {error}");
            return ExitCode::FAILURE;
        }
    };
    match run(Cli::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(%error, "CLI command failed");
            let mut source = error.source();
            while let Some(cause) = source {
                tracing::error!(%cause, "Caused by");
                source = cause.source();
            }
            ExitCode::FAILURE
        }
    }
}
