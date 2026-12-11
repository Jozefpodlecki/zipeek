use crate::shared::{request_lifecycle::use_request_scope, ui::ConfirmationDialog};
use crate::speech::use_speech_service;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_browser::local_speech::{CacheAction, CacheStatus};
use zipeek_ui::{attributes::DataAttributes, button::{Button, ButtonVariant}, feedback::LoadingState, typography::Typography};

#[derive(Clone, PartialEq, Eq)]
enum CacheView {
    Unchecked,
    Working(CacheAction),
    Complete { action: CacheAction, status: CacheStatus },
    Failed(String),
}

fn mib(bytes: u64) -> String { format!("{:.2} MiB", bytes as f64 / 1_048_576.0) }

#[function_component(SpeechCache)]
pub fn speech_cache() -> Html {
    let speech = use_speech_service();
    let requests = use_request_scope();
    let view = use_state(|| CacheView::Unchecked);
    let confirm = use_state(|| false);
    let run = {
        let view = view.clone();
        Callback::from(move |action: CacheAction| {
            let Some(ticket) = requests.try_begin() else { return; };
            view.set(CacheView::Working(action));
            let speech = speech.clone();
            let view = view.clone();
            spawn_local(async move {
                let result = speech.maintain_tts_cache(action).await;
                if ticket.complete() {
                    view.set(match result {
                        Ok(status) => CacheView::Complete { action, status },
                        Err(error) => CacheView::Failed(error),
                    });
                }
            });
        })
    };
    {
        let run = run.clone();
        use_effect_with((), move |_| { run.emit(CacheAction::Status); });
    }
    let busy = matches!(&*view, CacheView::Working(_));
    let ready = matches!(&*view, CacheView::Complete { .. });
    let disk_ready = matches!(&*view, CacheView::Complete { status, .. } if status.disk.is_some());
    let refresh = { let run = run.clone(); Callback::from(move |_| run.emit(CacheAction::Status)) };
    let clear_memory = { let run = run.clone(); Callback::from(move |_| run.emit(CacheAction::ClearMemory)) };
    let open = { let confirm = confirm.clone(); Callback::from(move |_| confirm.set(true)) };
    let cancel = { let confirm = confirm.clone(); Callback::from(move |()| confirm.set(false)) };
    let clear_all = { let confirm = confirm.clone(); Callback::from(move |()| { confirm.set(false); run.emit(CacheAction::ClearAll); }) };
    html! {
        <div class="space-y-3" data-speech-cache="">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h3 class={Typography::Heading.class()}>{"Generated audio"}</h3>
                <Button variant={ButtonVariant::CompactSecondary} disabled={busy} on_click={refresh} data={DataAttributes::default().with("data-speech-cache-refresh", "")}>{"Refresh"}</Button>
            </div>
            <p class="text-sm text-muted">{"Local TTS memory and generated WAV files. Recorded Mandarin assets, models and your microphone recordings are not affected."}</p>
            <div aria-live="polite" class="space-y-2 rounded-lg border border-line p-3 text-sm">
                {match &*view {
                    CacheView::Unchecked => html! { <p>{"Not checked"}</p> },
                    CacheView::Working(action) => html! { <LoadingState label={if *action == CacheAction::Status { "Checking speech cache" } else { "Clearing speech cache" }} inline={true}/> },
                    CacheView::Failed(error) => html! { <p role="alert">{error}</p> },
                    CacheView::Complete { action, status } => html! {
                        <>
                            <div class="flex flex-wrap justify-between gap-2"><span>{"Memory"}</span><span>{format!("{} entries · {}", status.memory_entries, mib(status.memory_bytes))}</span></div>
                            if let Some(disk) = &status.disk {
                                <div class="flex flex-wrap justify-between gap-2"><span>{"Disk"}</span><span>{format!("{} files · {} / {}", disk.entries, mib(disk.bytes), mib(disk.max_bytes))}</span></div>
                                <p class="break-all text-muted select-all">{disk.directory.clone()}</p>
                            } else { <p class="text-muted">{"Persistent cache is disabled or unavailable. Existing disk files are not accessible to this service."}</p> }
                            if *action != CacheAction::Status { <p>{if *action == CacheAction::ClearMemory {"Memory cache cleared."} else {"Generated audio cache cleared."}}</p> }
                        </>
                    },
                }}
            </div>
            <div class="flex flex-wrap gap-2">
                <Button variant={ButtonVariant::CompactSecondary} disabled={!ready || busy} on_click={clear_memory} data={DataAttributes::default().with("data-speech-cache-clear-memory", "")}>{"Clear memory"}</Button>
                <Button variant={ButtonVariant::CompactOutline} disabled={!disk_ready || busy} on_click={open} data={DataAttributes::default().with("data-speech-cache-clear-all", "")}>{"Clear all generated audio"}</Button>
            </div>
            <p class="text-sm text-muted">{"New WAV filenames expose a short input text prefix, backend and full cache hash. Keep this folder private. Existing hash-only files are renamed when their input is known on a disk hit. Prepared audio already held by an exercise is not replaced."}</p>
            if *confirm {
                <ConfirmationDialog title="Clear generated audio?" description="Delete all generated TTS cache files and clear service memory? Future requests will synthesize the audio again. Recorded assets and learner recordings are kept. This cannot be undone." confirm_label="Clear all" on_cancel={cancel} on_confirm={clear_all} busy={busy} confirm_test_id={Some(AttrValue::from("speech-cache-clear-all"))}/>
            }
        </div>
    }
}
