use std::collections::HashMap;

use yew::prelude::*;

use crate::practice::session_ui::creature_progress::CreatureProgress;

use super::ambient::PracticeAmbientVocabulary;
use super::lifecycle::TransitionState;
use super::progress::SessionProgress;

#[derive(Properties, PartialEq)]
pub struct SessionLayoutProps {
    pub progress: Option<SessionProgress>,
    pub vocabulary: Option<HashMap<String, String>>,
    pub state: TransitionState,
    pub showing_summary: bool,
    pub children: Children,
}

#[function_component(SessionLayout)]
pub fn session_layout(props: &SessionLayoutProps) -> Html {
    let panel = use_node_ref();
    html! {
        <div class="relative isolate w-full">
            if let Some(vocabulary) = &props.vocabulary {
                <PracticeAmbientVocabulary vocabulary={vocabulary.clone()} panel={panel.clone()} />
            }
            <main ref={panel}
                data-component="local-practice-session-page"
                data-state={props.state.as_str()}
                class={classes!("relative", "mx-auto", "flex", "min-h-dvh", "w-full", "max-w-4xl", "flex-col", "px-3", "py-4", "sm:px-5", "sm:py-6", props.showing_summary.then_some("justify-center"))}
            >
                <div class="mb-1 flex min-h-24 w-full shrink-0 items-center justify-center" data-practice-session-toolbar="">
                    if let Some(progress) = &props.progress {
                        <CreatureProgress completed={progress.completed} total={progress.total} endless={progress.endless} />
                    }
                </div>
                <div class="w-full min-w-0" data-practice-progress-layout="top">
                    <div class="relative mx-auto w-full max-w-3xl" data-practice-exercise-workspace="">
                        {for props.children.iter()}
                    </div>
                </div>
            </main>
        </div>
    }
}
