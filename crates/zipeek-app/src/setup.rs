use crate::updates::NativeUpdates;
use std::error::Error as StdError;
use tauri::path::BaseDirectory;
use tauri::{App, Manager};
use zipeek_native::downloads::NativeDownloads;
use zipeek_native::downloads::error::DownloadError;
#[cfg(debug_assertions)]
use zipeek_native::{lexical_sources::NativeLexicalSources, refinement::NativeRefinement};

use std::path::PathBuf;
use std::io::Error as IoError;
use std::sync::Mutex;
use tracing::info;
use zipeek_logging::init_with_default_file;
use zipeek_native::database::{DatabasePaths, NativeDatabase};
use zipeek_native::multiplayer::NativeMultiplayer;
use zipeek_native::services::{
    NativeServices, ai::NativeAi, image::NativeImage, speech::NativeSpeech,
};

pub fn setup(app: &mut App) -> Result<(), Box<dyn StdError>> {
    let data_root = app
        .path()
        .app_local_data_dir()
        .map_err(|error| DownloadError::Io(error.to_string()))?;
    let log_file = data_root.join("logs").join("app.log");
    let logging = init_with_default_file("warn,zipeek_app=info,zipeek_native::refinement=info", Some(&log_file))
        .map_err(|error| IoError::other(format!("Cannot initialize application logs: {error}")))?;
    app.manage(Mutex::new(logging));
    info!(event = "desktop_started", "Desktop diagnostics initialized");
    app.manage(NativeDownloads::new(data_root.clone())?);
    app.manage(NativeUpdates::new(app.handle()));
    app.manage(NativeServices::new(data_root.join("services")));
    app.manage(NativeMultiplayer::default());
    let paths = app.path();
    let staged = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("binaries");
    app.manage(NativeDatabase::new(DatabasePaths {
        dictionary_resource: paths
            .resolve("dictionary/hanzi.duckdb", BaseDirectory::Resource)
            .ok(),
        personal: Some(data_root.join("zipeek-personal.duckdb")),
        extension_resource: paths
            .resolve("extensions/fts.duckdb_extension", BaseDirectory::Resource)
            .ok(),
        staged_dictionary: staged.join("dictionary/hanzi.duckdb"),
        staged_extension: staged.join("extensions/fts.duckdb_extension"),
    })?);
    app.manage(NativeAi::new());
    #[cfg(debug_assertions)]
    {
        let runtime = tauri::async_runtime::handle().inner().clone();
        let sources = NativeLexicalSources::new(Ok(data_root));
        sources.start_optional_indexing(&runtime);
        app.manage(NativeRefinement::new(
            app.state::<NativeDatabase>().inner().clone(),
            sources.clone(),
            app.state::<NativeAi>().refinement_gate(),
            runtime,
        ));
        app.manage(sources);
    }
    app.manage(NativeImage::new());
    app.manage(NativeSpeech::new());
    Ok(())
}
