use crate::shared::request_lifecycle::use_request_scope;
use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlInputElement, InputEvent, MouseEvent};
use yew::functional::{use_effect_with, use_mut_ref, use_state};
use yew::{Callback, Html, Properties, TargetCast, classes, function_component, html};
use yew_icons::IconData;
use zipeek_browser::local_speech::*;
use zipeek_ui::{
    attributes::DataAttributes,
    button::*,
    display::duration_label,
    feedback::LoadingState,
    input::SearchField,
    navigation::{PagePosition, Pagination},
    typography::Typography,
};

#[derive(Properties, PartialEq)]
pub struct CacheEntriesProps {
    pub entries: Vec<CacheEntry>,
    pub recovery_entries: u32,
    pub on_retry: Callback<MouseEvent>,
}

fn persistence(state: &PersistenceState) -> (&'static str, IconData, &str) {
    match state {
        PersistenceState::Pending => ("Pending", IconData::LUCIDE_CLOCK, "Disk write in progress"),
        PersistenceState::Persisted => ("Saved", IconData::LUCIDE_CHECK, "FLAC saved"),
        PersistenceState::Failed(reason) => {
            ("Write failed", IconData::LUCIDE_ALERT_TRIANGLE, reason)
        }
        PersistenceState::Disabled(reason) => ("Memory only", IconData::LUCIDE_INFO, reason),
        PersistenceState::Missing => (
            "Missing",
            IconData::LUCIDE_ALERT_TRIANGLE,
            "Disk copy was removed or evicted",
        ),
        PersistenceState::Recovery(reason) => ("WAV saved", IconData::LUCIDE_HARD_DRIVE, reason),
    }
}

