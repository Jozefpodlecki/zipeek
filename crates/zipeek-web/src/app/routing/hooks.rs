use yew::prelude::*;

use yew_router::prelude::*;

#[hook]
pub fn use_required_navigator() -> Navigator {
    use_navigator().expect("Routed component must be rendered inside a BrowserRouter")
}
