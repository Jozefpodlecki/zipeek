use super::DictionaryPreparation;
use crate::app::*;
use crate::dictionary::WordQueryService;
use crate::platform::browser::use_document_root;
use crate::platform::database::context::DatabaseStatus;
use crate::platform::database::failure::DatabaseFailure;
use crate::platform::database::hooks::*;
use crate::platform::diagnostics::DatabaseDebugService;
use crate::platform::service_hooks::use_database_service;
use crate::settings::use_preferences_service;
use crate::word_sets::use_word_set_repository;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_browser::document::BrowserDocumentError;
use zipeek_plugin_web::presentation::TechnicalDetails;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;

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
    let database_service = use_database_service();
    let recovery_busy = use_state_eq(|| false);
    let recovery_notice = use_state_eq(|| None::<String>);
    let on_retry = {
        let commands = commands.clone();
        let recovery_busy = recovery_busy.clone();
        Callback::from(move |_| {
            if !*recovery_busy {
                commands.retry();
            }
        })
    };
    let on_recover = {
        let commands = commands.clone();
        let service = database_service.clone();
        let busy = recovery_busy.clone();
        let notice = recovery_notice.clone();
        Callback::from(move |_| {
            if *busy {
                return;
            }
            busy.set(true);
            notice.set(None);
            let commands = commands.clone();
            let service = service.clone();
            let busy = busy.clone();
            let notice = notice.clone();
            spawn_local(async move {
                match service.remove_dictionary_wal().await {
                    Ok(removed) => {
                        log::warn!("Removed dictionary WAL at {removed}");
                        notice.set(Some(format!("WAL removed at {removed}")));
                        commands.retry();
                    }
                    Err(error) => notice.set(Some(format!("WAL recovery failed: {error}"))),
                }
                busy.set(false);
            });
        })
    };
    match status {
        DatabaseStatus::Loading => html! { <DictionaryPreparation /> },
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
        DatabaseStatus::Failed(failure) => html! {
            <DatabaseFailureView
                {failure}
                allow_wal_recovery={database_service.runtime().supports_desktop_controls()}
                recovery_busy={*recovery_busy}
                recovery_notice={(*recovery_notice).clone()}
                {on_retry}
                {on_recover}
            />
        },
    }
}

#[derive(Properties, PartialEq)]
struct DatabaseFailureViewProps {
    failure: DatabaseFailure,
    allow_wal_recovery: bool,
    recovery_busy: bool,
    recovery_notice: Option<String>,
    on_retry: Callback<MouseEvent>,
    on_recover: Callback<MouseEvent>,
}

#[function_component(DatabaseFailureView)]
fn database_failure_view(props: &DatabaseFailureViewProps) -> Html {
    let failure = &props.failure;
    html! {
        <section
            aria-labelledby="dictionary-error-title"
            class="grid min-h-dvh place-items-center p-4"
        >
            <div class="w-full max-w-md rounded-2xl border border-line bg-surface p-6 text-center shadow-xl sm:p-8">
                <img
                    src="brand/logo.svg"
                    alt=""
                    class="mx-auto size-14 rounded-xl"
                />
                <h1
                    id="dictionary-error-title"
                    class="mt-4 text-2xl font-semibold text-ink"
                >
                    {failure.title()}
                </h1>
                <p
                    role="alert"
                    class="mt-3 text-sm leading-relaxed text-muted"
                >
                    <span data-database-error-message="">{failure.message()}</span>
                </p>
                <IconButton
                    label="Try again"
                    title="Try again"
                    class="mx-auto mt-5 grid size-10 place-items-center rounded-lg bg-brand-action text-white cursor-theme-pointer hover:bg-brand-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
                    on_click={props.on_retry.clone()}
                    disabled={props.recovery_busy}
                    data={DataAttributes::default().with("data-database-retry", "")}
                    icon={IconData::LUCIDE_REFRESH_CW}
                    width="20px"
                    height="20px"
                />
                if matches!(failure, DatabaseFailure::WalMismatch(_)) && props.allow_wal_recovery {
                    <div class="mt-4 space-y-2">
                        <Button
                            variant={ButtonVariant::CompactSecondary}
                            disabled={props.recovery_busy}
                            on_click={props.on_recover.clone()}
                            data={DataAttributes::default().with("data-dictionary-wal-recover", "")}
                        >
                            <>{if props.recovery_busy { "Removing WAL…" } else { "Remove WAL and retry" }}</>
                        </Button>
                        <p class="text-xs text-muted">{"Close other Zipeek or DuckDB processes first. This permanently deletes the dictionary WAL; personal learning data is not targeted."}</p>
                    </div>
                }
                if let Some(notice) = &props.recovery_notice {
                    <p
                        role="status"
                        class="mt-3 break-all text-sm text-muted"
                    >{notice}</p>
                }
                <div class="mt-5">
                    <TechnicalDetails
                        code={failure.code()}
                        details={failure.to_string()}
                    />
                </div>
            </div>
        </section>
    }
}
