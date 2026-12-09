use crate::courses::use_material_repository;
use crate::platform::service_hooks::use_database_service;
use crate::settings::HskPreferencesSelector;
use web_sys::HtmlSelectElement;
use web_sys::{HtmlInputElement, KeyboardEvent};
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_core::material::MaterialSet;
use zipeek_exercises::practice_draft::{DictionaryFilters, HskBand, VocabularySource};

mod category_controls;
mod personal_set;
mod tabs;

use category_controls::{CategorySearchInput, CategorySuggestions};
use personal_set::PersonalWordSetSelector;
use tabs::{VocabularyTab, VocabularyTabs};

use crate::practice::use_practice_repository;
use crate::word_sets;
use crate::word_sets::UserWordSet;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;

#[derive(Properties, PartialEq)]
pub struct PracticeVocabularySourceProps {
    pub source: VocabularySource,
    pub hsk_standard: u8,
    pub review_count: Option<usize>,
    pub personal_sets: Vec<UserWordSet>,
    pub on_change: Callback<VocabularySource>,
    pub on_toggle_hsk_band: Callback<HskBand>,
    pub on_select_hsk_standard: Callback<u8>,
}

#[function_component(PracticeVocabularySource)]
pub fn vocabulary_source(props: &PracticeVocabularySourceProps) -> Html {
    let is_acquired = matches!(&props.source, VocabularySource::AcquiredSet(_));
    let materials = use_material_repository();
    let personal = use_database_service();
    let acquired = use_state_eq(|| None::<Result<Vec<MaterialSet>, String>>);
    {
        let acquired = acquired.clone();
        use_effect_with(materials.clone(), move |materials| {
            let alive = Rc::new(Cell::new(true));
            let pending = alive.clone();
            let materials = materials.clone();
            spawn_local(async move {
                let result = materials
                    .acquired_vocabulary_sets(&personal)
                    .await
                    .map_err(|error| error.to_string());
                if pending.get() {
                    acquired.set(Some(result));
                }
            });
            move || alive.set(false)
        });
    }
    let first_acquired = acquired
        .as_ref()
        .and_then(|result| result.as_ref().ok())
        .and_then(|sets| {
            sets.iter()
                .find(|set| (word_sets::MIN_PRACTICE_WORDS..=word_sets::MAX_WORDS).contains(&(set.member_count as usize)))
        })
        .map(|set| set.id.clone());
    let on_acquired = {
        let on_change = props.on_change.clone();
        let first = first_acquired.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(id) = &first {
                on_change.emit(VocabularySource::AcquiredSet(id.clone()));
            }
        })
    };
    let on_acquired_choice = {
        let on_change = props.on_change.clone();
        Callback::from(move |event: Event| {
            let value = event.target_unchecked_into::<HtmlSelectElement>().value();
            if let Ok(id) = value.parse() {
                on_change.emit(VocabularySource::AcquiredSet(id));
            }
        })
    };
    let is_personal = matches!(&props.source, VocabularySource::PersonalSet { .. });
    let is_review = matches!(&props.source, VocabularySource::RecallReview);
    let on_review = {
        let on_change = props.on_change.clone();
        Callback::from(move |_| on_change.emit(VocabularySource::RecallReview))
    };
    let vocabulary_tab = use_state(|| VocabularyTab::Source);
    let on_select_vocabulary_tab = {
        let vocabulary_tab = vocabulary_tab.clone();
        Callback::from(move |tab| vocabulary_tab.set(tab))
    };
    let on_dictionary = {
        let on_change = props.on_change.clone();
        Callback::from(move |_| {
            on_change.emit(VocabularySource::Dictionary(DictionaryFilters::default()))
        })
    };
    let on_personal = {
        let on_change = props.on_change.clone();
        let first_set = props
            .personal_sets
            .iter()
            .find(|set| set.word_ids.len() >= word_sets::MIN_PRACTICE_WORDS)
            .map(|set| set.id.to_string());
        Callback::from(move |_| {
            if let Some(reference) = &first_set {
                on_change.emit(VocabularySource::PersonalSet {
                    reference: reference.clone(),
                });
            }
        })
    };
    let category_text = use_state(String::new);
    let suggestions = use_state_eq(Vec::<String>::new);
    let loading_categories = use_state(|| false);
    let words = use_practice_repository();
    let suggestion_epoch = use_mut_ref(|| 0u64);
    {
        let suggestions = suggestions.clone();
        let loading_categories = loading_categories.clone();
        let suggestion_epoch = suggestion_epoch.clone();
        use_effect_with(
            ((*category_text).clone(), words.clone()),
            move |(prefix, words)| {
                let alive = Rc::new(Cell::new(true));
                let epoch = {
                    let mut value = suggestion_epoch.borrow_mut();
                    *value += 1;
                    *value
                };
                let prefix = prefix.trim().to_owned();
                loading_categories.set(true);
                let suggestions = suggestions.clone();
                let loading_categories = loading_categories.clone();
                let generation = suggestion_epoch.clone();
                let pending = alive.clone();
                let words = words.clone();
                spawn_local(async move {
                    let result = words.practice_category_suggestions(&prefix).await;
                    if pending.get() && *generation.borrow() == epoch {
                        loading_categories.set(false);
                        match result {
                            Ok(values) => suggestions.set(values),
                            Err(error) => {
                                log::warn!("Category suggestions unavailable: {error}");
                                suggestions.set(Vec::new());
                            }
                        }
                    }
                });
                move || alive.set(false)
            },
        );
    }
    let on_category_text = {
        let category_text = category_text.clone();
        Callback::from(move |event: InputEvent| {
            category_text.set(event.target_unchecked_into::<HtmlInputElement>().value());
        })
    };
    let on_choose_category = {
        let on_change = props.on_change.clone();
        let source = props.source.clone();
        let category_text = category_text.clone();
        Callback::from(move |category: String| {
            if let VocabularySource::Dictionary(mut filters) = source.clone() {
                if filters.add_category(&category).is_ok() {
                    on_change.emit(VocabularySource::Dictionary(filters));
                    category_text.set(String::new());
                }
            }
        })
    };
    let on_add_category = {
        let suggestions = suggestions.clone();
        let category_text = category_text.clone();
        let on_choose_category = on_choose_category.clone();
        Callback::from(move |_: MouseEvent| {
            let category = category_text.trim().to_ascii_lowercase();
            if suggestions.contains(&category) {
                on_choose_category.emit(category);
            }
        })
    };
    let on_category_keydown = {
        let on_choose_category = on_choose_category.clone();
        let category_text = category_text.clone();
        let suggestions = suggestions.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.key() != "Enter" || event.is_composing() {
                return;
            }
            event.prevent_default();
            let category = category_text.trim().to_ascii_lowercase();
            if suggestions.contains(&category) {
                on_choose_category.emit(category);
            }
        })
    };
    let active_filters = match &props.source {
        VocabularySource::Dictionary(filters) => Some(filters.clone()),
        _ => None,
    };
    let vocabulary_source_content = {
        if is_acquired {
            let selected = match &props.source {
                VocabularySource::AcquiredSet(id) => id.to_string(),
                _ => String::new(),
            };
            match acquired.as_ref() {
                Some(Ok(sets)) => html! {
                    <label class="flex flex-col gap-2 text-sm font-semibold">
                        {"Acquired vocabulary"}
                        <select value={selected} onchange={on_acquired_choice} class="min-h-11 rounded-lg border border-line bg-raised px-3">
                            {for sets.iter().map(|set| html! { <option key={set.id.to_string()} value={set.id.to_string()} disabled={!(word_sets::MIN_PRACTICE_WORDS..=word_sets::MAX_WORDS).contains(&(set.member_count as usize))}>{&set.title}</option> })}
                        </select>
                    </label>
                },
                Some(Err(error)) => html! { <p role="alert" class="text-sm text-ink">{error}</p> },
                None => {
                    html! { <p role="status" class="text-sm text-muted">{"Loading acquired vocabulary…"}</p> }
                }
            }
        } else if is_review {
            let message = match props.review_count {
                Some(count) => format!(
                    "{count} vocabulary entries with unresolved recall mistakes. At least {} eligible words are required. Choose Multiple Choice or Matching.",
                    word_sets::MIN_PRACTICE_WORDS
                ),
                None => {
                    "Recall review requires enabled learning history and current analysis results."
                        .to_owned()
                }
            };
            html! { <p class="text-sm text-muted">{message}</p> }
        } else if is_personal {
            let selected_reference = match &props.source {
                VocabularySource::PersonalSet { reference } => reference.clone(),
                _ => props
                    .personal_sets
                    .first()
                    .map(|set| set.id.to_string())
                    .unwrap_or_default(),
            };
            html! {
                <PersonalWordSetSelector
                    {selected_reference}
                    personal_sets={props.personal_sets.clone()}
                    on_change={props.on_change.clone()}
                />
            }
        } else {
            let dictionary_source_panel = {
                if *vocabulary_tab == VocabularyTab::Source {
                    html! {
                    <div
                        role="tabpanel"
                        aria-label="Source and HSK levels"
                        data-vocabulary-panel="source"
                    >
                    <HskPreferencesSelector
                        standard={props.hsk_standard}
                        bands={active_filters.as_ref().map(|filters| filters.hsk.clone()).unwrap_or_default()}
                        on_standard={props.on_select_hsk_standard.clone()}
                        on_toggle={props.on_toggle_hsk_band.clone()}
                    />
                    </div>
                    }
                } else {
                    Html::default()
                }
            };
            let category_filters_panel = if *vocabulary_tab == VocabularyTab::Filters {
                let category_suggestion_list = if suggestions.is_empty() {
                    Html::default()
                } else {
                    html! {
                        <CategorySuggestions
                            suggestions={(*suggestions).clone()}
                            selected_categories={active_filters
                                .as_ref()
                                .map(|filters| filters.categories.iter().cloned().collect::<Vec<_>>())
                                .unwrap_or_default()}
                            on_choose={on_choose_category.clone()}
                        />
                    }
                };
                html! {
                <div
                    role="tabpanel"
                    aria-label="Categories and filters"
                    data-vocabulary-panel="filters"
                    class="flex flex-col gap-2"
                >
                    <label
                        for="practice-category-input"
                        class="text-sm font-semibold"
                    >
                        {"Categories"}
                    </label>
                    <CategorySearchInput
                        value={(*category_text).clone()}
                        exact_match={suggestions.contains(&category_text.trim().to_ascii_lowercase())}
                        on_input={on_category_text}
                        on_keydown={on_category_keydown}
                        on_add={on_add_category}
                    />
                    <div
                        class="flex flex-wrap gap-2"
                        aria-label="Selected categories"
                    >
                        {for active_filters.as_ref().into_iter().flat_map(|filters| filters.categories.iter()).map(|category| {
                            let source = props.source.clone();
                            let on_change = props.on_change.clone();
                            let selected_category = category.clone();
                            let on_choose_category = Callback::from(move |_| {
                                    if let VocabularySource::Dictionary(mut filters) = source.clone() {
                                        filters.remove_category(&selected_category);
                                        on_change.emit(VocabularySource::Dictionary(filters));
                                    }
                                });
                            html! {
                                <button
                                    type="button"
                                    key={category.clone()}
                                    data-category-chip={category.clone()}
                                    data-action="remove-practice-category"
                                    aria-label={format!("Remove {category} category")}
                                    class="min-h-9 rounded-full border border-accent bg-accent-soft px-3 text-sm"
                                    onclick={on_choose_category}
                                >
                                    {format!("{category} ×")}
                                </button>}
                        })}
                    </div>
                    {(*loading_categories).then(|| html! {
                        <p role="status" class="text-xs text-muted">{"Loading category choices…"}</p>
                    }).unwrap_or_default()}
                    {category_suggestion_list}
                    <p
                        class="text-xs text-muted"
                    >
                        {"Select categories from the list, or filter them by name. Selected categories apply to every exercise in this practice session."}
                    </p>
                </div>
                }
            } else {
                Html::default()
            };
            html! {
                <div
                    class="flex flex-col gap-4"
                >
                    <VocabularyTabs
                        selected={*vocabulary_tab}
                        on_select={on_select_vocabulary_tab}
                    />
                    {dictionary_source_panel}
                    {category_filters_panel}
                </div>
            }
        }
    };
    let element_classes_3 = classes!(
        "inline-flex",
        "min-h-11",
        "items-center",
        "gap-2",
        "rounded-lg",
        "border",
        "px-4",
        "text-sm",
        if !is_personal && !is_review && !is_acquired {
            classes!("border-brand-action", "bg-brand-action", "text-white")
        } else {
            classes!("border-line", "bg-raised")
        },
    );
    let element_classes_4 = classes!(
        "inline-flex",
        "min-h-11",
        "items-center",
        "gap-2",
        "rounded-lg",
        "border",
        "px-4",
        "text-sm",
        "disabled:opacity-50",
        if is_personal {
            "border-brand-action bg-brand-action text-white"
        } else {
            "border-line bg-raised"
        },
    );
    html! {
        <section
            data-component="practice-vocabulary-source"
            data-state={if is_review { "review" } else if is_personal { "personal" } else if is_acquired { "acquired" } else { "dictionary" }}
            class="flex flex-col gap-4 rounded-2xl border border-line bg-surface p-4 sm:p-5"
        >
            <div
                class="flex flex-wrap items-center justify-between gap-2"
            >
                <h2
                    class="text-lg font-semibold"
                >
                    {"Select vocabulary"}
                </h2>

            </div>
            <div
                role="tablist"
                aria-label="Vocabulary source"
                class="flex flex-wrap gap-2 rounded-xl border border-line bg-raised p-1"
            >
                <button
                    type="button"
                    data-vocabulary-dictionary=""
                    data-action="select-dictionary-vocabulary"
                    role="tab"
                    aria-selected={(!is_personal && !is_review && !is_acquired).to_string()}
                    onclick={on_dictionary}
                    class={element_classes_3}
                >
                    <Icon
                        data={IconData::LUCIDE_BOOK_OPEN}
                        width="17px"
                        height="17px"
                    />{"Dictionary / HSK"}
                </button>
                <button
                    type="button"
                    data-vocabulary-personal=""
                    data-action="select-personal-vocabulary"
                    role="tab"
                    aria-selected={is_personal.to_string()}
                    disabled={!props.personal_sets.iter().any(|set| set.word_ids.len() >= word_sets::MIN_PRACTICE_WORDS)}
                    onclick={on_personal}
                    class={element_classes_4}
                >
                    <Icon
                        data={IconData::LUCIDE_BOOKMARK}
                        width="17px"
                        height="17px"
                    />{"My Word Sets"}
                </button>
                <button type="button" role="tab" data-vocabulary-acquired="" aria-selected={is_acquired.to_string()}
                    disabled={first_acquired.is_none()} onclick={on_acquired}
                    class={classes!("inline-flex", "min-h-11", "items-center", "gap-2", "rounded-lg", "border", "px-4", "text-sm", "disabled:opacity-50", if is_acquired { classes!("border-brand-action", "bg-brand-action", "text-white") } else { classes!("border-line", "bg-raised") })}>
                    <Icon data={IconData::LUCIDE_GRADUATION_CAP} width="17px" height="17px" />{"Acquired material"}
                </button>
                <button type="button" role="tab" data-vocabulary-review=""
                    aria-selected={is_review.to_string()}
                    disabled={props.review_count.is_none_or(|count| count < word_sets::MIN_PRACTICE_WORDS) && !is_review}
                    onclick={on_review}
                    class={classes!("inline-flex", "min-h-11", "items-center", "gap-2", "rounded-lg", "border", "px-4", "text-sm", "disabled:opacity-50", if is_review { classes!("border-brand-action", "bg-brand-action", "text-white") } else { classes!("border-line", "bg-raised") })}>
                    <Icon data={IconData::LUCIDE_REFRESH_CW} width="17px" height="17px" />{"Recall review"}
                </button>
            </div>
            {vocabulary_source_content}
        </section>
    }
}
