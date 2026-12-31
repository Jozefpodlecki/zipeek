use crate::{service_startup, updates::NativeUpdates};
use std::{error::Error as StdError, io::Error as IoError};
use tauri::path::BaseDirectory;
use tauri::{App, Manager};
use zipeek_native::downloads::NativeDownloads;
#[cfg(debug_assertions)]
use zipeek_native::{lexical_sources::NativeLexicalSources, refinement::NativeRefinement};

use std::path::PathBuf;
use zipeek_native::database::*;
use zipeek_native::multiplayer::NativeMultiplayer;
use zipeek_native::services::{
    NativeServices, ServiceStartupStore, ai::NativeAi, image::NativeImage, speech::NativeSpeech,
};

pub(super) fn setup(app: &mut App, data_root: PathBuf) -> Result<(), Box<dyn StdError>> {
    let startup_store = ServiceStartupStore::new(&data_root);
    app.manage(NativeDownloads::new(data_root.clone())?);
    app.manage(NativeUpdates::new(app.handle()));
    app.manage(NativeServices::new(data_root.join("services")));
    app.manage(NativeMultiplayer::default());
    let paths = app.path();
    let staged = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("binaries");
    let resource_store = ResourceSettingsStore::open(&data_root).map_err(IoError::other)?;
    let resources = resource_store.status().map_err(IoError::other)?.startup;
    app.manage(resource_store);
    app.manage(NativeDatabase::new(DatabasePaths {
        dictionary: DictionarySource::Desktop {
            resource: paths
                .resolve("dictionary/hanzi.duckdb", BaseDirectory::Resource)
                .ok(),
            staged: staged.join("dictionary/hanzi.duckdb"),
        },
        personal: Some(data_root.join("zipeek-personal.duckdb")),
        fts: FtsProvider::SignedExtension {
            resource: paths
                .resolve("extensions/fts.duckdb_extension", BaseDirectory::Resource)
                .ok(),
            development_fallback: cfg!(debug_assertions)
                .then(|| staged.join("extensions/fts.duckdb_extension")),
        },
        access: if cfg!(debug_assertions) {
            DictionaryAccess::DevelopmentWritable
        } else {
            DictionaryAccess::ReadOnly
        },
        resources,
        diagnostics_directory: data_root.join("logs").join("duckdb"),
        temporary_directory: None,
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
    service_startup::initialize(app, startup_store);
    crate::history_retention::initialize(app);
    Ok(())
}
