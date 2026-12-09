use zipeek_ui::layout::FlowStyle;
use zipeek_ui::typography::Typography;
use zipeek_ui::input::TextField;
use zipeek_ui::button::Button;
use super::{BUTTON, FIELD, field_change};
use crate::platform::{
    performance_clock::use_performance_clock, service_hooks::use_refinement_service,
};
use crate::shared::ui::InlineError;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::refinement::{EvidenceLookup, EvidenceOrigin, EvidenceProvider};

#[derive(Properties, PartialEq)]
pub struct Props {
    pub provider: EvidenceProvider,
    pub enabled: bool,
}

#[derive(Clone)]
enum TestState {
    NotChecked,
    Checking(String),
    Finished {
        evidence: EvidenceLookup,
        elapsed_ms: u64,
    },
    Failed {
        query: String,
        error: String,
    },
}

#[function_component(LookupTest)]
pub fn lookup_test(props: &Props) -> Html {
    let service = use_refinement_service();
    let clock = use_performance_clock();
    let query = use_state_eq(|| "学习".to_owned());
    let state = use_state(|| TestState::NotChecked);
    let busy = matches!(&*state, TestState::Checking(_));
    let valid = !query.trim().is_empty()
        && query.trim().chars().count() <= 128
        && !query.chars().any(char::is_control);
    let lookup = {
        let query = query.clone();
        let state = state.clone();
        let provider = props.provider;
        let enabled = props.enabled;
        Callback::from(move |_: MouseEvent| {
            if !enabled || !valid || matches!(&*state, TestState::Checking(_)) {
                return;
            }
            let query = query.trim().to_owned();
            let state = state.clone();
            let service = service.clone();
            let clock = clock.clone();
            state.set(TestState::Checking(query.clone()));
            spawn_local(async move {
                let started = clock.now_ms();
                let result = service.lookup_source(provider, query.clone()).await;
                let elapsed_ms = (clock.now_ms() - started).max(0.0) as u64;
                state.set(match result {
                    Ok(evidence) => TestState::Finished {
                        evidence,
                        elapsed_ms,
                    },
                    Err(error) => TestState::Failed {
                        query,
                        error: error.to_string(),
                    },
                });
            });
        })
    };
    html! {
        <div class="space-y-2 border-t border-line pt-3">
            <label class="block text-xs text-muted">{"Functional lookup test"}</label>
            <div class={FlowStyle::WrappingRow.class()}>
                <TextField
                    class={FIELD}
                    label="Provider lookup query"
                    value={(*query).clone()}
                    on_input={field_change(query.clone())}
                    disabled={busy}
                />
                <Button class={BUTTON} on_click={lookup.clone()} disabled={!props.enabled || !valid || busy}>
                    <Icon data={if busy { IconData::LUCIDE_REFRESH_CW } else { IconData::LUCIDE_SEARCH }} width="16" height="16" class={classes!(busy.then_some("motion-safe:animate-spin"))} />
                    {if busy { "Checking" } else { "Test lookup" }}
                </Button>
            </div>
            {match &*state {
                TestState::NotChecked => html! { <p class={Typography::Caption.class()}>{"Not tested. No automatic external requests."}</p> },
                TestState::Checking(query) => html! { <p role="status" class="text-sm">{format!("Looking up {query}…")}</p> },
                TestState::Failed { query, error } => html! { <InlineError message="Provider lookup failed" code="PROVIDER_LOOKUP" details={format!("{query}: {error}")} on_retry={Some(lookup.clone())} /> },
                TestState::Finished { evidence, elapsed_ms } => {
                    let origin = match evidence.origin {
                        EvidenceOrigin::LocalIndex => "Local index",
                        EvidenceOrigin::Cache => "Cache (remote connectivity not tested)",
                        EvidenceOrigin::Remote => "Remote response",
                    };
                    html! {
                        <div class="space-y-2 rounded-lg bg-raised p-3 text-sm">
                            <p role="status" class="flex items-center gap-2">
                                <Icon data={if evidence.entries.is_empty() { IconData::LUCIDE_ALERT_TRIANGLE } else { IconData::LUCIDE_CHECK_CIRCLE }} width="16" height="16" />
                                {format!("{} · {} records · {elapsed_ms} ms", evidence.query, evidence.entries.len())}
                            </p>
                            <p class={Typography::Caption.class()}>{origin}{if evidence.truncated { " · bounded response" } else { "" }}</p>
                            if evidence.entries.is_empty() { <p class="text-muted">{"Lookup succeeded, but no matching evidence was returned."}</p> }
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
