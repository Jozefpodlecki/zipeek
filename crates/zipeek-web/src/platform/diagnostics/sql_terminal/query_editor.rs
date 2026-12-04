use std::cell::Cell;
use std::rc::Rc;

use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlTextAreaElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::platform::diagnostics::use_database_debug_service;

use super::query_examples::QueryExamples;
use super::query_tabs::QueryTabs;
use super::state::{QueryResult, WorkspaceAction, WorkspaceState};

#[derive(Properties, PartialEq)]
pub struct SqlQueryEditorProps {
    pub workspace: UseReducerHandle<WorkspaceState>,
    pub on_execute: Callback<()>,
}

#[function_component(SqlQueryEditor)]
pub fn sql_query_editor(props: &SqlQueryEditorProps) -> Html {
    let expanded = use_state(|| true);
    let workspace = props.workspace.clone();
    let query_counter = use_mut_ref(|| 1_u64);
    let queries = use_database_debug_service();
    let mounted = use_mut_ref(|| Rc::new(Cell::new(true)));

    {
        let mounted = mounted.clone();
        use_effect_with((), move |_| {
            let current = mounted.borrow().clone();
            move || current.set(false)
        });
    }

    let on_toggle = {
        let expanded = expanded.clone();
        Callback::from(move |_: MouseEvent| expanded.set(!*expanded))
    };
    let on_new = {
        let workspace = workspace.clone();
        let counter = query_counter.clone();
        Callback::from(move |()| {
            let id = {
                let mut value = counter.borrow_mut();
                *value += 1;
                *value
            };
            workspace.dispatch(WorkspaceAction::New(id));
        })
    };
    let on_select = {
        let workspace = workspace.clone();
        Callback::from(move |id: u64| workspace.dispatch(WorkspaceAction::Select(id)))
    };
    let on_close = {
        let workspace = workspace.clone();
        Callback::from(move |id: u64| workspace.dispatch(WorkspaceAction::Close(id)))
    };
    let on_example = {
        let workspace = workspace.clone();
        Callback::from(move |sql: String| {
            workspace.dispatch(WorkspaceAction::Edit(workspace.selected, sql))
        })
    };
    let selected = workspace
        .tabs
        .iter()
        .find(|tab| tab.id == workspace.selected);
    let on_run = {
        let queries = queries.clone();
        let workspace = workspace.clone();
        let mounted = mounted.clone();
        let on_execute = props.on_execute.clone();
        let selected = selected.map(|tab| {
            (
                tab.id,
                tab.generation,
                tab.statement.clone(),
                matches!(&tab.result, Some(QueryResult::Running)),
            )
        });
        Callback::from(move |_: MouseEvent| {
            let Some((id, generation, statement, running)) = selected.clone() else {
                return;
            };
            if running || statement.trim().is_empty() {
                return;
            }
            on_execute.emit(());
            workspace.dispatch(WorkspaceAction::Begin(id));
            let workspace = workspace.clone();
            let queries = queries.clone();
            let active = mounted.borrow().clone();
            spawn_local(async move {
                let result = queries
                    .select(&statement)
                    .await
                    .map_err(|error| error.to_string());
                if active.get() {
                    workspace.dispatch(WorkspaceAction::Complete(
                        id,
                        generation.saturating_add(1),
                        statement,
                        result,
                    ));
                }
            });
        })
    };

    html! {
        <section data-debug-sql-editor="" class="flex min-h-0 shrink-0 flex-col gap-2 border-t border-line p-3">
            <button type="button" onclick={on_toggle} aria-expanded={expanded.to_string()}
                class="flex min-h-9 items-center gap-2 text-left text-sm font-semibold focus-visible:outline-2 focus-visible:outline-accent">
                <Icon data={IconData::LUCIDE_TERMINAL} width="17" height="17" />
                {"SQL editor"}
                <Icon data={IconData::LUCIDE_CHEVRON_DOWN} width="16" height="16"
                    class={if *expanded { "ml-auto" } else { "ml-auto -rotate-90" }} />
            </button>
            {if *expanded {
                html! { <>
                    <QueryTabs
                        tabs={workspace.tabs.clone()}
                        selected={workspace.selected}
                        on_new={on_new}
                        on_select={on_select}
                        on_close={on_close}
                    />
                    <div class="flex items-center justify-between gap-2">
                        <QueryExamples on_example={on_example} />
                        <button type="button" data-debug-sql-run="" onclick={on_run}
                            disabled={selected.is_none_or(|tab| matches!(&tab.result, Some(QueryResult::Running)) || tab.statement.trim().is_empty())}
                            aria-label="Execute SQL query" title="Execute SQL query"
                            class="inline-flex size-9 items-center justify-center rounded-lg bg-brand-action text-white disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent">
                            <Icon data={IconData::LUCIDE_PLAY} width="17" height="17" />
                        </button>
                    </div>
                    {if let Some(tab) = selected {
                        let id = tab.id;
                        let on_input = {
                            let workspace = workspace.clone();
                            Callback::from(move |event: InputEvent| {
                                if let Some(input) = event.target_dyn_into::<HtmlTextAreaElement>() {
                                    workspace.dispatch(WorkspaceAction::Edit(id, input.value()));
                                }
                            })
                        };
                        html! {
                            <div key={id} class="flex min-h-0 flex-col gap-2">
                                <textarea id="debug-sql-input" aria-label="SQL editor" data-debug-sql-input=""
                                    value={tab.statement.clone()} oninput={on_input} rows="3" spellcheck="false"
                                    class="block h-20 min-h-20 w-full resize-y rounded-lg border border-line bg-surface p-3 font-mono text-sm leading-relaxed focus-visible:outline-2 focus-visible:outline-accent" />
                            </div>
                        }
                    } else { Html::default() }}
                </> }
            } else { Html::default() }}
        </section>
    }
}
