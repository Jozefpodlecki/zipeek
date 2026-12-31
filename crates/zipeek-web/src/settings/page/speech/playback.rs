use super::controller::VOICE_SAMPLE;
use super::feedback::*;
use super::voices::LocalVoiceSettings;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_application::speech::PronunciationSource;
use zipeek_services::speech::SpeechError;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct SpeechPlaybackProps {
    pub playing: bool,
    pub tts_feedback: Option<Result<Option<PronunciationSource>, SpeechError>>,
    pub on_cancel: Callback<MouseEvent>,
    pub on_tts_test: Callback<MouseEvent>,
}

#[function_component(SpeechPlayback)]
pub fn speech_playback(props: &SpeechPlaybackProps) -> Html {
    html! {
        <>
        <LocalVoiceSettings />
        <div class="flex min-w-0 flex-col gap-4 rounded-xl border border-line p-4 sm:p-5">
            <p class={Typography::BodyMuted.class()}>
                {"Pronunciation uses your preferred provider when it is available."}
            </p>
            <h3 class={Typography::Heading.class()}>
                {"Listen to a phrase"}
            </h3>
            <p
                class="text-lg font-medium"
                lang="zh-CN"
            >
                {VOICE_SAMPLE}
            </p>
            <div class="mt-auto flex items-center gap-3">
                <IconButton
                    title={if props.playing {"Stop"} else {"Play sample"}}
                    label={if props.playing {"Stop"} else {"Play sample"}}
                    on_click={if props.playing {props.on_cancel.clone()} else {props.on_tts_test.clone()}}
                    class="inline-flex size-10 items-center justify-center gap-2 rounded-lg bg-brand-action font-semibold text-white transition-colors hover:brightness-110 disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent motion-reduce:transition-none"
                    data={DataAttributes::default().with("data-speech-test-tts", "")}
                    icon={if props.playing {IconData::LUCIDE_SQUARE} else {IconData::LUCIDE_VOLUME_2}}
                    width="18px"
                    height="18px"
                />
                if props.playing { {speech_activity()} }
            </div>
            <div
                data-speech-tts-status=""
                class="min-h-5"
                aria-live="polite"
            >
                if let Some(Err(error)) = &props.tts_feedback {
                    {speech_error(error)}
                } else if let Some(Ok(Some(source))) = &props.tts_feedback {
                    <p
                        data-speech-actual-source={source.as_str()}
                        class={Typography::BodyMuted.class()}
                    >
                        {match source {
                            PronunciationSource::Browser => "Played using browser synthesis.",
                            PronunciationSource::Local => "Played using the connected speech service.",
                            PronunciationSource::Recorded => "Played using recorded Mandarin audio.",
                        }}
                    </p>
                }
            </div>
        </div>
        </>
    }
}
