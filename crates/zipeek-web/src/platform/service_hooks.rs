use yew::prelude::*;

use zipeek_services::{
    AppServices, RuntimeKind, ai::AiService, database::DatabaseService,
    file_export::NativeFileExportService, image::ImageService, lifecycle::LifecycleService,
    maintenance::MaintenanceService, process::ProcessService,
};

use crate::platform::service_management::{ServiceContext, ServiceHandle};

#[hook]
fn use_service_context() -> ServiceContext {
    use_context::<ServiceContext>().expect("ServiceProvider must wrap the application")
}

#[hook]
pub fn use_ai_service() -> ServiceHandle {
    use_service_context().ai
}

#[hook]
pub fn use_image_service() -> ServiceHandle {
    use_service_context().image
}

#[hook]
pub fn use_local_speech_status() -> ServiceHandle {
    use_service_context().speech
}

#[hook]
fn use_native_services() -> AppServices {
    use_context::<AppServices>().expect("Native service provider is required")
}

#[hook]
pub fn use_is_desktop() -> bool {
    use_native_services().runtime() == RuntimeKind::Desktop
}

#[hook]
pub fn use_database_service() -> DatabaseService {
    use_native_services().database()
}

#[hook]
pub fn use_native_ai() -> AiService {
    use_native_services().ai()
}

#[hook]
pub fn use_native_image() -> ImageService {
    use_native_services().image()
}

#[hook]
pub fn use_native_file_export() -> NativeFileExportService {
    use_native_services().file_export()
}

#[hook]
pub fn use_native_process() -> ProcessService {
    use_native_services().process()
}

#[hook]
pub fn use_native_maintenance() -> MaintenanceService {
    use_native_services().maintenance()
}

#[hook]
pub fn use_native_lifecycle() -> LifecycleService {
    use_native_services().lifecycle()
}
