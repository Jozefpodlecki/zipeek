#![allow(dead_code)]
#![allow(unused)]
#![allow(private_interfaces)]
#![allow(unused_imports)]

#[cfg(target_arch = "wasm32")]
mod app;
#[cfg(target_arch = "wasm32")]
pub mod appearance;
#[cfg(target_arch = "wasm32")]
pub mod components;
#[cfg(target_arch = "wasm32")]
pub mod contexts;
#[cfg(target_arch = "wasm32")]
mod env;
#[cfg(target_arch = "wasm32")]
mod font_preference;
#[cfg(target_arch = "wasm32")]
pub mod hooks;
#[cfg(target_arch = "wasm32")]
pub mod models;
#[cfg(target_arch = "wasm32")]
pub mod pages;
#[cfg(target_arch = "wasm32")]
mod preferences;
#[cfg(target_arch = "wasm32")]
mod reducers;
#[cfg(target_arch = "wasm32")]
pub mod route;
#[cfg(target_arch = "wasm32")]
mod services;
#[cfg(target_arch = "wasm32")]
mod setup;
#[cfg(target_arch = "wasm32")]
pub mod theme;
#[cfg(target_arch = "wasm32")]
mod theme_motion;

#[cfg(target_arch = "wasm32")]
pub use app::*;
#[cfg(target_arch = "wasm32")]
pub use env::*;
#[cfg(target_arch = "wasm32")]
pub use services::app_reset::{
    acquire_app_storage_session, mount_if_requested as mount_reset_if_requested,
};
#[cfg(target_arch = "wasm32")]
pub use setup::{setup, show_fatal_error};

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "pages/practice/vocabulary_exercises/character/mod.rs"]
mod character;
#[cfg(all(test, not(target_arch = "wasm32")))]
include!("native_tests/character_builder_contract.rs");
#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "services/practice_session_store/assessment.rs"]
mod assessment;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod services {
    pub(crate) mod practice_session_store {
        pub(crate) use crate::assessment::*;
    }
}
#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "pages/practice/local_quiz_session/assessment.rs"]
mod quiz_assessment;
#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "pages/practice/local_quiz_session/state.rs"]
mod state;
#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "pages/practice/local_session/summary/totals.rs"]
mod totals;
#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "components/desktop_maintenance/state.rs"]
mod maintenance_state;
#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "components/providers/notification_provider/state.rs"]
mod notification_state;
#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "pages/practice/generated_session/translation/state.rs"]
mod translation_state;
#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "services/database/error.rs"]
pub mod error;
#[cfg(all(test, not(target_arch = "wasm32")))]
pub use error::DbError;
#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "services/database/stroke_reference.rs"]
mod stroke_reference;
#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "services/database/row.rs"]
mod row;

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "pages/system/docs/model.rs"]
mod model;
#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "pages/system/docs/explorer_state.rs"]
mod explorer_state;
