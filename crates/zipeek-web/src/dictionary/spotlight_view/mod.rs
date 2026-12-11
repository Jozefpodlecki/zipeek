use zipeek_application::preferences::DiscoveryPreferences;
use zipeek_ui::button::{Button, ButtonVariant, IconButton};
use zipeek_ui::attributes::DataAttributes;
use crate::platform::ai::use_ai_runtime;
use crate::platform::browser::use_browser_navigator;
use zipeek_browser::clipboard::copy_hanzi;

use chrono::Utc;
use js_sys::encode_uri_component;
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;

use crate::dictionary::{LexicalCriteria, WordSpotlightData, WordSpotlightSelection};

mod discovery_card;
mod discovery_media;
use discovery_card::DiscoveryCard;
mod meaning_navigator;
mod state;
mod status;
mod word_header;

use crate::dictionary::use_word_query_service;
use yew::prelude::*;

use crate::shared::notifications::use_notification_service;

mod relations;
use meaning_navigator::MeaningNavigator;
use relations::SpotlightRelations;
mod actions;
use actions::SpotlightActions;
mod metadata;
use metadata::SpotlightMetadata;
use state::{SpotlightAction, SpotlightState, SpotlightStatus};
use status::SpotlightStatusView;
use word_header::WordSpotlightHeader;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct WordSpotlightProps {
    #[prop_or_default]
    pub daily: bool,
    #[prop_or_default]
    pub compact: bool,
    #[prop_or_default]
    pub criteria: LexicalCriteria,
    #[prop_or_default]
    pub discovery_preferences: DiscoveryPreferences,
    #[prop_or_default]
    pub discovery_seed: u64,
}

