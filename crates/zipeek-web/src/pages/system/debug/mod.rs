mod database_diagnostics;
mod learning_simulator;
mod native_storage;
mod opfs;
mod sql;
mod sql_examples;
mod sql_terminal;

use crate::preferences::KEY;
use database_diagnostics::DatabaseDiagnostics;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;

use crate::{
    appearance::{Density, Preset},
    hooks::use_app_environment,
    route::Route,
    services::ai,
};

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
    const fn label(self, desktop: bool) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Database => "DuckDB",
            Self::Sql => "SQL terminal",
            Self::Opfs if desktop => "Personal files",
            Self::Opfs => "OPFS",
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
    let ai_client = use_app_environment().ai;
    if !cfg!(debug_assertions) {
        return html! {
            <Redirect<Route>
                to={Route::Home}
            />
        };
    }
    let tab = use_state(|| DebugTab::Overview);
    let environment = use_app_environment();
    let desktop = environment.is_desktop;
    let config = ai_client.configuration();
    let preferences = environment.preferences.read();
    let preset = Preset::parse(&preferences.preset).unwrap_or(Preset::Lavender);
    let density = Density::parse(&preferences.density).unwrap_or(Density::Grid);
    let preferences_saved = environment
        .local_storage
        .get_item(KEY)
        .ok()
        .flatten()
        .is_some();

    html! {
        <section
            data-component="debug-page"
            class={classes!(
                "mx-auto", "w-full", "min-h-[36rem]", "rounded-xl", "border",
                "border-line", "bg-surface", "p-4", "md:p-6",
                "md:h-[calc(100dvh-7rem)]", "md:overflow-hidden",
                if matches!(*tab, DebugTab::Sql | DebugTab::LearningSimulator) { "flex max-w-[90rem] flex-col gap-4" } else { "max-w-5xl space-y-4" },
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
                    let label = choice.label(desktop);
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
                            {if choice == DebugTab::Database {
                                html! { <img src="public/duckdb.webp" alt="" width="20" height="20" class="size-5 object-contain" /> }
                            } else {
                                html! { <Icon data={icon} width="17" height="17" /> }
                            }}
                            {label}
                        </button>
                    }
                })}
            </nav>
            {if *tab == DebugTab::Overview { html! {
            <dl
                class="grid grid-cols-[minmax(8rem,1fr)_2fr] gap-3 text-sm"
            >
                <dt>
                    {"Build"}
                </dt>
                <dd>
                    {"Debug"}
                </dd>
                <dt>
                    {"AI endpoint"}
                </dt>
                <dd
                    class="break-all"
                >
                    {config.url}
                </dd>
                <dt>
                    {"Configured model"}
                </dt>
                <dd
                    class="break-all"
                >
                    {if config.model.is_empty() { "None" } else { config.model.as_str() }}
                </dd>
                <dt>
                    {"API key present"}
                </dt>
                <dd>
                    {if config.key_present { "Yes, tab memory" } else { "No" }}
                </dd>
                <dt>
                    {"Background preset"}
                </dt>
                <dd>
                    {preset.name()}
                </dd>
                <dt>
                    {"Layout density"}
                </dt>
                <dd>
                    {density.name()}
                </dd>
                <dt>
                    {"Preferences schema"}
                </dt>
                <dd>
                    {"v1 JSON"}
                </dd>
                <dt>
                    {"localStorage accessible"}
                </dt>
                <dd>
                    {"Yes"}
                </dd>
                <dt>
                    {"Preferences saved"}
                </dt>
                <dd>
                    {if preferences_saved { "Yes" } else { "No" }}
                </dd>
            </dl>
            } } else { Html::default() }}
            {if *tab == DebugTab::Database { html! { <DatabaseDiagnostics /> } } else { Html::default() }}
            {if *tab == DebugTab::Sql { html! { <sql_terminal::SqlTerminal /> } } else { Html::default() }}
            {if *tab == DebugTab::LearningSimulator { html! { <learning_simulator::LearningSimulator /> } } else { Html::default() }}
            {if *tab == DebugTab::Opfs { if desktop { html! { <native_storage::NativeStorageInspector /> } } else { html! { <opfs::OpfsInspector /> } } } else { Html::default() }}
        </section>
    }
}
