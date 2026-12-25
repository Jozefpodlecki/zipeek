use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::refinement::*;
use zipeek_ui::{button::Button, layout::PanelStyle, typography::Typography};

use super::{BUTTON, errors::DiagnosticIssue, lookup_test::LookupTest, remote_controls::RemoteControls};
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
                            <Icon
                                data={IconData::LUCIDE_BOOK_OPEN}
                                width="20"
                                height="20"
                            />
                        </span>
                        <div>
                            <h4 class="font-medium">{"Kaikki · Wiktionary"}</h4>
                            <p class={Typography::Caption.class()}>{kaikki}</p>
                        </div>
                    </div>
                    if can_prepare || *index_busy {
                        <Button
                            class={BUTTON}
                            disabled={*index_busy || !can_prepare}
                            on_click={prepare}
                        >
                            <Icon
                                data={if *index_busy { IconData::LUCIDE_REFRESH_CW } else { IconData::LUCIDE_DATABASE }}
                                width="16"
                                height="16"
                                class={classes!((*index_busy).then_some("motion-safe:animate-spin"))}
                            />
                            {if *index_busy { "Preparing" } else { "Prepare index" }}
                        </Button>
                    }
                </div>
                if let Some(SourceStatus { kaikki: KaikkiStatus::Failed { error }, .. }) = status {
                    <p
                        role="status"
                        class="break-words text-sm text-danger"
                    >{error}</p>
                }
                <LookupTest
                    provider={EvidenceProvider::Kaikki}
                    enabled={can_lookup}
                    on_error={props.on_error.clone()}
                    on_clear_issue={props.on_clear_issue.clone()}
                />
            </section>
            <RemoteControls
                provider={EvidenceProvider::TaiwanMandarin}
                enabled={status.map(|value| value.taiwan_mandarin_enabled)}
                on_error={props.on_error.clone()}
                on_clear_issue={props.on_clear_issue.clone()}
            />
            <RemoteControls
                provider={EvidenceProvider::Shufa}
                enabled={status.map(|value| value.shufa_enabled)}
                on_error={props.on_error.clone()}
                on_clear_issue={props.on_clear_issue.clone()}
            />
        </div>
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
