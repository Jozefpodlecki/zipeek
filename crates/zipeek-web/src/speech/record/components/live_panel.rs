use zipeek_plugin_web::speech::*;
use zipeek_plugin_web::contexts::speech::use_speech_service;
use std::{cell::Cell, rc::Rc};
use web_sys::console::error_1;
use zipeek_application::speech::SpeechOperation;
use zipeek_browser::audio::WaveformPeaks;
use zipeek_ui::button::*;
use zipeek_ui::typography::Typography;

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_browser::local_speech::live::*;

#[derive(Clone, PartialEq, Eq)]
enum LivePhase {
    Idle,
    Connecting,
    Listening,
    Finishing,
    Completed,
    Failed(String),
}

#[function_component(LivePanel)]
pub fn live_panel() -> Html {
    let speech = use_speech_service();
    let phase = use_state(|| LivePhase::Idle);
    let transcript = use_state(String::new);
    let waveform = use_state(WaveformPeaks::default);
    let session = use_mut_ref(|| None::<LiveConnection>);
    let generation = use_mut_ref(|| 0_u64);
    let mounted = use_mut_ref(|| true);
    {
        let session = session.clone();
        let generation = generation.clone();
        let mounted = mounted.clone();
        use_effect_with((), move |_| {
            *mounted.borrow_mut() = true;
            move || {
                *mounted.borrow_mut() = false;
                *generation.borrow_mut() += 1;
                session.borrow_mut().take();
            }
        });
    }
    let on_start = {
        let speech = speech.clone();
        let phase = phase.clone();
        let transcript = transcript.clone();
        let waveform = waveform.clone();
        let session = session.clone();
        let generation = generation.clone();
        let mounted = mounted.clone();
        Callback::from(move |_: MouseEvent| {
            if matches!(
                *phase,
                LivePhase::Connecting | LivePhase::Listening | LivePhase::Finishing
            ) {
                return;
            }
            session.borrow_mut().take();
            transcript.set(String::new());
            waveform.set(WaveformPeaks::default());
            phase.set(LivePhase::Connecting);
            *generation.borrow_mut() += 1;
            let request = *generation.borrow();
            let generation = generation.clone();
            let mounted = mounted.clone();
            let phase = phase.clone();
            let transcript = transcript.clone();
            let waveform = waveform.clone();
            let session = session.clone();
            let speech = speech.clone();
            spawn_local(async move {
                if let Err(error) = speech
                    .stt_provider(SpeechOperation::LiveTranscription)
                    .await
                {
                    if *mounted.borrow() && *generation.borrow() == request {
                        phase.set(LivePhase::Failed(error.to_string()));
                    }
                    return;
                }
                if !*mounted.borrow() || *generation.borrow() != request {
                    return;
                }
                let event_generation = generation.clone();
                let event_mounted = mounted.clone();
                let event_phase = phase.clone();
                let event_transcript = transcript.clone();
                let event_waveform = waveform.clone();
                let finished = Rc::new(Cell::new(false));
                let ready = Rc::new(Cell::new(false));
                let event_finished = finished.clone();
                let event_ready = ready.clone();
                let event_session = Rc::downgrade(&session);
                let on_event: Rc<dyn Fn(LiveEvent)> = Rc::new(move |event| {
                    if event_finished.get()
                        || !*event_mounted.borrow()
                        || *event_generation.borrow() != request
                    {
                        return;
                    }
                    match event {
                        LiveEvent::Connected => {}
                        LiveEvent::Waveform(peaks) => {
                            event_waveform.set(WaveformPeaks::from_levels(&peaks));
                        }
                        LiveEvent::Ready => {
                            if !event_ready.replace(true)
                                && event_session
                                    .upgrade()
                                    .is_some_and(|session| session.borrow().is_some())
                            {
                                event_phase.set(LivePhase::Listening);
                            }
                        }
                        LiveEvent::Partial(text) => event_transcript.set(text),
                        LiveEvent::Final(text) => {
                            event_finished.set(true);
                            event_transcript.set(text);
                            event_phase.set(LivePhase::Completed);
                        }
                        LiveEvent::Error(message) => {
                            event_finished.set(true);
                            event_phase.set(LivePhase::Failed(message));
                        }
                        LiveEvent::Closed => {
                            event_finished.set(true);
                            event_phase.set(LivePhase::Failed("Live session disconnected".into()));
                        }
                    }
                    if event_finished.get() {
                        let session = event_session.clone();
                        let generation = event_generation.clone();
                        spawn_local(async move {
                            if *generation.borrow() == request {
                                if let Some(session) = session.upgrade() {
                                    session.borrow_mut().take();
                                }
                            }
                        });
                    }
                });
                match LiveConnection::connect(on_event).await {
                    Ok(connection)
                        if *mounted.borrow()
                            && *generation.borrow() == request
                            && !finished.get() =>
                    {
                        session.borrow_mut().replace(connection);
                        if ready.get() {
                            phase.set(LivePhase::Listening);
                        }
                    }
                    Ok(_) => {}
                    Err(error)
                        if *mounted.borrow()
                            && *generation.borrow() == request
                            && !finished.get() =>
                    {
                        error_1(&error);
                        phase.set(LivePhase::Failed(
                            "Could not start microphone streaming".into(),
                        ));
                    }
                    Err(_) => {}
                }
            });
        })
    };
    let on_finish = {
        let session = session.clone();
        let phase = phase.clone();
        let generation = generation.clone();
        Callback::from(move |_: MouseEvent| {
            if *phase != LivePhase::Listening {
                return;
            }
            let result = session.borrow().as_ref().map(LiveConnection::finish);
            match result {
                Some(Ok(())) => phase.set(LivePhase::Finishing),
                _ => {
                    *generation.borrow_mut() += 1;
                    session.borrow_mut().take();
                    phase.set(LivePhase::Failed(
                        "Could not finish the live recording".into(),
                    ));
                }
            }
        })
    };
    let on_cancel = {
        let session = session.clone();
        let generation = generation.clone();
        let transcript = transcript.clone();
        let waveform = waveform.clone();
        let phase = phase.clone();
        Callback::from(move |_: MouseEvent| {
            *generation.borrow_mut() += 1;
            session.borrow_mut().take();
            transcript.set(String::new());
            waveform.set(WaveformPeaks::default());
            phase.set(LivePhase::Idle);
        })
    };
    html! {
        <section
            data-record-live=""
            class="rounded-2xl border border-line bg-surface p-5 shadow-sm space-y-4"
            aria-label="Experimental live recognition"
        >
            <div class="flex items-center justify-between gap-2">
                <h2 class={Typography::SectionTitle.class()}>{"Live recognition"}</h2>
                <span class="rounded-lg border border-line px-2 py-1 text-xs text-muted">{"Experimental · Qwen snapshots"}</span>
            </div>
            <div
                class="min-h-24 rounded-xl border border-line bg-raised p-4"
                aria-live="polite"
                aria-atomic="false"
            >
                if !transcript.is_empty() {
                    <p class="text-xl leading-relaxed text-ink">{(*transcript).clone()}</p>
                } else if matches!(*phase, LivePhase::Connecting | LivePhase::Listening | LivePhase::Finishing) {
                    <p class={Typography::BodyMuted.class()}>{"Waiting for speech..."}</p>
                }
            </div>
            if !waveform.as_slice().is_empty() && matches!(&*phase, LivePhase::Listening | LivePhase::Finishing) {
                <div
                    role="img"
                    aria-label="Live microphone sound levels"
                >
                    <AudioWaveform
                        peaks={(*waveform).clone()}
                        activity={WaveformActivity::Active}
                    />
                </div>
            }
            <div class="flex flex-wrap items-center gap-3">
                if matches!(*phase, LivePhase::Idle | LivePhase::Completed | LivePhase::Failed(_)) {
                    <IconButton
                        on_click={on_start}
                        label="Start live recognition"
                        class="inline-flex h-11 w-11 items-center justify-center rounded-xl bg-brand-action text-white"
                        icon={IconData::LUCIDE_MIC}
                        width="20px"
                        height="20px"
                    />
                }
                if *phase == LivePhase::Listening {
                    <IconButton
                        on_click={on_finish}
                        label="Finish live recognition"
                        title="Finish"
                        class="inline-flex h-11 w-11 items-center justify-center rounded-xl bg-brand-action text-white"
                        icon={IconData::LUCIDE_SQUARE}
                        width="18px"
                        height="18px"
                    />
                }
                if matches!(*phase, LivePhase::Connecting | LivePhase::Listening | LivePhase::Finishing) {
                    <Button
                        on_click={on_cancel}
                        variant={ButtonVariant::SmallOutline}
                    >{"Cancel"}</Button>
                }
                if *phase == LivePhase::Connecting { <span role="status" class={Typography::BodyMuted.class()}>{"Connecting..."}</span> }
                if *phase == LivePhase::Listening { <span role="status" class={Typography::BodyMuted.class()}>{"Streaming microphone"}</span> }
                if *phase == LivePhase::Finishing { <span role="status" class={Typography::BodyMuted.class()}>{"Finalizing..."}</span> }
                if let LivePhase::Failed(error) = &*phase { <span role="alert" class="text-sm text-danger">{error.clone()}</span> }
            </div>
        </section>
    }
}
