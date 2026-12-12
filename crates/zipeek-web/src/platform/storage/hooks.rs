use super::AppStorageSession;
use crate::platform::storage::personal_data::OpfsStore;
use web_sys::Storage;
use yew::prelude::*;
use zipeek_browser::storage::StorageGeneration;

#[hook]
pub fn use_local_storage() -> Storage {
    use_context::<Storage>().expect("Application local storage provider is required")
}

#[hook]
pub fn use_opfs_store() -> OpfsStore {
    use_context::<OpfsStore>().expect("Application opfs store provider is required")
}

#[hook]
pub fn use_app_storage_session() -> Option<AppStorageSession> {
    use_context::<Option<AppStorageSession>>()
        .expect("Application storage session provider is required")
}

#[hook]
pub fn use_storage_generation() -> Option<StorageGeneration> {
    use_context::<Option<StorageGeneration>>()
        .expect("Application storage generation provider is required")
}
