use crate::settings::{use_preference_value, use_preferences_service};
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_browser::{audio::AudioService, local_speech};
use zipeek_ui::button::*;
use zipeek_ui::input::{SelectField, SelectOption, TextField};

#[function_component(LocalVoiceSettings)]
pub fn local_voice_settings() -> Html {
    let capabilities = use_state(|| None::<Result<local_speech::LocalSpeechCapabilities, String>>);
    let feedback = use_state(String::new);
    let text = use_state(|| "你好，今天天气很好。".to_owned());
    let loading = use_state(|| true);
    let busy = use_state(|| false);
    let player = use_mut_ref(|| Rc::new(AudioService::default()));
    let refresh = {
        let capabilities = capabilities.clone();
        let loading = loading.clone();
        Callback::from(move |_: MouseEvent| {
            loading.set(true);
            let loading = loading.clone();
            let capabilities = capabilities.clone();
            spawn_local(async move {
                capabilities.set(Some(
                    local_speech::service_capabilities()
                        .await
                        .map_err(|e| format!("{e:?}")),
                ));
                loading.set(false);
            });
        })
    };
    {
        let capabilities = capabilities.clone();
        let loading = loading.clone();
        use_effect_with((), move |_| {
            spawn_local(async move {
                capabilities.set(Some(
                    local_speech::service_capabilities()
                        .await
                        .map_err(|e| format!("{e:?}")),
                ));
                loading.set(false);
            });
        });
    }
    let preferences = use_preferences_service();
    let pronunciation = use_preference_value(|preferences| {
        preferences.pronunciation_voice.clone().unwrap_or_default()
    });
    let expressive = use_preference_value(|preferences| {
        preferences.expressive_voice.clone().unwrap_or_default()
    });
    let test = {
        let feedback = feedback.clone();
        let busy = busy.clone();
        let player = player.clone();
        let text = text.clone();
        Callback::from(move |expressive: bool| {
            let feedback = feedback.clone();
            let busy = busy.clone();
            let player = player.borrow().clone();
            let text = (*text).clone();
            busy.set(true);
            feedback.set("Generating fresh speech…".into());
            spawn_local(async move {
                let start = js_sys::Date::now();
                let result = if expressive {
                    local_speech::synthesize_expressive_test(&text).await
                } else {
                    local_speech::synthesize_test(&text).await
                };
                match result {
                    Ok(wav) => {
                        feedback.set(format!(
                            "Fresh inference · {:.0} ms · {} bytes",
                            js_sys::Date::now() - start,
                            wav.size()
                        ));
                        if let Err(error) = player.play(&wav, || {}).await {
                            feedback.set(format!("Playback failed: {error:?}"));
                        }
                    }
                    Err(error) => feedback.set(format!("Synthesis failed: {error:?}")),
                }
                busy.set(false);
            });
        })
    };
    let options = match &*capabilities {
        Some(Ok(value)) => value
            .diagnostics
            .get("tts_supported_speaker_keys")
            .map(|keys| {
                let mut options = vec![SelectOption::new("", "Service default")];
                if !keys.is_empty() {
                    if keys
                        .split(',')
                        .any(|key| matches!(key, "vivian" | "serena"))
                    {
                        options.push(SelectOption::new(
                            "random",
                            "Random voice (Vivian / Serena)",
                        ));
                    }
                    if !keys.is_empty() {
                        options.push(SelectOption::new(
                            "random_all",
                            "Random voice (all available)",
                        ));
                    }
                    let speakers = ["vivian", "serena", "uncle_fu", "dylan", "eric"];
                    let supported =
                        speakers
                            .iter()
                            .enumerate()
                            .fold(0_u8, |mask, (index, speaker)| {
                                if keys.split(',').any(|key| key == *speaker) {
                                    mask | (1 << index)
                                } else {
                                    mask
                                }
                            });
                    for mask in 1_u8..=31 {
                        if mask.count_ones() < 2
                            || mask == 3
                            || mask == supported
                            || mask & supported != mask
                        {
                            continue;
                        }
                        let names = speakers
                            .iter()
                            .enumerate()
                            .filter(|(index, _)| mask & (1_u8 << *index) != 0)
                            .map(|(_, name)| *name)
                            .collect::<Vec<_>>()
                            .join(" / ");
                        options.push(SelectOption::new(
                            format!("random_{mask}"),
                            format!("Random: {names}"),
                        ));
                    }
                }
                options.extend(
                    keys.split(',')
                        .filter(|key| !key.is_empty())
                        .map(|key| SelectOption::new(key, key)),
                );
                options
            })
            .unwrap_or_default(),
        _ => {
            let mut options = vec![SelectOption::new("", "Service default")];
            for key in [pronunciation.as_str(), expressive.as_str()] {
                if !key.is_empty() && !options.iter().any(|option| option.value.as_ref() == key) {
                    options.push(SelectOption::new(key, key));
                }
            }
            options
        }
    };
    let change_voice = |expressive: bool, state: UseStateHandle<String>| {
        let feedback = feedback.clone();
        let preferences = preferences.clone();
        Callback::from(move |value: AttrValue| {
            let feedback = feedback.clone();
            let preferences = preferences.clone();
            let state = state.clone();
            spawn_local(async move {
                let voice = (!value.is_empty()).then(|| value.to_string());
                match preferences
                    .update(|preferences| {
                        if expressive {
                            preferences.expressive_voice = voice;
                        } else {
                            preferences.pronunciation_voice = voice;
                        }
                    })
                    .await
                {
                    Ok(()) => {
                        let saved = preferences.read();
                        state.set(
                            if expressive {
                                saved.expressive_voice
                            } else {
                                saved.pronunciation_voice
                            }
                            .unwrap_or_default(),
                        );
                        feedback.set("Voice preference saved for new requests.".into());
                    }
                    Err(error) => feedback.set(format!("Could not save voice: {error}")),
                }
            });
        })
    };
    let available = matches!(&*capabilities, Some(Ok(value)) if value.diagnostics.contains_key("tts_supported_speaker_keys"));
    let pronunciation_valid = options
        .iter()
        .any(|option| option.value.as_ref() == pronunciation.as_str());
    let expressive_valid = options
        .iter()
        .any(|option| option.value.as_ref() == expressive.as_str());
    let test_pronunciation = {
        let test = test.clone();
        Callback::from(move |_: MouseEvent| test.emit(false))
    };
    let test_expressive = Callback::from(move |_: MouseEvent| test.emit(true));
    html! {
        <div class="flex min-w-0 flex-col gap-3 rounded-xl border border-line p-4">
            <div class="flex items-center justify-between gap-3">
                <h3 class="flex items-center gap-2 font-semibold"><Icon data={IconData::LUCIDE_VOLUME_2} />{"Local speech voices"}</h3>
                <IconButton
                    icon={IconData::LUCIDE_REFRESH_CW}
                    label="Refresh available voices"
                    title="Refresh available voices"
                    variant={ButtonVariant::CompactIconOutline}
                    on_click={refresh}
                    disabled={*loading || *busy}
                />
            </div>
            if *loading { <p class="text-muted text-sm">{"Loading available voices…"}</p> }
            if let Some(Err(error)) = &*capabilities { <p role="alert" class="text-sm text-muted">{error}</p> }
            <p class="text-sm text-muted">{"Voice preferences apply to new synthesis requests without restarting the service."}</p>
            <p class="text-sm font-medium">{"Pronunciation voice"}</p>
            <SelectField
                label="Pronunciation voice"
                options={options.clone()}
                value={AttrValue::from((*pronunciation).clone())}
                on_change={change_voice(false, pronunciation.clone())}
                disabled={*loading || *busy || !available}
                invalid={available && !pronunciation_valid}
            />
            <p class="text-sm font-medium">{"Expressive voice"}</p>
            <SelectField
                label="Expressive voice"
                options={options.clone()}
                value={AttrValue::from((*expressive).clone())}
                on_change={change_voice(true, expressive.clone())}
                disabled={*loading || *busy || !available}
                invalid={available && !expressive_valid}
            />
            if available && (!pronunciation_valid || !expressive_valid) {
                <p role="alert">{"A saved voice is not supported by the reported model. Choose another voice or the service default."}</p>
            }
            <label
                class="text-sm font-medium"
                for="speech-voice-test-text"
            >{"Test text"}</label>
            <TextField
                id="speech-voice-test-text"
                label="Test text"
                value={AttrValue::from((*text).clone())}
                on_input={{let text = text.clone(); Callback::from(move |event: InputEvent| text.set(event.target_unchecked_into::<web_sys::HtmlInputElement>().value()))}}
                disabled={*busy}
            />
            <Button
                on_click={test_pronunciation}
                disabled={*loading || *busy || !available || !pronunciation_valid || text.trim().is_empty()}
                variant={ButtonVariant::CompactSecondary}
                class="flex items-center justify-center gap-2"
            ><Icon data={IconData::LUCIDE_VOLUME_2} />{"Test pronunciation (bypass cache)"}</Button>
            <Button
                on_click={test_expressive}
                disabled={*loading || *busy || !available || !expressive_valid || text.trim().is_empty()}
                variant={ButtonVariant::CompactSecondary}
                class="flex items-center justify-center gap-2"
            ><Icon data={IconData::LUCIDE_VOLUME_2} />{"Test expressive (bypass cache)"}</Button>
            <p aria-live="polite">{&*feedback}</p>
        </div>
    }
}
