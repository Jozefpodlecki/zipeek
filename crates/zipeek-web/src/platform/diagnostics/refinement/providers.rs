use zipeek_ui::layout::PanelStyle;
use zipeek_ui::typography::Typography;
use zipeek_ui::button::Button;
use super::{BUTTON, lookup_test::LookupTest};
use crate::platform::{
    performance_clock::use_performance_clock, service_hooks::use_refinement_service,
};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::refinement::{BaiduMode, EvidenceProvider, KaikkiStatus, SourceStatus};

#[derive(Properties, Clone, PartialEq)]
pub struct Props {
    pub source: Option<SourceStatus>,
    pub error: Option<String>,
}

#[function_component(ProviderPanel)]
pub fn provider_panel(props: &Props) -> Html {
    let service = use_refinement_service();
    let clock = use_performance_clock();
    let index_busy = use_state_eq(|| false);
    let index_result = use_state(|| None::<Result<String, String>>);
    let prepare = {
        let service = service.clone();
        let index_busy = index_busy.clone();
        let index_result = index_result.clone();
        Callback::from(move |_: MouseEvent| {
            if *index_busy {
                return;
            }
            let service = service.clone();
            let index_busy = index_busy.clone();
            let index_result = index_result.clone();
            index_busy.set(true);
            index_result.set(None);
            spawn_local(async move {
                let result = service
                    .prepare_kaikki()
                    .await
                    .map(|manifest| format!("Kaikki ready: {} pointers", manifest.pointers))
                    .map_err(|error| error.to_string());
                index_result.set(Some(result));
                index_busy.set(false);
            });
        })
    };
    let check = use_state(|| None::<Result<String, String>>);
    let checking = use_state_eq(|| false);
    let refresh = {
        let check = check.clone();
        let checking = checking.clone();
        Callback::from(move |_: MouseEvent| {
            if *checking {
                return;
            }
            checking.set(true);
            let check = check.clone();
            let checking = checking.clone();
            let service = service.clone();
            let clock = clock.clone();
            spawn_local(async move {
                let started = clock.now_ms();
                let result = service.sources().await;
                let elapsed = (clock.now_ms() - started).max(0.0) as u64;
                check.set(Some(result.map(|source| format!("Configuration and index status checked in {elapsed} ms · {} · {}. This does not test remote connectivity.", kaikki_label(&source.kaikki), baidu_label(source.baidu_mode))).map_err(|error| error.to_string())));
                checking.set(false);
            });
        })
    };
    let status = props.source.as_ref();
    let kaikki = status
        .map(|source| kaikki_label(&source.kaikki))
        .unwrap_or_else(|| {
            if props.error.is_some() {
                "Status unavailable".into()
            } else {
                "Checking…".into()
            }
        });
    let baidu = status
        .map(|source| baidu_label(source.baidu_mode))
        .unwrap_or(if props.error.is_some() {
            "Status unavailable"
        } else {
            "Checking…"
        });
    let can_prepare =
        status.is_some_and(|value| matches!(&value.kaikki, KaikkiStatus::Unindexed { .. }));
    let can_lookup =
        status.is_some_and(|value| matches!(&value.kaikki, KaikkiStatus::Ready { .. }));
    let baidu_enabled = status.is_some_and(|value| value.baidu_mode != BaiduMode::Disabled);
    html! {
        <div class="space-y-3">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <p class={Typography::BodyMuted.class()}>{"Provider diagnostics are independent of the refinement worker."}</p>
                <Button class={BUTTON} on_click={refresh} disabled={*checking}>
                    <Icon data={IconData::LUCIDE_REFRESH_CW} width="16" height="16" class={classes!((*checking).then_some("motion-safe:animate-spin"))} />
                    {if *checking { "Checking" } else { "Check availability" }}
                </Button>
            </div>
            if let Some(result) = &*check {
                {match result {
                    Ok(message) => html! { <p role="status" class={Typography::BodyMuted.class()}>{message}</p> },
                    Err(error) => html! { <p role="alert" class="text-sm text-danger">{error}</p> },
                }}
            }
            if let Some(error) = &props.error { <p role="alert" class="text-sm text-danger">{error}</p> }
            <section class={PanelStyle::Standard.class()}>
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <div class="flex items-center gap-3">
                        <span class="grid size-10 shrink-0 place-items-center rounded-lg bg-raised text-muted">
                            <Icon data={IconData::LUCIDE_BOOK_OPEN} width="20" height="20" />
                        </span>
                        <div><h4 class="font-medium">{"Kaikki · Wiktionary"}</h4><p class={Typography::Caption.class()}>{kaikki}</p></div>
                    </div>
                    <Button class={BUTTON} disabled={*index_busy || !can_prepare} on_click={prepare}>
                        <Icon data={if *index_busy { IconData::LUCIDE_REFRESH_CW } else { IconData::LUCIDE_DATABASE }} width="16" height="16" class={classes!((*index_busy).then_some("motion-safe:animate-spin"))} />
                        {if *index_busy { "Preparing" } else { "Prepare index" }}
                    </Button>
                </div>
                if let Some(result) = &*index_result {
                    {match result {
                        Ok(message) => html! { <p role="status" class="text-sm">{message}</p> },
                        Err(error) => html! { <p role="alert" class="text-sm text-danger">{error}</p> },
                    }}
                }
                if !can_lookup { <p class={Typography::Caption.class()}>{"Prepare a valid local index before testing retrieval."}</p> }
                <LookupTest provider={EvidenceProvider::Kaikki} enabled={can_lookup} />
            </section>
            <section class={PanelStyle::Standard.class()}>
                <div class="flex items-center gap-3">
                    <span class="grid size-10 shrink-0 place-items-center rounded-lg bg-raised text-muted">
                        <Icon data={IconData::LUCIDE_GLOBE} width="20" height="20" />
                    </span>
                    <div><h4 class="font-medium">{"Baidu Hanyu"}</h4><p class={Typography::Caption.class()}>{baidu}</p></div>
                </div>
                <p class={Typography::Caption.class()}>{"Lookup uses native permissions, cache policy, request pacing and the circuit breaker. A cached response does not establish remote availability."}</p>
                <LookupTest provider={EvidenceProvider::BaiduHanyu} enabled={baidu_enabled} />
            </section>
        </div>
    }
}

fn kaikki_label(status: &KaikkiStatus) -> String {
    match status {
        KaikkiStatus::Unavailable => "Source unavailable".into(),
        KaikkiStatus::Unindexed { source_bytes } => format!(
            "Unindexed · {:.1} MiB source",
            *source_bytes as f64 / 1048576.0
        ),
        KaikkiStatus::Indexing {
            bytes_indexed,
            source_bytes,
        } => match source_bytes.filter(|bytes| *bytes > 0) {
            Some(bytes) => format!(
                "Indexing · {:.1}%",
                (100.0 * *bytes_indexed as f64 / bytes as f64).min(100.0)
            ),
            None => format!("Indexing · {bytes_indexed} bytes read"),
        },
        KaikkiStatus::Ready { manifest } => format!(
            "Ready · {} records · {} pointers · {:.2} MiB index",
            manifest.records,
            manifest.pointers,
            manifest.index_bytes as f64 / 1048576.0
        ),
    }
}

fn baidu_label(mode: BaiduMode) -> &'static str {
    match mode {
        BaiduMode::Disabled => "Disabled · external requests not permitted",
        BaiduMode::CacheOnly => "Cache only · no remote requests",
        BaiduMode::RemoteEphemeral => "Authorised remote · no persistence",
        BaiduMode::RemoteCached => "Authorised remote · cache first",
    }
}
