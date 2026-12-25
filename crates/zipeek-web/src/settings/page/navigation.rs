use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::RuntimeKind;
use zipeek_ui::typography::Typography;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsSection {
    Appearance,
    Presentation,
    Characters,
    Ai,
    Images,
    Exercises,
    Speech,
    Learning,
    Database,
    Reset,
    Services,
    Updates,
}

impl SettingsSection {
    const ALL: [Self; 12] = [
        Self::Appearance,
        Self::Presentation,
        Self::Characters,
        Self::Ai,
        Self::Images,
        Self::Exercises,
        Self::Speech,
        Self::Learning,
        Self::Database,
        Self::Reset,
        Self::Services,
        Self::Updates,
    ];

    pub fn from_key(key: &str, runtime: RuntimeKind) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|section| section.key() == key && section.available_on(runtime))
    }

    pub const fn key(self) -> &'static str {
        match self {
            Self::Appearance => "appearance",
            Self::Presentation => "presentation",
            Self::Characters => "characters",
            Self::Ai => "ai",
            Self::Images => "images",
            Self::Exercises => "exercises",
            Self::Speech => "speech",
            Self::Learning => "learning",
            Self::Database => "database",
            Self::Reset => "reset",
            Self::Services => "services",
            Self::Updates => "updates",
        }
    }

    const fn available_on(self, runtime: RuntimeKind) -> bool {
        match self {
            Self::Services => runtime.permits_remote_ai(),
            Self::Database => runtime.uses_native_database(),
            Self::Updates => runtime.supports_desktop_controls(),
            _ => true,
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Appearance => "Appearance",
            Self::Presentation => "Presentation",
            Self::Characters => "Chinese Characters",
            Self::Ai => "Language AI",
            Self::Images => "Image Generation",
            Self::Exercises => "Exercises",
            Self::Speech => "Speech",
            Self::Learning => "Learning",
            Self::Database => "Database",
            Self::Reset => "Reset app",
            Self::Services => "Services",
            Self::Updates => "App updates",
        }
    }

    const fn icon(self) -> IconData {
        match self {
            Self::Appearance => IconData::LUCIDE_SUN,
            Self::Presentation => IconData::LUCIDE_LIST,
            Self::Characters => IconData::LUCIDE_LANGUAGES,
            Self::Ai => IconData::LUCIDE_CPU,
            Self::Images => IconData::LUCIDE_IMAGE,
            Self::Exercises => IconData::LUCIDE_PENCIL,
            Self::Speech => IconData::LUCIDE_MIC,
            Self::Learning => IconData::LUCIDE_BOOKMARK,
            Self::Database => IconData::LUCIDE_DATABASE,
            Self::Reset => IconData::LUCIDE_TRASH_2,
            Self::Services => IconData::LUCIDE_SERVER,
            Self::Updates => IconData::LUCIDE_DOWNLOAD,
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct SettingsNavigationProps {
    pub active_tab: SettingsSection,
    pub on_select: Callback<SettingsSection>,
    pub runtime: RuntimeKind,
    pub heading_ref: NodeRef,
}

#[function_component(SettingsNavigation)]
pub fn settings_navigation(props: &SettingsNavigationProps) -> Html {
    html! {
        <nav
            aria-label="Settings sections"
            data-settings-tabs=""
            class="flex min-w-0 flex-col gap-1 rounded-2xl border border-line bg-surface p-3"
        >
            <h1
                data-settings-overview-heading=""
                ref={props.heading_ref.clone()}
                tabindex="-1"
                class={classes!(Typography::Subheading.class(), "px-3", "pb-2", "pt-1")}
            >
                {"Settings"}
            </h1>
            {for SettingsSection::ALL.into_iter().filter(|section| section.available_on(props.runtime)).map(|section| {
                let selected = props.active_tab == section;
                let on_select = props.on_select.reform(move |_: MouseEvent| section);
                let class = classes!(
                    "flex", "min-h-11", "min-w-0", "items-center", "gap-3", "rounded-lg",
                    "px-3", "py-2.5", "text-left", "text-sm", "font-semibold", "transition-colors",
                    "focus-visible:outline-2", "focus-visible:outline-offset-2", "focus-visible:outline-accent",
                    if selected { "bg-accent-soft text-accent ring-1 ring-accent/55" } else { "text-muted hover:bg-raised" },
                );
                html! {
                    <button
                        key={section.key()}
                        type="button"
                        data-settings-tab-button={section.key()}
                        aria-current={selected.to_string()}
                        aria-controls="settings-active-panel"
                        onclick={on_select}
                        {class}
                    >
                        <Icon
                            data={section.icon()}
                            width="18px"
                            height="18px"
                            class="shrink-0"
                        />
                        <span class="min-w-0 flex-1 break-words">{section.label()}</span>
                        <span
                            data-settings-nav-chevron=""
                            aria-hidden="true"
                            class="shrink-0"
                        >
                            <Icon
                                data={IconData::LUCIDE_CHEVRON_RIGHT}
                                width="16px"
                                height="16px"
                            />
                        </span>
                    </button>
                }
            })}
        </nav>
    }
}
