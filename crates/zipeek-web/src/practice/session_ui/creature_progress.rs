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

fn endless_combo_tier(completed: usize) -> u8 {
    match completed {
        0..=2 => 1,
        3..=4 => 3,
        5..=9 => 5,
        _ => 10,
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
    let pulse_surface = use_node_ref();
    let previous_completion = use_mut_ref(|| props.completed);

    let current = use_mut_ref(|| 0.0_f32);
    {
        let reveal = reveal.clone();
        let current = current.clone();
        use_effect_with((target.to_bits(), appearance.preset.key()), move |_| {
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
            let interval = Interval::new(16, move || {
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
            });
            move || drop(interval)
        });
    }

    {
        let pulse_surface = pulse_surface.clone();
        let previous_completion = previous_completion.clone();
        let completed = props.completed;
        let endless = props.endless;
        let reduced_motion = cap_window
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .is_some_and(|query| query.matches());
        use_effect_with((completed, endless, reduced_motion), move |_| {
            let previous = *previous_completion.borrow();
            *previous_completion.borrow_mut() = completed;
            let interval = if endless && completed > previous && !reduced_motion {
                pulse_surface.cast::<Element>().map(|element| {
                    let combo = endless_combo_tier(completed);
                    let milestone = matches!(completed, 10 | 25 | 50 | 100);
                    let mut tween = Tween::new(0.0_f32, 1.0_f32)
                        .duration(1.05)
                        .easing(Easing::Linear)
                        .build();
                    Interval::new(16, move || {
                        if tween.is_complete() {
                            return;
                        }
                        tween.update(0.016);
                        let time = tween.value();
                        let envelope = if time < 0.32 {
                            time / 0.32
                        } else {
                            ((1.0 - time) / 0.68).max(0.0)
                        };
                        let boost = if milestone { 1.25 } else { 1.0 };
                        let glow = (envelope * (0.30 + combo as f32 * 0.11) * boost).min(1.0);
                        let sparkles = if time >= 0.25 {
                            (envelope * (0.30 + combo as f32 * 0.08) * boost).min(1.0)
                        } else {
                            0.0
                        };
                        let _ = element.set_attribute(
                            "style",
                            &format!(
                                "--creature-aura: {glow:.3}; --creature-sparkle: {sparkles:.3};"
                            ),
                        );
                    })
                })
            } else {
                None
            };
            move || drop(interval)
        });
    }

    let description = if props.endless {
        format!("Endless practice: {} exercises finished", props.completed)
    } else {
        format!("{} of {} exercises finished", props.completed, props.total)
    };
    let target_style = format!("--creature-target: {:.3}%;", illumination_position(target));
    let combo_tier = endless_combo_tier(props.completed);
    let rail_classes =
        "relative flex h-24 w-full shrink-0 items-center justify-center px-3 sm:h-28";
    let frame_classes =
        "practice-creature-frame relative aspect-[3/1] w-[min(100%,28rem)] sm:w-[36rem]";
    html! {
        <aside data-practice-step-progress="" data-creature-progress="" data-progress-creature={creature} data-creature-orientation="horizontal" data-animation-engine="animato"
            class={rail_classes}
            aria-label={format!("Practice progress: {creature}")}>
            <div class={frame_classes} style={target_style}>
                <img class="practice-creature-underlay absolute inset-0 h-full w-full object-contain"
                    src={image_url.clone()} data-creature-artwork={artwork} alt="" aria-hidden="true" />
                <div ref={reveal} class="practice-creature-reveal absolute inset-0"
                    data-creature-reveal="" data-reveal-treatment="feathered" style="--creature-progress: -6%;">
                    <img class="practice-creature-illuminated h-full w-full object-contain"
                        src={image_url.clone()} data-creature-artwork={artwork} alt="" aria-hidden="true" />
                </div>
                {if props.endless {
                    html! {
                        <div ref={pulse_surface} class="pointer-events-none absolute inset-0" data-endless-dragon-combo={combo_tier.to_string()}
                            style="--creature-aura: 0; --creature-sparkle: 0;" aria-hidden="true">
                            <img src={image_url.clone()} alt="" class="absolute inset-0 h-full w-full object-contain"
                                style="opacity: var(--creature-aura); filter: brightness(1.7) saturate(1.5) drop-shadow(0 0 18px rgba(232,181,255,.95));" />
                            {for (0..14).filter(|index| combo_tier >= 3 || index % 3 == 0).map(|index| {
                                let x = 10 + (index * 29) % 80;
                                let y = 12 + (index * 37) % 68;
                                let size = 3 + index % 4;
                                html! {
                                    <span key={index} class="absolute rounded-full bg-amber-200 shadow-[0_0_9px_3px_rgba(242,205,153,0.75)]"
                                        style={format!("left:{x}%;top:{y}%;width:{size}px;height:{size}px;opacity:var(--creature-sparkle);transform:scale(calc(0.6 + var(--creature-sparkle)));")} />
                                }
                            })}
                        </div>
                    }
                } else { Html::default() }}
            </div>
            <div class="sr-only" role="progressbar" aria-label="Practice exercises finished"
                aria-valuemin="0" aria-valuemax="100" aria-valuenow={target.round().to_string()}>
                {description}
            </div>
        </aside>
    }
}
