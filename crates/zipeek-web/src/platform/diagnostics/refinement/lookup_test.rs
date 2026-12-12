use super::{BUTTON, FIELD, errors::DiagnosticIssue, field_change};
use crate::platform::{
    performance_clock::use_performance_clock, service_hooks::use_refinement_service,
};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::refinement::{EvidenceLookup, EvidenceOrigin, EvidenceProvider};
use zipeek_ui::button::Button;
use zipeek_ui::input::TextField;
use zipeek_ui::layout::FlowStyle;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub provider: EvidenceProvider,
    pub enabled: bool,
    pub on_error: Callback<DiagnosticIssue>,
}

#[derive(Clone)]
enum TestState {
    NotChecked,
    Checking,
    Finished {
        evidence: EvidenceLookup,
        elapsed_ms: u64,
    },
    Failed,
}

#[function_component(LookupTest)]
pub fn lookup_test(props: &Props) -> Html {
    let service = use_refinement_service();
    let clock = use_performance_clock();
    let query = use_state_eq(|| "学习".to_owned());
    let state = use_state(|| TestState::NotChecked);
    let busy = matches!(&*state, TestState::Checking);
    let valid = !query.trim().is_empty()
        && query.trim().chars().count() <= 128
        && !query.chars().any(char::is_control);
    let lookup = {
        let query = query.clone();
        let state = state.clone();
        let provider = props.provider;
        let enabled = props.enabled;
        let on_error = props.on_error.clone();
        Callback::from(move |_: MouseEvent| {
            if !enabled || !valid || matches!(&*state, TestState::Checking) {
                return;
            }
            let query = query.trim().to_owned();
            let state = state.clone();
            let service = service.clone();
            let clock = clock.clone();
            let on_error = on_error.clone();
            state.set(TestState::Checking);
            spawn_local(async move {
                let started = clock.now_ms();
                let result = service.lookup_source(provider, query.clone()).await;
                let elapsed_ms = (clock.now_ms() - started).max(0.0) as u64;
                state.set(match result {
                    Ok(evidence) => TestState::Finished {
                        evidence,
                        elapsed_ms,
                    },
                    Err(error) => {
                        let (code, title) = match provider {
                            EvidenceProvider::Kaikki => {
                                ("REFINEMENT_KAIKKI_LOOKUP", "Kaikki lookup failed")
                            }
                            EvidenceProvider::BaiduHanyu => {
                                ("REFINEMENT_BAIDU_LOOKUP", "Baidu lookup failed")
                            }
                        };
                        on_error.emit(DiagnosticIssue::new(
                            code,
                            title,
                            format!("{query}: {error}"),
                        ));
                        TestState::Failed
                    }
                });
            });
        })
    };
    html! {
        <div class="space-y-2 border-t border-line pt-3">
            <div class={FlowStyle::WrappingRow.class()}>
                <TextField
                    class={FIELD}
                    label="Provider lookup query"
                    value={(*query).clone()}
                    on_input={field_change(query.clone())}
                    disabled={busy || !props.enabled}
                />
                <Button class={BUTTON} on_click={lookup.clone()} disabled={!props.enabled || !valid || busy}>
                    <Icon data={if busy { IconData::LUCIDE_REFRESH_CW } else { IconData::LUCIDE_SEARCH }} width="16" height="16" class={classes!(busy.then_some("motion-safe:animate-spin"))} />
                    {if busy { "Checking" } else { "Test lookup" }}
                </Button>
            </div>
            {match &*state {
                TestState::NotChecked | TestState::Checking => Html::default(),
                TestState::Failed => html! { <p role="status" class="text-xs text-muted">{"Lookup failed. See Errors."}</p> },
                TestState::Finished { evidence, elapsed_ms } => {
                    let origin = match evidence.origin {
                        EvidenceOrigin::LocalIndex => "Local index",
                        EvidenceOrigin::Cache => "Cache",
                        EvidenceOrigin::Remote => "Remote",
                    };
                    html! {
                        <div class="space-y-2 rounded-lg bg-raised p-3 text-sm">
                            <p role="status" class="flex items-center gap-2">
                                <Icon data={if evidence.entries.is_empty() { IconData::LUCIDE_ALERT_TRIANGLE } else { IconData::LUCIDE_CHECK_CIRCLE }} width="16" height="16" />
                                {format!("{} · {} records · {elapsed_ms} ms", evidence.query, evidence.entries.len())}
                            </p>
                            <p class={Typography::Caption.class()}>{origin}{if evidence.truncated { " · Truncated" } else { "" }}</p>
                            <div class="max-h-64 space-y-2 overflow-auto">
                                {for evidence.entries.iter().map(|entry| html! {
                                    <div class="border-t border-line pt-2">
                                        <p class="font-medium">{&entry.word}{" "}{entry.pinyin.as_deref().unwrap_or("")}</p>
                                        if !entry.readings.is_empty() {
                                            <p class={Typography::Caption.class()}>{entry.readings.iter().map(|reading| reading.pinyin.as_str()).collect::<Vec<_>>().join(" · ")}</p>
                                        }
                                        if let Some(definition) = &entry.definition_zh { <p>{definition}</p> }
                                        {for entry.senses.iter().map(|sense| html! { <p class="text-muted">{sense.glosses.join("; ")}</p> })}
                                    </div>
                                })}
                            </div>
                        </div>
                    }
                }
            }}
        </div>
    }
}
