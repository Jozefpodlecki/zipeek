use crate::courses::*;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct GrammarCardProps {
    pub entry: GrammarPatternRow,
    pub selected: bool,
    pub busy: bool,
    pub on_select: Callback<u32>,
}

#[function_component(GrammarCard)]
pub fn grammar_card(props: &GrammarCardProps) -> Html {
    let entry = &props.entry;
    let id = entry.id;
    let onclick = props.on_select.reform(move |_: MouseEvent| id);
    let short_label = entry.short_label.as_deref().unwrap_or(&entry.label);
    let class = classes!(
        "flex",
        "min-w-0",
        "flex-col",
        "gap-2",
        "rounded-lg",
        "border",
        "border-line",
        "p-3",
        "text-left",
        "hover:bg-raised",
        "focus-visible:outline-accent",
        props
            .selected
            .then(|| classes!("bg-accent-soft", "ring-1", "ring-accent"))
    );
    html! {
        <Button
            pressed={props.selected.to_string()}
            disabled={props.busy}
            title={entry.explanation.clone()}
            on_click={onclick}
            class={class}
            data={DataAttributes::default().with("data-grammar-pattern-id", id.to_string())}
        >
            <span class="flex w-full items-center gap-2">
                <Icon
                    data={grammar_function_icon(entry.icon_key.as_deref())}
                    width="22px"
                    class="shrink-0 text-accent"
                />
                <span class="min-w-0 flex-1 font-semibold">{short_label}</span>
                <Icon
                    data={if props.selected { IconData::LUCIDE_CHECK } else { IconData::LUCIDE_PLUS }}
                    width="18px"
                    class="shrink-0 text-accent"
                />
            </span>
            if !entry.notation.is_empty() { <span class={Typography::Caption.class()}>{&entry.notation}</span> }
            if entry.label != short_label { <span class={Typography::BodyMuted.class()}>{&entry.label}</span> }
            if let Some(pattern) = entry.template.as_deref().filter(|pattern| *pattern != short_label) {
                <span
                    data-grammar-structure=""
                    class="rounded-md bg-canvas px-2 py-1 text-xs text-accent"
                >{pattern}</span>
            }
            if let Some(example) = &entry.example {
                <span
                    data-grammar-example=""
                    class="mt-auto block border-l-2 border-accent pl-2"
                >
                    <span class="block text-sm">{example}</span>
                    <span class="block text-xs text-muted">{entry.translation.as_deref().unwrap_or_default()}</span>
                </span>
            }
        </Button>
    }
}
