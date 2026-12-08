use web_sys::Element;
use yew::prelude::*;

use super::database_status::WelcomeDatabaseStatus;
use super::journey_button::JourneyButton;
use super::welcome_panel::WelcomePanel;
use crate::platform::database::context::DatabaseStatus;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub status: DatabaseStatus,
    pub on_begin: Callback<MouseEvent>,
    pub on_panel: Callback<Element>,
}

#[function_component(LandingContent)]
pub fn landing_content(props: &Props) -> Html {
    let ready = matches!(&props.status, DatabaseStatus::Ready(_));

    html! {
        <main
            data-component="welcome-landing"
            class="flex min-h-dvh items-center justify-center px-5 py-12"
        >
            <WelcomePanel
                on_panel={props.on_panel.clone()}
                class={classes!("items-center", "px-6", "py-10", "text-center", "sm:px-10", "sm:py-12")}
            >
                <div class="flex items-center gap-3 text-xl font-semibold">
                    <img src="brand/logo.svg" alt="" class="size-9" />
                    {"Zipeek"}
                </div>
                <h1 class="font-welcome-serif text-4xl font-semibold leading-tight tracking-tight sm:text-6xl">
                    {"Discover Mandarin."}
                </h1>
                <p class="text-sm leading-relaxed text-white sm:text-[15px]">
                    {"Explore words, understand characters and build lasting knowledge."}
                </p>
                <WelcomeDatabaseStatus status={props.status.clone()} />
                <JourneyButton disabled={!ready} onclick={props.on_begin.clone()} />
            </WelcomePanel>
        </main>
    }
}
