use crate::attributes::DataAttributes;
use crate::button::IconButton;
use yew::prelude::*;
use yew_icons::IconData;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PagePosition {
    pub index: usize,
    pub count: usize,
}

impl PagePosition {
    pub fn previous(self) -> usize {
        self.index
            .min(self.count.saturating_sub(1))
            .saturating_sub(1)
    }

    pub const fn next(self) -> usize {
        self.index.saturating_add(1)
    }

    pub const fn at_start(self) -> bool {
        self.index == 0 || self.count == 0
    }

    pub const fn at_end(self) -> bool {
        self.next() >= self.count
    }

    pub fn label(self) -> String {
        let current = if self.count == 0 { 0 } else { self.next() };
        format!("{current} / {}", self.count)
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum PaginationMode {
    #[default]
    PreviousNext,
    FirstLast,
}

#[derive(Clone, Copy)]
enum PageAction {
    First,
    Previous,
    Next,
    Last,
}

impl PageAction {
    const fn marker(self) -> &'static str {
        match self {
            Self::First => "first",
            Self::Previous => "previous",
            Self::Next => "next",
            Self::Last => "last",
        }
    }

    const fn icon(self) -> IconData {
        match self {
            Self::First => IconData::LUCIDE_CHEVRONS_LEFT,
            Self::Previous => IconData::LUCIDE_CHEVRON_LEFT,
            Self::Next => IconData::LUCIDE_CHEVRON_RIGHT,
            Self::Last => IconData::LUCIDE_CHEVRONS_RIGHT,
        }
    }

    fn target(self, position: PagePosition) -> usize {
        match self {
            Self::First => 0,
            Self::Previous => position.previous(),
            Self::Next => position.next().min(position.count.saturating_sub(1)),
            Self::Last => position.count.saturating_sub(1),
        }
    }

    fn disabled(self, position: PagePosition) -> bool {
        match self {
            Self::First | Self::Previous => position.at_start(),
            Self::Next | Self::Last => position.at_end(),
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct PaginationProps {
    pub position: PagePosition,
    pub label: AttrValue,
    pub class: Classes,
    pub button_class: Classes,
    pub on_change: Callback<usize>,
    #[prop_or_default]
    pub mode: PaginationMode,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub has_more: bool,
    #[prop_or_default]
    pub data: DataAttributes,
    #[prop_or_default]
    pub action_markers: bool,
    #[prop_or_default]
    pub titles: bool,
    #[prop_or(AttrValue::from("Previous page"))]
    pub previous_label: AttrValue,
    #[prop_or(AttrValue::from("Next page"))]
    pub next_label: AttrValue,
    #[prop_or(AttrValue::from("16"))]
    pub icon_size: AttrValue,
}

#[function_component(Pagination)]
pub fn pagination(props: &PaginationProps) -> Html {
    let position = props.position;
    if position.count <= 1 && !props.has_more {
        return Html::default();
    }
    let render = |action: PageAction| {
        let label = match action {
            PageAction::First => AttrValue::from("First page"),
            PageAction::Previous => props.previous_label.clone(),
            PageAction::Next => props.next_label.clone(),
            PageAction::Last => AttrValue::from("Last page"),
        };
        let title = props.titles.then(|| label.clone());
        let has_more = props.has_more;
        let on_click = props.on_change.reform(move |_: MouseEvent| {
            if has_more && matches!(action, PageAction::Next) {
                position.next()
            } else {
                action.target(position)
            }
        });
        let data = DataAttributes::default().with(
            "data-page-action",
            props.action_markers.then(|| action.marker()),
        );
        html! {
            <IconButton
                icon={action.icon()}
                {label}
                {title}
                {data}
                {on_click}
                class={props.button_class.clone()}
                disabled={props.disabled || (action.disabled(position) && !(props.has_more && matches!(action, PageAction::Next)))}
                width={props.icon_size.clone()}
                height={props.icon_size.clone()}
            />
        }
    };
    props.data.apply(html! {
        <nav
            class={props.class.clone()}
            aria-label={props.label.clone()}
        >
            if props.mode == PaginationMode::FirstLast { {render(PageAction::First)} }
            {render(PageAction::Previous)}
            <span
                class="text-xs tabular-nums text-muted"
                aria-live="polite"
            >
                {if props.has_more { format!("{} / {}+", position.index + 1, position.count.max(1)) } else { position.label() }}
            </span>
            {render(PageAction::Next)}
            if props.mode == PaginationMode::FirstLast { {render(PageAction::Last)} }
        </nav>
    })
}
