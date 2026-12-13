use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::refinement::{BaiduMode, EvidenceProvider, KaikkiStatus, SourceStatus};
use zipeek_ui::{button::Button, input::Checkbox, layout::PanelStyle, typography::Typography};

use super::{BUTTON, errors::DiagnosticIssue, lookup_test::LookupTest};
use crate::platform::service_hooks::use_refinement_service;

#[derive(Properties, Clone, PartialEq)]
pub struct Props {
    pub source: Option<SourceStatus>,
    pub on_error: Callback<DiagnosticIssue>,
    pub on_clear_issue: Callback<&'static str>,
}

#[function_component(ProviderPanel)]
pub fn provider_panel(props: &Props) -> Html {
    let service = use_refinement_service();
    let index_busy = use_state_eq(|| false);
    let in_flight = use_mut_ref(|| false);
    let prepare = {
        let index_busy = index_busy.clone();
        let in_flight = in_flight.clone();
        let on_error = props.on_error.clone();
        Callback::from(move |_: MouseEvent| {
            if *in_flight.borrow() {
                return;
            }
            *in_flight.borrow_mut() = true;
            index_busy.set(true);
            let service = service.clone();
            let index_busy = index_busy.clone();
            let in_flight = in_flight.clone();
            let on_error = on_error.clone();
            spawn_local(async move {
                if let Err(error) = service.prepare_kaikki().await {
                    on_error.emit(DiagnosticIssue::new(
                        "REFINEMENT_KAIKKI_INDEX",
                        "Could not prepare Kaikki index",
                        error.to_string(),
                    ));
                }
                *in_flight.borrow_mut() = false;
                index_busy.set(false);
            });
        })
    };
    let status = props.source.as_ref();
    let kaikki = status
        .map(|source| kaikki_label(&source.kaikki))
        .unwrap_or_else(|| "Status unavailable".into());
    let can_prepare =
        status.is_some_and(|value| matches!(&value.kaikki, KaikkiStatus::Unindexed { .. }));
    let can_lookup =
        status.is_some_and(|value| matches!(&value.kaikki, KaikkiStatus::Ready { .. }));
    html! {
        <div class="space-y-3">
            <section class={PanelStyle::Standard.class()}>
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <div class="flex items-center gap-3">
                        <span class="grid size-10 shrink-0 place-items-center rounded-lg bg-raised text-muted">
                            <Icon data={IconData::LUCIDE_BOOK_OPEN} width="20" height="20" />
                        </span>
                        <div>
                            <h4 class="font-medium">{"Kaikki · Wiktionary"}</h4>
                            <p class={Typography::Caption.class()}>{kaikki}</p>
                        </div>
                    </div>
                    if can_prepare || *index_busy {
                        <Button class={BUTTON} disabled={*index_busy || !can_prepare} on_click={prepare}>
                            <Icon data={if *index_busy { IconData::LUCIDE_REFRESH_CW } else { IconData::LUCIDE_DATABASE }} width="16" height="16" class={classes!((*index_busy).then_some("motion-safe:animate-spin"))} />
                            {if *index_busy { "Preparing" } else { "Prepare index" }}
                        </Button>
                    }
                </div>
                if let Some(SourceStatus { kaikki: KaikkiStatus::Failed { error }, .. }) = status {
                    <p role="status" class="break-words text-sm text-danger">{error}</p>
                }
                <LookupTest provider={EvidenceProvider::Kaikki} enabled={can_lookup} on_error={props.on_error.clone()} on_clear_issue={props.on_clear_issue.clone()} />
            </section>
            <BaiduControls mode={status.map(|value| value.baidu_mode)} on_error={props.on_error.clone()} on_clear_issue={props.on_clear_issue.clone()} />
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct BaiduProps {
    mode: Option<BaiduMode>,
    on_error: Callback<DiagnosticIssue>,
    on_clear_issue: Callback<&'static str>,
}

#[function_component(BaiduControls)]
fn baidu_controls(props: &BaiduProps) -> Html {
    let service = use_refinement_service();
    let busy = use_state_eq(|| false);
    let in_flight = use_mut_ref(|| false);
    let acknowledged = use_state_eq(|| None::<BaiduMode>);
    {
        let acknowledged = acknowledged.clone();
        use_effect_with((props.mode, *acknowledged), move |(mode, saved)| {
            if saved.is_some() && saved == mode {
                acknowledged.set(None);
            }
        });
    }
    let effective = (*acknowledged).or(props.mode);
    let mode = effective.unwrap_or(BaiduMode::Disabled);
    let disabled = props.mode.is_none() || *busy;
    let change = |remote: bool| {
        let service = service.clone();
        let busy = busy.clone();
        let in_flight = in_flight.clone();
        let acknowledged = acknowledged.clone();
        let on_error = props.on_error.clone();
        Callback::from(move |event: Event| {
            if disabled || *in_flight.borrow() {
                return;
            }
            let checked = event.target_unchecked_into::<HtmlInputElement>().checked();
            let requested = if remote {
                mode.with_remote(checked)
            } else {
                mode.with_cache(checked)
            };
            *in_flight.borrow_mut() = true;
            busy.set(true);
            let service = service.clone();
            let busy = busy.clone();
            let in_flight = in_flight.clone();
            let acknowledged = acknowledged.clone();
            let on_error = on_error.clone();
            spawn_local(async move {
                match service.set_baidu_mode(requested).await {
                    Ok(saved) => acknowledged.set(Some(saved)),
                    Err(error) => on_error.emit(DiagnosticIssue::new(
                        "REFINEMENT_BAIDU_SETTINGS",
                        "Could not save Baidu settings",
                        error.to_string(),
                    )),
                }
                *in_flight.borrow_mut() = false;
                busy.set(false);
            });
        })
    };
    html! {
        <section class={PanelStyle::Standard.class()}>
            <div class="flex flex-wrap items-center justify-between gap-3">
                <div class="flex items-center gap-3">
                    <span class="grid size-10 shrink-0 place-items-center rounded-lg bg-raised text-muted">
                        <Icon data={IconData::LUCIDE_GLOBE} width="20" height="20" />
                    </span>
                    <div>
                        <h4 class="font-medium">{"Baidu Hanyu"}</h4>
                        <p class={Typography::Caption.class()}>{match effective {
                            None => "Status unavailable",
                            Some(BaiduMode::Disabled) => "Disabled",
                            Some(BaiduMode::CacheOnly) => "Cache only",
                            Some(BaiduMode::RemoteEphemeral) => "Remote · no persistent cache",
                            Some(BaiduMode::RemoteCached) => "Remote · local cache enabled",
                        }}</p>
                    </div>
                </div>
                <div class="flex flex-wrap items-center gap-4 text-sm">
                    <label class="flex items-center gap-2 cursor-theme-pointer">
                        <Checkbox checked={mode.remote_enabled()} disabled={disabled} on_change={change(true)}
                            label="Remote lookups" class="size-4 accent-accent" />
                        {"Remote lookups"}
                    </label>
                    <label class="flex items-center gap-2 cursor-theme-pointer">
                        <Checkbox checked={mode.cache_enabled()} disabled={disabled} on_change={change(false)}
                            label="Use local cache" class="size-4 accent-accent" />
                        {"Use local cache"}
                    </label>
                    if *busy {
                        <Icon data={IconData::LUCIDE_REFRESH_CW} width="16" height="16" class="motion-safe:animate-spin text-muted" />
                    }
                </div>
            </div>
            <LookupTest provider={EvidenceProvider::BaiduHanyu} enabled={!disabled && mode != BaiduMode::Disabled}
                on_error={props.on_error.clone()} on_clear_issue={props.on_clear_issue.clone()} />
        </section>
    }
}

fn kaikki_label(status: &KaikkiStatus) -> String {
    match status {
        KaikkiStatus::Unavailable => "Source unavailable".into(),
        KaikkiStatus::Failed { .. } => "Index error".into(),
        KaikkiStatus::Unindexed { source_bytes } => {
            format!("Unindexed · {:.1} MiB", *source_bytes as f64 / 1048576.0)
        }
        KaikkiStatus::Indexing {
            bytes_indexed,
            source_bytes,
        } => match source_bytes.filter(|bytes| *bytes > 0) {
            Some(bytes) => format!(
                "Indexing · {:.1}%",
                (100.0 * *bytes_indexed as f64 / bytes as f64).min(100.0)
            ),
            None => format!("Indexing · {bytes_indexed} bytes"),
        },
        KaikkiStatus::Ready { manifest } => format!("Ready · {} records", manifest.records),
    }
}
