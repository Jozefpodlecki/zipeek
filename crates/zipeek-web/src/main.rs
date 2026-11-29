use web_sys::window;

#[cfg(target_arch = "wasm32")]
use std::error::Error as StdError;
use web_sys::Window;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_futures::spawn_local;

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    eprintln!("zipeek-web runs in a browser; build for wasm32-unknown-unknown");
}

#[cfg(target_arch = "wasm32")]
use wasm_logger::{Config, init};
#[cfg(target_arch = "wasm32")]
use yew::Renderer;
#[cfg(target_arch = "wasm32")]
use zipeek_web::*;

#[cfg(target_arch = "wasm32")]
fn main() -> Result<(), Box<dyn StdError>> {
    console_error_panic_hook::set_once();
    let window = window().ok_or("Browser window unavailable")?;
    let document = window.document();
    if mount_reset_if_requested(window.clone()).map_err(|message| {
        show_fatal_error(document.as_ref(), &message);
        message
    })? {
        return Ok(());
    }
    spawn_local(async move {
        if let Err(message) = acquire_app_storage_session().await {
            show_fatal_error(document.as_ref(), &message);
            return;
        }
        if let Err(error) = start_application(window) {
            show_fatal_error(document.as_ref(), &error.to_string());
        }
    });
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn start_application(window: Window) -> Result<(), Box<dyn StdError>> {
    let environment = AppEnvironment::new(window)?;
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
