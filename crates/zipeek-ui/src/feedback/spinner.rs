use yew::prelude::*;

#[function_component(Spinner)]
pub fn spinner() -> Html {
    html! { <span class="loading-spinner" aria-hidden="true" /> }
}
