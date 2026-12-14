use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::{attributes::DataAttributes, navigation::{NavigationOption, NavigationStyle, TabList}};

#[derive(Clone, PartialEq)]
pub struct NavigationItem {
    pub key: &'static str,
    pub label: &'static str,
    pub icon: IconData,
}

#[derive(Properties, PartialEq)]
pub struct NavigationRowProps {
    pub items: Vec<NavigationItem>,
    pub selected: &'static str,
    pub primary: bool,
    pub on_select: Callback<&'static str>,
}

#[function_component(NavigationRow)]
pub fn navigation_row(props: &NavigationRowProps) -> Html {
    let (prefix, panel, label, row_class) = if props.primary {
        (
            "profile-section",
            "profile-section-panel",
            "Profile sections",
            "flex flex-wrap gap-1 rounded-xl border border-line bg-surface p-1",
        )
    } else {
        (
            "profile-tab",
            "profile-tab-panel",
            "Profile subsections",
            "flex flex-wrap gap-1 border-b border-line pb-2",
        )
    };
    let options = props.items.iter().map(|item| NavigationOption {
        content: Some(html! { <><Icon data={item.icon} width="16px" height="16px" />{item.label}</> }),
        data: DataAttributes::default().with("data-tab", item.key),
        ..NavigationOption::new(item.key, item.label)
    }).collect::<Vec<_>>();
    let on_change = {
        let items = props.items.clone();
        let on_select = props.on_select.clone();
        Callback::from(move |value: AttrValue| {
            if let Some(item) = items.iter().find(|item| item.key == value.as_str()) { on_select.emit(item.key); }
        })
    };
    html! {
        <TabList label={label} id_prefix={prefix} panel_id={panel} class={row_class}
            item_class={classes!("whitespace-nowrap", props.primary.then_some("flex-1"), props.primary.then_some("font-semibold"))}
            style={if props.primary { NavigationStyle::Pills } else { NavigationStyle::Accent }}
            options={options} value={props.selected} {on_change} />
    }
}
