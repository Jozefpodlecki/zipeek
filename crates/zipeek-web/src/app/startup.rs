use std::error::Error as StdError;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use wasm_logger::{Config, init};
use web_sys::{Window, window};
use yew::Renderer;
use zipeek_plugin_web::ProductComposition;

use super::bootstrap::{setup, show_fatal_error};
use super::environment::AppEnvironment;
use super::reset::mount_if_requested;
use super::root::App;
use crate::platform::storage::AppStorageSession;

pub fn run(composition: ProductComposition) -> Result<(), Box<dyn StdError>> {
    super::product::initialize(composition)?;
    console_error_panic_hook::set_once();
    let window = window().ok_or("Browser window unavailable")?;
    let document = window.document();
    if mount_if_requested(window.clone()).map_err(|message| {
        show_fatal_error(document.as_ref(), &message);
        message
    })? {
        return Ok(());
    }
    spawn_local(async move {
        let session = match AppStorageSession::optional(&window.navigator()) {
            Ok(session) => session,
            Err(error) => {
                show_fatal_error(document.as_ref(), &error.to_string());
                return;
            }
        };
        if let Some(session) = &session {
            if let Err(error) = session.acquire(window.unchecked_ref()).await {
                show_fatal_error(document.as_ref(), &error.to_string());
                return;
            }
        }
        if let Err(error) = start_application(window, session).await {
            show_fatal_error(document.as_ref(), &error.to_string());
        }
    });
    Ok(())
}

async fn start_application(
    window: Window,
    storage_session: Option<AppStorageSession>,
) -> Result<(), Box<dyn StdError>> {
    let environment = AppEnvironment::new(window, storage_session).await?;
    let level = environment
        .try_get_log_level_from_local_storage("RUST_LOG")
        .unwrap_or(if cfg!(debug_assertions) {
            log::Level::Debug
        } else {
            log::Level::Info
        });
    init(Config::new(level));

    setup(&environment);
    Renderer::<App>::with_root_and_props(environment.root.clone().into(), environment).render();
    Ok(())
}
