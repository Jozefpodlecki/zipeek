use crate::dictionary::use_word_query_service;
use crate::practice::GrammarPatternPicker;
use crate::practice::GrammarSelection;
use gloo::timers::callback::Timeout;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_core::Word;

#[derive(Clone, Default, PartialEq, Eq)]
pub struct TargetWord {
    pub hanzi: String,
    pub pinyin: String,
    pub meaning: String,
}

impl From<Word> for TargetWord {
    fn from(word: Word) -> Self {
        Self {
            hanzi: word.simplified,
            pinyin: word.pinyin,
            meaning: word.english.unwrap_or_default(),
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct GenerationControlsProps {
    pub target: TargetWord,
    pub grammar: GrammarSelection,
    pub complexity: &'static str,
    pub busy: bool,
    pub model_ready: bool,
    pub on_target: Callback<TargetWord>,
    pub on_grammar: Callback<GrammarSelection>,
    pub on_complexity: Callback<&'static str>,
    pub on_submit: Callback<MouseEvent>,
}

#[function_component(GenerationControls)]
pub fn generation_controls(props: &GenerationControlsProps) -> Html {
    let words = use_word_query_service();
    let query = use_state(String::new);
    let suggestions = use_state(|| None::<Result<Vec<Word>, String>>);
    {
        let words = words.clone();
        let suggestions = suggestions.clone();
        use_effect_with((*query).clone(), move |query| {
            suggestions.set(None);
            let live = Rc::new(Cell::new(true));
            let pending = live.clone();
            let query = query.trim().to_owned();
            let timer = (!query.is_empty()).then(|| {
                Timeout::new(200, move || {
                    spawn_local(async move {
                        let result = words
                            .suggest_words(&query, 12)
                            .await
                            .map_err(|error| error.to_string());
                        if pending.get() {
                            suggestions.set(Some(result));
                        }
                    });
                })
            });
            move || {
                live.set(false);
                drop(timer);
            }
        });
    }
    let on_input = {
        let query = query.clone();
        Callback::from(move |event: InputEvent| {
            query.set(event.target_unchecked_into::<HtmlInputElement>().value())
        })
    };
    let clear = {
        let on_target = props.on_target.clone();
        Callback::from(move |_: MouseEvent| on_target.emit(TargetWord::default()))
    };
    let ready = !props.target.hanzi.is_empty() || !props.grammar.all();
    html! {
        <section class="space-y-4 rounded-2xl border border-line bg-surface p-4 sm:p-5">
            <label for="sentence-vocabulary" class="text-sm font-semibold">{"Target vocabulary"}</label>
            <div class="relative">
                <input id="sentence-vocabulary" type="search" maxlength="128" value={(*query).clone()} oninput={on_input} disabled={props.busy}
                    placeholder="Search Hanzi, pinyin or meaning" class="w-full rounded-lg border border-line bg-raised p-3 text-sm" />
                if !query.trim().is_empty() {
                    <div class="absolute z-20 mt-1 max-h-64 w-full overflow-auto rounded-lg border border-line bg-surface p-2 shadow-lg">
                        {match &*suggestions {
                            None => html! { <p role="status" class="p-2 text-sm text-muted">{"Searching…"}</p> },
                            Some(Err(error)) => html! { <p role="alert" class="p-2 text-sm">{error}</p> },
                            Some(Ok(items)) if items.is_empty() => html! { <p class="p-2 text-sm text-muted">{"No matching vocabulary"}</p> },
                            Some(Ok(items)) => html! { {for items.iter().map(|word| {
                                let target = TargetWord::from(word.clone());
                                let on_target = props.on_target.clone();
                                let query = query.clone();
                                let onclick = Callback::from(move |_: MouseEvent| { on_target.emit(target.clone()); query.set(String::new()); });
                                html! { <button type="button" key={word.id.to_string()} {onclick} disabled={props.busy} class="block w-full rounded-md p-2 text-left hover:bg-raised focus-visible:outline-accent">
                                    <span class="font-semibold" lang="zh-Hans">{&word.simplified}</span><span class="ml-2 text-sm text-muted">{&word.pinyin}</span>
                                    <span class="block text-xs text-muted">{word.english.as_deref().unwrap_or_default()}</span>
                                </button> }
                            })} },
                        }}
                    </div>
                }
            </div>
            if !props.target.hanzi.is_empty() {
                <div class="flex items-start gap-3 rounded-lg border border-line bg-raised p-3">
                    <div class="min-w-0 flex-1"><strong lang="zh-Hans" class="text-2xl">{&props.target.hanzi}</strong><p class="text-sm text-muted">{&props.target.pinyin}</p><p class="text-sm">{&props.target.meaning}</p></div>
                    <button type="button" onclick={clear} disabled={props.busy} aria-label="Remove target vocabulary" title="Remove target vocabulary" class="rounded-md p-2 hover:bg-surface"><Icon data={IconData::LUCIDE_X} width="18px" /></button>
                </div>
            }
            <fieldset disabled={props.busy} class="space-y-2">
                <legend class="text-sm font-semibold">{"Sentence complexity"}</legend>
                <div class="grid grid-cols-3 gap-2">
                    {for [("simple", "Simple"), ("natural", "Natural"), ("advanced", "Advanced")].into_iter().map(|(value, label)| {
                        let change = props.on_complexity.clone();
                        let onclick = Callback::from(move |_: MouseEvent| change.emit(value));
                        html! { <button type="button" {onclick} aria-pressed={(props.complexity == value).to_string()} class={classes!("min-h-9", "rounded-lg", "border", "px-2", "text-sm", if props.complexity == value { "border-accent bg-accent-soft" } else { "border-line bg-surface" })}>{label}</button> }
                    })}
                </div>
                <GrammarPatternPicker selected={props.grammar} on_change={props.on_grammar.clone()} />
            </fieldset>
            <div class="flex items-center justify-between gap-2">
                <p class="text-xs text-muted">{if !props.model_ready { "Configure an AI model in Settings." } else if !ready { "Choose a word or grammar pattern." } else { "AI-generated example, not a dictionary citation." }}</p>
                <button type="button" data-generate-sentence="" disabled={!ready || props.busy || !props.model_ready} onclick={props.on_submit.clone()} aria-label="Generate sentence" title="Generate sentence" class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white disabled:opacity-40"><Icon data={IconData::LUCIDE_WAND_2} width="20px" /></button>
            </div>
        </section>
    }
}
