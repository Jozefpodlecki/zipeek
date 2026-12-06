use crate::platform::storage::personal_data::OpfsStore;
use yew::prelude::*;

#[hook]
pub fn use_local_storage() -> web_sys::Storage {
    use_context::<web_sys::Storage>().expect("Application local storage provider is required")
}

#[hook]
pub fn use_opfs_store() -> OpfsStore {
    use_context::<OpfsStore>().expect("Application opfs store provider is required")
}

#[hook]
pub fn use_app_storage_session() -> Option<super::AppStorageSession> {
    use_context::<Option<super::AppStorageSession>>()
        .expect("Application storage session provider is required")
}

#[hook]
pub fn use_storage_generation() -> Option<super::StorageGeneration> {
    use_context::<Option<super::StorageGeneration>>()
        .expect("Application storage generation provider is required")
}
