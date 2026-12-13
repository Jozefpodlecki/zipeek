use zipeek_ui::typography::Typography;
mod database_diagnostics;
mod hooks;
#[cfg(debug_assertions)]
mod refinement;
#[cfg(debug_assertions)]
mod logs;
mod repository;
#[cfg(debug_assertions)]
mod ui_gallery;
#[cfg(debug_assertions)]
use ui_gallery::UiGallery;

use crate::platform::ai::use_ai_runtime;
use crate::platform::service_hooks::use_is_desktop;
use crate::platform::storage::use_local_storage;
use crate::settings::use_preferences_service;
use crate::simulator::LearningSimulator;
pub use hooks::*;
pub use repository::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::navigation::TabButton;
mod native_storage;
mod opfs;
mod runtime;
mod runtime_identity;
mod sql;
mod sql_examples;
mod sql_terminal;
mod storage_view;
mod web_dictionary_storage;

use database_diagnostics::DatabaseDiagnostics;
use yew::prelude::*;
use yew_router::prelude::*;
use zipeek_application::preferences::KEY as PREFERENCES_KEY;

use crate::app::Route;
use crate::appearance::Density;
use crate::appearance::Preset;

#[derive(Clone, Copy, PartialEq, Eq)]
enum DebugTab {
    Overview,
    #[cfg(debug_assertions)]
    UiGallery,
    Database,
    Sql,
    Opfs,
    LearningSimulator,
    #[cfg(debug_assertions)]
    Refinement,
    #[cfg(debug_assertions)]
    Logs,
}

const DEBUG_TABS: &[DebugTab] = &[
    DebugTab::Overview,
    #[cfg(debug_assertions)]
    DebugTab::UiGallery,
    DebugTab::Database,
    DebugTab::Sql,
    DebugTab::Opfs,
    DebugTab::LearningSimulator,
    #[cfg(debug_assertions)]
    DebugTab::Refinement,
    #[cfg(debug_assertions)]
    DebugTab::Logs,
];

impl DebugTab {
    const fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            #[cfg(debug_assertions)]
            Self::UiGallery => "UI gallery",
            Self::Database => "DuckDB",
            Self::Sql => "SQL terminal",
            Self::Opfs => "Storage",
            Self::LearningSimulator => "Learning Simulator",
            #[cfg(debug_assertions)]
            Self::Refinement => "Dictionary refinement",
            #[cfg(debug_assertions)]
            Self::Logs => "Logs",
        }
    }
}

