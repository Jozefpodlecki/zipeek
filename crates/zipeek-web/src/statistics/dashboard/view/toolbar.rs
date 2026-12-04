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
use zipeek_db::learning::queries::PAGE_SIZE;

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
            .map(|event| (event.completed_at.utc_ms, event.id.0.clone()));
        Callback::from(move |_: MouseEvent| state.dispatch(DashboardAction::Next(cursor.clone())))
    };
    let count = props.data.page.visible;
    let range = if count == 0 {
        "No records on this page".to_owned()
    } else {
        format!(
            "Records {} to {}",
            state.page * PAGE_SIZE + 1,
            state.page * PAGE_SIZE + count
        )
    };
    html! { <nav aria-label="Statistics pages" class="flex flex-wrap items-center justify-between gap-3 border-t border-line pt-4">
        <p class="text-xs tabular-nums text-muted" role="status">{format!("Page {} ? {range}", state.page + 1)}</p>
        <div class="flex gap-2"><button type="button" class={CONTROL} onclick={first} disabled={state.page == 0}>{"First"}</button><button type="button" class={CONTROL} onclick={previous} disabled={state.page == 0}>{"Previous"}</button><button type="button" class={CONTROL} onclick={next} disabled={!props.data.page.has_next}>{"Next"}</button></div>
    </nav> }
}
