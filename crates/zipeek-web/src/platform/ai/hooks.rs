use crate::platform::ai::AiRuntime;
use yew::prelude::*;

#[hook]
pub fn use_ai_runtime() -> AiRuntime {
    use_context::<AiRuntime>().expect("Application ai provider is required")
}
