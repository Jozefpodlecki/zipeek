use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::{
    attributes::DataAttributes,
    navigation::{NavigationOption, NavigationStyle, TabList},
};

#[derive(Clone, PartialEq)]
pub struct NavigationItem {
    pub key: &'static str,
    pub label: &'static str,
    pub icon: IconData,
}

impl NavigationItem {
    fn to_option(&self) -> NavigationOption {
        NavigationOption {
            content: Some(html! {
                <>
                    <Icon data={self.icon} width="16px" height="16px" />
                    {self.label}
                </>
            }),
            data: DataAttributes::default().with("data-tab", self.key),
            ..NavigationOption::new(self.key, self.label)
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct NavigationRowProps {
    pub items: Vec<NavigationItem>,
    pub selected: &'static str,
    pub primary: bool,
    pub on_select: Callback<&'static str>,
}

impl NavigationRowProps {
    fn id_prefix(&self) -> &'static str {
        if self.primary {
            "profile-section"
        } else {
            "profile-tab"
        }
    }

    fn panel_id(&self) -> &'static str {
        if self.primary {
            "profile-section-panel"
        } else {
            "profile-tab-panel"
        }
    }

    fn label(&self) -> &'static str {
        if self.primary {
            "Profile sections"
        } else {
            "Profile subsections"
        }
    }

    fn row_class(&self) -> &'static str {
        if self.primary {
            "rounded-xl border border-line bg-surface p-1"
        } else {
            "border-b border-line pb-2"
        }
    }

    fn item_class(&self) -> Classes {
        classes!(
            "whitespace-nowrap",
            "max-lg:min-h-12",
            self.primary.then_some("lg:flex-1"),
            self.primary.then_some("font-semibold"),
        )
    }

    fn style(&self) -> NavigationStyle {
        if self.primary {
            NavigationStyle::Pills
        } else {
            NavigationStyle::Accent
        }
    }

    fn options(&self) -> Vec<NavigationOption> {
        self.items
            .iter()
            .map(NavigationItem::to_option)
            .collect()
    }

    fn on_change(&self) -> Callback<AttrValue> {
        let items = self.items.clone();
        let on_select = self.on_select.clone();

        Callback::from(move |value: AttrValue| {
            if let Some(item) =
                items.iter().find(|item| item.key == value.as_str())
            {
                on_select.emit(item.key);
            }
        })
    }
}

#[function_component(NavigationRow)]
pub fn navigation_row(props: &NavigationRowProps) -> Html {
    html! {
        <TabList
            label={props.label()}
            id_prefix={props.id_prefix()}
            panel_id={props.panel_id()}
            class={props.row_class()}
            item_class={props.item_class()}
            style={props.style()}
            options={props.options()}
            value={props.selected}
            on_change={props.on_change()}
            scrollable={true}
        />
    }
}