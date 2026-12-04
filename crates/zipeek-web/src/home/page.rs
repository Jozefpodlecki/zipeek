use yew::prelude::*;

use super::dashboard::HomeDashboard;

#[derive(Debug, Clone, PartialEq, Properties)]
pub struct Props {}

#[function_component(Home)]
pub fn home(_props: &Props) -> Html {
    html! {
        <main
            data-component="home-page"
            data-home=""
            class="mx-auto flex w-full max-w-6xl flex-col gap-4"
        >
            <HomeDashboard />
        </main>
    }
}
