mod vocabulary_picker;

use vocabulary_picker::VocabularyPicker;
use crate::practice::GrammarPatternPicker;
use crate::practice::GrammarSelection;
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
    let clear = {
        let on_target = props.on_target.clone();
        Callback::from(move |_: MouseEvent| on_target.emit(TargetWord::default()))
    };
    let ready = !props.target.hanzi.is_empty() || !props.grammar.all();
    html! {
        <section class="space-y-3 rounded-2xl border border-line bg-surface p-4 sm:p-5">
            <VocabularyPicker busy={props.busy} on_target={props.on_target.clone()} />
            if !props.target.hanzi.is_empty() {
                <div class="flex items-center gap-2 border-b border-line pb-2">
                    <div class="min-w-0 flex-1">
                        <div class="flex flex-wrap items-baseline gap-x-2"><strong lang="zh-Hans" class="text-lg">{&props.target.hanzi}</strong><span class="text-sm text-muted">{&props.target.pinyin}</span></div>
                        <p class="text-sm text-muted">{display_meaning(&props.target.meaning)}</p>
                    </div>
                    <button type="button" onclick={clear} disabled={props.busy} aria-label="Remove target vocabulary" title="Remove target vocabulary" class="rounded-md p-2 hover:bg-surface"><Icon data={IconData::LUCIDE_X} width="18px" /></button>
                </div>
            }
            <fieldset disabled={props.busy} class="space-y-3">
                <div class="flex flex-wrap items-center justify-between gap-2">
                <span class="text-sm text-muted">{"Complexity"}</span>
                <div role="group" aria-label="Sentence complexity" class="flex flex-wrap gap-1">
                    {for [("simple", "Simple"), ("natural", "Natural"), ("advanced", "Advanced")].into_iter().map(|(value, label)| {
                        let change = props.on_complexity.clone();
                        let onclick = Callback::from(move |_: MouseEvent| change.emit(value));
                        html! { <button type="button" {onclick} aria-pressed={(props.complexity == value).to_string()} class={classes!("min-h-9", "rounded-lg", "border", "px-2", "text-sm", if props.complexity == value { "border-accent bg-accent-soft" } else { "border-line bg-surface" })}>{label}</button> }
                    })}
                </div>
                </div>
                <GrammarPatternPicker compact={true} selected={props.grammar} on_change={props.on_grammar.clone()} />
            </fieldset>
            <div class="flex items-center justify-between gap-2">
                <span class="inline-flex items-center text-muted" tabindex="0" title={if !ready { "Choose a word or grammar pattern." } else { "AI-generated example, not a dictionary citation." }} aria-label={if !ready { "Choose a word or grammar pattern." } else { "AI-generated example, not a dictionary citation." }}><Icon data={IconData::LUCIDE_INFO} width="17px" /></span>
                <button type="button" data-generate-sentence="" disabled={!ready || props.busy || !props.model_ready} onclick={props.on_submit.clone()} aria-label="Generate sentence" title="Generate sentence" class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white disabled:opacity-40"><Icon data={IconData::LUCIDE_WAND_2} width="20px" /></button>
            </div>
        </section>
    }
}

fn display_meaning(meaning: &str) -> String {
    meaning.replace('|', " · ")
}
