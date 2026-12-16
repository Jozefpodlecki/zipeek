use crate::shared::request_lifecycle::use_request_scope;
use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlInputElement, InputEvent, MouseEvent};
use yew::{Callback, Html, Properties, TargetCast, classes, function_component, html};
use yew::functional::{use_effect_with, use_mut_ref, use_state};
use yew_icons::{Icon, IconData};
use zipeek_browser::local_speech::{MemoryCacheEntry, PersistenceState, SpeechPlayback, cached_audio, download_cached_audio, play_recorded_wav};
use zipeek_ui::{button::{ButtonVariant, IconButton}, display::duration_label, input::SearchField, typography::Typography};

#[derive(Properties, PartialEq)]
pub struct CacheEntriesProps {
    pub entries: Vec<MemoryCacheEntry>,
    pub on_retry: Callback<MouseEvent>,
}

fn persistence(state: &PersistenceState) -> (&'static str, IconData, &str) {
    match state {
        PersistenceState::Pending => ("Pending", IconData::LUCIDE_CLOCK, "Disk write in progress"),
        PersistenceState::Persisted => ("Saved", IconData::LUCIDE_CHECK, "FLAC present on disk"),
        PersistenceState::Failed(reason) => ("Write failed", IconData::LUCIDE_ALERT_TRIANGLE, reason),
        PersistenceState::Disabled(reason) => ("Memory only", IconData::LUCIDE_INFO, reason),
        PersistenceState::Missing => ("Missing on disk", IconData::LUCIDE_ALERT_TRIANGLE, "Disk copy was removed or evicted"),
    }
}

