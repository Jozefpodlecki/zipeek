use crate::settings::use_preference_value;
use crate::settings::use_preferences_service;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_application::preferences::EvidenceSubmission;
use zipeek_pedagogy::RecognitionPolicy;
use zipeek_ui::button::*;
use zipeek_ui::config::*;
use zipeek_ui::input::ConfigRangeField;

use zipeek_application::preferences::HanziAnimationSpeed;

#[function_component(ProgressionSettings)]
pub fn progression_settings() -> Html {
    let cap_preferences = use_preferences_service();
    let tolerance = use_preference_value(|preferences| preferences.matching_mistake_tolerance());
    let speed = use_preference_value(|preferences| preferences.hanzi_animation_speed);
    let error = use_state(|| None::<String>);
    let submission = use_preference_value(|preferences| preferences.evidence_submission);
    let set_submission = {
        let preferences = cap_preferences.clone();
        let submission = submission.clone();
        let error = error.clone();
        Callback::from(move |value| {
            let error = error.clone();
            let preferences = preferences.clone();
            let submission = submission.clone();
            spawn_local(async move {
                match preferences.set_evidence_submission(value).await {
                    Ok(()) => {
                        submission.set(preferences.read().evidence_submission);
                        error.set(None);
                    }
                    Err(message) => error.set(Some(message)),
                }
            });
        })
    };
    let policy = use_preference_value(|preferences| preferences.recognition_policy);
    let save_policy = {
        let preferences = cap_preferences.clone();
        let policy = policy.clone();
        let error = error.clone();
        Callback::from(move |value: RecognitionPolicy| {
            let error = error.clone();
            let policy = policy.clone();
            let preferences = preferences.clone();
            spawn_local(async move {
                match preferences.set_recognition_policy(value).await {
                    Ok(()) => {
                        policy.set(preferences.read().recognition_policy);
                        error.set(None);
                    }
                    Err(message) => error.set(Some(message)),
                }
            });
        })
    };
    let reset_policy = {
        let save_policy = save_policy.clone();
        Callback::from(move |_: MouseEvent| save_policy.emit(Default::default()))
    };
    let fast_policy = {
        let save_policy = save_policy.clone();
        Callback::from(move |_: MouseEvent| {
            save_policy.emit(RecognitionPolicy {
                required_days: 1,
                interval_hours: 0,
                daily_successes: 3,
                minimum_sessions: 1,
            })
        })
    };
    type PolicyField = (
        &'static str,
        &'static str,
        IconData,
        u16,
        u16,
        u16,
        fn(&mut RecognitionPolicy, u16),
    );
    let fields: [PolicyField; 4] = [
        (
            "days",
            "Qualifying days",
            IconData::LUCIDE_CLOCK,
            policy.required_days,
            1,
            365,
            |p, v| p.required_days = v,
        ),
        (
            "interval",
            "Interval (hours)",
            IconData::LUCIDE_CLOCK,
            policy.interval_hours,
            0,
            24,
            |p, v| p.interval_hours = v,
        ),
        (
            "successes",
            "Correct answers per day",
            IconData::LUCIDE_CHECK_CIRCLE,
            policy.daily_successes,
            1,
            1000,
            |p, v| p.daily_successes = v,
        ),
        (
            "sessions",
            "Minimum sessions per day",
            IconData::LUCIDE_REPEAT,
            policy.minimum_sessions,
            1,
            1000,
            |p, v| p.minimum_sessions = v,
        ),
    ];
    let set_tolerance = {
        let preferences = cap_preferences.clone();
        let tolerance = tolerance.clone();
        let error = error.clone();
        Callback::from(move |value: u8| {
            let error = error.clone();
            let preferences = preferences.clone();
            let tolerance = tolerance.clone();
            spawn_local(async move {
                match preferences.set_matching_mistake_tolerance(value).await {
                    Ok(()) => {
                        tolerance.set(preferences.read().matching_mistake_tolerance());
                        error.set(None);
                    }
                    Err(message) => error.set(Some(message)),
                }
            });
        })
    };
    let set_speed = {
        let preferences = cap_preferences.clone();
        let speed = speed.clone();
        let error = error.clone();
        Callback::from(move |value: HanziAnimationSpeed| {
            let error = error.clone();
            let preferences = preferences.clone();
            let speed = speed.clone();
            spawn_local(async move {
                match preferences.set_hanzi_animation_speed(value).await {
                    Ok(()) => {
                        speed.set(preferences.read().hanzi_animation_speed);
                        error.set(None);
                    }
                    Err(message) => error.set(Some(message)),
                }
            });
        })
    };
    html! {
        <div class="space-y-5">
            <section
                data-settings-assessment=""
                data-matching-mistake-tolerance=""
            >
                <ConfigSection
                    label="Matching mistake tolerance"
                    description="Allowed mistakes before a completed Matching round is partially correct. Applies to new sessions."
                >
                    <ConfigOptionGroup layout={ConfigLayout::Segments}>
                        {for [(0_u8, "Strict (0)"), (1, "1 mistake"), (2, "2 mistakes")].into_iter().map(|(value, label)| {
                            let set_tolerance = set_tolerance.clone();
                            let onclick = Callback::from(move |_: MouseEvent| set_tolerance.emit(value));
                            html! {
                                <Button
                                    key={value}
                                    pressed={(*tolerance == value).to_string()}
                                    on_click={onclick}
                                    class={classes!(CONFIG_CHOICE_CLASS, CONFIG_COMPACT_CLASS, "text-sm")}
                                >
                                    <>
                                        {label}
                                    </>
                                </Button>
                            }
                        })}
                    </ConfigOptionGroup>
                </ConfigSection>
            </section>
            <section
                data-settings-evidence-submission=""
                class="border-t border-line pt-4"
            >
                <ConfigSection
                    label="Learning evidence submission"
                    description="Fixed sessions only. Infinite sessions always submit completed rounds incrementally. Learning history must be enabled."
                >
                    <ConfigOptionGroup layout={ConfigLayout::Segments}>
                        {for [(EvidenceSubmission::OnCompletion, "On session completion"), (EvidenceSubmission::Incremental, "After each round")].into_iter().map(|(value, label)| {
                            let set_submission = set_submission.clone();
                            let onclick = Callback::from(move |_: MouseEvent| set_submission.emit(value));
                            html! {
                                <Button
                                    pressed={(*submission == value).to_string()}
                                    on_click={onclick}
                                    class={classes!(CONFIG_CHOICE_CLASS, CONFIG_COMPACT_CLASS, "text-sm")}
                                >
                                    <>
                                        {label}
                                    </>
                                </Button>
                            }
                        })}
                    </ConfigOptionGroup>
                </ConfigSection>
            </section>
            <section
                data-settings-recognition-policy=""
                class="border-t border-line pt-4"
            >
                <ConfigSection
                    label="Recognition policy"
                    description="Applies to new Practice sessions. Each item earns at most one qualifying success per completed session. Existing recognition awards are retained."
                >
                    <div class="grid grid-cols-1 gap-x-4 gap-y-2 md:grid-cols-2">
                        {for fields.into_iter().map(|(key, label, icon, value, min, max, update)| {
                            let save_policy = save_policy.clone();
                            let preferences = cap_preferences.clone();
                            let on_change = Callback::from(move |value: usize| {
                                if let Ok(value) = u16::try_from(value) {
                                    if (min..=max).contains(&value) {
                                        let mut next = preferences.read().recognition_policy;
                                        update(&mut next, value);
                                        save_policy.emit(next);
                                    }
                                }
                            });
                            html! {
                                <ConfigRangeField
                                    key={key}
                                    slider_id={format!("recognition-policy-{key}")}
                                    {label}
                                    {icon}
                                    value={usize::from(value)}
                                    min={usize::from(min)}
                                    max={usize::from(max)}
                                    step={1}
                                    {on_change}
                                    compact={true}
                                />
                            }
                        })}
                        <div class="flex items-center justify-end gap-1">
                            <IconButton
                                title="Use fast manual-test policy"
                                label="Use fast manual-test policy"
                                on_click={fast_policy}
                                variant={ButtonVariant::ModalSecondary}
                                icon={IconData::LUCIDE_ZAP}
                                width="18px"
                                height="18px"
                            />
                            <IconButton
                                title="Restore recognition defaults"
                                label="Restore recognition defaults"
                                on_click={reset_policy}
                                variant={ButtonVariant::ModalSecondary}
                                icon={IconData::LUCIDE_REFRESH_CW}
                                width="18px"
                                height="18px"
                            />
                        </div>
                    </div>
                </ConfigSection>
            </section>
            <section
                data-settings-hanzi-animation=""
                class="border-t border-line pt-4"
            >
                <ConfigSection
                    label="Stroke animation speed"
                    description="Controls Hanzi replay and visual guidance, not assessment accuracy."
                >
                    <ConfigOptionGroup layout={ConfigLayout::Segments}>
                        {for HanziAnimationSpeed::ALL.into_iter().map(|(value, label)| {
                            let set_speed = set_speed.clone();
                            let onclick = Callback::from(move |_: MouseEvent| set_speed.emit(value));
                            html! {
                                <Button
                                    key={value.key()}
                                    pressed={(*speed == value).to_string()}
                                    on_click={onclick}
                                    class={classes!(CONFIG_CHOICE_CLASS, CONFIG_COMPACT_CLASS, "text-sm")}
                                >
                                    <>
                                        {label}
                                    </>
                                </Button>
                            }
                        })}
                    </ConfigOptionGroup>
                </ConfigSection>
            </section>
            if let Some(message) = error.as_ref() { <p role="alert" class="text-sm text-ink">{message}</p> }
        </div>
    }
}