#[function_component(CacheEntries)]
pub fn cache_entries(props: &CacheEntriesProps) -> Html {
    let search = use_state(String::new);
    let page_index = use_state(|| 0usize);
    let page = use_state(|| None::<CachePage>);
    let loading = use_state(|| true);
    let revision = use_state(|| 0u32);
    let active = use_state(|| None::<String>);
    let expanded = use_state(|| None::<String>);
    let error = use_state(|| None::<String>);
    let list_error = use_state(|| None::<String>);
    let playback = use_mut_ref(|| None::<SpeechPlayback>);
    let requests = use_request_scope();
    let list_requests = use_request_scope();
    {
        let playback = playback.clone();
        use_effect_with((), move |_| {
            move || {
                if let Some(current) = playback.borrow_mut().take() {
                    current.stop();
                }
            }
        });
    }
    {
        let page = page.clone();
        let loading = loading.clone();
        let list_error = list_error.clone();
        let requests = list_requests.clone();
        let dependencies = ((*search).clone(), *page_index, *revision);
        use_effect_with(dependencies, move |(query, index, _)| {
            let ticket = requests.begin();
            loading.set(true);
            list_error.set(None);
            let request = CachePageRequest {
                page: *index as u32,
                query: query.chars().take(160).collect(),
            };
            spawn_local(async move {
                let result = cache_page(request).await;
                if ticket.complete() {
                    loading.set(false);
                    match result {
                        Ok(result) => page.set(Some(result)),
                        Err(detail) => {
                            page.set(None);
                            list_error.set(Some(
                                detail
                                    .as_string()
                                    .unwrap_or_else(|| "Could not load cached recordings".into()),
                            ));
                        }
                    }
                }
            });
        });
    }
    let stop = {
        let active = active.clone();
        let playback = playback.clone();
        let requests = requests.clone();
        Callback::from(move |_: MouseEvent| {
            requests.invalidate();
            if let Some(handle) = playback.borrow_mut().take() {
                handle.stop();
            }
            active.set(None);
        })
    };
    let on_search = {
        let search = search.clone();
        let page_index = page_index.clone();
        let expanded = expanded.clone();
        let active = active.clone();
        let playback = playback.clone();
        let requests = requests.clone();
        Callback::from(move |event: InputEvent| {
            requests.invalidate();
            if let Some(handle) = playback.borrow_mut().take() {
                handle.stop();
            }
            active.set(None);
            expanded.set(None);
            page_index.set(0);
            search.set(
                event
                    .target_unchecked_into::<HtmlInputElement>()
                    .value()
                    .chars()
                    .take(160)
                    .collect(),
            );
        })
    };
    let on_action = {
        let active = active.clone();
        let error = error.clone();
        let playback = playback.clone();
        let requests = requests.clone();
        let revision = revision.clone();
        Callback::from(move |(key, download): (String, bool)| {
            let Some(ticket) = requests.try_begin() else {
                return;
            };
            active.set(Some(key.clone()));
            error.set(None);
            let active = active.clone();
            let error = error.clone();
            let playback = playback.clone();
            let revision = revision.clone();
            spawn_local(async move {
                let result = match cached_audio(&key).await {
                    Ok(wav) if ticket.is_current() && download => download_cached_audio(&key, &wav),
                    Ok(wav) if ticket.is_current() => {
                        play_recorded_wav(&wav, |handle| {
                            if ticket.is_current() {
                                *playback.borrow_mut() = Some(handle);
                            } else {
                                handle.stop();
                            }
                        })
                        .await
                    }
                    Ok(_) => return,
                    Err(error) => Err(error),
                };
                if ticket.complete() {
                    let _ = playback.borrow_mut().take();
                    active.set(None);
                    revision.set((*revision).wrapping_add(1));
                    if let Err(detail) = result {
                        error.set(Some(detail.as_string().unwrap_or_else(|| {
                            "Could not access cached audio; refresh and retry".into()
                        })));
                    }
                }
            });
        })
    };
    let on_page = {
        let page_index = page_index.clone();
        let expanded = expanded.clone();
        Callback::from(move |index| {
            expanded.set(None);
            page_index.set(index);
        })
    };
    let retryable = props.recovery_entries > 0
        || props.entries.iter().any(|entry| {
            matches!(
                &entry.persistence,
                PersistenceState::Failed(_)
                    | PersistenceState::Missing
                    | PersistenceState::Pending
                    | PersistenceState::Recovery(_)
            )
        });
    html! {
        <section
            class="space-y-2 border-t border-line pt-2"
            aria-label="Generated audio recordings"
            data-speech-cache-inspector=""
        >
            <div class="flex items-center gap-2">
                <SearchField
                    class={classes!("w-full", "min-w-0", "rounded-lg", "border", "border-line", "bg-raised", "px-3", "min-h-9")}
                    label="Search cached audio"
                    placeholder="Search cached audio"
                    value={(*search).clone()}
                    on_input={on_search}
                />
                <IconButton
                    variant={ButtonVariant::CompactIconOutline}
                    label="Retry unsaved audio and WAV recovery"
                    title="Retry unsaved audio and WAV recovery without synthesis"
                    icon={IconData::LUCIDE_SAVE}
                    width="18px"
                    height="18px"
                    disabled={!retryable || active.is_some()}
                    on_click={props.on_retry.clone()}
                />
            </div>
            if let Some(message) = &*error {
                <p
                    role="alert"
                    class="break-words text-sm text-ink"
                >{message}</p>
            }
            if let Some(message) = &*list_error {
                <p
                    role="alert"
                    class="break-words text-sm text-ink"
                >{message}</p>
            }
            if *loading {
                <LoadingState
                    label="Loading recordings"
                    inline={true}
                />
            } else if let Some(result) = &*page {
                if result.entries.is_empty() {
                    <p class={Typography::Caption.class()}>{"No matching recordings."}</p>
                } else {
                    <div class="divide-y divide-line rounded-lg border border-line">
                        {for result.entries.iter().map(|entry| {
                            let (label, icon, detail) = persistence(&entry.persistence);
                            let selected = expanded.as_deref() == Some(entry.key.as_str());
                            let playing = active.as_deref() == Some(entry.key.as_str());
                            let toggle = {
                                let key = entry.key.clone();
                                let expanded = expanded.clone();
                                Callback::from(move |_: MouseEvent| {
                                    expanded.set(if expanded.as_deref() == Some(key.as_str()) { None } else { Some(key.clone()) });
                                })
                            };
                            let play = if playing { stop.clone() } else {
                                let callback = on_action.clone();
                                let key = entry.key.clone();
                                Callback::from(move |_: MouseEvent| callback.emit((key.clone(), false)))
                            };
                            let download = {
                                let callback = on_action.clone();
                                let key = entry.key.clone();
                                Callback::from(move |_: MouseEvent| callback.emit((key.clone(), true)))
                            };
                            let title = format!("{label}: {detail}");
                            html! {
                                <div
                                    key={entry.key.clone()}
                                    data-speech-cache-entry={entry.key.clone()}
                                >
                                    <div class="flex min-w-0 items-center gap-2 px-2 py-1">
                                        <span
                                            class="min-w-0 flex-1 truncate text-sm font-medium"
                                            title={entry.text.clone()}
                                        >{&entry.text}</span>
                                        if let Some(duration) = entry.duration_ms {
                                            <span class="shrink-0 text-xs tabular-nums text-muted">{duration_label(duration)}</span>
                                        }
                                        <span class="shrink-0 text-xs text-muted">{&entry.backend}</span>
                                        <IconButton
                                            variant={ButtonVariant::CompactIconOutline}
                                            icon={icon}
                                            label={label}
                                            title={title}
                                            expanded={selected.to_string()}
                                            width="16px"
                                            height="16px"
                                            on_click={toggle}
                                        />
                                        <IconButton
                                            variant={ButtonVariant::CompactIconOutline}
                                            label={if playing {"Stop cached audio"} else {"Play cached audio"}}
                                            title={if playing {"Stop cached audio"} else {"Play cached audio"}}
                                            icon={if playing {IconData::LUCIDE_SQUARE} else {IconData::LUCIDE_PLAY}}
                                            width="16px"
                                            height="16px"
                                            disabled={active.is_some() && !playing}
                                            on_click={play}
                                        />
                                        <IconButton
                                            variant={ButtonVariant::CompactIconOutline}
                                            label="Download cached WAV"
                                            title="Download cached WAV"
                                            icon={IconData::LUCIDE_DOWNLOAD}
                                            width="16px"
                                            height="16px"
                                            disabled={active.is_some()}
                                            on_click={download}
                                        />
                                    </div>
                                    if selected {
                                        <div
                                            class="space-y-1 border-t border-line bg-raised px-2 py-1.5 text-xs text-muted"
                                            role="status"
                                        >
                                            <p class="break-words">{detail}</p>
                                            if entry.duration_outlier { <p>{"Abnormal short-phrase duration."}</p> }
                                            if matches!(&entry.persistence, PersistenceState::Persisted | PersistenceState::Recovery(_)) {
                                                <p class="break-all">{&entry.filename}</p>
                                            }
                                        </div>
                                    }
                                </div>
                            }
                        })}
                    </div>
                    <div class="flex items-center justify-between gap-2">
                        <span class={Typography::Caption.class()}>{format!("{} recordings", result.total)}</span>
                        <Pagination
                            position={PagePosition { index: result.page as usize, count: (result.total as usize).div_ceil(CACHE_PAGE_SIZE) }}
                            label="Cached audio pages"
                            class={classes!("flex", "items-center", "gap-1")}
                            button_class={classes!("p-1")}
                            on_change={on_page}
                            disabled={active.is_some()}
                            titles={true}
                            action_markers={true}
                            data={DataAttributes::default().with("data-speech-cache-pagination", "")}
                        />
                    </div>
                }
            }
        </section>
    }
}
