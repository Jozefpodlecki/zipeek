use super::summary::GenerationSummary;
use super::super::state::{GenerationConfiguration, GenerationTab};
use crate::courses::GrammarPatternRow;
use crate::platform::ai::SentenceComplexity;
use std::rc::Rc;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct GenerationReviewProps {
    pub configuration: GenerationConfiguration,
    pub catalogue: Rc<Option<Result<Vec<GrammarPatternRow>, String>>>,
    pub busy: bool,
    pub model_ready: bool,
    pub on_complexity: Callback<SentenceComplexity>,
    pub on_submit: Callback<MouseEvent>,
    pub on_edit: Callback<GenerationTab>,
    pub on_retry: Callback<MouseEvent>,
}

#[function_component(GenerationReview)]
pub fn generation_review(props: &GenerationReviewProps) -> Html {
    let configuration = &props.configuration;
    let ready = configuration.ready();
    html! {
        <div class="space-y-3">
            <GenerationSummary vocabulary={configuration.vocabulary.clone()} grammar={configuration.grammar}
                catalogue={props.catalogue.clone()} busy={props.busy} on_edit={props.on_edit.clone()} on_retry={props.on_retry.clone()} />
            <fieldset disabled={props.busy} class="flex flex-wrap items-center justify-between gap-2">
                <span title="Sentence complexity" aria-label="Sentence complexity"><Icon data={IconData::LUCIDE_SLIDERS_HORIZONTAL} width="20px" /></span>
                <div role="group" aria-label="Sentence complexity" class="flex flex-wrap gap-1">
                    {for [(SentenceComplexity::Simple, "Simple"), (SentenceComplexity::Natural, "Natural"), (SentenceComplexity::Advanced, "Advanced")].into_iter().map(|(value, label)| {
                        let onclick = props.on_complexity.reform(move |_: MouseEvent| value);
                        let selected = configuration.complexity == value;
                        let class = classes!("min-h-9", "rounded-lg", "border", "px-3", "text-sm", if selected { classes!("border-accent", "bg-accent-soft") } else { classes!("border-line", "bg-surface") });
                        html! { <button type="button" {onclick} aria-pressed={selected.to_string()} {class}>{label}</button> }
                    })}
                </div>
            </fieldset>
            <div class="flex items-center justify-between gap-2">
                <span class="text-muted" tabindex="0" title={if ready { "AI-generated example, not a dictionary citation." } else { "Choose a word or grammar pattern." }} aria-label={if ready { "AI-generated example, not a dictionary citation." } else { "Choose a word or grammar pattern." }}><Icon data={IconData::LUCIDE_INFO} width="17px" /></span>
                <button type="button" data-generate-sentence="" disabled={!ready || props.busy || !props.model_ready} onclick={props.on_submit.clone()} aria-label="Generate sentence" title="Generate sentence" class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white disabled:opacity-40"><Icon data={IconData::LUCIDE_WAND_2} width="20px" /></button>
            </div>
        </div>
    }
}
