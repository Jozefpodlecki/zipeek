use yew::prelude::*;

use super::welcome_video::WelcomeVideo;

#[derive(Properties, PartialEq)]
pub struct Props {
    #[prop_or_default]
    pub video_src: Option<AttrValue>,
}

#[function_component(WelcomeBackground)]
pub fn welcome_background(props: &Props) -> Html {
    html! {
        <div
            aria-hidden="true"
            class="pointer-events-none absolute inset-0 overflow-hidden brightness-[0.82]"
        >
            <img
                src="landing/panorama.webp"
                alt=""
                draggable="false"
                class="absolute inset-0 size-full select-none object-cover"
            />
            if let Some(source) = &props.video_src {
                <WelcomeVideo
                    key={source.to_string()}
                    source={source.clone()}
                />
            }
        </div>
    }
}
