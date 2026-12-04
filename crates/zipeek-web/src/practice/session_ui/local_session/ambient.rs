use crate::platform::browser::use_browser_window;
use crate::practice::use_practice_repository;
use crate::settings::use_preferences_service;
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet, VecDeque},
    rc::Rc,
};

use gloo::timers::callback::Interval;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::dictionary::use_word_query_service;
use crate::practice::session_ui::vocabulary_exercises::load_words;

#[derive(Properties, PartialEq)]
pub struct AmbientVocabularyProps {
    pub vocabulary: HashMap<String, String>,
}

#[derive(Clone, PartialEq)]
struct AmbientWord {
    text: String,
    top: u32,
    right: bool,
    visible: bool,
}

fn random_word(text: String) -> AmbientWord {
    AmbientWord {
        text,
        top: 10 + (js_sys::Math::random() * 75.0) as u32,
        right: js_sys::Math::random() < 0.5,
        visible: true,
    }
}

#[function_component(PracticeAmbientVocabulary)]
pub fn practice_ambient_vocabulary(props: &AmbientVocabularyProps) -> Html {
    let cap_preferences = use_preferences_service();
    let cap_window = use_browser_window();
    let queries = use_word_query_service();
    let practice = use_practice_repository();
    let enabled = cap_preferences.read().ambient_practice_vocabulary;
    let reduced_motion = cap_window
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|query| query.matches());
    let word = use_state_eq(|| None::<AmbientWord>);
    {
        let word = word.clone();
        let queries = queries.clone();
        use_effect_with(
            (enabled && !reduced_motion, props.vocabulary.clone()),
            move |(enabled, vocabulary)| {
                let alive = Rc::new(Cell::new(true));
                let busy = Rc::new(Cell::new(false));
                let pool = Rc::new(RefCell::new(VecDeque::<String>::new()));
                let exclusions = Rc::new(RefCell::new(None::<HashSet<char>>));
                let current = Rc::new(RefCell::new(None::<AmbientWord>));
                word.set(None);
                let timer = if *enabled {
                    let active = alive.clone();
                    let initial_exclusions = Rc::clone(&exclusions);
                    let vocabulary = vocabulary.clone();
                    let initial_queries = practice.clone();
                    spawn_local(async move {
                        match load_words(&initial_queries, &vocabulary, false).await {
                            Ok(words) if active.get() => {
                                *initial_exclusions.borrow_mut() = Some(
                                    words
                                        .iter()
                                        .flat_map(|word| word.simplified.chars())
                                        .collect(),
                                );
                            }
                            Err(error) => {
                                log::warn!("Ambient vocabulary source unavailable: {error}")
                            }
                            _ => {}
                        }
                    });
                    let alive = alive.clone();
                    let exclusions = exclusions.clone();
                    let queries = queries.clone();
                    Some(Interval::new(2600, move || {
                        if !alive.get() || exclusions.borrow().is_none() {
                            return;
                        }
                        if let Some(previous) =
                            current.borrow_mut().as_mut().filter(|item| item.visible)
                        {
                            previous.visible = false;
                            word.set(Some(previous.clone()));
                            return;
                        }
                        if js_sys::Math::random() < 0.25 {
                            return;
                        }
                        if let Some(text) = pool.borrow_mut().pop_front() {
                            let next = random_word(text);
                            *current.borrow_mut() = Some(next.clone());
                            word.set(Some(next));
                            return;
                        }
                        if busy.replace(true) {
                            return;
                        }
                        let queries = queries.clone();
                        let alive = alive.clone();
                        let busy = busy.clone();
                        let pool = pool.clone();
                        let exclusions = exclusions.clone();
                        spawn_local(async move {
                            let result = queries.ambient_vocabulary().await;
                            busy.set(false);
                            if !alive.get() {
                                return;
                            }
                            match result {
                                Ok(words) => {
                                    if let Some(excluded) = exclusions.borrow().as_ref() {
                                        pool.borrow_mut().extend(words.into_iter().filter(
                                            |text| !text.chars().any(|ch| excluded.contains(&ch)),
                                        ));
                                    }
                                }
                                Err(error) => {
                                    log::warn!("Ambient vocabulary batch unavailable: {error}")
                                }
                            }
                        });
                    }))
                } else {
                    None
                };
                move || {
                    alive.set(false);
                    drop(timer);
                }
            },
        );
    }
    html! {
        <div aria-hidden="true" class="pointer-events-none absolute inset-0 overflow-hidden motion-reduce:hidden" data-practice-ambient-vocabulary="">
            if let Some(item) = word.as_ref() {
                <span lang="zh-Hans" class={classes!("absolute", "hidden", "xl:block", "w-[max(0px,calc((100%_-_56rem)/2))]", "overflow-hidden", "whitespace-nowrap", "text-center", "select-none", "text-2xl", "font-medium", "text-ink", "transition-opacity", "duration-700", if item.right { "right-0" } else { "left-0" }, if item.visible { "opacity-[0.09]" } else { "opacity-0" })} style={format!("top: {}%", item.top)}>{&item.text}</span>
            }
        </div>
    }
}
