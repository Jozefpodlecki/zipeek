use yew::{Callback, Html, Properties, classes, function_component, html};
use yew_icons::{Icon, IconData};
use zipeek_ui::navigation::{NavigationOption, NavigationStyle, SegmentedControl};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Activity,
    Configuration,
    Providers,
    Queue,
    History,
    Events,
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
    let tabs = [
        (Tab::Activity, IconData::LUCIDE_ACTIVITY, "Activity"),
        (Tab::Configuration, IconData::LUCIDE_SETTINGS, "Configuration"),
        (Tab::Providers, IconData::LUCIDE_DATABASE, "Providers"),
        (Tab::Queue, IconData::LUCIDE_LIST, "Queue"),
        (Tab::History, IconData::LUCIDE_HISTORY, "History"),
        (Tab::Events, IconData::LUCIDE_LIST, "Events"),
        (Tab::Errors, IconData::LUCIDE_ALERT_TRIANGLE, "Errors"),
    ];
    let options = tabs.iter().map(|(tab, icon, label)| NavigationOption {
        content: Some(html! {
            <>
                <Icon
                    data={*icon}
                    width="18px"
                    height="18px"
                    class={classes!((*tab == Tab::Errors && props.has_errors).then_some("text-danger"))}
                />
                {*label}
            </>
        }),
        ..NavigationOption::new((*tab as u8).to_string(), *label)
    }).collect::<Vec<_>>();
    let on_change = { let onselect = props.onselect.clone(); Callback::from(move |value: yew::AttrValue| {
        if let Some((tab, _, _)) = tabs.iter().find(|(tab, _, _)| (*tab as u8).to_string() == value.as_str()) { onselect.emit(*tab); }
    }) };
    html! { <SegmentedControl label="Dictionary refinement views" style={NavigationStyle::Outline} class="gap-2 border-b border-line pb-2"
        options={options} value={(props.selected as u8).to_string()} {on_change} /> }
}
