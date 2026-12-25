use super::super::model::*;
use super::super::state::GenerationTab;
use crate::courses::*;
use crate::practice::GrammarSelection;
use std::rc::Rc;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::button::Button;
use zipeek_ui::layout::*;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct GenerationSummaryProps {
    pub vocabulary: TargetVocabulary,
    pub grammar: GrammarSelection,
    pub catalogue: Rc<Option<Result<Vec<GrammarPatternRow>, String>>>,
    pub busy: bool,
    pub on_edit: Callback<GenerationTab>,
    pub on_retry: Callback<MouseEvent>,
}

#[function_component(GenerationSummary)]
pub fn generation_summary(props: &GenerationSummaryProps) -> Html {
    let edit_words = props
        .on_edit
        .reform(|_: MouseEvent| GenerationTab::Vocabulary);
    let edit_grammar = props.on_edit.reform(|_: MouseEvent| GenerationTab::Grammar);
    let grammar_summary = if props.grammar.all() {
        html! {
            <span class={Typography::BodyMuted.class()}>
                {"Unrestricted grammar"}
            </span>
        }
    } else {
        match &*props.catalogue {
            Some(Ok(entries)) => html! {
                {for entries.iter().filter(|entry| props.grammar.contains(entry.id)).map(|entry| html! {
                    <span
                        class="inline-flex items-center gap-1 rounded-md bg-accent-soft px-2 py-1 text-xs"
                        title={entry.label.clone()}
                    >
                        <Icon
                            data={grammar_function_icon(entry.icon_key.as_deref())}
                            width="15px"
                        />
                        {entry.short_label.as_deref().unwrap_or(&entry.label)}
                    </span>
                })}
            },
            Some(Err(error)) => html! {
                <div
                    role="alert"
                    class="flex items-center gap-2 text-sm"
                >
                    <span>{error}</span>
                    <Button
                        on_click={props.on_retry.clone()}
                        label="Retry grammar catalogue"
                        title="Retry grammar catalogue"
                    >
                        <Icon
                            data={IconData::LUCIDE_REFRESH_CW}
                            width="16px"
                        />
                    </Button>
                </div>
            },
            None => {
                html! {
                    <span
                        role="status"
                        aria-label="Loading grammar patterns"
                    >
                        <Icon
                            data={IconData::LUCIDE_REFRESH_CW}
                            width="16px"
                            class="animate-spin motion-reduce:animate-none"
                        />
                    </span>
                }
            }
        }
    };
    html! {
        <ResponsiveGrid style={GridStyle::CompactTwoColumns}>
            <section
                class={PanelStyle::Compact.class()}
                aria-label="Target vocabulary"
            >
                <div class="flex items-center justify-between">
                    <Icon
                        data={IconData::LUCIDE_LANGUAGES}
                        width="20px"
                        class="text-accent"
                    />
                    <Button
                        on_click={edit_words}
                        disabled={props.busy}
                        label="Edit vocabulary"
                        title="Edit vocabulary"
                        class="rounded-md p-2 hover:bg-raised"
                    >
                        <Icon
                            data={IconData::LUCIDE_SEARCH}
                            width="16px"
                        />
                    </Button>
                </div>
                if props.vocabulary.words().is_empty() {
                    <span class={Typography::BodyMuted.class()}>
                        {"Unrestricted vocabulary"}
                    </span>
                } else {
                    <div class="flex flex-wrap gap-1">
                        {for props.vocabulary.words().iter().map(|word| html! {
                            <span
                                class="inline-flex items-center gap-1 rounded-md bg-accent-soft px-2 py-1 text-sm"
                                title={display_meaning(&word.meaning)}
                            >
                                <span lang="zh-Hans">
                                    {&word.hanzi}
                                </span>
                                <span class={Typography::Caption.class()}>
                                    {&word.pinyin}
                                </span>
                            </span>
                        })}
                    </div>
                }
            </section>
            <section
                class={PanelStyle::Compact.class()}
                aria-label="Selected grammar patterns"
            >
                <div class="flex items-center justify-between">
                    <Icon
                        data={IconData::LUCIDE_BOOK_OPEN}
                        width="20px"
                        class="text-accent"
                    />
                    <Button
                        on_click={edit_grammar}
                        disabled={props.busy}
                        label="Edit grammar"
                        title="Edit grammar"
                        class="rounded-md p-2 hover:bg-raised"
                    >
                        <Icon
                            data={IconData::LUCIDE_SEARCH}
                            width="16px"
                        />
                    </Button>
                </div>
                <div class="flex max-h-32 flex-wrap gap-1 overflow-y-auto">
                    {grammar_summary}
                </div>
                if !props.grammar.all() {
                    <span
                        class="inline-flex items-center text-xs text-muted"
                        title="One selected grammar pattern is used per generated sentence."
                        tabindex="0"
                        aria-label="One selected grammar pattern is used per generated sentence."
                    >
                        <Icon
                            data={IconData::LUCIDE_INFO}
                            width="15px"
                        />
                    </span>
                }
            </section>
        </ResponsiveGrid>
    }
}
