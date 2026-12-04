use crate::app::StageAnimation;
use crate::app::StageAnimator;
use crate::platform::browser::use_browser_window;
use crate::platform::performance_clock::use_performance_clock;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct BrowseFadeProps {
    pub generation: u64,
    pub children: Children,
}

#[function_component(BrowseFade)]
pub fn browse_fade(props: &BrowseFadeProps) -> Html {
    let cap_window = use_browser_window();
    let clock = use_performance_clock();
    let region = use_node_ref();
    {
        let region = region.clone();
        let window = cap_window.clone();
        use_effect_with(props.generation, move |generation| {
            let handle = (*generation != 0).then(|| {
                StageAnimator::new(clock, region, window).play(
                    StageAnimation::Entrance,
                    0.15,
                    None,
                    None,
                )
            });
            move || drop(handle)
        });
    }
    html! { <div ref={region} class="browse-fade min-h-full h-full">{for props.children.iter()}</div> }
}