#[function_component(WordSpotlight)]
pub fn word_spotlight(props: &WordSpotlightProps) -> Html {
    let ai_client = use_ai_runtime();
    let word_queries = use_word_query_service();
    let cap_navigator = use_browser_navigator();
    let mounted = use_mut_ref(|| true);
    {
        let mounted = mounted.clone();
        use_effect_with((), move |_| {
            *mounted.borrow_mut() = true;
            move || *mounted.borrow_mut() = false
        });
    }
    let day = Utc::now().timestamp().div_euclid(86_400) as u32;
    let selection = if props.daily {
        WordSpotlightSelection::Daily(day)
    } else {
        WordSpotlightSelection::Discover(props.criteria.clone())
    };
    let state = {
        let selection = selection.clone();
        use_reducer(move || SpotlightState::new(selection))
    };
    {
        let dispatch = state.dispatcher();
        use_effect_with(selection.clone(), move |selection| {
            dispatch.dispatch(SpotlightAction::Configure(selection.clone()));
        });
    }
    {
        let dispatch = state.dispatcher();
        let previous = state.previous_id();
        let loading = state.is_loading();
        use_effect_with(
            (word_queries, state.selection.clone(), state.revision),
            move |(service, selection, revision)| {
                let active = Rc::new(Cell::new(true));
                if loading {
                    let pending = active.clone();
                    let selection = selection.clone();
                    let service = service.clone();
                    let revision = *revision;
                    spawn_local(async move {
                        let result = service.spotlight(selection, previous).await;
                        if pending.get() {
                            dispatch.dispatch(SpotlightAction::Loaded(revision, result));
                        }
                    });
                }
                move || active.set(false)
            },
        );
    }
    let toast = use_notification_service();
    let on_next = {
        let dispatch = state.dispatcher();
        Callback::from(move |_: MouseEvent| dispatch.dispatch(SpotlightAction::Next))
    };
    let on_previous = {
        let dispatch = state.dispatcher();
        Callback::from(move |_: MouseEvent| dispatch.dispatch(SpotlightAction::Previous))
    };
    let on_retry = {
        let dispatch = state.dispatcher();
        Callback::from(move |_: MouseEvent| dispatch.dispatch(SpotlightAction::Retry))
    };
    let configured = state.selection == selection;
    let result = if configured {
        match &state.status {
            SpotlightStatus::Loading => None,
            SpotlightStatus::Failed(error) => Some(Err(error.as_ref())),
            SpotlightStatus::Ready => state.current().map(Ok),
        }
    } else {
        None
    };
    let spotlight_content = {
        match result {
            None => html! { <SpotlightStatusView /> },
            Some(Err(error)) => {
                html! { <SpotlightStatusView error={Some(error.to_string())} on_retry={Some(on_retry.clone())} /> }
            }
            Some(Ok(WordSpotlightData {
                entry,
                meanings,
                relations,
            })) => {
                let word = &entry.word;
                let link = format!("#/browse/{}", word.id.as_i32());
                let writing_link = format!("#/write-hanzi?word_id={}", word.id.as_i32());
                let on_copy = {
                    let clipboard = cap_navigator.clipboard();
                    let hanzi = word.simplified.clone();
                    let toast = toast.clone();
                    let mounted = mounted.clone();
                    Callback::from(move |_| {
                        let clipboard = clipboard.clone();
                        let hanzi = hanzi.clone();
                        let toast = toast.clone();
                        let mounted = mounted.clone();
                        spawn_local(async move {
                            let copied = copy_hanzi(&clipboard, &hanzi).await;
                            if !*mounted.borrow() {
                                return;
                            }
                            match copied {
                                Ok(()) => toast.success("Hanzi copied to clipboard"),
                                Err(_) => {
                                    toast.error("Could not copy. Check clipboard permissions.")
                                }
                            }
                        });
                    })
                };
                let meaning =
                    meanings.get(state.meaning_index.min(meanings.len().saturating_sub(1)));
                let on_select_meaning = {
                    let dispatch = state.dispatcher();
                    Callback::from(move |index: usize| {
                        dispatch.dispatch(SpotlightAction::SelectMeaning(index));
                    })
                };
                let ai_configured = !ai_client.configuration().model.trim().is_empty();
                let sentences_link = format!(
                    "#/sentences?word={}&pinyin={}&meaning={}",
                    encode_uri_component(&word.simplified),
                    encode_uri_component(&word.pinyin),
                    encode_uri_component(
                        &meaning
                            .map(|sense| sense.definition.as_str())
                            .unwrap_or_default()
                    ),
                );
                let actions = actions::ActionsProps {
                    daily: props.daily, compact: props.compact, word_id: word.id,
                    dictionary_link: link, writing_link, sentences_link, ai_configured,
                    leading: Html::default(),
                };
                if !props.daily {
                    html! { <DiscoveryCard key={word.id.as_i32()} word={word.clone()} meanings={meanings.clone()} selected={state.meaning_index}
                        on_select={on_select_meaning} on_copy={on_copy} criteria={props.criteria.clone()}
                        preferences={props.discovery_preferences} seed={props.discovery_seed} {actions} /> }
                } else {
                    let word_display_meaning = html! {
                        <MeaningNavigator
                            meanings={meanings.clone()}
                            selected={state.meaning_index}
                            on_select={on_select_meaning}
                        />
                    };
                    html! {
                        <div
                            class={classes!(
                                "mx-auto", "flex", "w-full", "max-w-2xl", "flex-col",
                                "items-center", "text-center",
                                if props.compact { "gap-2" } else { "gap-3" },
                            )}
                        >
                            <WordSpotlightHeader
                                simplified={word.simplified.clone()}
                                traditional={word.traditional.clone()}
                                pinyin={word.pinyin.clone()}
                                on_copy={on_copy}
                                compact={props.compact}
                            />
                            {word_display_meaning}
                            <SpotlightRelations relations={relations.clone()} />
                            <SpotlightMetadata entry={entry.clone()} show_kind={!props.daily} />
                            <SpotlightActions daily={actions.daily} compact={actions.compact} word_id={actions.word_id}
                                dictionary_link={actions.dictionary_link} writing_link={actions.writing_link}
                                sentences_link={actions.sentences_link} ai_configured={actions.ai_configured} />
                        </div>
                    }
                }
            }
        }
    };
    html! {
        <section
            data-component="word-spotlight"
            data-state={match result { None => "loading", Some(Err(_)) => "error", Some(Ok(_)) => "ready" }}
            data-daily-word={if props.daily {"available"} else {"random"}}
            class={classes!(
                "relative", "w-full",
                if props.daily && props.compact { classes!("flex-1", "flex", "flex-col", "justify-center") } else { classes!("border", "border-line", "bg-surface") },
                if props.compact {
                    classes!("rounded-xl", "p-4")
                } else {
                    classes!("rounded-2xl", "px-4", "py-5", "shadow-lg", "sm:px-7", "sm:py-6")
                },
            )}
        >
            {spotlight_content}
            if !props.daily {
                <div class="mt-4 flex items-center justify-center gap-3 border-t border-line pt-3" aria-label="Discovery history">
                    <IconButton label="Previous discovery" title="Previous discovery" disabled={!configured || state.is_loading() || !state.can_previous()} on_click={on_previous} variant={ButtonVariant::CompactIconOutline} data={DataAttributes::default().with("data-discover-previous", "")} icon={IconData::LUCIDE_CHEVRON_LEFT} width="18px" height="18px" />
                    <Button label="Next discovery" title="Next discovery" disabled={!configured || !matches!(state.status, SpotlightStatus::Ready)} on_click={on_next} variant={ButtonVariant::CompactPrimary} data={DataAttributes::default().with("data-next-random-word", "").with("data-action", "refresh-spotlight-word")}>
                        <span class="inline-flex items-center gap-2"><Icon data={IconData::LUCIDE_DICE_5} width="18px" height="18px" />{"Next"}</span>
                    </Button>
                </div>
            }
        </section>
    }
}
