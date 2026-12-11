#[path = "../../zipeek-application/src/speech/provider.rs"]
mod provider;

use provider::{
    NoSpeechProvider, SpeechAvailability, SpeechOperation, SpeechProvider, SttProvider, TtsProvider,
};

#[test]
fn independent_provider_preferences_round_trip() {
    let tts = TtsProvider::Local;
    let stt = SttProvider::Browser;
    let saved = serde_json::to_string(&(tts, stt)).unwrap();
    assert_eq!(
        serde_json::from_str::<(TtsProvider, SttProvider)>(&saved).unwrap(),
        (tts, stt)
    );
    assert_eq!(tts.fallback_order()[0], TtsProvider::Local);
    assert_eq!(SpeechProvider::from(stt), SpeechProvider::Browser);
}

#[test]
fn provider_selection_covers_preferences_availability_and_operational_capability() {
    for operation in [
        SpeechOperation::Playback,
        SpeechOperation::Microphone,
        SpeechOperation::Waveform,
        SpeechOperation::RecordedAudio,
        SpeechOperation::LiveTranscription,
    ] {
        for preferred in [SpeechProvider::Browser, SpeechProvider::Local] {
            for browser in [false, true] {
                for local in [false, true] {
                    let availability = SpeechAvailability { browser, local };
                    let selected = operation.select(preferred, availability);
                    let browser_usable = browser
                        && matches!(
                            operation,
                            SpeechOperation::Playback | SpeechOperation::Microphone
                        );
                    let expected = match preferred {
                        SpeechProvider::Browser if browser_usable => Ok(SpeechProvider::Browser),
                        SpeechProvider::Local if local => Ok(SpeechProvider::Local),
                        _ if browser_usable => Ok(SpeechProvider::Browser),
                        _ if local => Ok(SpeechProvider::Local),
                        _ => Err(NoSpeechProvider(operation)),
                    };
                    assert_eq!(
                        selected, expected,
                        "{operation:?}, {preferred:?}, {availability:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn capability_fallback_does_not_change_preferences_and_errors_name_the_operation() {
    let preferred = TtsProvider::Browser;
    let available = SpeechAvailability {
        browser: true,
        local: true,
    };
    assert_eq!(
        SpeechOperation::Waveform.select(SpeechProvider::Browser, available),
        Ok(SpeechProvider::Local)
    );
    assert_eq!(preferred, TtsProvider::Browser);
    let error = SpeechOperation::RecordedAudio
        .select(SttProvider::Local.into(), SpeechAvailability::default())
        .unwrap_err();
    assert!(error.to_string().contains("recorded-audio transcription"));
    assert_eq!(TtsProvider::default(), TtsProvider::Automatic);
    assert_eq!(SttProvider::default(), SttProvider::Browser);
}

#[test]
fn pronunciation_preferences_have_explicit_fallback_order() {
    use TtsProvider::{Automatic, Browser, Local, Recorded};
    assert_eq!(Automatic.fallback_order(), [Local, Recorded, Browser]);
    assert_eq!(Browser.fallback_order(), [Browser, Recorded, Local]);
    assert_eq!(Local.fallback_order(), [Local, Recorded, Browser]);
    assert_eq!(Recorded.fallback_order(), [Recorded, Local, Browser]);
    assert_eq!(serde_json::to_string(&Recorded).unwrap(), "\"recorded\"");
    assert_eq!(
        serde_json::from_str::<TtsProvider>("\"recorded\"").unwrap(),
        Recorded
    );
}
