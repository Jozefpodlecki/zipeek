use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;

use crate::icon_pairs::round::*;
use crate::icon_pairs::state::RunHistory;

const HISTORY_PAGE_SIZE: usize = 10;
const CONTROL_CLASS: &str = "grid size-11 shrink-0 place-items-center rounded-lg border focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-40";

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum HistoryFilter {
    #[default]
    All,
    Outcome(Outcome),
}

impl HistoryFilter {
    fn includes(self, outcome: Outcome) -> bool {
        match self {
            Self::All => true,
            Self::Outcome(expected) => outcome == expected,
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Outcome(outcome) => outcome.label(),
        }
    }

    fn icon(self) -> IconData {
        match self {
            Self::All => IconData::LUCIDE_LIST,
            Self::Outcome(outcome) => outcome_icon(outcome),
        }
    }
}

pub fn outcome_icon(outcome: Outcome) -> IconData {
    match outcome {
        Outcome::Matched => IconData::LUCIDE_CHECK,
        Outcome::Assisted => IconData::LUCIDE_LIGHTBULB,
        Outcome::Failed => IconData::LUCIDE_X,
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct HistoryQuery {
    filter: HistoryFilter,
    page: usize,
}

impl HistoryQuery {
    fn filtered(self, filter: HistoryFilter) -> Self {
        Self { filter, page: 0 }
    }

    fn previous(self) -> Self {
        Self {
            page: self.page.saturating_sub(1),
            ..self
        }
    }

    fn next(self) -> Self {
        Self {
            page: self.page.saturating_add(1),
            ..self
        }
    }

    fn project<'a>(
        self,
        current: &'a [HistoryEntry],
        previous: &'a [HistoryEntry],
    ) -> HistoryPage<'a> {
        let mut entries = current
            .iter()
            .rev()
            .chain(previous.iter().rev())
            .filter(|entry| self.filter.includes(entry.outcome))
            .skip(self.page.saturating_mul(HISTORY_PAGE_SIZE))
            .take(HISTORY_PAGE_SIZE + 1)
            .collect::<Vec<_>>();
        let has_next = entries.len() > HISTORY_PAGE_SIZE;
        entries.truncate(HISTORY_PAGE_SIZE);
        HistoryPage {
            entries,
            has_previous: self.page > 0,
            has_next,
        }
    }
}

struct HistoryPage<'a> {
    entries: Vec<&'a HistoryEntry>,
    has_previous: bool,
    has_next: bool,
}

#[derive(Properties, PartialEq)]
pub struct HistoryPanelProps {
    pub query: HistoryQuery,
    pub current: Vec<HistoryEntry>,
    pub previous: RunHistory,
    pub on_change: Callback<HistoryQuery>,
    pub on_review: Callback<HistoryEntry>,
}

#[function_component(HistoryPanel)]
pub fn history_panel(props: &HistoryPanelProps) -> Html {
    let query = props.query;
    let HistoryPage {
        entries,
        has_previous,
        has_next,
    } = query.project(&props.current, props.previous.entries());
    let filters = [
        HistoryFilter::All,
        HistoryFilter::Outcome(Outcome::Matched),
        HistoryFilter::Outcome(Outcome::Assisted),
        HistoryFilter::Outcome(Outcome::Failed),
    ];
    let on_previous = props
        .on_change
        .reform(move |_: MouseEvent| query.previous());
    let on_next = props.on_change.reform(move |_: MouseEvent| query.next());
    let pagination_class = classes!(CONTROL_CLASS, "border-line", "hover:bg-raised");
    html! {
        <div
            class="space-y-2"
            data-icon-pairs-history-page={query.page.saturating_add(1).to_string()}
        >
            <div
                class="flex flex-wrap gap-1"
                role="group"
                aria-label="History outcome filter"
            >
                {for filters.into_iter().map(|filter| {
                    let selected = query.filter == filter;
                    let label = format!("{} history outcomes", filter.label());
                    let class = classes!(
                        CONTROL_CLASS,
                        if selected {
                            classes!("border-accent", "bg-accent-soft")
                        } else {
                            classes!("border-line", "hover:bg-raised")
                        },
                    );
                    let onclick = props.on_change.reform(move |_: MouseEvent| query.filtered(filter));
                    html! {
                        <IconButton
                            class={class}
                            label={label.clone()}
                            title={label}
                            pressed={selected.to_string()}
                            on_click={onclick}
                            data={DataAttributes::default().with("data-history-filter", filter.label())}
                            icon={filter.icon()}
                            width="18px"
                            height="18px"
                        />
                    }
                })}
            </div>
            if has_previous || has_next {
                <div class="flex justify-between gap-2 border-b border-line pb-2">
                    <span
                        class="sr-only"
                        role="status"
                    >{format!("History page {}", query.page.saturating_add(1))}</span>
                    <IconButton
                        class={pagination_class.clone()}
                        label="Previous history page"
                        title="Previous history page"
                        disabled={!has_previous}
                        on_click={on_previous}
                        icon={IconData::LUCIDE_CHEVRON_LEFT}
                        width="18px"
                        height="18px"
                    />
                    <IconButton
                        class={pagination_class}
                        label="Next history page"
                        title="Next history page"
                        disabled={!has_next}
                        on_click={on_next}
                        icon={IconData::LUCIDE_CHEVRON_RIGHT}
                        width="18px"
                        height="18px"
                    />
                </div>
            }
            if entries.is_empty() {
                <div
                    class="grid min-h-16 place-items-center text-sm text-muted"
                    role="status"
                >
                    {"No resolved pairs"}
                </div>
            } else {
                <div class="space-y-1">
                    {for entries.into_iter().map(|entry| {
                        let word = &entry.candidate;
                        let label = format!(
                            "{} · {} · {} · {} mistakes",
                            word.association.hanzi,
                            word.reading,
                            entry.outcome.label(),
                            entry.mistakes,
                        );
                        let selected = (*entry).clone();
                        let onclick = props.on_review.reform(move |_: MouseEvent| selected.clone());
                        let outcome_class = match entry.outcome {
                            Outcome::Matched => "shrink-0 text-ink",
                            Outcome::Assisted => "shrink-0 text-accent",
                            Outcome::Failed => "shrink-0 text-danger",
                        };
                        html! {
                            <Button
                                class="flex min-h-11 w-full items-center gap-2 rounded-lg p-2 text-left hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                                label={label.clone()}
                                title={label}
                                on_click={onclick}
                                data={DataAttributes::default().with("data-icon-pairs-history-entry", "").with("data-history-outcome", entry.outcome.label())}
                            >
                                <Icon
                                    data={word.association.icon}
                                    width="24px"
                                    height="24px"
                                />
                                <span class="min-w-0 flex-1 break-words">
                                    <span
                                        class="block font-medium"
                                        lang="zh-Hans"
                                    >{word.association.hanzi}</span>
                                    <span
                                        class="block text-xs text-muted"
                                        lang="zh-Latn-pinyin"
                                    >{&word.reading}</span>
                                </span>
                                <span
                                    class={outcome_class}
                                    aria-hidden="true"
                                >
                                    <Icon
                                        data={outcome_icon(entry.outcome)}
                                        width="18px"
                                        height="18px"
                                    />
                                </span>
                            </Button>
                        }
                    })}
                </div>
            }

        </div>
    }
}

#[cfg(test)]
mod tests;
