use yew::prelude::*;

use super::ambient_hanzi::AmbientHanzi;
use super::onboarding::OnboardingForm;
use crate::app::{AppStageTransition, StageEntrance};
use crate::platform::database::{context::DatabaseStatus, hooks::{use_database_commands, use_database_status, use_dictionary}};

#[derive(Properties, PartialEq)]
pub struct LandingProps {
    pub on_enter: Callback<MouseEvent>,
    #[prop_or_default]
    pub start_configuring: bool,
}

#[function_component(LandingPage)]
pub fn landing_page(props: &LandingProps) -> Html {
    let configuring = use_state_eq(|| props.start_configuring);
    let status = use_database_status();
    let ready = matches!(&status, DatabaseStatus::Ready(_));
    let dictionary = use_dictionary();
    let commands = use_database_commands();
    let retry = Callback::from(move |_: MouseEvent| commands.retry());
    let navigator = crate::platform::browser::use_browser_navigator();
    let copy_result = use_state_eq(|| None::<String>);
    let copy = {
        let copy_result = copy_result.clone();
        let details = match &status { DatabaseStatus::Failed(failure) => format!("{}\n{}", failure.code(), failure), _ => String::new() };
        Callback::from(move |_: MouseEvent| {
            let clipboard = navigator.clipboard();
            let details = details.clone();
            let copy_result = copy_result.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let result = zipeek_browser::clipboard::copy_hanzi(&clipboard, &details).await;
                copy_result.set(Some(if result.is_ok() { "Diagnostics copied" } else { "Could not copy diagnostics" }.into()));
            });
        })
    };
    let on_begin = {
        let configuring = configuring.clone();
        Callback::from(move |_: MouseEvent| { if ready && dictionary.database().is_ok() { configuring.set(true); } })
    };
    html! {
        <div class="relative isolate min-h-dvh overflow-hidden bg-[#20252c]">
            <img src="landing/panorama.webp" alt="" aria-hidden="true" class="pointer-events-none absolute inset-0 size-full object-cover brightness-[0.82]" />
            <AmbientHanzi />
            <div class="relative z-10">
                <StageEntrance>
                    <AppStageTransition stage={if *configuring && ready { "onboarding" } else { "landing" }}>
                        {if *configuring && ready {
                            html! { <OnboardingForm on_enter={props.on_enter.clone()} /> }
                        } else {
                            html! { <main data-component="welcome-landing" class="flex min-h-dvh items-center justify-center px-5 py-12">
                                <section class="border border-white/20 bg-[#161b22]/52 text-white shadow-[0_18px_64px_#10141c55] backdrop-blur-[8px] flex w-full max-w-3xl flex-col items-center gap-5 rounded-3xl px-6 py-10 text-center sm:px-10 sm:py-12">
                                    <div class="flex items-center gap-3 text-xl font-semibold">
                                        <img src="brand/favicon-32x32.png" alt="" class="size-9" />
                                        {"Zipeek"}
                                    </div>
                                    <h1 class="font-welcome-serif text-4xl font-semibold leading-tight tracking-tight sm:text-6xl">{"Discover Mandarin."}</h1>
                                    <p class="text-sm leading-relaxed text-white sm:text-[15px]">{"Explore words, understand characters and build lasting knowledge."}</p>
                                    {match &status {
                                        DatabaseStatus::Loading => html! { <p role="status" data-welcome-database-state="loading">{"Preparing dictionary…"}</p> },
                                        DatabaseStatus::Ready(_) => html! { <span data-welcome-database-state="ready" hidden=true /> },
                                        DatabaseStatus::Failed(failure) => html! {
                                            <section data-welcome-database-state="failed" role="alert" class="w-full rounded-xl border border-white/35 bg-black/30 p-4 text-left space-y-3">
                                                <h2 class="font-semibold">{failure.title()}</h2>
                                                <p data-database-error-message="" class="text-sm">{failure.message()}</p>
                                                <button type="button" data-database-retry="" onclick={retry} class="rounded-lg border border-white/40 px-4 py-2">{"Try again"}</button>
                                                <details data-component="technical-details" class="text-sm"><summary>{failure.code()}</summary><button type="button" onclick={copy} class="mt-2 rounded-lg border border-white/40 px-4 py-2">{"Copy details"}</button>{if let Some(result) = &*copy_result { html! { <p role="status">{result}</p> } } else { Html::default() }}<pre class="mt-2 max-h-40 overflow-auto whitespace-pre-wrap break-words">{failure.to_string()}</pre></details>
                                            </section>
                                        },
                                    }}
                                    <button type="button" data-welcome-enter="" disabled={!ready} onclick={on_begin} class="bg-[#f4f2ed] text-[#242930] transition-colors duration-[180ms] hover:bg-white disabled:opacity-50 disabled:cursor-not-allowed motion-reduce:transition-none mt-2 min-h-12 rounded-xl px-8 font-semibold focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-white">{"Get started"}</button>
                                </section>
                            </main> }
                        }}
                    </AppStageTransition>
                </StageEntrance>
            </div>
        </div>
    }
}
