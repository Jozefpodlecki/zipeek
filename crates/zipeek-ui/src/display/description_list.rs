use yew::prelude::*;

#[derive(Clone, PartialEq)]
pub struct DescriptionItem {
    pub label: AttrValue,
    pub value: AttrValue,
}

impl DescriptionItem {
    pub fn new(label: impl Into<AttrValue>, value: impl Into<AttrValue>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum DescriptionListDensity {
    #[default]
    Standard,
    Compact,
}

#[derive(Properties, PartialEq)]
pub struct DescriptionListProps {
    pub items: Vec<DescriptionItem>,
    #[prop_or_default]
    pub density: DescriptionListDensity,
}

#[function_component(DescriptionList)]
pub fn description_list(props: &DescriptionListProps) -> Html {
    let (density, list_class, row_class, label_wrap) = match props.density {
        DescriptionListDensity::Standard => (
            "standard",
            classes!("divide-y", "divide-line"),
            classes!("gap-1", "py-2", "sm:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]", "sm:gap-3"),
            "break-words",
        ),
        DescriptionListDensity::Compact => (
            "compact",
            Classes::new(),
            classes!("grid-cols-[minmax(0,2fr)_minmax(0,3fr)]", "gap-2", "py-0.5"),
            "[overflow-wrap:anywhere]",
        ),
    };
    let row_class = classes!("grid", "min-w-0", row_class);
    html! {
        <dl
            data-ui="description-list"
            data-density={density}
            class={classes!("min-w-0", "text-sm", list_class)}
        >
            {for props.items.iter().map(|item| html! {
                <div
                    key={item.label.to_string()}
                    data-part="item"
                    class={row_class.clone()}
                >
                    <dt
                        class={classes!("min-w-0", "text-muted", label_wrap)}
                    >
                        {item.label.clone()}
                    </dt>
                    <dd class="min-w-0 [overflow-wrap:anywhere] font-medium text-ink select-text">
                        {item.value.clone()}
                    </dd>
                </div>
            })}
        </dl>
    }
}
