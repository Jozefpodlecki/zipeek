use yew::prelude::*;
use zipeek_ui::{attributes::DataAttributes, navigation::*};

use zipeek_application::practice::session::PracticeSession;

use super::tile::exercise_card;
use super::timeline::session_timeline;

const PAGE_SIZE: usize = 12;

#[derive(Properties, PartialEq)]
pub struct SessionOverviewProps {
    pub session: PracticeSession,
}

#[function_component(SessionOverview)]
pub fn session_overview(props: &SessionOverviewProps) -> Html {
    let session = &props.session;
    let pages = session.steps.len().div_ceil(PAGE_SIZE);
    let current = session.current.min(session.steps.len().saturating_sub(1)) / PAGE_SIZE;
    let selection = use_state_eq(|| (session.id.clone(), None::<usize>));
    let selected = if selection.0 == session.id {
        selection.1
    } else {
        None
    };
    let page = selected.unwrap_or(current).min(pages.saturating_sub(1));
    {
        let selection = selection.clone();
        use_effect_with((session.id.clone(), pages), move |(id, count)| {
            if &selection.0 != id {
                selection.set((id.clone(), None));
            } else if selection.1.is_some_and(|page| page >= *count) {
                selection.set((id.clone(), Some(count.saturating_sub(1))));
            }
        });
    }
    let on_change = {
        let id = session.id.clone();
        let selection = selection.clone();
        Callback::from(move |page| selection.set((id.clone(), Some(page))))
    };
    let start = page * PAGE_SIZE;
    let end = (start + PAGE_SIZE).min(session.steps.len());
    let range = if session.steps.is_empty() {
        "No exercises".to_owned()
    } else {
        format!("{}–{end} of {} exercises", start + 1, session.steps.len())
    };
    html! {
        <>
            {session_timeline(session)}
            <div class="flex flex-wrap items-center justify-between gap-2">
                <p
                    data-practice-overview-range=""
                    role="status"
                    class="text-xs text-muted"
                >{range}</p>
                <Pagination
                    position={PagePosition { index: page, count: pages }}
                    label="Practice history pages"
                    class="flex items-center gap-2"
                    button_class="inline-flex size-11 items-center justify-center rounded-xl border border-line hover:bg-raised"
                    {on_change}
                    mode={PaginationMode::FirstLast}
                    titles=true
                    action_markers=true
                    data={DataAttributes::default().with("data-practice-overview-pagination", "")}
                />
            </div>
            <ol
                data-practice-session-overview=""
                class="grid grid-cols-[repeat(auto-fill,minmax(min(100%,12rem),1fr))] gap-2 sm:gap-3"
            >
                {for session.steps.iter().enumerate().skip(start).take(PAGE_SIZE).map(|(index, step)| exercise_card(step, index == session.current))}
            </ol>
        </>
    }
}
