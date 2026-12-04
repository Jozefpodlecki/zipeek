use crate::error::CliError;
use zipeek_geo_assets::BuildOptions as GeoBuildOptions;
use zipeek_geo_assets::FetchOptions as GeoFetchOptions;
use zipeek_geo_assets::areacity::BuildOptions as AreacityBuildOptions;
use zipeek_geo_assets::areacity::FetchOptions as AreacityFetchOptions;
use zipeek_geo_assets::areacity::audit as audit_areacity;
use zipeek_geo_assets::areacity::build as build_areacity;
use zipeek_geo_assets::areacity::fetch as fetch_areacity;
use zipeek_geo_assets::build as build_geoboundaries;
use zipeek_geo_assets::fetch as fetch_geoboundaries;

use std::{io::Error as IoError, path::PathBuf};
use clap::ValueEnum;

use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum GeoCommand {
    Fetch {
        #[arg(long, value_enum, default_value = "geoboundaries")]
        provider: GeoProvider,
        #[arg(long)]
        output: PathBuf,
        #[arg(long, default_value_t = false)]
        force: bool,
    },
    Audit {
        #[arg(long, value_enum, default_value = "areacity")]
        provider: AuditProvider,
        #[arg(long)]
        input: PathBuf,
    },
    Build {
        #[arg(long, value_enum, default_value = "geoboundaries")]
        provider: GeoProvider,
        #[arg(long)]
        input: Option<PathBuf>,
        #[arg(long)]
        provinces: Option<PathBuf>,
        #[arg(long)]
        prefectures: Option<PathBuf>,
        #[arg(long)]
        catalog: Option<PathBuf>,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        source: Option<String>,
        #[arg(long)]
        version: Option<String>,
        #[arg(long)]
        attribution: Option<String>,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum GeoProvider { Areacity, Geoboundaries }

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum AuditProvider { Areacity }

pub async fn run(command: GeoCommand) -> Result<(), CliError> {
    match command {
        GeoCommand::Fetch {
            provider,
            output,
            force,
        } => match provider {
            GeoProvider::Areacity => fetch_areacity(AreacityFetchOptions { output, force })
                .await
                .map_err(|error| CliError::command("geo fetch", IoError::other(error).into())),
            GeoProvider::Geoboundaries => fetch_geoboundaries(GeoFetchOptions { output, force })
                .await
                .map_err(|error| CliError::command("geo fetch", IoError::other(error).into())),
        },
        GeoCommand::Audit { provider, input } => match provider {
            AuditProvider::Areacity => {
                let report = audit_areacity(&input).map_err(|error| {
                    CliError::command("geo audit", IoError::other(error).into())
                })?;
                println!(
                    "{}",
                    serde_json::to_string_pretty(&report)
                        .map_err(|error| CliError::command("geo audit", error.into()))?
                );
                Ok(())
            }
        },
        GeoCommand::Build {
            provider,
            input,
            provinces,
            prefectures,
            catalog,
            output,
            source,
            version,
            attribution,
        } => match provider {
            GeoProvider::Areacity => {
                let input = input.ok_or_else(|| {
                    CliError::command(
                        "geo build",
                        IoError::other("--input is required for AreaCity").into(),
                    )
                })?;
                let report = build_areacity(&AreacityBuildOptions { input, output }).map_err(
                    |error| CliError::command("geo build", IoError::other(error).into()),
                )?;
                println!(
                    "AreaCity assets: {} provinces, {} playable prefectures",
                    report.provinces, report.prefectures
                );
                if !report.missing_prefectures.is_empty() {
                    eprintln!(
                        "AreaCity warning: {} Taiwan prefecture records have no upstream polygons and are excluded from Hard mode (see geo audit)",
                        report.missing_prefectures.len()
                    );
                }
                Ok(())
            }
            GeoProvider::Geoboundaries => build_geoboundaries(&GeoBuildOptions {
                provinces: provinces.ok_or_else(|| {
                    CliError::command(
                        "geo build",
                        IoError::other("--provinces is required").into(),
                    )
                })?,
                prefectures,
                catalog: catalog.ok_or_else(|| {
                    CliError::command(
                        "geo build",
                        IoError::other("--catalog is required").into(),
                    )
                })?,
                output,
                source: source.ok_or_else(|| {
                    CliError::command(
                        "geo build",
                        IoError::other("--source is required").into(),
                    )
                })?,
                version: version.ok_or_else(|| {
                    CliError::command(
                        "geo build",
                        IoError::other("--version is required").into(),
                    )
                })?,
                attribution: attribution.ok_or_else(|| {
                    CliError::command(
                        "geo build",
                        IoError::other("--attribution is required").into(),
                    )
                })?,
            })
            .map_err(|error| CliError::command("geo build", IoError::other(error).into())),
        },
    }
}
