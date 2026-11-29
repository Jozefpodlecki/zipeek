use web_sys::Element;
use web_sys::HtmlTextAreaElement;
use web_sys::KeyboardEvent;

use gloo::events::EventListener;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::hooks::{use_app_environment, use_database_debug_service};

use super::sql::bounded_select;
use super::sql_examples::EXAMPLES;

mod results;
mod state;

use results::render_result;

use state::{QueryResult, WorkspaceAction, WorkspaceState};

#[function_component(SqlTerminal)]
pub(super) fn sql_terminal() -> Html {
    let debug_queries = use_database_debug_service();
    let environment = use_app_environment();
    let workspace = use_reducer(WorkspaceState::default);
    let query_counter = use_mut_ref(|| 1_u64);
    let examples_ref = use_node_ref();

    {
        let examples_ref = examples_ref.clone();
        let document = environment.document.clone();
        use_effect_with((), move |_| {
            let close = {
                let examples_ref = examples_ref.clone();
                move || {
                    if let Some(element) = examples_ref.cast::<Element>() {
                        let _ = element.remove_attribute("open");
                    }
                }
            };
            let pointer_listener = {
                let close = close.clone();
                EventListener::new(&document, "pointerdown", move |event| {
                    let within_menu = event
                        .target()
                        .and_then(|target| target.dyn_into::<Element>().ok())
                        .and_then(|element| {
                            element
                                .closest("[data-debug-sql-examples-menu]")
                                .ok()
                                .flatten()
                        })
                        .is_some();
                    if !within_menu {
                        close();
                    }
                })
            };
            let key_listener = {
                EventListener::new(&document, "keydown", move |event| {
                    if event
                        .dyn_ref::<KeyboardEvent>()
                        .is_some_and(|key| key.key() == "Escape")
                    {
                        close();
                    }
                })
            };
            move || {
                drop(pointer_listener);
                drop(key_listener);
            }
        });
    }

    let selected = workspace
        .tabs
        .iter()
        .find(|tab| tab.id == workspace.selected);
    let on_new = {
        let workspace = workspace.clone();
        let counter = query_counter.clone();
        Callback::from(move |_: MouseEvent| {
            let id = {
                let mut value = counter.borrow_mut();
                *value += 1;
                *value
            };
            workspace.dispatch(WorkspaceAction::New(id));
        })
    };
    let on_run = {
        let debug_queries = debug_queries.clone();
        let workspace = workspace.clone();
        let selected = selected.map(|tab| {
            (
                tab.id,
                tab.statement.clone(),
                matches!(&tab.result, Some(QueryResult::Running)),
            )
        });
        Callback::from(move |_: MouseEvent| {
            let Some((id, statement, running)) = selected.clone() else {
                return;
            };
            if running {
                return;
            }
            workspace.dispatch(WorkspaceAction::Begin(id));
            let validated = bounded_select(&statement).map_err(str::to_owned);
            let workspace = workspace.clone();
            let debug_queries = debug_queries.clone();
            spawn_local(async move {
                let outcome = match validated {
                    Err(message) => Err(message),
                    Ok(sql) => debug_queries
                        .select(&sql)
                        .await
                        .map_err(|error| error.to_string()),
                };
                workspace.dispatch(WorkspaceAction::Complete(id, statement, outcome));
            });
        })
    };

    html! {
        <section data-debug-sql-terminal="" class="flex min-h-0 flex-col gap-3 rounded-xl border border-line bg-raised p-3 md:h-[calc(100dvh-19rem)] md:min-h-[26rem] md:overflow-hidden">
            <div role="tablist" aria-label="SQL query tabs" class="flex min-h-10 shrink-0 items-center gap-1 overflow-x-auto border-b border-line pb-2">
                {for workspace.tabs.iter().map(|tab| {
                    let id = tab.id;
                    let active = workspace.selected == id;
                    let on_select = {
                        let workspace = workspace.clone();
                        Callback::from(move |_: MouseEvent| workspace.dispatch(WorkspaceAction::Select(id)))
                    };
                    let on_close = {
                        let workspace = workspace.clone();
                        Callback::from(move |_: MouseEvent| workspace.dispatch(WorkspaceAction::Close(id)))
                    };
                    html! {
                        <div key={id} class={classes!("flex", "shrink-0", "items-center", "rounded-md", if active { "bg-accent-soft" } else { "hover:bg-surface" })}>
                            <button type="button" role="tab" aria-selected={active.to_string()} onclick={on_select} class="flex min-h-9 items-center gap-2 px-3 text-sm font-medium focus-visible:outline-2 focus-visible:outline-accent">
                                <Icon data={IconData::LUCIDE_FILE_CODE} width="16" height="16" />
                                {format!("Query {id}")}
                                {if matches!(&tab.result, Some(QueryResult::Running)) { html! { <Icon data={IconData::LUCIDE_REFRESH_CW} width="13" height="13" class="animate-spin motion-reduce:animate-none" /> } } else { Html::default() }}
                            </button>
                            {if workspace.tabs.len() > 1 { html! {
                                <button type="button" aria-label={format!("Close Query {id}")} onclick={on_close} class="flex size-8 items-center justify-center rounded-md text-muted hover:text-foreground focus-visible:outline-2 focus-visible:outline-accent">
                                    <Icon data={IconData::LUCIDE_X} width="14" height="14" />
                                </button>
                            } } else { Html::default() }}
                        </div>
                    }
                })}
                <button type="button" onclick={on_new} aria-label="New SQL query tab" title="New query" class="flex size-9 shrink-0 items-center justify-center rounded-md text-muted hover:bg-surface hover:text-foreground focus-visible:outline-2 focus-visible:outline-accent">
                    <Icon data={IconData::LUCIDE_PLUS} width="17" height="17" />
                </button>
            </div>
            <div class="flex shrink-0 flex-wrap items-center justify-between gap-2">
                <details ref={examples_ref.clone()} data-debug-sql-examples-menu="" class="group relative z-10">
                    <summary data-debug-sql-examples="" class="flex min-h-9 cursor-pointer list-none items-center gap-2 rounded-lg border border-line bg-surface px-3 text-sm font-medium hover:border-accent focus-visible:outline-2 focus-visible:outline-accent">
                        <Icon data={IconData::LUCIDE_BOOK_OPEN} width="16" height="16" />
                        {"Examples"}
                        <Icon data={IconData::LUCIDE_CHEVRON_DOWN} width="14" height="14" class="transition-transform group-open:rotate-180" />
                    </summary>
                    <div class="absolute left-0 top-full mt-2 max-h-80 w-[min(36rem,82vw)] overflow-auto rounded-xl border border-line bg-raised p-3 shadow-xl">
                        {for [
                            ("Explore", 0_usize, 5_usize),
                            ("HSK and vocabulary", 5, 15),
                            ("Dictionary diagnostics", 15, EXAMPLES.len()),
                        ].into_iter().map(|(group, start, end)| html! {
                            <div class="mb-3 last:mb-0" key={group}>
                                <p class="mb-2 px-2 text-xs font-semibold uppercase tracking-wide text-muted">{group}</p>
                                <div class="grid grid-cols-1 gap-1 sm:grid-cols-2">
                                    {for EXAMPLES[start..end].iter().map(|example| {
                                        let sql = example.sql.to_owned();
                                        let workspace = workspace.clone();
                                        let examples_ref = examples_ref.clone();
                                        let id = workspace.selected;
                                        let onclick = Callback::from(move |_: MouseEvent| {
                                            workspace.dispatch(WorkspaceAction::Edit(id, sql.clone()));
                                            if let Some(element) = examples_ref.cast::<Element>() {
                                                let _ = element.remove_attribute("open");
                                            }
                                        });
                                        html! {
                                            <button type="button" key={example.label} title={example.sql} {onclick}
                                                class="min-h-9 rounded-md px-2 py-2 text-left text-sm text-foreground hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-accent">
                                                {example.label}
                                            </button>
                                        }
                                    })}
                                </div>
                            </div>
                        })}
                    </div>
                </details>
                <button type="button" data-debug-sql-run="" disabled={selected.is_some_and(|tab| matches!(&tab.result, Some(QueryResult::Running)))} onclick={on_run} aria-label="Execute SQL query" title="Execute SQL query" class="inline-flex size-9 items-center justify-center rounded-lg bg-brand-action text-white focus-visible:outline-2 focus-visible:outline-accent">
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
                    <div key={id} class="flex min-h-0 flex-1 flex-col gap-3">
                        <textarea id="debug-sql-input" aria-label="SQL editor" data-debug-sql-input="" value={tab.statement.clone()} oninput={on_input} rows="6" spellcheck="false" class="block h-36 min-h-28 w-full shrink-0 resize-y rounded-lg border border-line bg-surface p-3 font-mono text-sm leading-relaxed focus-visible:outline-2 focus-visible:outline-accent" />
                        <section aria-label="Query result" data-debug-sql-workspace="" class="flex min-h-40 flex-1 flex-col overflow-hidden rounded-lg border border-line bg-surface">
                            <div class="min-h-0 flex-1 overflow-auto p-3" role="tabpanel">
                                {if let Some(result) = &tab.result { render_result(result) } else { html! {
                                    <div class="flex items-center gap-2 text-sm text-muted"><Icon data={IconData::LUCIDE_TABLE} width="17" height="17" />{"Run the query to view results"}</div>
                                }}}
                            </div>
                        </section>
                    </div>
                }
            } else { Html::default() }}
        </section>
    }
}

