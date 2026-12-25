use super::{BUTTON, FIELD, errors::DiagnosticIssue, field_change};
use crate::platform::{
    performance_clock::use_performance_clock, service_hooks::use_refinement_service,
};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::refinement::*;
use zipeek_ui::button::Button;
use zipeek_ui::display::duration_label;
use zipeek_ui::input::TextField;
use zipeek_ui::layout::FlowStyle;
use zipeek_ui::typography::Typography;
use crate::shared::request_lifecycle::use_request_scope;
use zipeek_plugin_web::presentation::InlineError;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub provider: EvidenceProvider,
    pub enabled: bool,
    pub on_error: Callback<DiagnosticIssue>,
    pub on_clear_issue: Callback<&'static str>,
}

#[derive(Clone)]
enum TestState {
    NotChecked,
    Checking,
    Finished {
        evidence: EvidenceLookup,
        elapsed_ms: u64,
    },
    Failed {
        issue: DiagnosticIssue,
        kind: LookupFailureKind,
    },
}

fn failure_guidance(kind: LookupFailureKind) -> &'static str {
    match kind {
        LookupFailureKind::InvalidQuery => "Enter a valid word or phrase.",
        LookupFailureKind::Disabled => "Enable the provider before attempting another lookup.",
        LookupFailureKind::MissingSource => "Configure the local source file before retrying.",
        LookupFailureKind::IndexUnavailable => "Prepare or rebuild the local evidence index.",
        LookupFailureKind::Busy => "Wait for the current provider operation to finish.",
        LookupFailureKind::Limit => "The operation exceeded a supported resource limit.",
        LookupFailureKind::InvalidResponse => "The provider response did not match the supported data contract; inspect the adapter before retrying.",
        LookupFailureKind::AccessDenied => "The provider refused access. Verify permission; do not repeatedly retry a refused request.",
        LookupFailureKind::RateLimited => "Respect the provider's retry interval before another manual lookup.",
        LookupFailureKind::ProviderError => "The remote provider reported a failure; inspect the returned status or error code.",
        LookupFailureKind::NetworkTimeout | LookupFailureKind::NetworkError => "Check connectivity and provider availability before retrying.",
        LookupFailureKind::LocalError | LookupFailureKind::Unavailable => "Check local source configuration and the desktop service diagnostics.",
        LookupFailureKind::Unknown => "Inspect the reported diagnostic before retrying.",
    }
}

fn provider_diagnostic(provider: EvidenceProvider) -> (&'static str, &'static str) {
    match provider {
        EvidenceProvider::Kaikki => ("REFINEMENT_KAIKKI_LOOKUP", "Kaikki lookup failed"),
        EvidenceProvider::TaiwanMandarin => ("REFINEMENT_TAIWAN_MANDARIN_LOOKUP", "Taiwan Mandarin lookup failed"),
        EvidenceProvider::Shufa => ("REFINEMENT_SHUFA_LOOKUP", "Shufa lookup failed"),
    }
}

