use web_sys::Element;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_application::onboarding::DESKTOP_RELEASES_URL;
use crate::platform::browser::use_landing_download_available;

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
    let download_available = use_landing_download_available();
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
                    <img
                        src="brand/logo.svg"
                        alt=""
                        class="size-9"
                    />
                    {"Zipeek"}
                </div>
                <h1 class="font-welcome-serif text-4xl font-semibold leading-tight tracking-tight sm:text-6xl">
                    {"Discover Mandarin."}
                </h1>
                <p class="text-sm leading-relaxed text-white sm:text-[15px]">
                    {"Explore words, understand characters and build lasting knowledge."}
                </p>
                <WelcomeDatabaseStatus status={props.status.clone()} />
                <JourneyButton
                    disabled={!ready}
                    onclick={props.on_begin.clone()}
                />
                if download_available {
                    <div class="flex flex-col items-center gap-1 border-t border-white/20 pt-4 text-center">
                        <a
                            href={DESKTOP_RELEASES_URL}
                            target="_blank"
                            rel="noopener noreferrer"
                            data-landing-download=""
                            class="inline-flex min-h-11 items-center justify-center gap-2 rounded-lg px-4 text-sm font-semibold text-white underline underline-offset-4 hover:bg-white/10 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-white"
                        >
                            <span aria-hidden="true"><Icon data={IconData::LUCIDE_DOWNLOAD} width="18px" height="18px" /></span>
                            {"Download Zipeek"}
                        </a>
                        <p class="text-sm text-white/85">{"Get the desktop application for your computer."}</p>
                    </div>
                }
            </WelcomePanel>
        </main>
    }
}
