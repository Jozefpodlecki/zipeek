use zipeek_ui::layout::PanelStyle;
use zipeek_ui::typography::Typography;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::input::SelectField;
use web_sys::HtmlSelectElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_db::sentence_bank::SentenceSetRecord;
use zipeek_exercises::material::SentenceSource;

#[derive(Properties, PartialEq)]
pub struct SentenceSourceProps {
    pub source: SentenceSource,
    pub sets: Vec<SentenceSetRecord>,
    pub has_saved: bool,
    pub loading: bool,
    pub error: Option<String>,
    pub on_change: Callback<SentenceSource>,
}

#[function_component(PracticeSentenceSource)]
pub fn practice_sentence_source(props: &SentenceSourceProps) -> Html {
    let selected = match &props.source {
        SentenceSource::GeneratedFromVocabulary => "generated".to_owned(),
        SentenceSource::AllSaved => "all".to_owned(),
        SentenceSource::PersonalSet(id) => id.to_string(),
    };
    let missing = match &props.source {
        SentenceSource::PersonalSet(id) => !props.sets.iter().any(|set| set.id == id.as_str()),
        _ => false,
    };
    let on_change = {
        let on_change = props.on_change.clone();
        Callback::from(move |event: Event| {
            let value = event.target_unchecked_into::<HtmlSelectElement>().value();
            match value.as_str() {
                "generated" => on_change.emit(SentenceSource::GeneratedFromVocabulary),
                "all" => on_change.emit(SentenceSource::AllSaved),
                id => {
                    if let Ok(id) = id.parse() {
                        on_change.emit(SentenceSource::PersonalSet(id));
                    }
                }
            }
        })
    };
    html! {
        <section class={PanelStyle::Surface.class()} data-practice-sentence-source="">
            <h3 class="flex items-center gap-2 font-semibold">
                <Icon data={IconData::LUCIDE_BOOK_OPEN} width="18px" height="18px" />
                {"Sentences"}
            </h3>
            <label class="block space-y-1 text-sm">
                <span class="text-muted">{"Source"}</span>
                <SelectField
                    label="Sentence source"
                    on_change={on_change}
                    class="min-h-11 w-full rounded-lg border border-line bg-raised px-3 text-ink"
                    data={DataAttributes::default().with("data-practice-sentence-select", "")}
                >
                    <option value="generated" selected={selected == "generated"}>{"AI generated from vocabulary"}</option>
                    <option value="all" selected={selected == "all"} disabled={!props.has_saved && selected != "all"}>{"All saved sentences"}</option>
                    if missing {
                        <option value={selected.clone()} selected=true disabled=true>{"Unavailable Sentence Set"}</option>
                    }
                    {for props.sets.iter().map(|set| html! {
                        <option key={set.id.clone()} value={set.id.clone()} selected={selected == set.id} disabled={set.members.is_empty()}>
                            {format!("{} ({})", set.name, set.members.len())}
                        </option>
                    })}
                </SelectField>
            </label>
            if props.loading {
                <p class={Typography::Caption.class()}>{"Loading Sentence Sets…"}</p>
            } else if let Some(error) = &props.error {
                <p role="alert" class={Typography::Caption.class()}>{error.clone()}</p>
            } else if !props.has_saved {
                <p class={Typography::Caption.class()}>{"Save a sentence in Profile to practise it here."}</p>
            }
        </section>
    }
}
