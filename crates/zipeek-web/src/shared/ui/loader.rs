use zipeek_ui::feedback::{Spinner, SpinnerSize};
use yew::prelude::*;

#[derive(Debug, Clone, PartialEq, Properties)]
pub struct Props {}

#[function_component(Loader)]
pub fn loader(_props: &Props) -> Html {
    html! {
        <div
            data-loading="yew"
            class="loading-screen"
            role="status"
            aria-live="polite"
        >
            <div
                class="loading-panel"
            >
                <Spinner size={SpinnerSize::Large} />
                <p>
                    {"Preparing Zipeek"}
                </p>
                <p class="loading-detail">{"Loading the application and local dictionary…"}</p>
            </div>
        </div>
    }
}