#[function_component(CacheEntries)]
pub fn cache_entries(props: &CacheEntriesProps) -> Html {
    let search = use_state(String::new);
    let active = use_state(|| None::<String>);
    let error = use_state(|| None::<String>);
    let playback = use_mut_ref(|| None::<SpeechPlayback>);
    let requests = use_request_scope();
    {
        let playback = playback.clone();
        use_effect_with((), move |_| move || {
            if let Some(current) = playback.borrow_mut().take() { current.stop(); }
        });
    }
    let on_search = {
        let search = search.clone();
        Callback::from(move |event: InputEvent| search.set(event.target_unchecked_into::<HtmlInputElement>().value()))
    };
    let on_action = {
        let active = active.clone();
        let error = error.clone();
        let playback = playback.clone();
        let requests = requests.clone();
        Callback::from(move |(key, download): (String, bool)| {
            let Some(ticket) = requests.try_begin() else { return; };
            active.set(Some(key.clone()));
            error.set(None);
            let active = active.clone();
            let error = error.clone();
            let playback = playback.clone();
            spawn_local(async move {
                let result = match cached_audio(&key).await {
                    Ok(wav) if ticket.is_current() && download => download_cached_audio(&key, &wav),
                    Ok(wav) if ticket.is_current() => play_recorded_wav(&wav, |handle| {
                        if ticket.is_current() { *playback.borrow_mut() = Some(handle); }
                        else { handle.stop(); }
                    }).await,
                    Ok(_) => return,
                    Err(error) => Err(error),
                };
                if ticket.complete() {
                    let _ = playback.borrow_mut().take();
                    active.set(None);
                    if let Err(detail) = result {
                        error.set(Some(detail.as_string().unwrap_or_else(|| "Could not access cached audio; refresh and retry".into())));
                    }
                }
            });
        })
    };
    let stop = {
        let active = active.clone();
        let playback = playback.clone();
        let requests = requests.clone();
        Callback::from(move |_: MouseEvent| {
            requests.invalidate();
            if let Some(handle) = playback.borrow_mut().take() { handle.stop(); }
            active.set(None);
        })
    };
    let saved = props.entries.iter().filter(|entry| entry.persistence == PersistenceState::Persisted).count();
    let retryable = props.entries.iter().filter(|entry| matches!(&entry.persistence, PersistenceState::Failed(_) | PersistenceState::Missing | PersistenceState::Pending)).count();
    let query = search.trim().to_lowercase();
    let matching = props.entries.iter().filter(|entry| query.is_empty() || entry.text.to_lowercase().contains(&query) || entry.backend.contains(&query) || entry.key.contains(&query)).collect::<Vec<_>>();
    html! {
        <section class="space-y-3 border-t border-line pt-3" aria-label="Recent generated audio" data-speech-cache-inspector="">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <div>
                    <h4 class={Typography::SmallHeading.class()}>
                        {"Recent generated audio"}
                    </h4>
                    <p class={Typography::Caption.class()}>
                        {format!("{} of {} memory entries saved on disk · {} eligible for retry", saved, props.entries.len(), retryable)}
                    </p>
                </div>
                <IconButton
                    variant={ButtonVariant::CompactIconOutline}
                    label="Retry unsaved disk writes"
                    title="Retry unsaved disk writes without synthesizing again"
                    icon={IconData::LUCIDE_SAVE}
                    width="18px"
                    height="18px"
                    disabled={retryable == 0 || active.is_some()}
                    on_click={props.on_retry.clone()}
                />
            </div>
            <SearchField
                class={classes!("w-full", "rounded-lg", "border", "border-line", "bg-raised", "px-3", "min-h-10")}
                label="Search cached audio"
                placeholder="Search Hanzi, backend or cache identity"
                value={(*search).clone()}
                on_input={on_search}
            />
            if let Some(message) = &*error { <p role="alert" class="break-words text-sm text-ink">{message}</p> }
            if active.is_some() { <div class="flex items-center justify-between gap-2"><p role="status" class={Typography::Caption.class()}>{"Accessing original cached audio"}</p><IconButton variant={ButtonVariant::CompactIconOutline} label="Stop cached audio" title="Stop cached audio" icon={IconData::LUCIDE_SQUARE} width="18px" height="18px" on_click={stop}/></div> }
            if matching.is_empty() { <p class={Typography::Caption.class()}>{"No matching memory entries."}</p> }
            <div class="divide-y divide-line rounded-lg border border-line">
                {for matching.into_iter().map(|entry| {
                    let (label, icon, detail) = persistence(&entry.persistence);
                    let play = { let callback = on_action.clone(); let key = entry.key.clone(); Callback::from(move |_: MouseEvent| callback.emit((key.clone(), false))) };
                    let download = { let callback = on_action.clone(); let key = entry.key.clone(); Callback::from(move |_: MouseEvent| callback.emit((key.clone(), true))) };
                    html! {
                        <div key={entry.key.clone()} class="flex flex-wrap items-start gap-3 p-3" data-speech-cache-entry={entry.key.clone()}>
                            <div class="min-w-0 flex-1 space-y-1">
                                <div class="flex flex-wrap items-baseline gap-2">
                                    <span lang="zh-CN" class="break-words font-semibold text-lg">
                                        {&entry.text}
                                    </span>
                                    <span class={Typography::Caption.class()}>
                                        {format!("{} · {}", entry.backend, entry.duration_ms.map(duration_label).unwrap_or_else(|| "Duration unavailable".into()))}
                                    </span>
                                </div>
                                <div class="flex items-center gap-2 text-sm" title={detail.to_owned()}>
                                    <Icon data={icon} width="16px" height="16px"/>
                                    <span>
                                        {label}
                                    </span>
                                </div>
                                if entry.duration_outlier { <p role="status" class="flex items-center gap-1 text-sm text-ink"><Icon data={IconData::LUCIDE_ALERT_TRIANGLE} width="16px" height="16px"/>{"Abnormal duration for a short phrase. Inspect or export the recording."}</p> }
                                if matches!(&entry.persistence, PersistenceState::Failed(_) | PersistenceState::Disabled(_) | PersistenceState::Missing) { <p class="break-words text-xs text-muted">{detail}</p> }
                                if entry.persistence == PersistenceState::Persisted { <p class="break-all text-xs text-muted" title={entry.filename.clone()}>{&entry.filename}</p> }
                            </div>
                            <div class="flex items-center gap-1">
                                <IconButton
                                    variant={ButtonVariant::CompactIconOutline}
                                    label="Play cached WAV"
                                    title="Play the original cached recording"
                                    icon={IconData::LUCIDE_PLAY}
                                    width="18px"
                                    height="18px"
                                    disabled={active.is_some()}
                                    on_click={play}
                                />
                                <IconButton
                                    variant={ButtonVariant::CompactIconOutline}
                                    label="Export cached WAV"
                                    title="Export the original cached recording"
                                    icon={IconData::LUCIDE_DOWNLOAD}
                                    width="18px"
                                    height="18px"
                                    disabled={active.is_some()}
                                    on_click={download}
                                />
                            </div>
                        </div>
                    }
                })}
            </div>
            <p class={Typography::Caption.class()}>
                {"Showing the most recent memory entries, not the full disk archive. Playback and export never request new synthesis."}
            </p>
        </section>
    }
}
