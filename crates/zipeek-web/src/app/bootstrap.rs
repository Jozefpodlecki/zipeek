use web_sys::console::error_1;

use web_sys::Document;

use crate::app::environment::AppEnvironment;

pub fn setup(environment: &AppEnvironment) {
    if let Err(error) = environment
        .theme_manager
        .apply(environment.theme_manager.load())
    {
        log::warn!("Could not apply initial theme: {error}");
    }

    let appearance = environment.preferences.appearance();
    if let Err(error) = environment.appearance_manager.apply(&appearance) {
        log::warn!("Could not apply initial appearance: {error:?}");
    }
}

pub fn show_fatal_error(document: Option<&Document>, message: &str) {
    error_1(&message.into());
    let Some(document) = document else {
        return;
    };
    display_fatal_error(document);
}

fn display_fatal_error(document: &Document) {
    if let Some(root) = document.get_element_by_id("root") {
        let _ = root.set_attribute("hidden", "");
    }
    if let Some(error) = document.get_element_by_id("error") {
        let _ = error.remove_attribute("hidden");
    }
}
