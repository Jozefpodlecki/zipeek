use super::query_selection::selected_statement;
use std::cell::Cell;
use std::rc::Rc;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;
use zipeek_ui::input::TextArea;

use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlTextAreaElement;
use yew::prelude::*;
use yew_icons::IconData;

use crate::platform::diagnostics::use_database_debug_service;

use super::query_examples::QueryExamples;
use super::query_tabs::QueryTabs;
use super::state::*;

#[derive(Properties, PartialEq)]
pub struct SqlQueryEditorProps {
    pub workspace: UseReducerHandle<WorkspaceState>,
    pub visible: bool,
}

#[function_component(SqlQueryEditor)]
pub fn sql_query_editor(props: &SqlQueryEditorProps) -> Html {
    let workspace = props.workspace.clone();
    let input_ref = use_node_ref();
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
        let input_ref = input_ref.clone();
        let selected = selected.map(|tab| {
            (
                tab.id,
                tab.generation,
                tab.statement.clone(),
                matches!(&tab.result, Some(QueryResult::Running)),
            )
        });
        Callback::from(move |()| {
            let Some((id, generation, statement, running)) = selected.clone() else {
                return;
            };
            if running || statement.trim().is_empty() {
                return;
            }
            let statement = match input_ref.cast::<HtmlTextAreaElement>() {
                Some(input) => match selected_statement(&input, &statement) {
                    Ok(statement) => statement,
                    Err(message) => {
                        workspace.dispatch(WorkspaceAction::Begin(id, statement.clone()));
                        workspace.dispatch(WorkspaceAction::Complete(
                            id,
                            generation.saturating_add(1),
                            statement,
                            Err(message),
                        ));
                        return;
                    }
                },
                None => return,
            };
            if statement.trim().is_empty() {
                return;
            }
            workspace.dispatch(WorkspaceAction::Begin(id, statement.clone()));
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

    let on_click = {
        let run = on_run.clone();
        Callback::from(move |_: MouseEvent| run.emit(()))
    };
    let on_keydown = {
        let run = on_run.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.key() == "Enter"
                && (event.ctrl_key() || event.meta_key())
                && !event.is_composing()
            {
                event.prevent_default();
                run.emit(());
            }
        })
    };
    let editor_class = if props.visible {
        "flex min-h-0 shrink-0 flex-col gap-1 border-b border-line pb-2"
    } else {
        "hidden"
    };
    html! {
        <section
            data-debug-sql-editor=""
            class={editor_class}
        >
            <div class="flex min-w-0 shrink-0 items-center gap-2">
                <div class="min-w-0 flex-1">
                    <QueryTabs
                        tabs={workspace.tabs.clone()}
                        selected={workspace.selected}
                        on_new={on_new}
                        on_select={on_select}
                        on_close={on_close}
                    />
                </div>
                <div class="flex shrink-0 items-center gap-2">
                    <QueryExamples on_example={on_example} />
                    <IconButton
                        on_click={on_click}
                        disabled={selected.is_none_or(|tab| matches!(&tab.result, Some(QueryResult::Running)) || tab.statement.trim().is_empty())}
                        label="Execute SQL query"
                        title="Execute SQL query (Ctrl+Enter)"
                        class="inline-flex size-9 items-center justify-center rounded-lg bg-brand-action text-white disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent"
                        data={DataAttributes::default().with("data-debug-sql-run", "")}
                        icon={IconData::LUCIDE_PLAY}
                        width="17"
                        height="17"
                    />
                </div>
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
                    <div
                        key={id}
                        id="sql-query-panel"
                        role="tabpanel"
                        aria-labelledby={format!("sql-query-tab-{id}")}
                        class="flex shrink-0 flex-col"
                    >
                        <TextArea
                            node_ref={input_ref.clone()}
                            id="debug-sql-input"
                            label="SQL editor"
                            value={tab.statement.clone()}
                            on_input={on_input}
                            on_keydown={on_keydown.clone()}
                            rows="5"
                            spellcheck="false"
                            class="block h-36 min-h-16 max-h-[35dvh] w-full resize-y border border-line bg-surface p-2 font-mono text-sm leading-relaxed focus-visible:outline-2 focus-visible:outline-accent"
                            data={DataAttributes::default().with("data-debug-sql-input", "")}
                        />
                    </div>
                }
            } else { Html::default() }}
        </section>
    }
}
