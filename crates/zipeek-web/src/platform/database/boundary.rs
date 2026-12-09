use crate::app::{StageAnimation, StageEntrance};
use crate::dictionary::WordQueryService;
use crate::platform::browser::use_document_root;
use crate::platform::database::context::DatabaseStatus;
use crate::platform::database::hooks::{
    use_database_commands, use_database_status, use_dictionary,
};
use crate::platform::diagnostics::DatabaseDebugService;
use crate::settings::use_preferences_service;
use crate::shared::ui::{Loader, TechnicalDetails};
use crate::word_sets::use_word_set_repository;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_browser::document::BrowserDocumentError;

#[derive(Properties, PartialEq)]
pub struct DatabaseBoundaryProps {
    pub children: Children,
}

#[function_component(DatabaseBoundary)]
pub fn database_boundary(props: &DatabaseBoundaryProps) -> Html {
    let status = use_database_status();
    let document = use_document_root();
    {
        use_effect_with(status.clone(), move |status| {
            let state = match status {
                DatabaseStatus::Loading => "loading",
                DatabaseStatus::Ready(_) => "ready",
                DatabaseStatus::Failed(_) => "failed",
            };
            let result = (|| {
                document.set_root_attribute("data-database-state", state)?;
                if let DatabaseStatus::Ready(metadata) = status {
                    document.set_root_attribute(
                        "data-database-rows",
                        &metadata.row_count.to_string(),
                    )?;
                    document.set_root_attribute("data-database-engine", &metadata.engine)?;
                } else {
                    document.remove_root_attribute("data-database-rows")?;
                    document.remove_root_attribute("data-database-engine")?;
                }
                Ok::<(), BrowserDocumentError>(())
            })();
            if let Err(error) = result {
                log::warn!("Could not publish database state: {error}");
            }
            move || {
                for attribute in [
                    "data-database-state",
                    "data-database-rows",
                    "data-database-engine",
                ] {
                    if let Err(error) = document.remove_root_attribute(attribute) {
                        log::warn!("Could not clear database state: {error}");
                    }
                }
            }
        });
    }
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
    let word_queries = use_memo(dictionary.database().ok(), |database| {
        database.clone().map(WordQueryService::new)
    });
    let commands = use_database_commands();
    let on_retry = Callback::from(move |_| commands.retry());
    match status {
        DatabaseStatus::Loading => html! { <Loader /> },
        DatabaseStatus::Ready(_) => {
            let database = dictionary
                .database()
                .expect("DatabaseStatus::Ready requires a populated database slot");
            let word_queries = word_queries
                .as_ref()
                .clone()
                .expect("Ready dictionary has query service");
            let debug_queries = DatabaseDebugService::new(database);
            html! {
                <ContextProvider<WordQueryService> context={word_queries}>
                    <ContextProvider<DatabaseDebugService> context={debug_queries}>
                        <StageEntrance animation={StageAnimation::FadeEntrance}>{for props.children.iter()}</StageEntrance>
                </ContextProvider<DatabaseDebugService>>
                </ContextProvider<WordQueryService>>
            }
        }
        DatabaseStatus::Failed(failure) => {
            html! {
                <section
                    aria-labelledby="dictionary-error-title"
                    class="grid min-h-dvh place-items-center p-4"
                >
                    <div class="w-full max-w-md rounded-2xl border border-line bg-surface p-6 text-center shadow-xl sm:p-8">
                        <img src="brand/logo.svg" alt="" class="mx-auto size-14 rounded-xl" />
                        <h1 id="dictionary-error-title" class="mt-4 text-2xl font-semibold text-ink">
                            {failure.title()}
                        </h1>
                        <p role="alert" class="mt-3 text-sm leading-relaxed text-muted">
                            <span data-database-error-message="">{failure.message()}</span>
                        </p>
                        <button
                            type="button"
                            aria-label="Try again"
                            title="Try again"
                            class="mx-auto mt-5 grid size-10 place-items-center rounded-lg bg-brand-action text-white cursor-theme-pointer hover:bg-brand-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
                            onclick={on_retry}
                            data-database-retry=""
                        >
                            <Icon data={IconData::LUCIDE_REFRESH_CW} width="20px" height="20px" />
                        </button>
                        <div class="mt-5">
                            <TechnicalDetails code={failure.code()} details={failure.to_string()} />
                        </div>
                    </div>
                </section>
            }
        }
    }
}
