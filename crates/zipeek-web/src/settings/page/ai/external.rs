use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::input::*;
use zipeek_ui::layout::DisclosurePanel;
use zipeek_ui::typography::Typography;

use super::controller::AiSettingsController;

const FIELD: &str = "min-h-10 w-full rounded-lg border border-line bg-raised px-3 text-sm font-normal text-ink focus-visible:outline-2 focus-visible:outline-accent";

pub(super) fn external_fields(controller: &AiSettingsController) -> Html {
    let state = &controller.state;
    let discovered_model = state.models.iter().any(|name| name == &state.model);
    let model_field = html! {
        <TextField
            value={state.model.clone()}
            on_input={controller.on_model.clone()}
            on_blur={controller.on_model_commit.clone()}
            label="Model ID"
            placeholder="Model ID"
            class={FIELD}
            data={DataAttributes::default().with("data-ai-model-setting", "")}
        />
    };
    let authentication_label = if state.has_key {
        "Authentication · Key set"
    } else {
        "Authentication (optional)"
    };
    html! {
        <div class="space-y-3">
            <label class="flex flex-col gap-1 text-sm font-medium">
                {"Server URL"}
                <TextField
                    value={state.url.clone()}
                    on_input={controller.on_url.clone()}
                    on_blur={controller.on_url_commit.clone()}
                    placeholder="http://127.0.0.1:1234/v1/"
                    class={FIELD}
                    data={DataAttributes::default().with("data-ai-base-url", "")}
                    kind={TextFieldKind::Url}
                />
            </label>
            <div class="space-y-1">
                <div class="flex items-center justify-between gap-2">
                    <span class="text-sm font-medium">{"Model"}</span>
                    <IconButton
                        variant={ButtonVariant::CompactIconOutline}
                        on_click={controller.on_discover.clone()}
                        disabled={state.busy() || state.dirty() || state.url.trim().is_empty()}
                        icon={IconData::LUCIDE_REFRESH_CW}
                        width="16px"
                        height="16px"
                        icon_class={if state.discovering() {"animate-spin motion-reduce:animate-none"} else {""}}
                        title="Discover available models"
                        label="Discover available models"
                    />
                </div>
                if state.models.is_empty() {
                    {model_field}
                } else {
                    <SelectField
                        value={if discovered_model {Some(AttrValue::from(state.model.clone()))} else {None}}
                        on_change={controller.on_model_selected.clone()}
                        label="Available models"
                        placeholder="Select a model"
                        class={FIELD}
                        options={state.models.iter().map(|name| SelectOption::new(name, name)).collect::<Vec<_>>()}
                    />
                    <DisclosurePanel
                        class="space-y-2"
                        summary_class="cursor-theme-pointer text-xs text-muted hover:text-ink"
                        summary={html! {{"Enter a model ID manually"}}}
                    >
                        {model_field}
                    </DisclosurePanel>
                }
                if let Some(message) = &state.discovery_error {
                    <p
                        role="alert"
                        class="flex items-start gap-2 text-xs text-muted"
                    >
                        <Icon
                            data={IconData::LUCIDE_ALERT_TRIANGLE}
                            width="15px"
                            height="15px"
                        />
                        <span>{message}</span>
                    </p>
                }
            </div>
            <DisclosurePanel
                class="rounded-lg border border-line px-3 py-2"
                summary_class="cursor-theme-pointer text-sm font-medium"
                summary={html! {{authentication_label}}}
            >
                <div class="mt-2 space-y-2">
                    <div class="flex items-end gap-2">
                        <label class="min-w-0 flex flex-1 flex-col gap-1 text-sm font-medium">
                            {"API key"}
                            <TextField
                                autocomplete="off"
                                value={state.key.clone()}
                                on_input={controller.on_key.clone()}
                                on_blur={controller.on_key_commit.clone()}
                                placeholder={if state.has_key {"Key set"} else {"Optional"}}
                                class={FIELD}
                                kind={TextFieldKind::Password}
                                data={DataAttributes::default().with("data-ai-api-key", "")}
                            />
                        </label>
                        if state.has_key {
                            <IconButton
                                variant={ButtonVariant::RaisedIcon}
                                on_click={controller.on_clear_key.clone()}
                                icon={IconData::LUCIDE_X}
                                width="16px"
                                height="16px"
                                title="Clear session key"
                                label="Clear session key"
                            />
                        }
                    </div>
                    <p class={Typography::Caption.class()}>{"Keys stay in this browser tab. LAN HTTP is unencrypted."}</p>
                </div>
            </DisclosurePanel>
        </div>
    }
}
