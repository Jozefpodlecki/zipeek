use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_application::service_providers::RemoteHostError;
use zipeek_services::RuntimeKind;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::config::*;
use zipeek_ui::input::*;
use zipeek_ui::typography::Typography;

use super::{
    configuration::use_provider_configuration, feedback::render_provider_feedback,
    state::ProviderChoice,
};

#[derive(Properties, PartialEq)]
pub struct RemoteProviderSettingsProps {
    pub runtime: RuntimeKind,
}

#[function_component(RemoteProviderSettings)]
pub fn remote_provider_settings(props: &RemoteProviderSettingsProps) -> Html {
    let configuration = use_provider_configuration(props.runtime);
    let choice = configuration.choice();
    let validation = configuration.validation_error();
    let choices = configuration
        .choices()
        .map(|choice| {
            let mut option = RadioOption::new(choice.key(), choice.label());
            option.option.icon = Some(choice.icon());
            option.title = Some(choice.description().into());
            option.data = option
                .data
                .with("data-ai-provider-preference-option", choice.key());
            option
        })
        .collect::<Vec<_>>();
    let on_save = configuration.on_submit();
    let feedback = configuration
        .feedback()
        .map(render_provider_feedback)
        .unwrap_or_default();
    html! {
        <>
        if props.runtime == RuntimeKind::Android {
            <super::pairing::SpeechPairing />
        }
        <form
            data-remote-provider-configuration=""
            data-remote-transport="pending"
            data-provider-dirty={configuration.is_dirty().to_string()}
            onsubmit={on_save}
            class="min-w-0 space-y-3 rounded-xl border border-line p-3 sm:p-4"
        >
            <h3 class={Typography::SmallHeading.class()}>
                {"AI service provider preference"}
            </h3>
            <fieldset class="min-w-0">
                <legend class="sr-only">
                    {"Preferred provider"}
                </legend>
                <div data-provider-options="">
                    <RadioGroup name="ai-provider-preference" label="Preferred provider" layout={ConfigLayout::List}
                        value={Some(AttrValue::from(choice.key()))} options={choices} on_change={configuration.on_select()} show_check=true />
                </div>
            </fieldset>
            if choice == ProviderChoice::Remote {
                <p
                    data-provider-availability=""
                    class="flex items-start gap-2 text-xs text-muted"
                >
                    <span
                        aria-hidden="true"
                        class="shrink-0"
                    >
                        <Icon
                            data={IconData::LUCIDE_INFO}
                            width="16px"
                            height="16px"
                        />
                    </span>
                    <span>
                        {if props.runtime == RuntimeKind::Android {
                            "Speech requires a trusted pairing document matching this host. Other remote AI services are not connected yet."
                        } else {
                            "Host preference only. Remote AI connection is not available yet."
                        }}
                    </span>
                </p>
                <RemoteHostFields
                    address={configuration.address()}
                    port={configuration.port()}
                    origin={configuration.origin()}
                    on_address={configuration.on_address()}
                    on_port={configuration.on_port()}
                    {validation}
                />
                if let Some(error) = validation {
                    <p
                        id="remote-provider-validation"
                        data-remote-provider-validation="error"
                        role="status"
                        class="text-xs text-danger"
                    >
                        {error.to_string()}
                    </p>
                }
            }
            <div class="flex flex-wrap items-center justify-between gap-2">
                <span
                    role="status"
                    class="text-xs text-muted"
                    data-provider-change-status=""
                >
                    {if configuration.is_dirty() { "Unsaved changes" } else { "Up to date" }}
                </span>
                <Button
                    variant={ButtonVariant::CompactSecondary}
                    kind={ButtonKind::Submit}
                    class="inline-flex min-h-11 items-center gap-2"
                    disabled={!configuration.can_save()}
                    label="Save provider preference"
                    title="Save provider preference"
                    data={DataAttributes::default().with("data-remote-provider-save", "")}
                >
                    <span aria-hidden="true">
                        <Icon
                            data={IconData::LUCIDE_SAVE}
                            width="18px"
                            height="18px"
                        />
                    </span>
                    <span>
                        {"Save"}
                    </span>
                </Button>
            </div>
            {feedback}
        </form>
        </>
    }
}

#[derive(Properties, PartialEq)]
struct RemoteHostFieldsProps {
    address: String,
    port: String,
    origin: Option<String>,
    on_address: Callback<InputEvent>,
    on_port: Callback<InputEvent>,
    validation: Option<RemoteHostError>,
}

#[function_component(RemoteHostFields)]
fn remote_host_fields(props: &RemoteHostFieldsProps) -> Html {
    let address_invalid = matches!(
        props.validation,
        Some(RemoteHostError::InvalidAddress | RemoteHostError::NonPrivateAddress)
    );
    let port_invalid = matches!(
        props.validation,
        Some(RemoteHostError::InvalidPort | RemoteHostError::ZeroPort)
    );
    html! {
        <div
            data-provider-host-fields=""
            class="grid min-w-0 gap-3"
        >
            <FormField label="Host IPv4 address">
                <TextField
                    style={FieldStyle::RaisedBlockInk}
                    class="min-h-11 min-w-0"
                    value={props.address.clone()}
                    on_input={props.on_address.clone()}
                    autocomplete="off"
                    invalid={address_invalid.to_string()}
                    described_by={address_invalid.then_some("remote-provider-validation")}
                    maxlength="15"
                    placeholder="192.168.1.123"
                    data={DataAttributes::default().with("data-remote-host-address", "")}
                />
            </FormField>
            <FormField label="Port">
                <TextField
                    style={FieldStyle::RaisedBlockInk}
                    class="min-h-11 min-w-0"
                    value={props.port.clone()}
                    on_input={props.on_port.clone()}
                    inputmode="numeric"
                    invalid={port_invalid.to_string()}
                    described_by={port_invalid.then_some("remote-provider-validation")}
                    autocomplete="off"
                    maxlength="5"
                    placeholder="8443"
                    data={DataAttributes::default().with("data-remote-host-port", "")}
                />
            </FormField>
            if let Some(origin) = props.origin.clone() {
                <p
                    class="break-all text-xs text-muted"
                    data-remote-host-origin=""
                >
                    {origin}
                </p>
            }
        </div>
    }
}
