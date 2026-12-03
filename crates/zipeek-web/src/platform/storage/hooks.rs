use yew::prelude::*;

#[hook]
pub(crate) fn use_local_storage() -> web_sys::Storage {
    use_context::<web_sys::Storage>().expect("Application local storage provider is required")
}

#[hook]
pub(crate) fn use_opfs_store() -> crate::platform::storage::personal_data::OpfsStore {
    use_context::<crate::platform::storage::personal_data::OpfsStore>().expect("Application opfs store provider is required")
}
