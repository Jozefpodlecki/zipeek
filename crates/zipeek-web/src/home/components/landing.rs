use web_sys::Element;
use yew::prelude::*;

use super::ambient_hanzi::AmbientHanzi;
use super::landing_content::LandingContent;
use super::onboarding::OnboardingForm;
use super::welcome_background::WelcomeBackground;
use crate::app::*;
use crate::platform::database::{context::DatabaseStatus, hooks::*};

#[derive(Properties, PartialEq)]
pub struct LandingProps {
    pub on_enter: Callback<MouseEvent>,
    #[prop_or_default]
    pub start_configuring: bool,
}

#[function_component(LandingPage)]
pub fn landing_page(props: &LandingProps) -> Html {
    let panel = use_state_eq(|| None::<Element>);
    let on_panel = {
        let panel = panel.clone();
        use_callback((), move |element: Element, _| panel.set(Some(element)))
    };
    let configuring = use_state_eq(|| props.start_configuring);
    let status = use_database_status();
    let ready = matches!(&status, DatabaseStatus::Ready(_));
    let dictionary = use_dictionary();
    let on_begin = {
        let configuring = configuring.clone();
        Callback::from(move |_: MouseEvent| {
            if ready && dictionary.database().is_ok() {
                configuring.set(true);
            }
        })
    };
    let show_onboarding = *configuring && ready;
    let stage = if show_onboarding {
        "onboarding"
    } else {
        "landing"
    };

    html! {
        <div class="relative isolate min-h-dvh overflow-hidden bg-[#20252c]">
            <WelcomeBackground />
            <AmbientHanzi panel={(*panel).clone()} />
            <div class="relative z-10">
                <StageEntrance>
                    <AppStageTransition {stage}>
                        if show_onboarding {
                            <OnboardingForm
                                on_enter={props.on_enter.clone()}
                                on_panel={on_panel.clone()}
                            />
                        } else {
                            <LandingContent
                                {status}
                                {on_begin}
                                {on_panel}
                            />
                        }
                    </AppStageTransition>
                </StageEntrance>
            </div>
        </div>
    }
}
