use crate::courses::*;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::input::ListOption;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct GrammarSuggestionProps {
    pub entry: GrammarPatternRow,
    pub selected: bool,
    pub active: bool,
    pub disabled: bool,
    pub on_highlight: Callback<u32>,
    pub on_select: Callback<u32>,
}

#[function_component(GrammarSuggestion)]
pub fn grammar_suggestion(props: &GrammarSuggestionProps) -> Html {
    let entry = &props.entry;
    let id = entry.id;
    let onclick = {
        let highlight = props.on_highlight.clone();
        let select = props.on_select.clone();
        Callback::from(move |_: MouseEvent| {
            highlight.emit(id);
            select.emit(id);
        })
    };
    let class = classes!(
        "flex",
        "w-full",
        "items-center",
        "gap-3",
        "text-left",
        "rounded-lg",
        "px-3",
        "py-2",
        "border",
        "border-line",
        "hover:bg-raised",
        "aria-selected:bg-accent-soft",
        "focus-visible:outline-accent",
        props
            .active
            .then(|| classes!("bg-raised", "ring-1", "ring-accent"))
    );
    let icon = if props.selected {
        IconData::LUCIDE_CHECK
    } else {
        IconData::LUCIDE_PLUS
    };
    html! {
        <ListOption
            id={format!("grammar-option-{id}")}
            title={entry.explanation.clone()}
            data={DataAttributes::default().with("data-grammar-pattern-id", id.to_string())}
            selected={props.selected}
            pressed={props.selected.to_string()}
            disabled={props.disabled}
            on_select={onclick}
            {class}
        >
            {suggestion_content(entry, props.active)}
            <Icon
                data={icon}
                width="18px"
                height="18px"
                class="shrink-0 text-muted"
            />
        </ListOption>
    }
}

fn suggestion_content(entry: &GrammarPatternRow, active: bool) -> Html {
    html! {
        <>
            <span
                class="grid size-10 shrink-0 place-items-center rounded-md bg-accent-soft text-accent"
                title={if entry.function_labels.is_empty() { "Grammar pattern".to_owned() } else { entry.function_labels.clone() }}
            >
                <Icon
                    data={grammar_function_icon(entry.icon_key.as_deref())}
                    width="22px"
                    height="22px"
                />
            </span>
            <span class="min-w-0 flex-1 space-y-1">
                <span class="flex flex-wrap items-baseline gap-x-2 gap-y-0.5">
                    <span class={Typography::Heading.class()}>
                        {entry.short_label.as_deref().unwrap_or(&entry.label)}
                    </span>
                    if !entry.notation.is_empty() { <span class={Typography::Caption.class()}>{&entry.notation}</span> }
                </span>
                if entry.short_label.is_some() { <span class="block text-sm text-muted">{&entry.label}</span> }
                if active {
                    if let Some(pattern) = &entry.template {
                        <span
                            data-grammar-structure=""
                            class="block rounded-md border border-line bg-canvas px-2 py-1 text-sm text-accent"
                        >
                            {pattern}
                        </span>
                    }
                    if let Some(example) = &entry.example {
                        <span
                            data-grammar-example=""
                            class="block border-l-2 border-accent pl-2"
                        >
                            <span class="block text-sm">
                                {example}
                            </span>
                            <span class="block text-xs text-muted">
                                {entry.translation.as_deref().unwrap_or_default()}
                            </span>
                        </span>
                    }
                }
            </span>
        </>
    }
}
