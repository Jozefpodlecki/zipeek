use super::super::records::SectionPayload;
use super::{
    CONTROL,
    state::{
        CharacterKind, DashboardAction, DashboardState, DashboardTab, EvidenceView, ReviewSubject,
    },
};
use std::rc::Rc;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_db::learning::queries::{HistoryCategory, HistoryOrigin, HistoryPageSize};

#[derive(Properties, PartialEq)]
pub struct DashboardToolbarProps {
    pub state: UseReducerHandle<DashboardState>,
    pub refreshing: bool,
}

#[function_component(DashboardToolbar)]
pub fn dashboard_toolbar(props: &DashboardToolbarProps) -> Html {
    let state = &props.state;
    let refresh = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(DashboardAction::Refresh))
    };
    html! {
        <header class="space-y-4">
            <div class="flex items-start justify-between gap-4">
                <h1 class="text-2xl font-semibold tracking-tight text-ink">{"Statistics"}</h1>
                <button type="button" class="grid size-9 place-items-center rounded-md text-muted hover:bg-raised hover:text-ink focus-visible:outline-2 focus-visible:outline-accent" onclick={refresh} disabled={props.refreshing} aria-label={if props.refreshing { "Refreshing statistics" } else { "Refresh statistics" }} title="Refresh statistics"><Icon data={IconData::LUCIDE_REFRESH_CW} width="18" class={if props.refreshing { "motion-safe:animate-spin" } else { "" }} /></button>
            </div>
            <nav aria-label="Statistics sections" class="flex gap-1 overflow-x-auto border-b border-line pb-2">
                {for DashboardTab::PRIMARY.map(|tab| {
                    let selected = state.tab.group() == tab;
                    let state = state.clone();
                    let select = Callback::from(move |_: MouseEvent| state.dispatch(DashboardAction::Section(tab)));
                    html! { <button type="button" data-stats-tab={tab.key()} aria-current={selected.then_some("page")} class={classes!("inline-flex", "items-center", "gap-2", "shrink-0", "whitespace-nowrap", "border-b-2", "px-3", "py-2", "text-sm", if selected { classes!("border-accent", "font-semibold", "text-ink") } else { classes!("border-transparent", "text-muted", "hover:text-ink") })} onclick={select}><Icon data={tab.icon()} width="17px" height="17px" />{tab.group_label()}</button> }
                })}
            </nav>
            <div class="flex flex-wrap items-center justify-between gap-3">
                <div class="flex flex-wrap gap-1" aria-label="Statistics subsections">
                    {for state.tab.secondary().iter().copied().map(|tab| {
                        let selected = state.tab == tab;
                        let state = state.clone();
                        let select = Callback::from(move |_: MouseEvent| state.dispatch(DashboardAction::Section(tab)));
                        html! { <button type="button" class={classes!("inline-flex", "items-center", "gap-1.5", "rounded-md", "px-2.5", "py-2", "text-sm", "focus-visible:outline-2", "focus-visible:outline-accent", if selected { classes!("bg-raised", "text-ink", "font-semibold") } else { classes!("text-muted", "hover:text-ink") })} aria-pressed={selected.to_string()} onclick={select}>{tab.secondary_label()}</button> }
                    })}
                </div>
                <label class="flex items-center text-sm text-muted"><select aria-label="Reporting period" class="appearance-auto rounded-md border border-line bg-canvas px-2 py-1.5 text-sm text-ink focus-visible:outline-2 focus-visible:outline-accent" value={state.days.to_string()} onchange={{let state = state.clone(); Callback::from(move |event: Event| { if let Ok(days) = event.target_unchecked_into::<web_sys::HtmlSelectElement>().value().parse::<u16>() { state.dispatch(DashboardAction::Period(days)); } })}}>
                    <option value="30">{"30 days"}</option><option value="90">{"90 days"}</option><option value="0">{"All time"}</option>
                </select></label>
            </div>
            if state.tab == DashboardTab::History {
                <div class="flex flex-wrap items-center gap-2" aria-label="History filters">
                    {for [(HistoryCategory::All, "All"), (HistoryCategory::Practice, "Practice"), (HistoryCategory::Games, "Games"), (HistoryCategory::StudySets, "Study sets")].map(|(category, label)| {
                        let selected = state.history_filter.category == category;
                        let state = state.clone();
                        let select = Callback::from(move |_: MouseEvent| state.dispatch(DashboardAction::HistoryCategory(category)));
                        html! { <button type="button" class={CONTROL} aria-pressed={selected.to_string()} onclick={select}>{label}</button> }
                    })}
                    <select aria-label="History source" class={CONTROL} value={match state.history_filter.origin {
                        HistoryOrigin::All => "all",
                        HistoryOrigin::Learner => "learner",
                        HistoryOrigin::Simulator => "simulator",
                    }} onchange={{
                        let state = state.clone();
                        Callback::from(move |event: Event| {
                            let origin = match event.target_unchecked_into::<web_sys::HtmlSelectElement>().value().as_str() {
                                "learner" => HistoryOrigin::Learner,
                                "simulator" => HistoryOrigin::Simulator,
                                _ => HistoryOrigin::All,
                            };
                            state.dispatch(DashboardAction::HistoryOrigin(origin));
                        })
                    }}>
                        <option value="all">{"All sources"}</option>
                        <option value="learner">{"Learner"}</option>
                        <option value="simulator">{"Simulated"}</option>
                    </select>
                    <input type="search" aria-label="Search history" placeholder="Search saved evidence" class={CONTROL} maxlength="256" value={state.history_filter.search.clone()}
                        onchange={{let state = state.clone(); Callback::from(move |event: Event| {
                            let value = event.target_unchecked_into::<web_sys::HtmlInputElement>().value();
                            state.dispatch(DashboardAction::HistorySearch(value));
                        })}} />
                </div>
                <div class="flex flex-wrap items-center justify-between gap-2" aria-label="History week">
                    <div class="flex items-center gap-2">
                        {for [(-1, "Previous week", IconData::LUCIDE_CHEVRON_LEFT), (1, "Next week", IconData::LUCIDE_CHEVRON_RIGHT)].map(|(direction, label, icon)| {
                            let state = state.clone();
                            let onclick = Callback::from(move |_: MouseEvent| state.dispatch(DashboardAction::HistoryWeekShift(direction)));
                            html! { <button type="button" class={CONTROL} aria-label={label} title={label} {onclick}><Icon data={icon} width="18px" height="18px" /></button> }
                        })}
                        if let Some(week) = state.week() {
                            <span class="text-sm tabular-nums">{format!("{} – {}", week.start, week.end)}</span>
                        }
                    </div>
                    if state.history_filter.day.is_some() {
                        <button type="button" class={CONTROL} onclick={{
                            let state = state.clone();
                            Callback::from(move |_: MouseEvent| state.dispatch(DashboardAction::HistoryDay(None)))
                        }}>{"All dates"}</button>
                    }
                </div>
            }
            if state.tab == DashboardTab::Characters {
                <div class="flex gap-2" aria-label="Character type">{for [(CharacterKind::Hanzi, "Hanzi"), (CharacterKind::Radical, "Radicals")].map(|(kind, label)| {
                    let selected = state.character_kind == kind;
                    let state = state.clone();
                    let select = Callback::from(move |_: MouseEvent| state.dispatch(DashboardAction::Characters(kind)));
                    html! { <button type="button" class={CONTROL} aria-pressed={selected.to_string()} onclick={select}>{label}</button> }
                })}</div>
            }
            if state.tab == DashboardTab::Review {
                <div class="flex gap-2" aria-label="Review subject">{for [(ReviewSubject::Vocabulary, "Vocabulary"), (ReviewSubject::Hanzi, "Hanzi")].map(|(subject, label)| {
                    let selected = state.review_subject == subject;
                    let state = state.clone();
                    let select = Callback::from(move |_: MouseEvent| state.dispatch(DashboardAction::ReviewSubject(subject)));
                    html! { <button type="button" class={CONTROL} aria-pressed={selected.to_string()} onclick={select}>{label}</button> }
                })}</div>
            }
            if state.supports_recognition() {
                <div class="flex gap-2" aria-label="Evidence view">{for [(EvidenceView::Observations, "Practice observations"), (EvidenceView::Recognition, "Recognition progress")].map(|(view, label)| {
                    let selected = state.view == view;
                    let state = state.clone();
                    let select = Callback::from(move |_: MouseEvent| state.dispatch(DashboardAction::View(view)));
                    html! { <button type="button" class={CONTROL} aria-pressed={selected.to_string()} onclick={select}>{label}</button> }
                })}</div>
            }
        </header>
    }
}

