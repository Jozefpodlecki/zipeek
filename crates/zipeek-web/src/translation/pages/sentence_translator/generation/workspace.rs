use super::grammar::GrammarCatalogue;
use super::review::GenerationReview;
use super::state::*;
use super::tabs::GenerationTabs;
use super::vocabulary::VocabularyCatalogue;
use crate::courses::use_grammar_catalogue;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct GenerationControlsProps {
    pub configuration: GenerationConfiguration,
    pub active: GenerationTab,
    pub busy: bool,
    pub model_ready: bool,
    pub on_change: Callback<GenerationAction>,
    pub on_tab: Callback<GenerationTab>,
    pub on_submit: Callback<MouseEvent>,
}

#[function_component(GenerationControls)]
pub fn generation_controls(props: &GenerationControlsProps) -> Html {
    let configuration = &props.configuration;
    let (catalogue, retry) = use_grammar_catalogue();
    let catalogue = use_memo(catalogue, |catalogue| (**catalogue).clone());
    let on_retry = Callback::from(move |_: MouseEvent| retry.set(retry.wrapping_add(1)));
    let on_target = props.on_change.reform(GenerationAction::ToggleTarget);
    let on_grammar = props.on_change.reform(GenerationAction::ToggleGrammar);
    let on_clear_grammar = props
        .on_change
        .reform(|_: MouseEvent| GenerationAction::ClearGrammar);
    let on_complexity = props.on_change.reform(GenerationAction::Complexity);
    let grammar_count = if configuration.grammar.all() {
        0
    } else {
        configuration.grammar.len()
    };
    html! {
        <section
            data-component="sentence-generation"
            data-generation-step={props.active.key()}
            class="space-y-3 rounded-2xl border border-line bg-surface p-3 sm:p-4"
        >
            <GenerationTabs
                active={props.active}
                vocabulary_count={configuration.vocabulary.words().len()}
                {grammar_count}
                busy={props.busy}
                on_change={props.on_tab.clone()}
            />
            <div hidden={props.active != GenerationTab::Vocabulary}>
                <VocabularyCatalogue
                    vocabulary={configuration.vocabulary.clone()}
                    busy={props.busy}
                    {on_target}
                />
            </div>
            <div hidden={props.active != GenerationTab::Grammar}>
                <GrammarCatalogue
                    selected={configuration.grammar.clone()}
                    busy={props.busy}
                    catalogue={catalogue.clone()}
                    on_retry={on_retry.clone()}
                    on_select={on_grammar}
                    on_clear={on_clear_grammar}
                />
            </div>
            if props.active == GenerationTab::Generate {
                <GenerationReview
                    configuration={configuration.clone()}
                    catalogue={catalogue.clone()}
                    busy={props.busy}
                    model_ready={props.model_ready}
                    {on_complexity}
                    on_submit={props.on_submit.clone()}
                    on_edit={props.on_tab.clone()}
                    on_retry={on_retry}
                />
            }
        </section>
    }
}
