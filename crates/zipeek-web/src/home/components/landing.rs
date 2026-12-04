use yew::prelude::*;

use super::ambient_hanzi::AmbientHanzi;
use super::onboarding::OnboardingForm;
use crate::app::{AppStageTransition, StageEntrance};

#[derive(Properties, PartialEq)]
pub struct LandingProps {
    pub on_enter: Callback<MouseEvent>,
}

#[function_component(LandingPage)]
pub fn landing_page(props: &LandingProps) -> Html {
    let configuring = use_state_eq(|| false);
    let on_begin = {
        let configuring = configuring.clone();
        Callback::from(move |_: MouseEvent| configuring.set(true))
    };
    let on_back = {
        let configuring = configuring.clone();
        Callback::from(move |_: MouseEvent| configuring.set(false))
    };
    html! {
        <div class="relative isolate min-h-dvh overflow-hidden bg-[#20252c]">
            <img src="landing/panorama.webp" alt="" aria-hidden="true" class="pointer-events-none absolute inset-0 size-full object-cover brightness-[0.82]" />
            <AmbientHanzi />
            <div class="relative z-10">
                <StageEntrance>
                    <AppStageTransition stage={if *configuring { "onboarding" } else { "landing" }}>
                        {if *configuring {
                            html! { <OnboardingForm on_enter={props.on_enter.clone()} on_back={on_back} /> }
                        } else {
                            html! { <main data-component="welcome-landing" class="flex min-h-dvh items-center justify-center px-5 py-12">
                                <section class="border border-white/20 bg-[#161b22]/85 text-white shadow-[0_18px_64px_#10141c55] backdrop-blur-[14px] flex w-full max-w-2xl flex-col items-center gap-5 rounded-3xl px-6 py-10 text-center sm:px-10 sm:py-12">
                                    <div class="flex items-center gap-3 text-xl font-semibold">
                                        <img src="brand/favicon-32x32.png" alt="" class="size-9" />
                                        {"Zipeek"}
                                    </div>
                                    <h1 class="text-4xl font-extrabold tracking-tight sm:text-6xl">{"Discover Mandarin."}</h1>
                                    <p class="max-w-lg text-base leading-relaxed text-white/85 sm:text-lg">{"Explore words, understand characters and build lasting knowledge."}</p>
                                    <button type="button" data-welcome-enter="" onclick={on_begin} class="bg-[#f4f2ed] text-[#242930] transition-colors duration-[180ms] hover:bg-white motion-reduce:transition-none mt-2 min-h-12 rounded-xl px-8 font-semibold focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-white">{"Get started"}</button>
                                </section>
                            </main> }
                        }}
                    </AppStageTransition>
                </StageEntrance>
            </div>
        </div>
    }
}
