use yew::prelude::*;
use yew_icons::{Icon, IconData};

pub(super) fn is_valid_section(section: &str, is_desktop: bool) -> bool {
    if matches!(section, "services" | "updates") {
        return is_desktop;
    }
    matches!(
        section,
        "appearance"
            | "characters"
            | "exercises"
            | "ai"
            | "images"
            | "practice"
            | "learning"
            | "speech"
            | "reset"
    )
}

#[derive(Properties, PartialEq)]
pub(super) struct SettingsNavigationProps {
    pub active_tab: String,
    pub on_select: Callback<String>,
    pub is_desktop: bool,
}

#[function_component(SettingsNavigation)]
pub(super) fn settings_navigation(props: &SettingsNavigationProps) -> Html {
    let tabs = [
        ("appearance", "Appearance", IconData::LUCIDE_SUN),
        (
            "characters",
            "Chinese Characters",
            IconData::LUCIDE_LANGUAGES,
        ),
        ("ai", "Language AI", IconData::LUCIDE_CPU),
        ("images", "Image Generation", IconData::LUCIDE_IMAGE),
        ("practice", "Practice", IconData::LUCIDE_VOLUME_2),
        ("exercises", "Exercises", IconData::LUCIDE_PENCIL),
        ("speech", "Speech", IconData::LUCIDE_MIC),
        ("learning", "Learning", IconData::LUCIDE_BOOKMARK),
        ("reset", "Reset app", IconData::LUCIDE_TRASH_2),
        ("services", "Services", IconData::LUCIDE_SERVER),
        ("updates", "App updates", IconData::LUCIDE_DOWNLOAD),
    ];
    html! {
        <nav
            aria-label="Settings sections"
            data-settings-tabs=""
            class="flex flex-wrap content-start gap-1 rounded-2xl border border-line bg-surface p-3 lg:flex-col lg:sticky lg:top-[calc(var(--topbar-height)+1.5rem)] lg:max-h-[calc(100dvh-var(--topbar-height)-3rem)] lg:overflow-y-auto"
        >
            {for tabs.into_iter().filter(|(name, _, _)| props.is_desktop || !matches!(*name, "services" | "updates")).map(|(name, label, icon)| {
                let select_tab = props.on_select.clone();
                let on_select_tab = Callback::from(move |_| select_tab.emit(name.to_owned()));
                let element_classes_1 = classes!(
                                "rounded-lg",
                                "px-3",
                                "py-2.5",
                                "text-left",
                                "text-sm",
                                "font-semibold",
                                "transition-colors",
                                "focus-visible:outline-2",
                                "focus-visible:outline-offset-2",
                                "focus-visible:outline-accent",
                                if props.active_tab == name {"bg-accent-soft text-accent ring-1 ring-accent/55"} else {"text-muted hover:bg-raised"},
                            );
                html! {
                    <button
                        key={name}
                        type="button"
                        data-settings-tab-button={name}
                        aria-current={(props.active_tab == name).to_string()}
                        aria-controls="settings-active-panel"
                        onclick={on_select_tab}
                        class={element_classes_1}
                    >
                        <span
                            class="inline-flex items-center gap-2"
                        >
                            <Icon
                                data={icon}
                                width="16px"
                                height="16px"
                            />{label}
                            </span>
                    </button>
                }
            })}
        </nav>
    }
}

#[cfg(test)]
mod tests {
    use super::is_valid_section;

    #[test]
    fn services_section_is_desktop_only() {
        assert!(is_valid_section("services", true));
        assert!(!is_valid_section("services", false));
        assert!(is_valid_section("speech", false));
        assert!(is_valid_section("exercises", false));
        assert!(!is_valid_section("unknown", true));
    }
}
