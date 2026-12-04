use crate::app::StageEntrance;
use crate::platform::desktop::maintenance::ModelDownloads;
use crate::platform::service_hooks::use_is_desktop;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::maintenance::ModelSlot;

use super::speech_controller::{SpeechSettingsController, use_speech_settings_controller};

mod diagnostics;
mod feedback;
mod playback;
mod provider;

use diagnostics::SpeechDiagnostics;
use playback::SpeechPlayback;
use provider::SpeechProvider;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SpeechTab {
    Provider,
    Models,
    Playback,
    Diagnostics,
}

#[function_component(SpeechSettings)]
pub fn speech_settings() -> Html {
    let cap_is_desktop = use_is_desktop();
    let tab = use_state(|| SpeechTab::Provider);
    let SpeechSettingsController {
        local,
        tts_feedback,
        stt_feedback,
        listening,
        recording_phase,
        microphone_level,
        playing,
        on_tts_test,
        on_stop_recording,
        on_stt_test,
        on_cancel,
    } = use_speech_settings_controller();
    html! {
        <section data-settings-speech="" class="rounded-2xl border border-line bg-surface p-5 space-y-4">
            <div class="space-y-2">
                <h2 class="text-xl font-semibold">{"Speech"}</h2>
            </div>
            <nav class="flex flex-wrap gap-1 border-b border-line pb-2" aria-label="Speech sections">
                {for [(SpeechTab::Provider, "Provider", IconData::LUCIDE_SERVER), (SpeechTab::Models, "Models", IconData::LUCIDE_FILE_BOX), (SpeechTab::Playback, "Playback", IconData::LUCIDE_VOLUME_2), (SpeechTab::Diagnostics, "Diagnostics", IconData::LUCIDE_INFO)].into_iter().filter(|(value, _, _)| *value != SpeechTab::Models || cap_is_desktop).map(|(value, label, icon)| {
                    let active = *tab == value;
                    let tab = tab.clone();
                    let onclick = Callback::from(move |_| tab.set(value));
                    html! { <button type="button" {onclick} disabled={*listening || *playing} data-speech-subtab={match value { SpeechTab::Provider => "provider", SpeechTab::Models => "models", SpeechTab::Playback => "playback", SpeechTab::Diagnostics => "diagnostics" }} aria-pressed={active.to_string()} class={classes!("inline-flex", "items-center", "gap-2", "rounded-lg", "px-3", "py-2", "text-sm", "disabled:opacity-50", if active { "bg-accent-soft text-accent" } else { "text-muted hover:bg-raised" })}><Icon data={icon} width="16px" height="16px"/>{label}</button> }
                })}
            </nav>
            if *tab == SpeechTab::Models { <StageEntrance key="models"><ModelDownloads slots={vec![ModelSlot::Tts, ModelSlot::Stt]} embedded={true}/></StageEntrance> }
            if *tab == SpeechTab::Provider {
                <StageEntrance key="provider">
                    <SpeechProvider />
                </StageEntrance>
            }
            if *tab == SpeechTab::Playback {
                <StageEntrance key="playback">
                    <SpeechPlayback
                        local={*local}
                        playing={*playing}
                        tts_feedback={(*tts_feedback).clone()}
                        on_cancel={on_cancel.clone()}
                        on_tts_test={on_tts_test.clone()}
                    />
                </StageEntrance>
            }
            if *tab == SpeechTab::Diagnostics {
                <StageEntrance key="diagnostics">
                    <SpeechDiagnostics
                        local={*local}
                        listening={*listening}
                        recording_phase={*recording_phase}
                        microphone_level={*microphone_level}
                        stt_feedback={(*stt_feedback).clone()}
                        on_stop_recording={on_stop_recording.clone()}
                        on_stt_test={on_stt_test.clone()}
                    />
                </StageEntrance>
            }
        </section>
    }
}
