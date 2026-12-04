use super::DatabaseDebugService;
use yew::prelude::*;

#[hook]
pub fn use_database_debug_service() -> DatabaseDebugService {
    use_context::<DatabaseDebugService>()
        .expect("DatabaseDebugService requires a ready DatabaseBoundary")
}
