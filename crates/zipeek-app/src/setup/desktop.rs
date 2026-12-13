use std::error::Error as StdError;
use crate::updates::NativeUpdates;
use tauri::path::BaseDirectory;
use tauri::{App, Manager};
use zipeek_native::downloads::NativeDownloads;
#[cfg(debug_assertions)]
use zipeek_native::{lexical_sources::NativeLexicalSources, refinement::NativeRefinement};

use std::path::PathBuf;
use zipeek_native::database::{DatabasePaths, DictionaryAccess, DictionarySource, FtsProvider, NativeDatabase};
use zipeek_native::multiplayer::NativeMultiplayer;
use zipeek_native::services::{
    NativeServices, ai::NativeAi, image::NativeImage, speech::NativeSpeech,
};

pub(super) fn setup(app: &mut App, data_root: PathBuf) -> Result<(), Box<dyn StdError>> {
    app.manage(NativeDownloads::new(data_root.clone())?);
    app.manage(NativeUpdates::new(app.handle()));
    app.manage(NativeServices::new(data_root.join("services")));
    app.manage(NativeMultiplayer::default());
    let paths = app.path();
    let staged = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("binaries");
    app.manage(NativeDatabase::new(DatabasePaths {
        dictionary: DictionarySource::Desktop {
            resource: paths.resolve("dictionary/hanzi.duckdb", BaseDirectory::Resource).ok(),
            staged: staged.join("dictionary/hanzi.duckdb"),
        },
        personal: Some(data_root.join("zipeek-personal.duckdb")),
        fts: FtsProvider::SignedExtension {
            resource: paths.resolve("extensions/fts.duckdb_extension", BaseDirectory::Resource).ok(),
            development_fallback: cfg!(debug_assertions).then(|| staged.join("extensions/fts.duckdb_extension")),
        },
        access: if cfg!(debug_assertions) { DictionaryAccess::DevelopmentWritable } else { DictionaryAccess::ReadOnly },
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
    Ok(())
}
