use crate::platform::database::context::DatabaseCommands;
use crate::platform::database::context::DatabaseStatus;
use crate::platform::database::context::Dictionary;
use crate::platform::database::queries::DatabaseDebugService;
use crate::platform::database::queries::WordQueryService;
use yew::prelude::*;

#[hook]
pub fn use_dictionary() -> Dictionary {
    use_context::<Dictionary>().expect("Dictionary provider is missing; mount DatabaseProvider")
}

#[hook]
pub fn use_word_query_service() -> WordQueryService {
    use_context::<WordQueryService>()
        .expect("WordQueryService requires a ready DatabaseBoundary")
}

#[hook]
pub(crate) fn use_database_debug_service() -> DatabaseDebugService {
    use_context::<DatabaseDebugService>()
        .expect("DatabaseDebugService requires a ready DatabaseBoundary")
}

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
