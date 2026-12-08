use gloo::events::EventListener;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{Event, HtmlVideoElement};
use yew::prelude::*;

use crate::platform::browser::use_browser_window;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub source: AttrValue,
}

#[function_component(WelcomeVideo)]
pub fn welcome_video(props: &Props) -> Html {
    let window = use_browser_window();
    let node = use_node_ref();
    let playing = use_state_eq(|| false);
    {
        let node = node.clone();
        let playing = playing.clone();
        let source = props.source.clone();
        use_effect_with(source, move |source| {
            let lifecycle = (|| {
                let video = node.cast::<HtmlVideoElement>()?;
                let document = window.document()?;
                let media = window
                    .match_media("(prefers-reduced-motion: reduce)")
                    .ok()
                    .flatten()?;
                let update = {
                    let video = video.clone();
                    let document = document.clone();
                    let media = media.clone();
                    let source = (*source).clone();
                    let playing = playing.clone();
                    move || {
                        if document.hidden() || media.matches() {
                            let _ = video.pause();
                            playing.set(false);
                            return;
                        }
                        if !video.has_attribute("src")
                            && video.set_attribute("src", source.as_str()).is_err()
                        {
                            playing.set(false);
                            return;
                        }
                        video.set_muted(true);
                        video.set_loop(true);
                        match video.play() {
                            Ok(promise) => {
                                let playing = playing.clone();
                                spawn_local(async move {
                                    if JsFuture::from(promise).await.is_err() {
                                        playing.set(false);
                                    }
                                });
                            }
                            Err(_) => playing.set(false),
                        }
                    }
                };
                let visibility = {
                    let update = update.clone();
                    EventListener::new(&document, "visibilitychange", move |_| update())
                };
                let motion = {
                    let update = update.clone();
                    EventListener::new(&media, "change", move |_| update())
                };
                update();
                Some((video, visibility, motion))
            })();
            move || {
                if let Some((video, visibility, motion)) = lifecycle {
                    drop((visibility, motion));
                    let _ = video.pause();
                    let _ = video.remove_attribute("src");
                    video.load();
                }
            }
        });
    }
    let onplaying = {
        let playing = playing.clone();
        Callback::from(move |_: Event| playing.set(true))
    };
    let onerror = {
        let playing = playing.clone();
        Callback::from(move |_: Event| playing.set(false))
    };
    let class = classes!(
        "absolute",
        "inset-0",
        "size-full",
        "object-cover",
        "motion-reduce:hidden",
        "motion-safe:transition-opacity",
        "duration-700",
        if *playing { "opacity-100" } else { "opacity-0" },
    );

    html! {
        <video
            ref={node}
            muted=true
            playsinline=true
            preload="none"
            {onplaying}
            {onerror}
            data-welcome-video=""
            {class}
        />
    }
}
