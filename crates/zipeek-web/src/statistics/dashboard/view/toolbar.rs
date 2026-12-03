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
                <div><h1 class="text-2xl font-semibold tracking-tight text-ink">{"Learning statistics"}</h1><p class="mt-1 text-sm text-muted">{"Explore your activity, recognition progress and learning evidence."}</p></div>
                <button type="button" class={CONTROL} onclick={refresh} aria-label="Refresh statistics" title="Refresh statistics"><Icon data={IconData::LUCIDE_REFRESH_CW} width="18" /></button>
            </div>
            <nav aria-label="Statistics sections" class="flex gap-1 overflow-x-auto border-b border-line pb-2">
                {for DashboardTab::ALL.map(|tab| {
                    let selected = state.tab == tab;
                    let state = state.clone();
                    let select = Callback::from(move |_: MouseEvent| state.dispatch(DashboardAction::Section(tab)));
                    html! { <button type="button" data-stats-tab={tab.key()} aria-current={selected.then_some("page")} class={classes!(CONTROL, "shrink-0", "whitespace-nowrap", selected.then_some("border-accent bg-accent-soft font-semibold"))} onclick={select}>{tab.label()}</button> }
                })}
            </nav>
            <div class="flex flex-wrap items-center justify-between gap-3">
                <div class="flex flex-wrap items-center gap-1" aria-label="Reporting period">
                    {for [(30, "30 days"), (90, "90 days"), (0, "All time")].map(|(days, label)| {
                        let selected = state.days == days;
                        let state = state.clone();
                        let select = Callback::from(move |_: MouseEvent| state.dispatch(DashboardAction::Period(days)));
                        html! { <button type="button" class={classes!(CONTROL, selected.then_some("border-accent bg-accent-soft"))} aria-pressed={selected.to_string()} onclick={select}>{label}</button> }
                    })}
                </div>
                <p class="max-w-md text-xs text-muted">{"Activity follows recorded learner dates. Recognition shows lifetime evidence."}</p>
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
