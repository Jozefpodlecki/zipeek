mod database_diagnostics;
mod hooks;
mod repository;

use crate::platform::ai::use_ai_runtime;
use crate::platform::service_hooks::use_is_desktop;
use crate::platform::storage::use_local_storage;
use crate::settings::use_preferences_service;
use crate::simulator::LearningSimulator;
pub use hooks::*;
pub use repository::*;
mod native_storage;
mod opfs;
mod runtime;
mod sql;
mod sql_examples;
mod sql_terminal;

use crate::settings::PREFERENCES_KEY;
use database_diagnostics::DatabaseDiagnostics;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;

use crate::app::Route;
use crate::appearance::Density;
use crate::appearance::Preset;

#[derive(Clone, Copy, PartialEq, Eq)]
enum DebugTab {
    Overview,
    Database,
    Sql,
    Opfs,
    LearningSimulator,
}

const DEBUG_TABS: [DebugTab; 5] = [
    DebugTab::Overview,
    DebugTab::Database,
    DebugTab::Sql,
    DebugTab::Opfs,
    DebugTab::LearningSimulator,
];

impl DebugTab {
    const fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Database => "DuckDB",
            Self::Sql => "SQL terminal",
            Self::Opfs => "Storage",
            Self::LearningSimulator => "Learning Simulator",
        }
    }

    const fn icon(self) -> IconData {
        match self {
            Self::Overview => IconData::LUCIDE_INFO,
            Self::Database => IconData::LUCIDE_DATABASE,
            Self::Sql => IconData::LUCIDE_TERMINAL,
            Self::Opfs => IconData::LUCIDE_FOLDER,
            Self::LearningSimulator => IconData::LUCIDE_SLIDERS_HORIZONTAL,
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

    html! {
        <section
            data-component="debug-page"
            class={classes!(
                "mx-auto", "w-full", "min-h-[36rem]", "rounded-xl", "border",
                "border-line", "bg-surface", "p-4", "md:p-6",
                "max-w-[90rem]", "flex", "flex-col", "gap-4",
                "md:h-[calc(100dvh-7rem)]", "md:overflow-y-auto",
            )}
        >
            <h2
                class="flex items-center gap-2 text-2xl font-bold"
            >
                <Icon
                    data={IconData::LUCIDE_INFO}
                    width="24"
                    height="24"
                />
                {"Development diagnostics"}
            </h2>
            <nav aria-label="Debug sections" role="tablist" data-debug-tabs="" class="flex flex-wrap gap-2 border-b border-line pb-4">
                {for DEBUG_TABS.into_iter().map(|choice| {
                    let label = choice.label();
                    let icon = choice.icon();
                    let active = *tab == choice;
                    let tab = tab.clone();
                    let onclick = Callback::from(move |_: MouseEvent| tab.set(choice));
                    let tab_classes = classes!(
                        "inline-flex", "items-center", "gap-2", "min-h-10", "rounded-lg", "border",
                        "px-4", "text-sm", "font-semibold", "focus-visible:outline-2",
                        "focus-visible:outline-accent",
                        if active { "border-accent bg-accent-soft" } else { "border-line" },
                    );
                    html! {
                        <button key={label} type="button" role="tab" data-debug-tab={label} aria-selected={active.to_string()} {onclick} class={tab_classes}>
                            <Icon data={icon} width="17" height="17" />
                            {label}
                        </button>
                    }
                })}
            </nav>
            {if *tab == DebugTab::Overview { html! {
            <>
            <div class="grid gap-3 sm:grid-cols-3">
                <div class="rounded-xl border border-line bg-raised/50 p-4"><p class="text-xs text-muted">{"Build"}</p><p class="text-xl font-semibold">{"Debug"}</p></div>
                <div class="rounded-xl border border-line bg-raised/50 p-4"><p class="text-xs text-muted">{"Preferences"}</p><p class="text-xl font-semibold">{if preferences_saved { "Saved" } else { "Not saved" }}</p><p class="text-xs text-muted">{"Schema v1 JSON"}</p></div>
                <div class="rounded-xl border border-line bg-raised/50 p-4"><p class="text-xs text-muted">{"Appearance"}</p><p class="font-semibold">{preset.name()}</p><p class="text-xs text-muted">{density.name()}</p></div>
            </div>
            <section class="space-y-3 rounded-xl border border-line bg-raised/50 p-4">
                <h3 class="font-semibold">{"AI configuration"}</h3>
                <dl class="grid grid-cols-[minmax(0,1fr)_minmax(0,2fr)] gap-3 text-sm">
                    <dt class="text-muted">{"Endpoint"}</dt><dd class="break-all">{config.url}</dd>
                    <dt class="text-muted">{"Model"}</dt><dd class="break-all">{if config.model.is_empty() { "None" } else { config.model.as_str() }}</dd>
                    <dt class="text-muted">{"API key present"}</dt><dd>{if config.key_present { "Yes, tab memory" } else { "No" }}</dd>
                </dl>
            </section>
            <runtime::RuntimeDiagnostics />
            </>
            } } else { Html::default() }}
            {if *tab == DebugTab::Database { html! { <DatabaseDiagnostics /> } } else { Html::default() }}
            {if *tab == DebugTab::Sql { html! { <sql_terminal::SqlTerminal /> } } else { Html::default() }}
            {if *tab == DebugTab::LearningSimulator { html! { <LearningSimulator /> } } else { Html::default() }}
            {if *tab == DebugTab::Opfs { html! { <> <runtime::RuntimeDiagnostics storage=true /> {if desktop { html! { <native_storage::NativeStorageInspector /> } } else { html! { <opfs::OpfsInspector /> } }} </> } } else { Html::default() }}
        </section>
    }
}
