use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::state::GenerationTab;

#[derive(Properties, PartialEq)]
pub struct GenerationTabsProps {
    pub active: GenerationTab,
    pub vocabulary_count: usize,
    pub grammar_count: usize,
    pub busy: bool,
    pub on_change: Callback<GenerationTab>,
}

#[function_component(GenerationTabs)]
pub fn generation_tabs(props: &GenerationTabsProps) -> Html {
    let tabs = [
        (
            GenerationTab::Vocabulary,
            "Vocabulary",
            IconData::LUCIDE_LANGUAGES,
            props.vocabulary_count,
        ),
        (
            GenerationTab::Grammar,
            "Grammar",
            IconData::LUCIDE_BOOK_OPEN,
            props.grammar_count,
        ),
        (
            GenerationTab::Generate,
            "Generate",
            IconData::LUCIDE_WAND_2,
            0,
        ),
    ];
    html! {
        <nav aria-label="Sentence generation steps" class="grid grid-cols-3 gap-1 border-b border-line pb-2">
            {for tabs.into_iter().map(|(tab, label, icon, count)| {
                let onclick = props.on_change.reform(move |_: MouseEvent| tab);
                let selected = props.active == tab;
                let class = classes!("flex", "min-w-0", "items-center", "justify-center", "flex-wrap", "gap-1", "sm:gap-2", "rounded-lg", "px-2", "py-2", "text-sm", "focus-visible:outline-accent", selected.then(|| classes!("bg-accent-soft", "text-accent")));
                html! {
                    <button type="button" data-generation-tab={tab.key()} aria-pressed={selected.to_string()}
                        disabled={props.busy} {onclick} {class}>
                        <Icon data={icon} width="18px" />
                        <span>{label}</span>
                        if count > 0 { <span class="text-xs text-muted">{count}</span> }
                    </button>
                }
            })}
        </nav>
    }
}
