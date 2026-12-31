use yew::prelude::*;
#[cfg(debug_assertions)]
use zipeek_services::{refinement::RefinementService, diagnostic_logs::DiagnosticLogService};

use zipeek_services::{
    AppServices, RuntimeKind, ai::AiService, database::DatabaseService,
    file_export::NativeFileExportService, image::ImageService, lifecycle::LifecycleService,
    maintenance::MaintenanceService, process::ProcessService,
};

use crate::platform::service_management::*;
use zipeek_local_tls::service::ServiceKind;

#[hook]
pub fn use_ai_service() -> ServiceHandle {
    use_monitored_service(ServiceKind::Ai)
}

#[hook]
pub fn use_image_service() -> ServiceHandle {
    use_monitored_service(ServiceKind::Image)
}

#[hook]
pub fn use_local_speech_status() -> ServiceHandle {
    use_monitored_service(ServiceKind::Speech)
}

#[hook]
fn use_native_services() -> AppServices {
    use_context::<AppServices>().expect("Native service provider is required")
}

#[hook]
pub fn use_remote_speech_service() -> zipeek_services::remote_speech::RemoteSpeechService {
    use_native_services().remote_speech()
}

#[hook]
pub fn use_runtime_kind() -> RuntimeKind {
    use_native_services().runtime()
}

#[hook]
pub fn use_is_desktop() -> bool {
    use_runtime_kind().supports_desktop_controls()
}

#[hook]
pub fn use_native_storage() -> bool {
    use_runtime_kind().uses_native_database()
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

#[cfg(debug_assertions)]
#[hook]
pub fn use_refinement_service() -> RefinementService {
    use_native_services().refinement()
}

#[cfg(debug_assertions)]
#[hook]
pub fn use_diagnostic_logs() -> DiagnosticLogService {
    use_native_services().diagnostic_logs()
}
