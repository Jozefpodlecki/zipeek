use crate::settings::{use_preferences, use_preferences_service};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_application::preferences::*;
use zipeek_plugin_web::practice::typography::ExerciseTypography;
use zipeek_ui::button::Button;
use zipeek_ui::config::NumberPicker;
use zipeek_ui::input::*;
use zipeek_ui::typography::Typography;

#[function_component(ExerciseSettings)]
pub fn exercise_settings() -> Html {
    let cap_preferences = use_preferences_service();
    let snapshot = use_preferences();
    let size = snapshot.exercise_hanzi_size;
    let spacing = snapshot.exercise_hanzi_spacing;
    let ambient = snapshot.ambient_practice_vocabulary;
    let retries = snapshot.generation_retries();
    let illustrations = snapshot.illustrations;
    let error = use_state(|| None::<String>);
    let auto_continue = snapshot.auto_continue_exercises;
    let continuation_delay = snapshot.auto_continue_delay_seconds.min(2);
    let toggle_auto_continue = {
        let preferences = cap_preferences.clone();
        let error = error.clone();
        Callback::from(move |value: bool| {
            let error = error.clone();
            let preferences = preferences.clone();
            spawn_local(async move {
                match preferences
                    .update(|settings| settings.auto_continue_exercises = value)
                    .await
                {
                    Ok(()) => {
                        error.set(None);
                    }
                    Err(message) => error.set(Some(message)),
                }
            });
        })
    };
    let choose_continuation_delay = {
        let preferences = cap_preferences.clone();
        let error = error.clone();
        Callback::from(move |value: u8| {
            let error = error.clone();
            let preferences = preferences.clone();
            spawn_local(async move {
                let value = value.min(2);
                match preferences
                    .update(|settings| settings.auto_continue_delay_seconds = value)
                    .await
                {
                    Ok(()) => {
                        error.set(None);
                    }
                    Err(message) => error.set(Some(message)),
                }
            });
        })
    };
    let choose = {
        let preferences = cap_preferences.clone();
        let error = error.clone();
        Callback::from(move |value: ExerciseHanziSize| {
            let error = error.clone();
            let preferences = preferences.clone();
            spawn_local(async move {
                match preferences
                    .update(|settings| settings.exercise_hanzi_size = value)
                    .await
                {
                    Ok(()) => {
                        error.set(None);
                    }
                    Err(message) => error.set(Some(message)),
                }
            });
        })
    };
    let choose_spacing = {
        let preferences = cap_preferences.clone();
        let error = error.clone();
        Callback::from(move |value: ExerciseHanziSpacing| {
            let error = error.clone();
            let preferences = preferences.clone();
            spawn_local(async move {
                match preferences
                    .update(|settings| settings.exercise_hanzi_spacing = value)
                    .await
                {
                    Ok(()) => {
                        error.set(None);
                    }
                    Err(message) => error.set(Some(message)),
                }
            });
        })
    };
    let toggle_ambient = {
        let preferences = cap_preferences.clone();
        let error = error.clone();
        Callback::from(move |value: bool| {
            let error = error.clone();
            let preferences = preferences.clone();
            spawn_local(async move {
                match preferences
                    .update(|settings| settings.ambient_practice_vocabulary = value)
                    .await
                {
                    Ok(()) => {
                        error.set(None);
                    }
                    Err(message) => {
                        error.set(Some(message));
                    }
                }
            });
        })
    };
    let choose_retries = {
        let preferences = cap_preferences.clone();
        let error = error.clone();
        Callback::from(move |value: u8| {
            let error = error.clone();
            let preferences = preferences.clone();
            spawn_local(async move {
                match preferences
                    .update(|settings| {
                        settings.ai_generation_retries = value.min(MAX_GENERATION_RETRIES)
                    })
                    .await
                {
                    Ok(()) => {
                        error.set(None);
                    }
                    Err(message) => error.set(Some(message)),
                }
            });
        })
    };
    enum IllustrationChange {
        Enabled(bool),
        Frequency(u8),
        Prefetch(bool),
    }
    let update_illustrations = {
        let preferences = cap_preferences.clone();
        let error = error.clone();
        Callback::from(move |change: IllustrationChange| {
            let error = error.clone();

            let preferences = preferences.clone();
            spawn_local(async move {
                match preferences
                    .update(|settings| match change {
                        IllustrationChange::Enabled(value) => {
                            settings.illustrations.enabled = value
                        }
                        IllustrationChange::Frequency(value) => {
                            settings.illustrations.frequency = value
                        }
                        IllustrationChange::Prefetch(value) => {
                            settings.illustrations.prefetch = value
                        }
                    })
                    .await
                {
                    Ok(()) => {
                        error.set(None);
                    }
                    Err(message) => error.set(Some(message)),
                }
            });
        })
    };
    let toggle_illustrations = {
        let update = update_illustrations.clone();
        Callback::from(move |checked: bool| {
            update.emit(IllustrationChange::Enabled(checked));
        })
    };
    let frequency = {
        let update = update_illustrations.clone();
        Callback::from(move |value: usize| {
            update.emit(IllustrationChange::Frequency(value.min(100) as u8))
        })
    };
    let prefetch = {
        let update = update_illustrations.clone();
        Callback::from(move |checked: bool| {
            update.emit(IllustrationChange::Prefetch(checked));
        })
    };
    let typography = ExerciseTypography {
        size: size,
        spacing: spacing,
    };
    html! {
        <section
            class="min-w-0 space-y-5 rounded-2xl border border-line bg-surface p-4 sm:p-6"
            data-settings-exercises=""
        >
            <h2 class={Typography::Subheading.class()}>
                {"Exercises"}
            </h2>
            <fieldset class="space-y-3"><legend class="font-semibold">{"Hanzi text size"}</legend>
                <div
                    data-settings-choice-grid=""
                    class="grid min-w-0 gap-2"
                >
                    {for ExerciseHanziSize::ALL.into_iter().map(|(value, label)| {
                        let choose = choose.clone();
                        let onclick = Callback::from(move |_: MouseEvent| choose.emit(value));
                        html! {
                            <Button
                                pressed={(size == value).to_string()}
                                on_click={onclick}
                                class={classes!("min-h-11", "min-w-0", "break-words", "rounded-lg", "border", "px-2", "py-3", if size == value {"border-accent bg-accent-soft"} else {"border-line bg-raised"})}
                            >
                                <>
                                    {label}
                                </>
                            </Button>
                        }
                    })}
                </div>
            </fieldset>
            <fieldset class="space-y-3"><legend class="font-semibold">{"Hanzi character spacing"}</legend>
                <div
                    data-settings-choice-grid=""
                    class="grid min-w-0 gap-2"
                >
                    {for ExerciseHanziSpacing::ALL.into_iter().map(|(value, label)| {
                        let choose = choose_spacing.clone();
                        let onclick = Callback::from(move |_: MouseEvent| choose.emit(value));
                        html! {
                            <Button
                                pressed={(spacing == value).to_string()}
                                on_click={onclick}
                                class={classes!("min-h-11", "min-w-0", "break-words", "rounded-lg", "border", "px-2", "py-3", if spacing == value {"border-accent bg-accent-soft"} else {"border-line bg-raised"})}
                            >
                                <>
                                    {label}
                                </>
                            </Button>
                        }
                    })}
                </div>
            </fieldset>
            <div class="space-y-2 rounded-xl border border-line p-5 text-center">
                <p
                    lang="zh-Hans"
                    class={typography.prompt()}
                >
                    {"我正在学习中文。"}
                </p>
                <p class={Typography::BodyMuted.class()}>
                    {"wǒ zhèngzài xuéxí zhōngwén"}
                </p>
                <div class="flex flex-wrap justify-center gap-2">
                    {for ["我", "正在", "学习", "中文"].into_iter().map(|word| html! { <span lang="zh-Hans" class={classes!(typography.tile(), "rounded-lg", "border", "border-line", "bg-raised", "px-3", "py-2")}>{word}</span> })}
                </div>
            </div>
            <label class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2 text-sm">
                <span>
                    {"Ambient Hanzi during Practice"}
                </span>
                <Checkbox
                    state={CheckState::from(ambient)}
                    on_change={toggle_ambient}
                />
            </label>
            <label class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2 text-sm">
                <span>{"Automatically continue completed exercises"}</span>
                <Checkbox
                    state={CheckState::from(auto_continue)}
                    on_change={toggle_auto_continue}
                />
            </label>
            if auto_continue {
                <NumberPicker
                    label="Continuation delay (seconds)"
                    description="Matching and correct Multiple Choice answers advance automatically. Other exercises retain manual review."
                    min={0}
                    max={2}
                    selected={continuation_delay}
                    on_change={choose_continuation_delay}
                    marker={Some("data-auto-continue-delay")}
                />
            }
            <NumberPicker
                label="AI generation retries"
                description="Retry invalid generated content before showing an error. Zero disables retries."
                min={0}
                max={MAX_GENERATION_RETRIES}
                selected={retries}
                on_change={choose_retries}
                marker={Some("data-ai-generation-retries")}
            />
            <fieldset
                class="space-y-3 border-t border-line pt-3"
                data-contextual-illustration-settings=""
            >
                <legend class="font-semibold">
                    {"Contextual illustrations"}
                </legend>
                <label class="flex items-center justify-between gap-3 text-sm">
                    <span>
                        {"AI illustrations in Sentence Translation"}
                    </span>
                    <Checkbox
                        state={CheckState::from(illustrations.enabled)}
                        on_change={toggle_illustrations}
                    />
                </label>
                <p class={Typography::BodyMuted.class()}>
                    {"Enable only if the image service has sufficient independent resources for concurrent AI and speech. Running image jobs cannot be preempted. Saved personal sentences are not sent for illustration."}
                </p>
                if illustrations.enabled {
                    <ConfigRangeField
                        label="Illustration frequency (%)"
                        icon={IconData::LUCIDE_IMAGE}
                        min={0}
                        max={100}
                        step={5}
                        value={usize::from(illustrations.frequency())}
                        on_change={frequency}
                        slider_id="contextual-illustration-frequency"
                    />
                    <label class="flex items-center justify-between gap-3 text-sm">
                        <span>
                            {"Prepare next illustration"}
                        </span>
                        <Checkbox
                            state={CheckState::from(illustrations.prefetch)}
                            on_change={prefetch}
                        />
                    </label>
                }
            </fieldset>
            if let Some(message) = error.as_ref() { <p role="alert">{message}</p> }
        </section>
    }
}
