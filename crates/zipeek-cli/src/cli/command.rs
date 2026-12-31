use crate::android::{self, AndroidCommand};
use super::build;
use super::{build::BuildCommand, context::Workspace};
use crate::{archive, database, desktop, error::CliError, evidence, geo, native, resources, web};
use crate::{
    desktop::service_package::ServiceKind,
    geo::GeoCommand,
    native::NativeDuckdbCommand,
    resources::{audio::AudioCommand, dictionary::DictionaryCommand, hanzi::HanziCommand},
    web::command::WebCommand,
};
use clap::{Parser, Subcommand};
use desktop::frontend::FrontendMode;
use desktop::msi::{self, MsiProfile};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "zipeek-cli",
    version,
    about = "Zipeek development and asset tooling"
)]
pub struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    Gateway {
        #[command(subcommand)]
        command: crate::gateway::GatewayCommand,
    },
    Android {
        #[command(subcommand)]
        command: AndroidCommand,
    },
    Audio {
        #[command(subcommand)]
        command: AudioCommand,
    },
    Build {
        #[command(subcommand)]
        command: BuildCommand,
    },

    Pack {
        archive: Option<PathBuf>,
    },

    Unpack {
        archive: Option<PathBuf>,
    },

    Hanzi {
        #[command(subcommand)]
        command: HanziCommand,
    },

    DesktopFrontend {
        #[arg(long, conflicts_with = "release")]
        serve: bool,
        #[arg(long)]
        release: bool,
        #[arg(long, conflicts_with_all = ["serve", "release"])]
        prepare_only: bool,
    },

    DesktopSidecars {
        #[arg(long, conflicts_with = "resources_only")]
        release: bool,
        #[arg(long)]
        resources_only: bool,
    },

    VerifyMsi {
        #[arg(long)]
        path: PathBuf,
        #[arg(long, value_enum, default_value = "standard")]
        profile: MsiProfile,
    },

    ServicePackage {
        #[arg(long, value_enum)]
        service: ServiceKind,
        #[arg(long)]
        version: String,
        #[arg(long)]
        target: String,
        #[arg(long)]
        revision: String,
        #[arg(long)]
        executable: PathBuf,
    },

    Duckdb {
        #[command(subcommand)]
        command: NativeDuckdbCommand,
    },

    Dictionary {
        #[command(subcommand)]
        command: DictionaryCommand,
    },

    DbBrowseCheck,

    DbCheck {
        #[arg(long, value_name = "FILE")]
        dictionary: Option<PathBuf>,
    },

    DbCompress,

    DbGenerate {
        #[arg(long, value_name = "FILE")]
        dictionary: Option<PathBuf>,
    },

    E2eClean,

    PackE2e {
        #[arg(long, conflicts_with = "run")]
        all: bool,
        #[arg(long)]
        run: Option<PathBuf>,
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long)]
        diagnostics: bool,
        #[arg(long, conflicts_with = "no_videos", hide = true)]
        include_videos: bool,
        #[arg(long)]
        no_videos: bool,
        #[arg(long)]
        recorder: Option<PathBuf>,
    },

    DbInstall {
        #[arg(long)]
        require_enrichment: bool,
    },

    DbInstallApproved {
        #[arg(long)]
        run_id: String,
        #[arg(long)]
        manifest_sha256: String,
    },

    Geo {
        #[command(subcommand)]
        command: GeoCommand,
    },

    Web {
        #[command(subcommand)]
        command: WebCommand,
    },
}

pub async fn run(args: Cli) -> Result<(), CliError> {
    let workspace = Workspace::locate().map_err(CliError::Workspace)?;
    let root = workspace.root();
    match args.command {
        Command::Gateway { command } => crate::gateway::run(command).await
            .map_err(|error| CliError::command("gateway", error)),
        Command::Android { command } => android::run(root, command)
            .map_err(|error| CliError::command("android", error)),
        Command::Audio { command } => resources::audio::run(root, command),
        Command::Build { command } => build::run(root, command),
        Command::Pack { archive } => archive::command::pack(&workspace, archive).await,
        Command::Unpack { archive } => archive::command::unpack(&workspace, archive).await,
        Command::Hanzi { command } => resources::hanzi::run(root, command),
        Command::DesktopFrontend {
            serve,
            release,
            prepare_only,
        } => desktop::frontend::run(root, FrontendMode::from_flags(serve, release, prepare_only))
            .map_err(|error| CliError::command("desktop-frontend", error)),
        Command::DesktopSidecars {
            release,
            resources_only,
        } => desktop::sidecars::stage(root, release, resources_only)
            .map_err(|error| CliError::command("desktop-sidecars", error.into())),
        Command::VerifyMsi { path, profile } => msi::verify(root, &path, profile)
            .map_err(|error| CliError::command("verify-msi", error)),
        Command::ServicePackage {
            service,
            version,
            target,
            revision,
            executable,
        } => desktop::service_package::package(
            root,
            service,
            &version,
            &target,
            &revision,
            &executable,
        )
        .map_err(|error| CliError::command("service-package", error)),
        Command::Duckdb {
            command: NativeDuckdbCommand::Prepare,
        } => native::duckdb::prepare(root)
            .await
            .map_err(|error| CliError::command("duckdb prepare", error)),
        Command::Dictionary { command } => resources::dictionary::run(root, command)
            .await
            .map_err(|error| CliError::command("dictionary acquisition", error)),
        Command::DbCheck { dictionary } => database::check(root, dictionary.as_deref())
            .map_err(|error| CliError::command("db-check", error)),
        Command::DbBrowseCheck => database::browse_check(root)
            .map_err(|error| CliError::command("db-browse-check", error)),
        Command::DbCompress => {
            database::compress_latest(root).map_err(|error| CliError::command("db-compress", error))
        }
        Command::DbGenerate { dictionary } => database::generate(root, dictionary.as_deref())
            .map_err(|error| CliError::command("db-generate", error)),
        Command::E2eClean => evidence::clean(root)
            .map(|_| ())
            .map_err(|error| CliError::command("e2e-clean", error)),
        Command::PackE2e {
            all,
            run,
            output,
            diagnostics,
            include_videos: _,
            no_videos,
            recorder,
        } => evidence::pack(
            root,
            evidence::PackOptions {
                scope: if all {
                    evidence::EvidenceScope::All
                } else if let Some(run) = run.as_deref() {
                    evidence::EvidenceScope::Run(run)
                } else {
                    evidence::EvidenceScope::Latest
                },
                output: output.as_deref(),
                diagnostics,
                recorder: recorder.as_deref(),
                include_videos: !no_videos,
            },
        )
        .await
        .map_err(|error| CliError::command("pack-e2e", error)),
        Command::DbInstall { require_enrichment } => database::install(root, require_enrichment)
            .map_err(|error| CliError::command("db-install", error)),
        Command::DbInstallApproved {
            run_id,
            manifest_sha256,
        } => database::install_approved(root, &run_id, &manifest_sha256)
            .map_err(|error| CliError::command("db-install-approved", error)),
        Command::Geo { command } => geo::run(command).await,
        Command::Web { command } => web::command::run(root, command),
    }
}
