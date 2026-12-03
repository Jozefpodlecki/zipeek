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