#[function_component(LookupTest)]
pub fn lookup_test(props: &Props) -> Html {
    let service = use_refinement_service();
    let clock = use_performance_clock();
    let requests = use_request_scope();
    let provider = props.provider;
    let query = use_state_eq(move || {
        match provider {
            EvidenceProvider::TaiwanMandarin => "學習",
            _ => "学习",
        }.to_owned()
    });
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
        let on_clear_issue = props.on_clear_issue.clone();
        Callback::from(move |_: MouseEvent| {
            if !enabled || !valid || matches!(&*state, TestState::Checking) {
                return;
            }
            let Some(ticket) = requests.try_begin() else {
                return;
            };
            let query = query.trim().to_owned();
            let state = state.clone();
            let service = service.clone();
            let clock = clock.clone();
            let on_error = on_error.clone();
            let on_clear_issue = on_clear_issue.clone();
            state.set(TestState::Checking);
            spawn_local(async move {
                let started = clock.now_ms();
                let result = service.lookup_source(provider, query.clone()).await;
                if !ticket.complete() {
                    return;
                }
                let elapsed_ms = (clock.now_ms() - started).max(0.0) as u64;
                let (code, title) = provider_diagnostic(provider);
                state.set(match result {
                    Ok(evidence) => {
                        on_clear_issue.emit(code);
                        TestState::Finished { evidence, elapsed_ms }
                    }
                    Err(error) => {
                        let issue = DiagnosticIssue::new(
                            code,
                            title,
                            format!("{query} · {}: {}", duration_label(elapsed_ms), error.detail),
                        ).inline();
                        on_error.emit(issue.clone());
                        TestState::Failed { issue, kind: error.kind }
                    }
                });
            });
        })
    };
    let on_query = {
        let update = field_change(query.clone());
        let state = state.clone();
        Callback::from(move |event: InputEvent| {
            update.emit(event);
            state.set(TestState::NotChecked);
        })
    };
    html! {
        <div
            class="space-y-2 border-t border-line pt-3"
            data-ui="refinement-provider-lookup"
            data-provider={props.provider.as_str()}
        >
            <div class={FlowStyle::WrappingRow.class()}>
                <TextField
                    class={classes!(FIELD, "w-full", "min-w-0", "sm:w-auto", "max-lg:min-h-12")}
                    label="Provider lookup query"
                    value={(*query).clone()}
                    on_input={on_query}
                    disabled={busy || !props.enabled}
                />
                <Button
                    class={classes!(BUTTON, "w-full", "sm:w-auto", "max-lg:min-h-12")}
                    on_click={lookup.clone()}
                    disabled={!props.enabled || !valid || busy}
                >
                    <Icon
                        data={if busy { IconData::LUCIDE_REFRESH_CW } else { IconData::LUCIDE_SEARCH }}
                        width="16"
                        height="16"
                        class={classes!(busy.then_some("motion-safe:animate-spin"))}
                    />
                    {if busy { "Checking" } else { "Test lookup" }}
                </Button>
            </div>
            {match &*state {
                TestState::NotChecked | TestState::Checking => Html::default(),
                TestState::Failed { issue, kind } => html! {
                    <InlineError
                        message={issue.title}
                        code={issue.code}
                        description={format!("{} {}", issue.details, failure_guidance(*kind))}
                        details={issue.details.clone()}
                    />
                },
                TestState::Finished { evidence, elapsed_ms } => {
                    let origin = match evidence.origin {
                        EvidenceOrigin::LocalIndex => "Local index",
                        EvidenceOrigin::Remote => "Remote",
                    };
                    html! {
                        <div class="space-y-2 rounded-lg bg-raised p-3 text-sm">
                            <p
                                role="status"
                                class="flex items-center gap-2"
                            >
                                <Icon
                                    data={if evidence.entries.is_empty() { IconData::LUCIDE_ALERT_TRIANGLE } else { IconData::LUCIDE_CHECK_CIRCLE }}
                                    width="16"
                                    height="16"
                                />
                                {format!("{} · {} records · {}", evidence.query, evidence.entries.len(), duration_label(*elapsed_ms))}
                            </p>
                            <p class={Typography::Caption.class()}>
                                {origin}
                                {if evidence.truncated { " · Truncated" } else { "" }}
                            </p>
                            <div class="max-h-64 space-y-2 overflow-auto">
                                {for evidence.entries.iter().map(|entry| html! {
                                    <div class="min-w-0 break-words border-t border-line pt-2">
                                        <p class="font-medium">
                                            {&entry.word}
                                            {" "}
                                            {entry.pinyin.as_deref().unwrap_or("")}
                                        </p>
                                        if !entry.readings.is_empty() {
                                            <p class={Typography::Caption.class()}>
                                                {entry.readings.iter().map(|reading| reading.pinyin.as_str()).collect::<Vec<_>>().join(" · ")}
                                            </p>
                                        }
                                        if let Some(definition) = &entry.definition { <p class="break-words">{definition}</p> }
                                        if let Some(origin) = entry.definition_origin {
                                            <p class={Typography::Caption.class()}>{match origin {
                                                DefinitionOrigin::AiGenerated => "AI-generated English gloss",
                                                DefinitionOrigin::CcCedictDerived => "CC-CEDICT-derived gloss",
                                            }}</p>
                                        }
                                        if let Some(traditional) = entry.traditional.as_ref().filter(|value| *value != &entry.word) {
                                            <p class={Typography::Caption.class()}>
                                                {format!("Traditional: {traditional}")}
                                            </p>
                                        }
                                        if let Some(zhuyin) = &entry.zhuyin { <p class={Typography::Caption.class()}>{zhuyin}</p> }
                                        if !entry.parts_of_speech.is_empty() { <p class={Typography::Caption.class()}>{format!("POS: {}", entry.parts_of_speech.join(" · "))}</p> }
                                        if let Some(rank) = entry.taiwan_rank { <p class={Typography::Caption.class()}>{format!("Taiwan frequency rank: {rank}")}</p> }
                                        if let Some(level) = &entry.tocfl_level_name { <p class={Typography::Caption.class()}>{format!("TOCFL: {level}")}</p> }
                                        {for entry.curricula.iter().map(|curriculum| html! {
                                            <p class={Typography::Caption.class()}>
                                                {format!("{}: {}", curriculum.name, curriculum.levels.iter().map(|level| if level.start == level.end { level.start.to_string() } else { format!("{}–{}", level.start, level.end) }).collect::<Vec<_>>().join(", "))}
                                            </p>
                                        })}
                                        {for entry.senses.iter().map(|sense| html! {
                                            <p class="text-muted">
                                                {sense.glosses.join("; ")}
                                            </p>
                                        })}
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
