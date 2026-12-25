use crate::app::StageEntrance;
use crate::platform::desktop::maintenance::ModelDownloads;
use crate::platform::service_hooks::use_is_desktop;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::maintenance::ModelSlot;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::typography::Typography;

use controller::{SpeechSettingsController, use_speech_settings_controller};

mod cache;
mod cache_entries;
mod controller;
mod diagnostics;
mod feedback;
mod playback;
mod provider;
mod recorded_audio;
mod state;
mod voices;

use cache::SpeechCache;
use diagnostics::SpeechDiagnostics;
use playback::SpeechPlayback;
use provider::SpeechProvider;
use recorded_audio::RecordedAudio;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SpeechTab {
    Provider,
    Models,
    Playback,
    RecordedAudio,
    Cache,
    Diagnostics,
}

#[function_component(SpeechSettings)]
pub fn speech_settings() -> Html {
    let cap_is_desktop = use_is_desktop();
    let tab = use_state(|| SpeechTab::Provider);
    let SpeechSettingsController {
        state,
        on_tts_test,
        on_stop_recording,
        on_stt_test,
        on_cancel,
    } = use_speech_settings_controller();
    html! {
        <section
            data-settings-speech=""
            class="min-w-0 space-y-4 rounded-2xl border border-line bg-surface p-4 sm:p-5"
        >
            <div class="space-y-2">
                <h2 class={Typography::Subheading.class()}>{"Speech"}</h2>
            </div>
            <nav
                class="flex flex-wrap gap-1 border-b border-line pb-2"
                aria-label="Speech sections"
            >
                {for [(SpeechTab::Provider, "Provider", IconData::LUCIDE_SERVER), (SpeechTab::Models, "Models", IconData::LUCIDE_FILE_BOX), (SpeechTab::Playback, "Playback", IconData::LUCIDE_VOLUME_2), (SpeechTab::RecordedAudio, "Recorded Audio", IconData::LUCIDE_FILE_AUDIO), (SpeechTab::Cache, "Cache", IconData::LUCIDE_DATABASE), (SpeechTab::Diagnostics, "Diagnostics", IconData::LUCIDE_INFO)].into_iter().filter(|(value, _, _)| *value != SpeechTab::Models || cap_is_desktop).map(|(value, label, icon)| {
                    let active = *tab == value;
                    let tab = tab.clone();
                    let onclick = Callback::from(move |_| tab.set(value));
                    html! { <Button on_click={onclick} disabled={!state.phase.is_idle()} pressed={active.to_string()} class={classes!("inline-flex", "items-center", "gap-2", "rounded-lg", "px-3", "py-2", "text-sm", "disabled:opacity-50", if active { "bg-accent-soft text-accent" } else { "text-muted hover:bg-raised" })} data={DataAttributes::default().with("data-speech-subtab", match value { SpeechTab::Provider => "provider", SpeechTab::Models => "models", SpeechTab::Playback => "playback", SpeechTab::RecordedAudio => "recorded-audio", SpeechTab::Cache => "cache", SpeechTab::Diagnostics => "diagnostics" })}><Icon data={icon} width="16px" height="16px"/>{label}</Button> }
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
                        playing={state.phase.playback_active()}
                        tts_feedback={state.tts_feedback.clone()}
                        on_cancel={on_cancel.clone()}
                        on_tts_test={on_tts_test.clone()}
                    />
                </StageEntrance>
            }
            if *tab == SpeechTab::RecordedAudio {
                <StageEntrance key="recorded-audio"><RecordedAudio /></StageEntrance>
            }
            if *tab == SpeechTab::Cache {
                <StageEntrance key="cache"><SpeechCache /></StageEntrance>
            }
            if *tab == SpeechTab::Diagnostics {
                <StageEntrance key="diagnostics">
                    <SpeechDiagnostics
                        phase={state.phase}
                        stt_feedback={state.stt_feedback.clone()}
                        on_cancel={on_cancel.clone()}
                        on_stop_recording={on_stop_recording.clone()}
                        on_stt_test={on_stt_test.clone()}
                    />
                </StageEntrance>
            }
        </section>
    }
}
