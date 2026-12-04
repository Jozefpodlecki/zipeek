use crate::app::StageEntrance;
use crate::dictionary::WordQueryService;
use crate::platform::database::context::DatabaseStatus;
use crate::platform::database::hooks::use_database_commands;
use crate::platform::database::hooks::use_database_status;
use crate::platform::database::hooks::use_dictionary;
use crate::platform::diagnostics::DatabaseDebugService;
use crate::settings::use_preferences_service;
use crate::shared::ui::Loader;
use crate::word_sets::use_word_set_repository;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct DatabaseBoundaryProps {
    pub children: Children,
}

#[function_component(DatabaseBoundary)]
pub fn database_boundary(props: &DatabaseBoundaryProps) -> Html {
    let status = use_database_status();
    let cap_preferences = use_preferences_service();
    let cap_word_sets = use_word_set_repository();
    {
        let repository = cap_word_sets.clone();
        let preferences = cap_preferences.clone();
        use_effect_with(matches!(&status, DatabaseStatus::Ready(_)), move |ready| {
            if *ready && preferences.recording_enabled().unwrap_or(false) {
                spawn_local(async move {
                    if let Err(error) = repository.read().await {
                        log::warn!("Preparing Word Set storage failed: {error}");
                    }
                });
            }
        });
    }
    let dictionary = use_dictionary();
    let commands = use_database_commands();
    let on_retry = Callback::from(move |_| commands.retry());
    match status {
        DatabaseStatus::Loading => html! { <div
            data-database-state="loading"
        >
        <Loader />
        </div> },
        DatabaseStatus::Ready(metadata) => {
            let database = dictionary
                .database()
                .expect("DatabaseStatus::Ready requires a populated database slot");
            let word_queries = WordQueryService::new(database.clone());
            let debug_queries = DatabaseDebugService::new(database);
            html! {
                <ContextProvider<WordQueryService> context={word_queries}>
                    <ContextProvider<DatabaseDebugService> context={debug_queries}>
                    <div
                        data-database-state="ready"
                        data-database-rows={metadata.row_count.to_string()}
                        data-database-engine={metadata.engine}
                    >
                        <StageEntrance>{for props.children.iter()}</StageEntrance>
                    </div>
                </ContextProvider<DatabaseDebugService>>
                </ContextProvider<WordQueryService>>
            }
        }
        DatabaseStatus::Failed(message) => {
            html! {
                <section
                    data-database-state="failed"
                    aria-labelledby="dictionary-error-title"
                    class="flex min-h-[65vh] items-center justify-center px-4 py-12"
                >
                    <div
                        class="w-full max-w-xl rounded-3xl border border-line bg-surface/95 px-6 py-9 text-center shadow-2xl sm:px-10 sm:py-12"
                    >
                        <div
                            aria-hidden="true"
                            class="mx-auto flex size-16 items-center justify-center rounded-2xl border border-line bg-raised text-accent"
                        >
                            <Icon
                                data={IconData::LUCIDE_DATABASE}
                                width="32px"
                                height="32px"
                            />
                        </div>
                        <p
                            class="mt-6 text-xs font-semibold uppercase tracking-[.14em] text-muted"
                        >
                            {"Dictionary connection failed"}
                        </p>
                        <h1
                            id="dictionary-error-title"
                            class="mt-3 text-3xl font-bold leading-tight tracking-tight text-ink sm:text-4xl"
                        >
                            {"We couldn't load your dictionary"}
                        </h1>
                        <p
                            role="alert"
                            class="mx-auto mt-4 max-w-md text-base leading-relaxed text-muted"
                        >
                            {"Zipeek couldn't initialize the vocabulary database. You can try connecting again."}
                        </p>
                        <p
                            data-database-error-message=""
                            class="mx-auto mt-3 max-w-md break-words text-sm text-muted"
                        >
                            {message}
                        </p>
                        <button
                            type="button"
                            class="mt-7 inline-flex min-h-12 items-center justify-center gap-2 rounded-xl bg-brand-action px-7 py-3 font-semibold text-white transition-colors duration-150 hover:bg-brand-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent motion-reduce:transition-none"
                            onclick={on_retry}
                            data-database-retry=""
                        >
                            <Icon
                                data={IconData::LUCIDE_REFRESH_CW}
                                width="18px"
                                height="18px"
                            />
                            {"Try again"}
                        </button>
                        <div
                            class="mt-8 rounded-xl border border-line bg-raised/50 px-5 py-4 text-left"
                        >
                            <div
                                class="flex items-center gap-2 text-sm font-semibold text-ink"
                            >
                                <Icon
                                    data={IconData::LUCIDE_INFO}
                                    width="17px"
                                    height="17px"
                                />
                                {"If the issue continues"}
                            </div>
                            <p
                                class="mt-2 text-sm leading-relaxed text-muted"
                            >
                                {"Reload the page. If the dictionary still fails to open, check the browser console for technical details."}
                            </p>
                        </div>
                    </div>
                </section>
            }
        }
    }
}
