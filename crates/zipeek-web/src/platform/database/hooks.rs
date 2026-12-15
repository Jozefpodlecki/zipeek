use crate::platform::database::context::DatabaseCommands;
use crate::platform::database::context::DatabaseStatus;
use yew::prelude::*;

pub use zipeek_plugin_web::contexts::dictionary::use_dictionary;

#[hook]
pub fn use_database_status() -> DatabaseStatus {
    use_context::<DatabaseStatus>()
        .expect("DatabaseStatus provider is missing; mount DatabaseProvider")
}

#[hook]
pub fn use_database_commands() -> DatabaseCommands {
    use_context::<DatabaseCommands>()
        .expect("DatabaseCommands provider is missing; mount DatabaseProvider")
}