#[function_component(DebugPage)]
pub fn debug_page() -> Html {
    let ai_client = use_ai_runtime();
    if !cfg!(debug_assertions) {
        return html! {
            <Redirect<Route>
                to={Route::Home}
            />
        };
    }
    let tab = use_state(|| DebugTab::Overview);
    let cap_is_desktop = use_is_desktop();
    let cap_local_storage = use_local_storage();
    let cap_preferences = use_preferences_service();
    let desktop = cap_is_desktop;
    let config = ai_client.configuration();
    let preferences = cap_preferences.read();
    let preset = Preset::parse(&preferences.preset).unwrap_or(Preset::Lavender);
    let density = Density::parse(&preferences.density).unwrap_or(Density::Grid);
    let preferences_saved = cap_local_storage
        .get_item(PREFERENCES_KEY)
        .ok()
        .flatten()
        .is_some();

    #[cfg(debug_assertions)]
    let refinement = if desktop && *tab == DebugTab::Refinement {
        html! { <refinement::RefinementDiagnostics /> }
    } else {
        Html::default()
    };
    #[cfg(not(debug_assertions))]
    let refinement = Html::default();
    #[cfg(debug_assertions)]
    let gallery = if *tab == DebugTab::UiGallery {
        html! { <UiGallery /> }
    } else {
        Html::default()
    };
    #[cfg(not(debug_assertions))]
    let gallery = Html::default();
    #[cfg(debug_assertions)]
    let logs = if desktop && *tab == DebugTab::Logs { html! { <logs::ApplicationLogs /> } } else { Html::default() };
    #[cfg(not(debug_assertions))]
    let logs = Html::default();
    html! {
        <section
            data-component="debug-page"
            class={classes!(
                "mx-auto", "w-full", "rounded-xl", "border",
                "border-line", "bg-surface",
                "flex", "flex-col",
                if *tab == DebugTab::Sql { "p-2 gap-2" } else { "p-4 md:p-6 max-w-[90rem] gap-3" },
                (*tab == DebugTab::Sql).then_some("h-[calc(100dvh-var(--topbar-height)-3rem)]"),
                (*tab == DebugTab::Sql).then_some("min-h-0"),
                (*tab == DebugTab::Sql).then_some("overflow-hidden"),
            )}
        >
            <h2
                class="shrink-0 text-xl font-semibold"
            >
                {"Development diagnostics"}
            </h2>
            <nav aria-label="Debug sections" role="tablist" data-debug-tabs="" class="flex shrink-0 flex-wrap gap-2 border-b border-line">
                {for DEBUG_TABS.iter().copied().filter(|choice| match choice {
                    #[cfg(debug_assertions)]
                    DebugTab::Refinement | DebugTab::Logs => desktop,
                    _ => true,
                }).map(|choice| {
                    let label = choice.label();
                    let active = *tab == choice;
                    let tab = tab.clone();
                    let onclick = Callback::from(move |_: MouseEvent| tab.set(choice));
                    let tab_classes = classes!(
                        "inline-flex", "items-center", "min-h-10", "border-b-2",
                        "px-3", "text-sm", "font-medium", "focus-visible:outline-2",
                        "focus-visible:outline-accent",
                        if active { "border-accent text-ink" } else { "border-transparent text-muted hover:text-ink" },
                    );
                    html! {
                        <TabButton key={label} selected={active} on_select={onclick} class={tab_classes} data={DataAttributes::default().with("data-debug-tab", label)}>
                            <>{label}</>
                        </TabButton>
                    }
                })}
            </nav>
            {if *tab == DebugTab::Overview { html! {
            <>
            <section class="space-y-2">
                <h3 class={Typography::Heading.class()}>{"Application"}</h3>
                <dl class="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)] gap-x-4 gap-y-1 text-sm">
                    <dt class="text-muted">{"Build"}</dt><dd>{"Debug"}</dd>
                    <dt class="text-muted">{"Preferences"}</dt><dd>{if preferences_saved { "Saved · Schema v1" } else { "Not saved" }}</dd>
                    <dt class="text-muted">{"Theme"}</dt><dd>{preset.name()}</dd>
                    <dt class="text-muted">{"Layout"}</dt><dd>{density.name()}</dd>
                </dl>
            </section>
            <runtime::RuntimeDiagnostics />
            <section class="space-y-2 border-t border-line pt-3">
                <h3 class={Typography::Heading.class()}>{"AI configuration"}</h3>
                <dl class="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)] gap-x-4 gap-y-1 text-sm">
                    <dt class="text-muted">{"Endpoint"}</dt><dd class="break-all">{config.url}</dd>
                    <dt class="text-muted">{"Model"}</dt><dd class="break-all">{if config.model.is_empty() { "Not configured" } else { config.model.as_str() }}</dd>
                    <dt class="text-muted">{"API key present"}</dt><dd>{if config.key_present { "Yes, tab memory" } else { "No" }}</dd>
                </dl>
            </section>
            </>
            } } else { Html::default() }}
            {refinement}
            {gallery}
            {logs}
            {if *tab == DebugTab::Database { html! { <DatabaseDiagnostics /> } } else { Html::default() }}
            {if *tab == DebugTab::Sql { html! { <sql_terminal::SqlTerminal /> } } else { Html::default() }}
            {if *tab == DebugTab::LearningSimulator { html! { <LearningSimulator /> } } else { Html::default() }}
            {if *tab == DebugTab::Opfs {
                html! {
                    <>
                        <runtime::RuntimeDiagnostics storage=true />
                        {if desktop {
                            html! {
                                <>
                                    <native_storage::NativeStorageInspector kind={native_storage::DatabaseKind::Personal} />
                                    <native_storage::NativeStorageInspector kind={native_storage::DatabaseKind::Dictionary} />
                                </>
                            }
                        } else {
                            html! {
                                <>
                                    <opfs::OpfsInspector />
                                    <web_dictionary_storage::WebDictionaryStorage />
                                </>
                            }
                        }}
                    </>
                }
            } else { Html::default() }}
        </section>
    }
}
