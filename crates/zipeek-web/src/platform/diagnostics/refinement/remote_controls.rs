use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::refinement::EvidenceProvider;
use zipeek_ui::{input::SwitchControl, layout::PanelStyle, typography::Typography};

use super::{errors::DiagnosticIssue, lookup_test::LookupTest};
use crate::{platform::service_hooks::use_refinement_service, shared::request_lifecycle::use_request_scope};

#[derive(Properties, PartialEq)]
pub struct Props {
    pub provider: EvidenceProvider,
    pub enabled: Option<bool>,
    pub on_error: Callback<DiagnosticIssue>,
    pub on_clear_issue: Callback<&'static str>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SaveState {
    Idle,
    Saving,
    Awaiting(bool),
}

#[function_component(RemoteControls)]
pub fn remote_controls(props: &Props) -> Html {
    let service = use_refinement_service();
    let requests = use_request_scope();
    let state = use_state_eq(|| SaveState::Idle);
    {
        let state = state.clone();
        use_effect_with((props.enabled, *state), move |(enabled, phase)| {
            if matches!(phase, SaveState::Awaiting(saved) if Some(*saved) == *enabled) {
                state.set(SaveState::Idle);
            }
        });
    }
    let effective = match *state {
        SaveState::Awaiting(saved) => Some(saved),
        _ => props.enabled,
    };
    let provider = props.provider;
    let (label, code, description) = match provider {
        EvidenceProvider::TaiwanMandarin => ("Taiwan Mandarin", "REFINEMENT_TAIWAN_MANDARIN_SETTINGS", "Traditional script · AI-generated English glosses"),
        EvidenceProvider::Shufa => ("Shufa", "REFINEMENT_SHUFA_SETTINGS", "Simplified and traditional · CC-CEDICT glosses"),
        EvidenceProvider::Kaikki => ("Kaikki", "REFINEMENT_KAIKKI_SETTINGS", "Local index"),
    };
    let disabled = props.enabled.is_none() || *state != SaveState::Idle;
    let change = {
        let state = state.clone();
        let on_error = props.on_error.clone();
        let on_clear_issue = props.on_clear_issue.clone();
        Callback::from(move |checked: bool| {
            if disabled {
                return;
            }
            let Some(ticket) = requests.try_begin() else {
                return;
            };
            state.set(SaveState::Saving);
            let service = service.clone();
            let state = state.clone();
            let on_error = on_error.clone();
            let on_clear_issue = on_clear_issue.clone();
            spawn_local(async move {
                let result = service.set_remote_enabled(provider, checked).await;
                if !ticket.complete() {
                    return;
                }
                match result {
                    Ok(saved) => {
                        on_clear_issue.emit(code);
                        state.set(SaveState::Awaiting(saved));
                    }
                    Err(error) => {
                        on_error.emit(DiagnosticIssue::new(code, "Could not save provider settings", error.to_string()));
                        state.set(SaveState::Idle);
                    }
                }
            });
        })
    };
    html! {
        <section
            class={PanelStyle::Standard.class()}
            data-ui="refinement-provider"
            data-provider={provider.as_str()}
        >
            <div class="flex flex-wrap items-center justify-between gap-3">
                <div class="flex min-w-0 items-center gap-3">
                    <span class="grid size-10 shrink-0 place-items-center rounded-lg bg-raised text-muted">
                        <Icon
                            data={IconData::LUCIDE_GLOBE}
                            width="20"
                            height="20"
                        />
                    </span>
                    <div class="min-w-0 break-words">
                        <h4 class="font-medium">{label}</h4>
                        <p class={Typography::Caption.class()}>{match effective {
                            None => "Status unavailable",
                            Some(false) => "Disabled",
                            Some(true) => "Remote · no persistent response cache",
                        }}</p>
                        <p class={Typography::Caption.class()}>{description}</p>
                    </div>
                </div>
                <label class="flex min-h-12 items-center gap-2 text-sm cursor-theme-pointer">
                    <SwitchControl
                        checked={effective.unwrap_or(false)}
                        disabled={disabled}
                        on_change={change}
                        label={format!("Enable {label}")}
                    />
                    {"Enabled"}
                    if *state != SaveState::Idle {
                        <Icon
                            data={IconData::LUCIDE_REFRESH_CW}
                            width="16"
                            height="16"
                            class="motion-safe:animate-spin text-muted"
                        />
                    }
                </label>
            </div>
            <LookupTest
                {provider}
                enabled={props.enabled.is_some() && effective == Some(true) && *state != SaveState::Saving}
                on_error={props.on_error.clone()}
                on_clear_issue={props.on_clear_issue.clone()}
            />
        </section>
    }
}
