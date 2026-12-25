use crate::courses::*;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;

#[derive(Properties, PartialEq)]
pub struct GrammarBadgeProps {
    pub entry: GrammarPatternRow,
    pub on_remove: Callback<u32>,
}

#[function_component(GrammarBadge)]
pub fn grammar_badge(props: &GrammarBadgeProps) -> Html {
    let entry = &props.entry;
    let id = entry.id;
    let onclick = props.on_remove.reform(move |_: MouseEvent| id);
    html! {
        <Button
            on_click={onclick}
            class="flex items-center gap-1 rounded-md bg-accent-soft px-2 py-1 text-xs focus-visible:outline-accent"
            pressed="true"
            label={format!("Remove {}", entry.label)}
            title={entry.label.clone()}
            data={DataAttributes::default().with("data-grammar-selected-id", id.to_string())}
        >
            <Icon
                data={grammar_function_icon(entry.icon_key.as_deref())}
                width="15px"
                height="15px"
                class="text-accent shrink-0"
            />
            {entry.short_label.as_deref().unwrap_or(&entry.label)}
            <Icon
                data={IconData::LUCIDE_X}
                width="14px"
                height="14px"
            />
        </Button>
    }
}
