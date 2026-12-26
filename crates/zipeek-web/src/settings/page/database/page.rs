use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_db::resource_settings::SearchPlanMode;
use zipeek_ui::button::*;
use zipeek_ui::input::*;
use zipeek_ui::typography::Typography;

use super::budget::BudgetCard;
use super::configuration::use_configuration;
use super::state::*;

#[function_component(DatabaseSettings)]
pub fn database_settings() -> Html {
    let configuration = use_configuration();
    let content = match configuration.view() {
        View::Loading => {
            html! { <p role="status" class="text-sm text-muted">{"Loading database settings…"}</p> }
        }
        View::Failed(error) => html! {
            <div
                class="flex flex-wrap items-center gap-2"
                role="alert"
            >
                <p class="min-w-0 flex-1 break-words text-sm text-danger">
                    {error}
                </p>
                <IconButton
                    icon={IconData::LUCIDE_ROTATE_CCW}
                    variant={ButtonVariant::RaisedIcon}
                    label="Retry database settings"
                    title="Retry database settings"
                    on_click={configuration.reload()}
                />
            </div>
        },
        View::Ready(draft) => {
            let settings = draft.settings();
            let status = draft.status();
            let plan_mode = configuration.plan_mode();
            let on_plan_mode = Callback::from(move |value: AttrValue| {
                if let Ok(mode) = SearchPlanMode::parse(value.as_str()) {
                    plan_mode.emit(mode);
                }
            });
            let combined =
                u64::from(settings.dictionary.memory_mib) + u64::from(settings.personal.memory_mib);
            html! {
                <>
                    <BudgetCard
                        title="Dictionary"
                        icon={IconData::LUCIDE_BOOK_OPEN}
                        budget={settings.dictionary}
                        startup={status.startup.dictionary}
                        maximum={status.limits.dictionary}
                        disabled={draft.saving()}
                        on_change={configuration.budget(DatabaseKind::Dictionary)}
                    />
                    <BudgetCard
                        title="Personal database"
                        icon={IconData::LUCIDE_DATABASE}
                        budget={settings.personal}
                        startup={status.startup.personal}
                        maximum={status.limits.personal}
                        disabled={draft.saving()}
                        on_change={configuration.budget(DatabaseKind::Personal)}
                    />
                    <p class="text-xs text-muted">
                        {format!("Combined buffer memory budget: {} GiB. Other allocations may exceed these limits.", combined as f64 / 1024.0)}
                    </p>
                    <section class="min-w-0 space-y-3 rounded-xl border border-line p-3 sm:p-4">
                        <h3 class={classes!(Typography::SmallHeading.class(), "flex", "items-center", "gap-2")}>
                            <Icon
                                data={IconData::LUCIDE_ACTIVITY}
                                width="20px"
                                height="20px"
                            />
                            {"Diagnostics"}
                        </h3>
                        <label class="flex min-h-11 items-center justify-between gap-3 text-sm">
                            <span>
                                {"Dictionary query profiling"}
                            </span>
                            <Checkbox
                                state={CheckState::from(settings.profile)}
                                disabled={draft.saving()}
                                on_change={configuration.profile()}
                            />
                        </label>
                        <label class="flex min-h-11 items-center justify-between gap-3 text-sm">
                            <span>
                                {"Dictionary timing trace"}
                            </span>
                            <Checkbox
                                state={CheckState::from(settings.trace)}
                                disabled={draft.saving()}
                                on_change={configuration.trace()}
                            />
                        </label>
                        <div class="flex min-w-0 flex-wrap items-center justify-between gap-2 text-sm">
                            <span>
                                {"Dictionary search plan"}
                            </span>
                            <SelectField
                                style={FieldStyle::RaisedSelect}
                                value={settings.search_plan_mode.value()}
                                on_change={on_plan_mode}
                                label="Dictionary search plan"
                                disabled={draft.saving()}
                                class="max-w-full text-sm"
                                options={[SearchPlanMode::Normal, SearchPlanMode::ExplainThenExecute, SearchPlanMode::ExplainOnly].into_iter().map(|mode| SelectOption::new(mode.value(), mode.label())).collect::<Vec<_>>()}
                            />
                        </div>
                        if settings.search_plan_mode == SearchPlanMode::ExplainOnly || status.startup.search_plan_mode == SearchPlanMode::ExplainOnly {
                            <p
                                role="status"
                                class="text-sm text-muted"
                            >
                                {"Explain only saves estimated plans without executing dictionary text searches. Ordinary lookups and personal data operations continue normally."}
                            </p>
                        }
                        <p class="text-xs text-muted">
                            {"Diagnostic files: app-local data / logs / duckdb. Plans and replay records may include SQL and search terms. Actual engine profiles remain in native console output. Review files before sharing."}
                        </p>
                        <p class="text-xs text-muted">
                            {format!("Startup search mode: {}", status.startup.search_plan_mode.label())}
                        </p>
                        <p class="text-xs text-muted">
                            {format!("Startup request: profiling {} · tracing {}", if status.startup.profile { "on" } else { "off" }, if status.startup.trace { "on" } else { "off" })}
                        </p>
                    </section>
                    if status.recovery_required {
                        <p
                            role="alert"
                            class="text-sm text-danger"
                        >
                            {"Saved resource configuration was invalid. Safe platform defaults are in use; save to replace the invalid configuration."}
                        </p>
                    }
                    if status.environment_overrides {
                        <p
                            role="status"
                            class="text-sm text-muted"
                        >
                            {"Environment overrides take precedence over saved preferences."}
                        </p>
                    }
                    if let Some(error) = draft.error() {
                        <p
                            role="alert"
                            class="break-words text-sm text-danger"
                        >
                            {error}
                        </p>
                    }
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <div
                            class="min-w-0 text-xs text-muted"
                            role="status"
                        >
                            {if draft.saving() { "Saving…" } else if draft.dirty() { "Unsaved changes" } else if status.saved != status.startup { "Saved settings differ from startup configuration" } else { "Up to date" }}
                            <p>
                                {"Changes apply after restarting Zipeek."}
                            </p>
                        </div>
                        <div class="flex gap-2">
                            <IconButton
                                icon={IconData::LUCIDE_ROTATE_CCW}
                                label="Restore database defaults"
                                title="Restore database defaults"
                                variant={ButtonVariant::RaisedIcon}
                                disabled={draft.saving() || settings == status.defaults}
                                on_click={configuration.restore()}
                                class="size-11"
                            />
                            <IconButton
                                icon={IconData::LUCIDE_SAVE}
                                label="Save database settings"
                                title="Save database settings"
                                variant={ButtonVariant::RaisedIcon}
                                disabled={!draft.can_save()}
                                on_click={configuration.save()}
                                class="size-11"
                            />
                        </div>
                    </div>
                </>
            }
        }
    };
    html! {
        <section
            data-database-settings=""
            class="min-w-0 space-y-4 rounded-2xl border border-line bg-surface p-4 sm:p-5"
            aria-labelledby="database-settings-heading"
        >
            <h2
                id="database-settings-heading"
                class={Typography::Subheading.class()}
            >
                {"Database"}
            </h2>
            {content}
        </section>
    }
}
