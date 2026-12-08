use yew::prelude::*;
use zipeek_services::refinement::{BaiduMode, KaikkiStatus, SourceStatus};

#[derive(Properties, Clone, PartialEq)]
pub struct Props {
    pub source: Option<SourceStatus>,
    pub error: Option<String>,
    pub prepare: Callback<MouseEvent>,
    pub busy: bool,
}

#[function_component(ProviderPanel)]
pub fn provider_panel(props: &Props) -> Html {
    let status = props.source.as_ref();
    let kaikki = status.map(|source| match &source.kaikki {
        KaikkiStatus::Unavailable => "Source unavailable".into(),
        KaikkiStatus::Unindexed { source_bytes } => format!("Unindexed · {:.1} MiB source", *source_bytes as f64 / 1048576.0),
        KaikkiStatus::Indexing { bytes_indexed, source_bytes } => match source_bytes.filter(|bytes| *bytes > 0) {
            Some(bytes) => format!("Indexing · {:.1}%", 100.0 * *bytes_indexed as f64 / bytes as f64),
            None => format!("Indexing · {} bytes read", bytes_indexed),
        },
        KaikkiStatus::Ready { manifest } => format!("Ready · {} records · {} pointers · {:.2} MiB index", manifest.records, manifest.pointers, manifest.index_bytes as f64 / 1048576.0),
    }).unwrap_or_else(|| "Checking…".into());
    let baidu = status.map(|source| match source.baidu_mode { BaiduMode::Disabled => "Disabled", BaiduMode::CacheOnly => "Cache only", BaiduMode::RemoteEphemeral => "Authorised remote · no persistence", BaiduMode::RemoteCached => "Authorised remote · cache first" }).unwrap_or("Checking…");
    let can_prepare = status.is_some_and(|value| matches!(&value.kaikki, KaikkiStatus::Unindexed { .. }));
    html! {
        <section class="space-y-3 rounded-xl border border-line p-4"><h4 class="font-medium">{"Evidence providers"}</h4>
            <div class="flex flex-wrap items-center justify-between gap-2"><div><p class="font-medium text-sm">{"Kaikki · Wiktionary"}</p><p class="text-sm text-muted">{kaikki}</p></div><button type="button" class={super::BUTTON} disabled={props.busy || !can_prepare} onclick={props.prepare.clone()}>{"Prepare index"}</button></div>
            <div class="border-t border-line pt-3"><p class="text-sm font-medium">{"Baidu Hanyu"}</p><p class="text-sm text-muted">{baidu}</p></div>
            {if let Some(error) = &props.error { html! { <p role="alert" class="text-sm">{error}</p> } } else { Html::default() }}
        </section>
    }
}
