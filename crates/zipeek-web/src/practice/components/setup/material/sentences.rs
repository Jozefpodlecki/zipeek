use std::collections::BTreeSet;

use yew::functional::use_state_eq;
use yew::{Callback, Html, Properties, function_component, html};
use yew_icons::{Icon, IconData};
use zipeek_core::material::SentenceSetId;
use zipeek_db::sentence_bank::SentenceSetRecord;
use zipeek_exercises::material::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::config::CONFIG_CHOICE_CLASS;
use zipeek_ui::layout::PanelStyle;
use zipeek_ui::typography::Typography;

use super::picker::*;

#[derive(Properties, PartialEq)]
pub struct SentenceMaterialProps {
    pub source: SentenceSource,
    pub sets: Vec<SentenceSetRecord>,
    pub has_saved: bool,
    pub loading: bool,
    pub error: Option<String>,
    pub on_change: Callback<SentenceSource>,
}

#[function_component(PracticeSentenceMaterial)]
pub fn practice_sentence_material(props: &SentenceMaterialProps) -> Html {
    let generated = !props.source.is_saved();
    let select_generated = props
        .on_change
        .reform(|_| SentenceSource::GeneratedFromVocabulary);
    let select_saved = {
        let source = props.source.clone();
        props.on_change.reform(move |_| {
            if source.is_saved() {
                source.clone()
            } else {
                SentenceSource::AllSaved
            }
        })
    };
    html! {
        <section
            class={PanelStyle::Surface.class()}
            data-practice-sentence-source=""
        >
            <h3 class="flex items-center gap-2 font-semibold">
                <Icon
                    data={IconData::LUCIDE_BOOK_OPEN}
                    width="18px"
                    height="18px"
                />
                {"Sentence material"}
            </h3>
            <div
                class="flex flex-wrap gap-2"
                role="group"
                aria-label="Sentence material mode"
            >
                <Button
                    label="Generate from vocabulary"
                    title="Generate sentences from vocabulary"
                    class={CONFIG_CHOICE_CLASS}
                    pressed={generated.to_string()}
                    on_click={select_generated}
                    data={DataAttributes::default().with("data-sentence-material-mode", "generated")}
                >
                    <span class="inline-flex items-center gap-2">
                        <Icon
                            data={IconData::LUCIDE_WAND_2}
                            width="16px"
                            height="16px"
                        />
                        {"Generate from vocabulary"}
                    </span>
                </Button>
                <Button
                    label="Sentence sets"
                    class={CONFIG_CHOICE_CLASS}
                    pressed={(!generated).to_string()}
                    on_click={select_saved}
                    data={DataAttributes::default().with("data-sentence-material-mode", "saved")}
                >
                    <span class="inline-flex items-center gap-2">
                        <Icon
                            data={IconData::LUCIDE_BOOK_OPEN}
                            width="16px"
                            height="16px"
                        />
                        {"Sentence sets"}
                    </span>
                </Button>
            </div>
            if !generated {
                <SavedSentencePicker
                    id="practice-sentence-sets"
                    source={props.source.clone()}
                    sets={props.sets.clone()}
                    has_saved={props.has_saved}
                    loading={props.loading}
                    error={props.error.clone()}
                    on_change={props.on_change.clone()}
                />
            }
        </section>
    }
}

#[derive(Properties, PartialEq)]
pub struct BuilderMaterialProps {
    pub source: BuilderSentenceSource,
    pub sets: Vec<SentenceSetRecord>,
    pub has_saved: bool,
    pub loading: bool,
    pub error: Option<String>,
    pub on_change: Callback<BuilderSentenceSource>,
}

