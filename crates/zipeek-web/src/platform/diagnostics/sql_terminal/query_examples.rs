use crate::platform::browser::use_browser_document;
use gloo::events::EventListener;
use wasm_bindgen::JsCast;
use web_sys::{Element, KeyboardEvent};
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::button::Button;

use super::super::sql_examples::EXAMPLES;

#[derive(Properties, PartialEq)]
pub struct QueryExamplesProps {
    pub on_example: Callback<String>,
}

#[function_component(QueryExamples)]
pub fn query_examples(props: &QueryExamplesProps) -> Html {
    let element = use_node_ref();
    let document = use_browser_document();

    {
        let element = element.clone();
        use_effect_with((), move |_| {
            let close = {
                let element = element.clone();
                move || {
                    if let Some(details) = element.cast::<Element>() {
                        let _ = details.remove_attribute("open");
                    }
                }
            };
            let pointer = {
                let close = close.clone();
                EventListener::new(&document, "pointerdown", move |event| {
                    let within = event
                        .target()
                        .and_then(|target| target.dyn_into::<Element>().ok())
                        .and_then(|target| {
                            target
                                .closest("[data-debug-sql-examples-menu]")
                                .ok()
                                .flatten()
                        })
                        .is_some();
                    if !within {
                        close();
                    }
                })
            };
            let escape = EventListener::new(&document, "keydown", move |event| {
                if event
                    .dyn_ref::<KeyboardEvent>()
                    .is_some_and(|key| key.key() == "Escape")
                {
                    close();
                }
            });
            move || {
                drop(pointer);
                drop(escape);
            }
        });
    }

    html! {
        <details
            ref={element.clone()}
            data-debug-sql-examples-menu=""
            class="group relative z-10"
        >
            <summary
                data-debug-sql-examples=""
                aria-label="SQL examples"
                title="SQL examples"
                class="flex min-h-9 cursor-theme-pointer list-none items-center gap-2 rounded-lg border border-line bg-surface px-3 text-sm font-medium hover:border-accent focus-visible:outline-2 focus-visible:outline-accent"
            >
                <Icon
                    data={IconData::LUCIDE_BOOK_OPEN}
                    width="16"
                    height="16"
                />
                <Icon
                    data={IconData::LUCIDE_CHEVRON_DOWN}
                    width="14"
                    height="14"
                    class="transition-transform group-open:rotate-180"
                />
            </summary>
            <div class="absolute right-0 top-full mt-2 max-h-80 w-[min(36rem,82vw)] overflow-auto rounded-xl border border-line bg-raised p-3 shadow-xl">
                {for [
                    ("Explore", 0_usize, 5_usize),
                    ("HSK and vocabulary", 5, 15),
                    ("Dictionary diagnostics", 15, EXAMPLES.len()),
                ].into_iter().map(|(group, start, end)| html! {
                    <div
                        key={group}
                        class="mb-3 last:mb-0"
                    >
                        <p class="mb-2 px-2 text-xs font-semibold uppercase tracking-wide text-muted">{group}</p>
                        <div class="grid grid-cols-1 gap-1 sm:grid-cols-2">
                            {for EXAMPLES[start..end].iter().map(|example| {
                                let sql = example.sql.to_owned();
                                let on_example = props.on_example.clone();
                                let element = element.clone();
                                let onclick = Callback::from(move |_: MouseEvent| {
                                    on_example.emit(sql.clone());
                                    if let Some(details) = element.cast::<Element>() {
                                        let _ = details.remove_attribute("open");
                                    }
                                });
                                html! {
                                    <Button
                                        key={example.label}
                                        title={example.sql}
                                        on_click={onclick}
                                        class="min-h-9 rounded-md px-2 py-2 text-left text-sm text-foreground hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-accent"
                                    >
                                        <>{example.label}</>
                                    </Button>
                                }
                            })}
                        </div>
                    </div>
                })}
            </div>
        </details>
    }
}
