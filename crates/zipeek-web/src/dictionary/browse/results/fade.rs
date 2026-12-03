use crate::app::hooks::use_app_environment;
use crate::app::hooks::use_performance_clock;
use crate::app::stage_transition::StageAnimator;
use crate::app::stage_transition::StageAnimation;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub(super) struct BrowseFadeProps {
    pub generation: u64,
    pub children: Children,
}

#[function_component(BrowseFade)]
pub(super) fn browse_fade(props: &BrowseFadeProps) -> Html {
    let environment = use_app_environment();
    let clock = use_performance_clock();
    let region = use_node_ref();
    {
        let region = region.clone();
        let window = environment.window.clone();
        use_effect_with(props.generation, move |generation| {
            let handle = (*generation != 0).then(|| {
                StageAnimator::new(clock, region, window).play(StageAnimation::Entrance, 0.15, None, None)
            });
            move || drop(handle)
        });
    }
    html! { <div ref={region} class="browse-fade min-h-full h-full">{for props.children.iter()}</div> }
}
