use yew::prelude::*;

use crate::platform::service_management::ServiceContext;
use crate::platform::service_management::ServiceHandle;

#[hook]
pub fn use_ai_service() -> ServiceHandle {
    use_context::<ServiceContext>()
        .expect("ServiceProvider must wrap the application")
        .ai
}

#[hook]
pub fn use_image_service() -> ServiceHandle {
    use_context::<ServiceContext>()
        .expect("ServiceProvider must wrap the application")
        .image
}

#[hook]
pub fn use_local_speech_status() -> ServiceHandle {
    use_context::<ServiceContext>()
        .expect("ServiceProvider must wrap the application")
        .speech
}

use zipeek_services::{AppServices, RuntimeKind};

#[hook]
fn use_native_services() -> AppServices {
    use_context::<AppServices>().expect("Native service provider is required")
}

#[hook]
pub(crate) fn use_is_desktop() -> bool {
    use_native_services().runtime() == RuntimeKind::Desktop
}

#[hook]
pub(crate) fn use_native_database() -> zipeek_services::database::DatabaseService {
    use_native_services().database()
}

#[hook]
pub(crate) fn use_native_ai() -> zipeek_services::ai::AiService {
    use_native_services().ai()
}

#[hook]
pub(crate) fn use_native_image() -> zipeek_services::image::ImageService {
    use_native_services().image()
}

#[hook]
pub(crate) fn use_native_file_export() -> zipeek_services::file_export::NativeFileExportService {
    use_native_services().file_export()
}

#[hook]
pub(crate) fn use_native_process() -> zipeek_services::process::ProcessService {
    use_native_services().process()
}

#[hook]
pub(crate) fn use_native_maintenance() -> zipeek_services::maintenance::MaintenanceService {
    use_native_services().maintenance()
}

#[hook]
pub(crate) fn use_native_lifecycle() -> zipeek_services::lifecycle::LifecycleService {
    use_native_services().lifecycle()
}
