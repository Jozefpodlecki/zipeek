use crate::platform::browser::use_browser_window;
use web_sys::Element;

use animato::{Easing, Tween, Update};
use gloo::timers::callback::Interval;
use yew::prelude::*;

use crate::appearance::Preset;
use crate::appearance::use_appearance;

fn creature_for(preset: Preset) -> (&'static str, &'static str) {
    match preset {
        Preset::Lavender => ("dragon", "dragon.webp"),
        Preset::Jade => ("qilin", "qilin.webp"),
        Preset::Sunset => ("phoenix", "phoenix.webp"),
        Preset::Midnight => ("white-tiger", "white-tiger.webp"),
        Preset::Ink => ("crane", "crane.webp"),
        Preset::Maple => ("deer", "deer.webp"),
    }
}

fn creature_asset_path(preset: Preset, hosted: bool) -> String {
    let (_, file) = creature_for(preset);
    let prefix = if hosted { "/zipeek" } else { "" };
    format!("{prefix}/practice/{file}")
}

#[derive(Properties, PartialEq)]
pub struct CreatureProgressProps {
    pub completed: usize,
    pub total: usize,
    pub endless: bool,
}

fn illumination_position(progress: f32) -> f32 {
    if progress <= 0.0 {
        -6.0
    } else if progress >= 100.0 {
        106.0
    } else {
        progress
    }
}

fn completed_percent(completed: usize, total: usize, endless: bool) -> f32 {
    if endless || total == 0 {
        0.0
    } else {
        (completed.min(total) as f32 / total as f32) * 100.0
    }
}

fn endless_illumination(completed: usize) -> u8 {
    match completed {
        0 => 0,
        1..=2 => 20,
        3..=4 => 40,
        5..=9 => 65,
        10..=24 => 85,
        _ => 100,
    }
}

#[function_component(CreatureProgress)]
pub fn creature_progress(props: &CreatureProgressProps) -> Html {
    let cap_window = use_browser_window();
    let appearance = use_appearance();
    let (creature, artwork) = creature_for(appearance.preset);
    let hosted = cap_window
        .location()
        .pathname()
        .ok()
        .is_some_and(|path| path == "/zipeek" || path.starts_with("/zipeek/"));
    let image_url = creature_asset_path(appearance.preset, hosted);
    let target = completed_percent(props.completed, props.total, props.endless);
    let reveal = use_node_ref();

    let current = use_mut_ref(|| 0.0_f32);
    let endless = props.endless;
    {
        let reveal = reveal.clone();
        let current = current.clone();
        use_effect_with(
            (target.to_bits(), appearance.preset.key(), endless),
            move |_| {
                let initial = *current.borrow();
                if let Some(element) = reveal.cast::<Element>() {
                    let _ = element.remove_attribute("data-illumination-complete");
                    let _ = element.set_attribute(
                        "style",
                        &format!(
                            "--creature-progress: {:.3}%;",
                            illumination_position(initial)
                        ),
                    );
                }
                let mut tween = Tween::new(initial, target)
                    .duration(0.35)
                    .easing(Easing::EaseOutCubic)
                    .build();
                let interval = (!endless).then(|| {
                    Interval::new(16, move || {
                        if tween.is_complete() {
                            return;
                        }
                        tween.update(0.016);
                        let value = tween.value();
                        *current.borrow_mut() = value;
                        let illumination = illumination_position(value);
                        if let Some(element) = reveal.cast::<Element>() {
                            let _ = element.set_attribute(
                                "style",
                                &format!("--creature-progress: {illumination:.3}%;"),
                            );
                            if tween.is_complete() && target >= 100.0 {
                                let _ = element.set_attribute("data-illumination-complete", "");
                            }
                        }
                    })
                });
                move || drop(interval)
            },
        );
    }

    let description = if props.endless {
        format!("Endless practice: {} exercises finished", props.completed)
    } else {
        format!("{} of {} exercises finished", props.completed, props.total)
    };
    let target_style = format!("--creature-target: {:.3}%;", illumination_position(target));
    let intensity = endless_illumination(props.completed);
    let endless_style = format!("--creature-intensity: {:.2};", f32::from(intensity) / 100.0);
    let rail_classes = if matches!(appearance.preset, Preset::Jade) {
        "relative flex h-28 w-full shrink-0 items-center justify-center px-3 sm:h-36"
    } else {
        "relative flex h-24 w-full shrink-0 items-center justify-center px-3 sm:h-28"
    };
    let frame_classes = if matches!(appearance.preset, Preset::Jade) {
        "practice-creature-frame relative aspect-[4/1] w-[min(100%,28rem)] sm:w-[min(100%,36rem)]"
    } else {
        "practice-creature-frame relative aspect-[3/1] w-[min(100%,28rem)] sm:w-[36rem]"
    };
    html! {
        <aside
            data-practice-step-progress=""
            data-creature-progress=""
            data-progress-creature={creature}
            data-creature-orientation="horizontal"
            data-animation-engine="animato"
            class={rail_classes}
            aria-label={format!("Practice progress: {creature}")}
        >
            <div
                class={frame_classes}
                style={target_style}
            >
                <img
                    class="practice-creature-underlay absolute inset-0 h-full w-full object-contain"
                    src={image_url.clone()}
                    data-creature-artwork={artwork}
                    alt=""
                    aria-hidden="true"
                />
                <div
                    ref={reveal}
                    class="practice-creature-reveal absolute inset-0"
                    data-creature-reveal=""
                    data-reveal-treatment="feathered"
                    style="--creature-progress: -6%;"
                >
                    <img
                        class="practice-creature-illuminated h-full w-full object-contain"
                        src={image_url.clone()}
                        data-creature-artwork={artwork}
                        alt=""
                        aria-hidden="true"
                    />
                </div>
                if props.endless {
                    <img
                        src={image_url.clone()}
                        alt=""
                        aria-hidden="true"
                        class="practice-creature-endless absolute inset-0 h-full w-full object-contain"
                        data-endless-illumination={intensity.to_string()}
                        style={endless_style}
                    />
                    if props.completed > 0 {
                        <img
                            key={props.completed.to_string()}
                            src={image_url.clone()}
                            alt=""
                            aria-hidden="true"
                            data-endless-milestone={matches!(props.completed, 10 | 25 | 50 | 100).to_string()}
                            class="practice-creature-endless-pulse pointer-events-none absolute inset-0 h-full w-full object-contain"
                        />
                    }
                }

            </div>
            <div
                class="sr-only"
                role={if props.endless { "status" } else { "progressbar" }}
                aria-label="Practice exercises finished"
                aria-valuemin={(!props.endless).then(|| "0")}
                aria-valuemax={(!props.endless).then(|| "100")}
                aria-valuenow={(!props.endless).then(|| target.round().to_string())}
                aria-valuetext={(!props.endless).then(|| description.clone())}
            >
                {description}
            </div>
        </aside>
    }
}
