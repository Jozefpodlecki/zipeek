use yew::prelude::*;

#[hook]
pub fn use_ai_runtime() -> crate::platform::ai::AiRuntime {
    use_context::<crate::platform::ai::AiRuntime>().expect("Application ai provider is required")
}
