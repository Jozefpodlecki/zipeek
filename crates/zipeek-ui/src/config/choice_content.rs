use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct ChoiceContentProps {
    pub label: AttrValue,
    #[prop_or_default]
    pub description: AttrValue,
    #[prop_or_default]
    pub icon: Option<IconData>,
    #[prop_or_default]
    pub selected: bool,
    #[prop_or_default]
    pub show_check: bool,
}

#[function_component(ChoiceContent)]
pub fn choice_content(props: &ChoiceContentProps) -> Html {
    html! {
        <>
            <span class="flex items-center gap-2">
                if let Some((left, right)) = props.label.split_once(" → ") {
                    <span>{left}</span><Icon data={IconData::LUCIDE_ARROW_RIGHT} width="16px" height="16px" /><span>{right}</span>
                } else {
                    if let Some(icon) = props.icon { <Icon data={icon} width="16px" height="16px" /> }
                    <span
                        class="flex-1 font-medium"
                    >
                        {&props.label}
                    </span>
                }
                if props.selected && props.show_check { <Icon data={IconData::LUCIDE_CHECK} width="16px" height="16px" /> }
            </span>
            if !props.description.is_empty() { <span class="block text-xs text-muted">{&props.description}</span> }
        </>
    }
}
