use crate::settings::use_preferences_service;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_plugin_web::contexts::notifications::use_notification_bus;
use zipeek_ui::config::CONFIG_NAV_ITEM_CLASS;

use crate::settings::personal_storage::PersonalStoragePanel;

use super::{
    diagnostics::LearningDiagnostics, progress::ProgressionSettings, recording::RecordingControl,
    retention::HistoryRetentionSettings, review::ReviewSettings,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum LearningTab {
    General,
    Progression,
    Review,
    Data,
}

impl LearningTab {
    const ALL: [Self; 4] = [Self::General, Self::Progression, Self::Review, Self::Data];

    const fn key(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Progression => "progression",
            Self::Review => "review",
            Self::Data => "data",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Progression => "Progression",
            Self::Review => "Review",
            Self::Data => "Data",
        }
    }

    const fn icon(self) -> IconData {
        match self {
            Self::General => IconData::LUCIDE_SLIDERS_HORIZONTAL,
            Self::Progression => IconData::LUCIDE_GRADUATION_CAP,
            Self::Review => IconData::LUCIDE_BOOK_OPEN,
            Self::Data => IconData::LUCIDE_DATABASE,
        }
    }
}

#[function_component(LearningSettings)]
pub fn learning_settings() -> Html {
    let cap_notifications = use_notification_bus();
    let cap_preferences = use_preferences_service();
    let tab = use_state_eq(|| LearningTab::General);
    let enabled = use_state_eq(|| cap_preferences.recording_enabled().unwrap_or(false));
    {
        let enabled = enabled.clone();
        let preferences = cap_preferences.clone();
        let notifications = cap_notifications.recording.clone();
        use_effect_with((), move |_| {
            let subscription = notifications.subscribe(move || {
                enabled.set(preferences.recording_enabled().unwrap_or(false));
            });
            move || drop(subscription)
        });
    }
    let visible_tab = if !*enabled && matches!(*tab, LearningTab::Progression | LearningTab::Review)
    {
        LearningTab::General
    } else {
        *tab
    };
    html! {
        <section
            data-settings-learning=""
            class="space-y-4 rounded-xl border border-line bg-surface p-4 sm:p-5"
        >
            <h2 class="flex items-center gap-2 text-lg font-semibold">
                <Icon
                    data={IconData::LUCIDE_GRADUATION_CAP}
                    width="20px"
                    height="20px"
                />
                {"Learning"}
            </h2>
            <nav
                aria-label="Learning settings sections"
                class="flex flex-wrap gap-1 border-b border-line pb-3"
                data-learning-settings-tabs=""
            >
                {for LearningTab::ALL.into_iter().map(|target| {
                    let selected = visible_tab == target;
                    let locked = !*enabled && matches!(target, LearningTab::Progression | LearningTab::Review);
                    let tab = tab.clone();
                    let onclick = Callback::from(move |_: MouseEvent| tab.set(target));
                    html! {
                        <button
                            key={target.key()}
                            type="button"
                            data-learning-settings-tab={target.key()}
                            aria-pressed={selected.to_string()}
                            aria-controls="learning-settings-panel"
                            aria-selected={selected.to_string()}
                            disabled={locked}
                            title={if locked { "Enable learning first" } else { target.label() }}
                            {onclick}
                            class={classes!(CONFIG_NAV_ITEM_CLASS, "sm:w-auto", "disabled:opacity-40", "disabled:cursor-theme-disabled")}
                        >
                            <Icon
                                data={target.icon()}
                                width="16px"
                                height="16px"
                            />
                            {target.label()}
                        </button>
                    }
                })}
            </nav>
            <div
                id="learning-settings-panel"
                role="region"
                aria-label={visible_tab.label()}
                data-learning-settings-panel={visible_tab.key()}
            >
                {match visible_tab {
                    LearningTab::General => html! { <RecordingControl /> },
                    LearningTab::Progression => html! { <ProgressionSettings /> },
                    LearningTab::Review => html! { <ReviewSettings /> },
                    LearningTab::Data => html! {
                        <div class="space-y-4">
                            <HistoryRetentionSettings />
                            <PersonalStoragePanel />
                            <LearningDiagnostics />
                        </div>
                    },
                }}
            </div>
        </section>
    }
}
