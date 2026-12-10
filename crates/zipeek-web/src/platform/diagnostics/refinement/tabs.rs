use zipeek_ui::navigation::Segment;
use super::BUTTON;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Activity,
    Configuration,
    Providers,
    Queue,
    History,
    Errors,
}

impl Tab {
    pub const fn bit(self) -> u8 {
        1 << self as u8
    }
}

#[derive(Properties, PartialEq)]
pub struct Props {
    pub selected: Tab,
    pub onselect: Callback<Tab>,
    pub has_errors: bool,
}

#[function_component(RefinementTabs)]
pub fn refinement_tabs(props: &Props) -> Html {
    html! {
        <nav aria-label="Dictionary refinement views" class="flex flex-wrap gap-2 border-b border-line pb-2">
            {for [
                (Tab::Activity, IconData::LUCIDE_ACTIVITY, "Activity"),
                (Tab::Configuration, IconData::LUCIDE_SETTINGS, "Configuration"),
                (Tab::Providers, IconData::LUCIDE_DATABASE, "Providers"),
                (Tab::Queue, IconData::LUCIDE_LIST, "Queue"),
                (Tab::History, IconData::LUCIDE_HISTORY, "History"),
                (Tab::Errors, IconData::LUCIDE_ALERT_TRIANGLE, "Errors"),
            ].into_iter().map(|(tab, icon, label)| {
                let selected = props.selected == tab;
                let onselect = props.onselect.clone();
                html! {
                    <Segment selected={selected} class={classes!(BUTTON, selected.then_some("bg-raised"), selected.then_some("text-accent"))} on_select={Callback::from(move |_: MouseEvent| onselect.emit(tab))}>
                        <Icon data={icon} width="18" height="18" class={classes!((tab == Tab::Errors && props.has_errors).then_some("text-danger"))} />{label}
                    </Segment>
                }
            })}
        </nav>
    }
}
