use zipeek_browser::motion::motion_preference;
use zipeek_ui::layout::FlowStyle;
use zipeek_ui::typography::Typography;
mod state;

use crate::StrokeReplay;
use zipeek_plugin_web::contexts::hanzi::use_hanzi_repository;
use zipeek_services::hanzi::GlyphReference;
use zipeek_plugin_web::contexts::browser::use_browser_window;
use zipeek_plugin_web::contexts::preferences::use_preferences_store;
use gloo::{events::EventListener, timers::callback::Timeout};
use state::{PreviewAction, PreviewState};
use std::{cell::Cell, collections::BTreeMap, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_hanzi_writing::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;

const CHARACTER_LIMIT: usize = 12;

#[derive(Properties, PartialEq)]
pub struct HanziStrokePreviewProps {
    pub text: String,
    pub namespace: AttrValue,
    #[prop_or(AttrValue::from("zh-Hans"))]
    pub language: AttrValue,
}

#[function_component(HanziStrokePreview)]
pub fn hanzi_stroke_preview(props: &HanziStrokePreviewProps) -> Html {
    let queries = use_hanzi_repository();
    let window = use_browser_window();
    let preferences = use_preferences_store();
    let speed = preferences.read().hanzi_animation_speed;
    let characters: Vec<_> = props
        .text
        .chars()
        .filter(|c| is_hanzi_character(*c))
        .take(CHARACTER_LIMIT)
        .collect();
    let initial = characters.clone();
    let state = use_reducer_eq(move || PreviewState::new(initial));
    let reduced = use_state_eq(|| false);
    {
        let reduced = reduced.clone();
        let state = state.clone();
        use_effect_with(window, move |window| {
            let media = match motion_preference(window) {
                Ok(media) => media,
                Err(error) => {
                    log::warn!("Could not read motion preference: {error:?}");
                    None
                }
            };
            let listener = media.map(|media| {
                reduced.set(media.matches());
                let target = media.clone();
                EventListener::new(&target, "change", move |_| {
                    reduced.set(media.matches());
                    state.dispatch(PreviewAction::Stop);
                })
            });
            move || drop(listener)
        });
    }
    {
        let state = state.clone();
        use_effect_with((characters, queries), move |(characters, queries)| {
            let alive = Rc::new(Cell::new(true));
            let active = alive.clone();
            let characters = characters.clone();
            let queries = queries.clone();
            state.dispatch(PreviewAction::Reset(characters.clone()));
            spawn_local(async move {
                let mut cache = BTreeMap::<char, Result<GlyphReference, String>>::new();
                for (index, character) in characters.into_iter().enumerate() {
                    if !active.get() {
                        break;
                    }
                    let result = if let Some(result) = cache.get(&character) {
                        result.clone()
                    } else {
                        let result = queries
                            .stroke_reference(character)
                            .await
                            .map_err(|error| error.to_string());
                        cache.insert(character, result.clone());
                        result
                    };
                    if active.get() {
                        state.dispatch(PreviewAction::Loaded(index, result));
                    }
                }
            });
            move || alive.set(false)
        });
    }
    {
        let state = state.clone();
        use_effect_with((speed, *reduced), move |_| {
            state.dispatch(PreviewAction::Stop)
        });
    }
    {
        let state = state.clone();
        let count = state
            .active
            .and_then(|active| state.references.get(active.index))
            .and_then(|value| value.as_ref())
            .and_then(|value| value.as_ref().ok())
            .map_or(0, |value| value.strokes.len());
        use_effect_with(
            (state.active, speed, *reduced, count),
            move |(active, speed, reduced, count)| {
                let timer = active.map(|active| {
                    let duration = if *reduced {
                        1
                    } else {
                        count * speed.stroke_interval_ms() + 200
                    };
                    Timeout::new(duration as u32, move || {
                        state.dispatch(PreviewAction::Finished(active.epoch))
                    })
                });
                move || drop(timer)
            },
        );
    }
    if state.characters.is_empty() {
        return Html::default();
    }
    let play_all = {
        let state = state.clone();
        Callback::from(move |_| state.dispatch(PreviewAction::PlayAll))
    };
    html! {
        <section
            data-component="hanzi-stroke-preview"
            class="space-y-3 border-t border-line pt-4"
            aria-label="Stroke order"
        >
            <div class="flex flex-wrap items-center justify-between gap-3">
                <h2 class={Typography::Heading.class()}>{"Stroke order"}</h2>
                <Button
                    on_click={play_all}
                    disabled={!state.ready()}
                    class="inline-flex min-h-10 items-center gap-2 rounded-lg px-3 text-sm text-accent hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-40"
                    data={DataAttributes::default().with("data-stroke-play-all", "")}
                >
                    <Icon
                        data={IconData::LUCIDE_PLAY}
                        width="16"
                        height="16"
                    />{"Play all"}
                </Button>
            </div>
            <div class={FlowStyle::WrappingRow.class()}>
                {for state.characters.iter().enumerate().map(|(index, character)| {
                    let reference = state.references[index].as_ref();
                    let playing = state.active.filter(|active| active.index == index);
                    let on_play = {
                        let state = state.clone();
                        Callback::from(move |_| state.dispatch(PreviewAction::Play(index)))
                    };
                    let label = format!("Play stroke order for {character}");
                    html! {
                        <div
                            key={index}
                            class="w-20 space-y-1"
                        >
                            <Button
                                on_click={on_play}
                                disabled={!matches!(reference, Some(Ok(_)))}
                                label={label.clone()}
                                title={label}
                                pressed={playing.is_some().to_string()}
                                class="relative block aspect-square w-full rounded-lg border border-line bg-raised text-ink hover:border-accent focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50"
                                data={DataAttributes::default().with("data-stroke-character", character.to_string())}
                            >
                                if let Some(Ok(reference)) = reference {
                                    <svg
                                        viewBox="0 0 1024 1024"
                                        aria-hidden="true"
                                        class="h-full w-full"
                                    >
                                        <path
                                            d="M 512 0 V 1024 M 0 512 H 1024"
                                            stroke="currentColor"
                                            stroke-opacity="0.12"
                                            stroke-dasharray="24 24"
                                            fill="none"
                                        />
                                        <g transform="scale(1 -1) translate(0 -900)">
                                            if let Some(active) = playing {
                                                {for reference.strokes.iter().map(|path| html! { <path d={path.clone()} fill="currentColor" opacity="0.12" /> })}
                                                if let Ok(strokes) = reference_medians(&reference.medians, reference.strokes.len()) {
                                                    <StrokeReplay
                                                        key={active.epoch}
                                                        paths={reference.strokes.clone()}
                                                        strokes={strokes}
                                                        namespace={format!("{}-{index}-{}", props.namespace, active.epoch)}
                                                        speed={speed}
                                                        fill="currentColor"
                                                    />
                                                }
                                            } else {
                                                {for reference.strokes.iter().map(|path| html! { <path d={path.clone()} fill="currentColor" /> })}
                                            }
                                        </g>
                                    </svg>
                                } else {
                                    <span
                                        lang={props.language.clone()}
                                        class="text-4xl"
                                    >{character}</span>
                                }
                            </Button>
                            <p
                                class="text-center text-xs text-muted"
                                role="status"
                            >
                                {match reference {
                                    None => "Loading",
                                    Some(Err(_)) => "Unavailable",
                                    Some(Ok(_)) if playing.is_some() => "Playing",
                                    Some(Ok(_)) => "Replay",
                                }}
                            </p>
                        </div>
                    }
                })}
            </div>
            if props.text.chars().filter(|c| is_hanzi_character(*c)).count() > CHARACTER_LIMIT {
                <p class={Typography::Caption.class()}>{"Showing the first 12 characters."}</p>
            }
        </section>
    }
}
