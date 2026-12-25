use crate::platform::desktop::maintenance::*;
use crate::platform::service_hooks::*;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::maintenance::ModelSlot;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::feedback::*;
use zipeek_ui::navigation::Segment;
use zipeek_ui::typography::Typography;

use super::super::native_services::NativeServicePanel;
use super::controller::use_ai_settings_controller;
use super::diagnostics::{status, trace};
use super::external::external_fields;
use super::state::AiProvider;

#[derive(Clone, Copy, PartialEq, Eq)]
enum AiSettingsTab {
    Provider,
    Models,
    Diagnostics,
}

impl AiSettingsTab {
    fn key(self) -> &'static str {
        match self {
            Self::Provider => "provider",
            Self::Models => "models",
            Self::Diagnostics => "diagnostics",
        }
    }
}

fn provider_tile(
    key: &'static str,
    name: &'static str,
    detail: &'static str,
    icon: IconData,
    selected: bool,
    on_select: Callback<MouseEvent>,
) -> Html {
    let class = classes!(
        "flex",
        "min-h-16",
        "items-center",
        "gap-3",
        "rounded-lg",
        "border",
        "px-3",
        "py-2",
        "text-left",
        "transition-colors",
        "focus-visible:outline-2",
        "focus-visible:outline-offset-2",
        "focus-visible:outline-accent",
        if selected {
            "border-accent bg-accent-soft text-ink"
        } else {
            "border-line bg-raised/50 text-ink hover:bg-raised"
        }
    );
    html! {
        <Segment
            {selected}
            {on_select}
            {class}
            data={DataAttributes::default().with("data-ai-provider", key)}
        >
            <Icon
                data={icon}
                width="20px"
                height="20px"
            />
            <span class="min-w-0 flex-1">
                <span class="block text-sm font-semibold">{name}</span>
                <span class="block text-xs text-muted">{detail}</span>
            </span>
            if selected {
                <Icon
                    data={IconData::LUCIDE_CHECK_CIRCLE}
                    width="18px"
                    height="18px"
                    class="shrink-0 text-accent"
                />
            }
        </Segment>
    }
}

#[function_component(AiTranslationSettings)]
pub fn ai_translation_settings() -> Html {
    let controller = use_ai_settings_controller();
    let tab = use_state(|| AiSettingsTab::Provider);
    let is_desktop = use_is_desktop();
    let service = use_ai_service();
    let state = &controller.state;
    let local = state.provider() == AiProvider::Local && is_desktop;
    let busy = state.busy();
    let show_local_service =
        is_desktop && (*tab == AiSettingsTab::Models || (*tab == AiSettingsTab::Provider && local));
    let tabs = [
        (AiSettingsTab::Provider, "Provider", IconData::LUCIDE_SERVER),
        (AiSettingsTab::Models, "Models", IconData::LUCIDE_FILE_BOX),
        (
            AiSettingsTab::Diagnostics,
            "Diagnostics",
            IconData::LUCIDE_INFO,
        ),
    ];
    let on_models = {
        let tab = tab.clone();
        Callback::from(move |_: MouseEvent| tab.set(AiSettingsTab::Models))
    };
    let test_icon = if state.test_busy() {
        IconData::LUCIDE_REFRESH_CW
    } else {
        IconData::LUCIDE_PLUG
    };
    html! {
        <section
            data-settings-ai=""
            class="space-y-3 rounded-2xl border border-line bg-surface p-4 sm:p-5"
        >
            <h2 class={Typography::Subheading.class()}>{"Language AI"}</h2>
            <nav
                class="flex flex-wrap gap-1 border-b border-line pb-2"
                aria-label="Language AI sections"
            >
                {for tabs.into_iter().filter(|(value, _, _)| *value != AiSettingsTab::Models || is_desktop).map(|(value, label, icon)| {
                    let tab = tab.clone();
                    let active = *tab == value;
                    let onclick = Callback::from(move |_| tab.set(value));
                    let class = classes!(
                        "inline-flex", "items-center", "gap-2", "rounded-lg", "px-3", "py-2", "text-sm",
                        if active { "bg-accent-soft text-accent" } else { "text-muted hover:bg-raised" }
                    );
                    html! {
                        <Segment
                            selected={active}
                            on_select={onclick}
                            {class}
                            data={DataAttributes::default().with("data-ai-settings-subtab", value.key())}
                        >
                            <Icon
                                data={icon}
                                width="16px"
                                height="16px"
                            />
                            {label}
                        </Segment>
                    }
                })}
            </nav>
            if *tab == AiSettingsTab::Provider {
                if is_desktop {
                    <div
                        class="grid gap-2 sm:grid-cols-2"
                        role="group"
                        aria-label="AI provider"
                    >
                        {provider_tile("local", "Zipeek Local AI", "On-device inference", IconData::LUCIDE_CPU, local, controller.on_local.clone())}
                        {provider_tile("lmstudio", "OpenAI-compatible API", "LM Studio or external server", IconData::LUCIDE_SERVER, !local, controller.on_lmstudio.clone())}
                    </div>
                }
                if local {
                    <div class="space-y-2">
                        <div class="flex items-center justify-between gap-2">
                            <h3 class={Typography::SmallHeading.class()}>{"Model"}</h3>
                            <IconButton
                                variant={ButtonVariant::CompactIconOutline}
                                on_click={on_models}
                                icon={IconData::LUCIDE_FILE_BOX}
                                width="16px"
                                height="16px"
                                label="Manage local models"
                                title="Manage local models"
                            />
                        </div>
                        <SelectedAiModel status={service.status.clone()} />
                    </div>
                } else {
                    {external_fields(&controller)}
                }
                {status(state)}
            } else if *tab == AiSettingsTab::Models {
                <ModelDownloads
                    slots={vec![ModelSlot::Ai]}
                    embedded={true}
                    ai_status={service.status.clone()}
                />
            } else {
                <div class="flex flex-wrap items-end justify-between gap-3 text-sm">
                    <div class="min-w-0 space-y-1">
                        <p class="break-all">{format!("Endpoint: {}", state.url)}</p>
                        <p class="break-all">{format!("Model: {}", state.model)}</p>
                    </div>
                    <div class="flex items-center gap-2">
                        <IconButton
                            variant={ButtonVariant::RaisedIcon}
                            on_click={controller.on_test.clone()}
                            disabled={busy || state.dirty() || state.model.trim().is_empty()}
                            title="Test inference"
                            label="Test inference"
                            icon={test_icon}
                            width="16px"
                            height="16px"
                            icon_class={if state.test_busy() {"animate-spin motion-reduce:animate-none"} else {""}}
                            data={DataAttributes::default().with("data-ai-test-connection", "")}
                        />
                        if state.test_busy() {
                            <IconButton
                                variant={ButtonVariant::RaisedIcon}
                                on_click={controller.on_cancel_test.clone()}
                                title="Dismiss connection test"
                                label="Dismiss connection test"
                                icon={IconData::LUCIDE_X}
                                width="16px"
                                height="16px"
                            />
                        }
                    </div>
                </div>
                {status(state)}
                {trace(state)}
            }
            if show_local_service {
                <NativeServicePanel
                    service={service}
                    compact={true}
                />
            }
            if let Some(error) = &state.persistence_error {
                <StatusNotice
                    kind={StatusKind::Error}
                    message={error.clone()}
                />
            }
        </section>
    }
}
