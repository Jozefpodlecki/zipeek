use crate::app::*;
use crate::platform::browser::use_browser_window;
use crate::platform::performance_clock::use_performance_clock;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::RuntimeKind;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::navigation::*;
use zipeek_ui::typography::Typography;

use super::super::external_service::ExternalAiServicePanel;
use super::{managed::DesktopServicesSettings, provider::RemoteProviderSettings};

const TAB_PREFIX: &str = "services-settings-tab";
const PANEL_ID: &str = "services-settings-panel";

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum ServicesTab {
    #[default]
    General,
    Managed,
    External,
}

impl ServicesTab {
    const ALL: [Self; 3] = [Self::General, Self::Managed, Self::External];

    const fn key(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Managed => "managed",
            Self::External => "external",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Managed => "Managed services",
            Self::External => "External services",
        }
    }

    const fn short_label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Managed => "Managed",
            Self::External => "External",
        }
    }

    const fn icon(self) -> IconData {
        match self {
            Self::General => IconData::LUCIDE_SETTINGS,
            Self::Managed => IconData::LUCIDE_SERVER,
            Self::External => IconData::LUCIDE_NETWORK,
        }
    }

    fn from_key(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tab| tab.key() == value)
    }

    fn option(self) -> NavigationOption {
        NavigationOption {
            content: Some(html! {
                <>
                    <Icon
                        data={self.icon()}
                        width="16px"
                        height="16px"
                        class="shrink-0 max-sm:hidden"
                    />
                    <span class="sm:hidden">{self.short_label()}</span>
                    <span class="hidden sm:inline">{self.label()}</span>
                </>
            }),
            data: DataAttributes::default().with("data-services-tab", self.key()),
            ..NavigationOption::new(self.key(), self.label())
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct ServicesSettingsProps {
    pub runtime: RuntimeKind,
}

#[function_component(ServicesSettings)]
pub fn services_settings(props: &ServicesSettingsProps) -> Html {
    let selected = use_state_eq(ServicesTab::default);
    let desktop = props.runtime.supports_managed_services();
    let active = if desktop {
        *selected
    } else {
        ServicesTab::General
    };
    let panel = use_node_ref();
    let previous = use_mut_ref(|| active);
    let window = use_browser_window();
    let clock = use_performance_clock();
    {
        let panel = panel.clone();
        use_effect_with(active, move |active| {
            let changed = previous.replace(*active) != *active;
            let handle = changed.then(|| {
                StageAnimator::new(clock, panel, window).play(
                    StageAnimation::FadeEntrance,
                    0.18,
                    None,
                    None,
                )
            });
            move || drop(handle)
        });
    }
    let on_change = Callback::from(move |value: AttrValue| {
        if let Some(tab) = ServicesTab::from_key(value.as_str()) {
            selected.set(tab);
        }
    });
    let options = ServicesTab::ALL
        .into_iter()
        .map(ServicesTab::option)
        .collect::<Vec<_>>();
    let labelled_by = desktop.then(|| navigation_item_id(TAB_PREFIX, active.key()));
    html! {
        <section
            data-component="services-settings"
            data-services-active={active.key()}
            class="min-w-0 space-y-4 rounded-2xl border border-line bg-surface p-4 sm:p-5"
            aria-labelledby="services-settings-heading"
        >
            <h2
                id="services-settings-heading"
                class={Typography::Subheading.class()}
            >{"Services"}</h2>
            if desktop {
                <TabList
                    label="Services sections"
                    id_prefix={TAB_PREFIX}
                    panel_id={PANEL_ID}
                    class="rounded-xl border border-line bg-raised/50 p-1"
                    item_class="flex-1 whitespace-nowrap max-sm:px-2 max-lg:min-h-12"
                    style={NavigationStyle::Pills}
                    value={active.key()}
                    {options}
                    {on_change}
                    scrollable={true}
                />
            }
            <div
                id={PANEL_ID}
                ref={panel}
                role={desktop.then_some("tabpanel")}
                aria-labelledby={labelled_by}
                data-stage-motion="fade"
                class="min-w-0"
            >
                <div
                    data-services-pane="general"
                    hidden={active != ServicesTab::General}
                >
                    <RemoteProviderSettings runtime={props.runtime} />
                </div>
                if desktop {
                    <div
                        data-services-pane="managed"
                        hidden={active != ServicesTab::Managed}
                    >
                        <DesktopServicesSettings active={active == ServicesTab::Managed} />
                    </div>
                    <div
                        data-services-pane="external"
                        hidden={active != ServicesTab::External}
                    >
                        <ExternalAiServicePanel active={active == ServicesTab::External} />
                    </div>
                }
            </div>
        </section>
    }
}