#[function_component(BuilderSentenceMaterial)]
pub fn builder_sentence_material(props: &BuilderMaterialProps) -> Html {
    let built_in = matches!(props.source, BuilderSentenceSource::BuiltIn);
    let generated = props.source.generated();
    let select_generated = props.on_change.reform(|_| BuilderSentenceSource::GeneratedFromVocabulary);
    let select_built_in = props.on_change.reform(|_| BuilderSentenceSource::BuiltIn);
    let select_saved = {
        let source = props.source.clone();
        props.on_change.reform(move |_| match &source {
            BuilderSentenceSource::BuiltIn | BuilderSentenceSource::GeneratedFromVocabulary => {
                BuilderSentenceSource::Saved(SentenceSource::AllSaved)
            }
            BuilderSentenceSource::Saved(_) => source.clone(),
        })
    };
    html! {
        <section
            class={PanelStyle::Surface.class()}
            data-practice-builder-material=""
            data-practice-authored-material={built_in.then_some("")}
        >
            <h3 class="flex items-center gap-2 font-semibold">
                <Icon
                    data={IconData::LUCIDE_LAYERS}
                    width="18px"
                    height="18px"
                />
                {"Sentence Builder material"}
            </h3>
            <div
                class="flex flex-wrap gap-2"
                role="group"
                aria-label="Sentence Builder material mode"
            >
                <Button
                    label="Generate from vocabulary"
                    class={CONFIG_CHOICE_CLASS}
                    pressed={generated.to_string()}
                    on_click={select_generated}
                    data={DataAttributes::default().with("data-builder-material-mode", "generated")}
                >
                    {"Generate from vocabulary"}
                </Button>
                <Button
                    label="Built-in sentences"
                    class={CONFIG_CHOICE_CLASS}
                    pressed={built_in.to_string()}
                    on_click={select_built_in}
                    data={DataAttributes::default().with("data-builder-material-mode", "built-in")}
                >
                    <span class="inline-flex items-center gap-2">
                        <Icon
                            data={IconData::LUCIDE_BOOK_OPEN}
                            width="16px"
                            height="16px"
                        />
                        {"Built-in sentences"}
                    </span>
                </Button>
                <Button
                    label="Sentence Sets"
                    class={CONFIG_CHOICE_CLASS}
                    pressed={props.source.saved().is_some().to_string()}
                    on_click={select_saved}
                    data={DataAttributes::default().with("data-builder-material-mode", "saved")}
                >
                    <span class="inline-flex items-center gap-2">
                        <Icon
                            data={IconData::LUCIDE_BOOKMARK}
                            width="16px"
                            height="16px"
                        />
                        {"Sentence Sets"}
                    </span>
                </Button>
            </div>
            if let Some(source) = props.source.saved() {
                <SavedSentencePicker
                    id="practice-builder-sentence-sets"
                    source={source.clone()}
                    sets={props.sets.clone()}
                    has_saved={props.has_saved}
                    loading={props.loading}
                    error={props.error.clone()}
                    on_change={props.on_change.reform(BuilderSentenceSource::Saved)}
                />

            }
        </section>
    }
}

#[derive(Properties, PartialEq)]
struct SavedSentencePickerProps {
    id: &'static str,
    source: SentenceSource,
    sets: Vec<SentenceSetRecord>,
    has_saved: bool,
    loading: bool,
    error: Option<String>,
    on_change: Callback<SentenceSource>,
}

#[function_component(SavedSentencePicker)]
fn saved_sentence_picker(props: &SavedSentencePickerProps) -> Html {
    let query = use_state_eq(String::new);
    let all_saved = matches!(props.source, SentenceSource::AllSaved);
    let selected_ids = match &props.source {
        SentenceSource::PersonalSet(id) => BTreeSet::from([id.clone()]),
        SentenceSource::PersonalSets(ids) => ids.clone(),
        _ => BTreeSet::new(),
    };
    let select_all = props.on_change.reform(|_| SentenceSource::AllSaved);
    let rows = props
        .sets
        .iter()
        .map(|set| {
            let selected = selected_ids.iter().any(|id| id.to_string() == set.id);
            PickerRow {
                id: set.id.clone(),
                label: set.name.clone(),
                detail: format!("{} sentences", set.members.len()),
                group: String::new(),
                icon: IconData::LUCIDE_BOOK_OPEN,
                selected,
                disabled: !selected && (set.members.is_empty() || selected_ids.len() >= 32),
            }
        })
        .collect::<Vec<_>>();
    let selected = selected_ids
        .iter()
        .map(|id| {
            rows.iter()
                .find(|row| row.id == id.to_string())
                .cloned()
                .unwrap_or_else(|| PickerRow {
                    id: id.to_string(),
                    label: "Unavailable Sentence Set".into(),
                    detail: id.to_string(),
                    group: String::new(),
                    icon: IconData::LUCIDE_BOOK_OPEN,
                    selected: true,
                    disabled: false,
                })
        })
        .collect::<Vec<_>>();
    let on_select = {
        let on_change = props.on_change.clone();
        Callback::from(move |value: String| {
            let Ok(id) = value.parse::<SentenceSetId>() else {
                return;
            };
            let mut ids = selected_ids.clone();
            if !ids.remove(&id) && ids.len() < 32 {
                ids.insert(id);
            }
            on_change.emit(SentenceSource::PersonalSets(ids));
        })
    };
    let selection_empty = selected.is_empty();
    let on_query = {
        let query = query.clone();
        Callback::from(move |value| query.set(value))
    };
    html! {
        <div class="space-y-3 rounded-xl border border-line p-3">
            <Button
                label="All saved sentences"
                class={CONFIG_CHOICE_CLASS}
                pressed={all_saved.to_string()}
                on_click={select_all}
                disabled={!props.has_saved && !all_saved}
            >
                <span class="inline-flex items-center gap-2">
                    <Icon
                        data={IconData::LUCIDE_LAYERS}
                        width="16px"
                        height="16px"
                    />
                    {"All saved sentences"}
                </span>
            </Button>
            <MaterialPicker
                id={props.id}
                label="Choose Sentence Sets"
                placeholder="Search sentence collections…"
                {rows}
                {selected}
                query={(*query).clone()}
                {on_query}
                {on_select}
                loading={props.loading}
                error={props.error.clone()}
                hint=""
            />
            if !all_saved && selection_empty { <p class={Typography::Caption.class()}>{"Choose at least one Sentence Set or select All saved sentences."}</p> }
            if !props.loading && props.error.is_none() && !props.has_saved {
                <p class={Typography::Caption.class()}>
                    {"Save sentences in Profile to use a sentence set."}
                </p>
            }
        </div>
    }
}
