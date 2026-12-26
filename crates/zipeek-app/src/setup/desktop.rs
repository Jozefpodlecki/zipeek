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
    let new_window = tauri::menu::MenuItemBuilder::with_id("new-window", "New window").accelerator("CmdOrCtrl+N").build(app)?;
    let quit = tauri::menu::MenuItemBuilder::with_id("quit-application", "Quit").accelerator("CmdOrCtrl+Q").build(app)?;
    let file = tauri::menu::SubmenuBuilder::new(app, "File").item(&new_window).item(&quit).build()?;
    let menu = tauri::menu::MenuBuilder::new(app).item(&file).build()?;
    app.set_menu(menu)?;
    app.on_menu_event(|app, event| {
        match event.id().as_ref() {
            "new-window" => {
                let origin = app.webview_windows().into_values().find(|window| window.is_focused().unwrap_or(false)).or_else(|| app.get_webview_window("main"));
                if let Some(origin) = origin {
                    let app = app.clone();
                    tauri::async_runtime::spawn(async move {
                        let windows = app.state::<crate::windows::ApplicationWindows>().inner().clone();
                        if let Err(error) = windows.open(&origin).await {
                            use tauri::Emitter;
                            tracing::error!(event="window_creation_failed", %error);
                            if let Err(event_error) = app.emit_to(origin.label(), "zipeek-window-error", error) { tracing::error!(event="window_error_notification_failed", %event_error); }
                        }
                    });
                }
            }
            "quit-application" => {
                if let Err(error) = app.state::<crate::windows::ApplicationWindows>().request_close("main") { tracing::error!(event="application_quit_failed", %error); }
            }
            _ => {}
        }
    });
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
    Ok(())
}