#[derive(Properties, PartialEq)]
pub struct PageControlsProps {
    pub state: UseReducerHandle<DashboardState>,
    pub data: Rc<SectionPayload>,
    pub busy: bool,
}

#[function_component(PageControls)]
pub fn page_controls(props: &PageControlsProps) -> Html {
    let state = &props.state;
    let first = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(DashboardAction::First))
    };
    let previous = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(DashboardAction::Previous))
    };
    let next = {
        let state = state.clone();
        let cursor = props
            .data
            .history
            .last()
            .map(|entry| (entry.cursor_ms, entry.id.clone()));
        let newest = props
            .data
            .history
            .first()
            .map(|entry| (entry.cursor_ms, entry.id.clone()));
        Callback::from(move |_: MouseEvent| {
            state.dispatch(DashboardAction::Next {
                cursor: cursor.clone(),
                newest: newest.clone(),
            })
        })
    };
    let count = props.data.page.visible;
    let page = props.data.page.index;
    let size = props.data.page.size;
    let range = if count == 0 {
        "No records on this page".to_owned()
    } else {
        format!("Records {} to {}", page * size + 1, page * size + count)
    };
    let disabled = props.busy;
    let on_page_size = {
        let state = state.clone();
        Callback::from(move |event: Event| {
            let value = event
                .target_unchecked_into::<web_sys::HtmlSelectElement>()
                .value();
            let size = match value.as_str() {
                "25" => HistoryPageSize::TwentyFive,
                "50" => HistoryPageSize::Fifty,
                "100" => HistoryPageSize::Hundred,
                _ => return,
            };
            state.dispatch(DashboardAction::HistoryPageSize(size));
        })
    };
    html! {
        <nav aria-label="Statistics pages" class="flex flex-wrap items-center justify-between gap-3 border-t border-line pt-4" aria-busy={disabled.to_string()}>
            <p class="text-xs tabular-nums text-muted" role="status">{format!("Page {} · {range}", page + 1)}</p>
            <div class="flex flex-wrap items-center gap-2">
                if state.tab == DashboardTab::History {
                    <select aria-label="History page size" class={CONTROL} value={state.history_page_size.limit().to_string()} onchange={on_page_size}>
                        <option value="25">{"25 / page"}</option>
                        <option value="50">{"50 / page"}</option>
                        <option value="100">{"100 / page"}</option>
                    </select>
                }
                <button type="button" class={CONTROL} onclick={first} disabled={disabled || page == 0} aria-label="First page" title="First page">
                    <Icon data={IconData::LUCIDE_CHEVRONS_LEFT} width="18px" height="18px" />
                </button>
                <button type="button" class={CONTROL} onclick={previous} disabled={disabled || page == 0} aria-label="Previous page" title="Previous page">
                    <Icon data={IconData::LUCIDE_CHEVRON_LEFT} width="18px" height="18px" />
                </button>
                <button type="button" class={CONTROL} onclick={next} disabled={disabled || !props.data.page.has_next} aria-label="Next page" title="Next page">
                    <Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="18px" height="18px" />
                </button>
            </div>
        </nav>
    }
}
