use std::rc::Rc;

use gloo::events::EventListener;
use yew::prelude::*;

#[derive(Clone, Copy, PartialEq)]
struct GlyphPosition {
    position: (u8, u8),
    size: u8,
    duration: u8,
    phase: u8,
}

const fn position(x: u8, y: u8, size: u8, duration: u8, phase: u8) -> GlyphPosition {
    GlyphPosition {
        position: (x, y),
        size,
        duration,
        phase,
    }
}

const MOBILE_POSITIONS: usize = 20;
const POSITIONS: [GlyphPosition; 48] = [
    position(12, 13, 36, 7, 3),
    position(31, 19, 28, 9, 6),
    position(66, 12, 44, 8, 2),
    position(86, 20, 30, 6, 4),
    position(9, 44, 32, 10, 7),
    position(92, 51, 38, 8, 4),
    position(17, 72, 26, 7, 5),
    position(84, 75, 32, 9, 7),
    position(29, 88, 36, 8, 5),
    position(70, 86, 40, 10, 8),
    position(48, 8, 24, 7, 5),
    position(52, 94, 28, 8, 1),
    position(4, 25, 25, 8, 2),
    position(23, 6, 22, 6, 3),
    position(42, 27, 30, 9, 4),
    position(56, 22, 32, 10, 6),
    position(77, 5, 26, 7, 4),
    position(95, 9, 30, 8, 5),
    position(4, 61, 28, 9, 1),
    position(19, 51, 24, 7, 6),
    position(81, 45, 27, 8, 3),
    position(96, 68, 22, 6, 2),
    position(8, 86, 32, 10, 4),
    position(40, 76, 30, 8, 6),
    position(61, 72, 24, 6, 1),
    position(91, 91, 34, 9, 5),
    position(39, 96, 22, 7, 2),
    position(75, 97, 24, 8, 7),
    position(6, 8, 24, 7, 1),
    position(35, 5, 27, 8, 2),
    position(58, 5, 30, 9, 3),
    position(89, 6, 33, 10, 4),
    position(5, 35, 36, 11, 5),
    position(24, 35, 24, 7, 6),
    position(35, 35, 27, 8, 7),
    position(47, 35, 30, 9, 1),
    position(60, 35, 33, 10, 2),
    position(74, 35, 36, 11, 3),
    position(94, 35, 24, 7, 4),
    position(6, 75, 27, 8, 5),
    position(25, 65, 30, 9, 6),
    position(37, 65, 33, 10, 7),
    position(50, 65, 36, 11, 1),
    position(64, 65, 24, 7, 2),
    position(76, 65, 27, 8, 3),
    position(95, 80, 30, 9, 4),
    position(16, 94, 33, 10, 5),
    position(61, 94, 36, 11, 6),
];

pub fn shuffle_ambient_pool(mut pool: Vec<String>) -> Vec<String> {
    for index in (1..pool.len()).rev() {
        match crate::shared::randomness::random_index(index + 1) {
            Ok(other) => pool.swap(index, other),
            Err(error) => {
                log::warn!("Could not shuffle ambient Hanzi: {error}");
                break;
            }
        }
    }
    pool
}

#[derive(Default, PartialEq, Eq)]
struct GlyphCycle(usize);

impl Reducible for GlyphCycle {
    type Action = ();

    fn reduce(self: Rc<Self>, _: ()) -> Rc<Self> {
        Rc::new(Self(self.0.wrapping_add(1)))
    }
}

#[derive(Properties, PartialEq)]
struct AmbientGlyphProps {
    position: GlyphPosition,
    characters: Vec<String>,
    desktop_only: bool,
    practice: bool,
}

#[function_component(AmbientGlyph)]
fn ambient_glyph(props: &AmbientGlyphProps) -> Html {
    let cycle = use_reducer_eq(GlyphCycle::default);
    let node = use_node_ref();
    {
        let dispatcher = cycle.dispatcher();
        use_effect_with(node.clone(), move |node| {
            let listener = node.cast::<web_sys::Element>().map(|element| {
                EventListener::new(&element, "animationiteration", move |_| {
                    dispatcher.dispatch(());
                })
            });
            move || drop(listener)
        });
    }
    let glyph = props.position;
    let text = props.characters[cycle.0 % props.characters.len()].clone();
    let jitter_x = (cycle.0 % 3) as i16 - 1;
    let jitter_y = (cycle.0 % 5) as i16 - 2;
    let size = if props.practice && text.chars().count() > 1 {
        glyph.size.min(22)
    } else {
        glyph.size
    };
    let glyph_classes = classes!(
        "absolute",
        "font-welcome-hanzi",
        if props.practice {
            "text-[length:clamp(16px,2vw,var(--glyph-size))]"
        } else {
            "text-[length:clamp(22px,3vw,var(--glyph-size))]"
        },
        props.practice.then_some("[writing-mode:vertical-rl]"),
        "whitespace-nowrap",
        if props.practice {
            "text-ink"
        } else {
            "text-white"
        },
        "select-none",
        "opacity-0",
        (!props.practice).then_some("[text-shadow:0_2px_14px_#17212b]"),
        "animate-welcome-breathe",
        "motion-reduce:animate-none",
        if props.practice {
            "motion-reduce:hidden"
        } else {
            "motion-reduce:opacity-[0.15]"
        },
        "motion-reduce:-translate-x-1/2",
        "motion-reduce:-translate-y-1/2",
        if props.desktop_only {
            classes!("hidden", "md:block")
        } else {
            Classes::new()
        },
    );
    html! {
        <span ref={node}
            data-ambient-glyph=""
            class={glyph_classes}
            style={format!(
                "left:{}%;top:{}%;--glyph-size:{}px;--glyph-duration:{}s;--glyph-delay:-{}s;--glyph-opacity:{}",
                i16::from(glyph.position.0) + jitter_x, i16::from(glyph.position.1) + jitter_y,
                size, glyph.duration, glyph.phase,
                if props.practice { "0.14" } else { "0.36" },
            )}
        >{text}</span>
    }
}

// Practice uses only the outer margins, leaving the answer workspace clear.
const PRACTICE_POSITIONS: [GlyphPosition; 16] = [
    position(18, 8, 30, 8, 2),
    position(78, 13, 26, 9, 5),
    position(68, 24, 32, 10, 3),
    position(24, 32, 24, 7, 4),
    position(20, 44, 28, 9, 7),
    position(78, 53, 34, 8, 3),
    position(68, 64, 26, 10, 6),
    position(25, 72, 30, 9, 2),
    position(20, 84, 24, 7, 5),
    position(78, 94, 28, 9, 6),
    position(78, 40, 24, 11, 4),
    position(18, 60, 30, 8, 1),
    position(20, 20, 26, 11, 6),
    position(78, 78, 32, 10, 8),
    position(70, 5, 24, 9, 3),
    position(22, 95, 26, 8, 5),
];

#[derive(Properties, PartialEq)]
pub struct AmbientFieldProps {
    pub characters: Vec<String>,
    #[prop_or_default]
    pub practice: bool,
}

fn glyphs(pool: &[String], positions: &[GlyphPosition], practice: bool) -> Html {
    html! {
        {for positions.iter().copied().enumerate().take(pool.len()).map(|(index, position)| {
            let characters = pool.iter().skip(index).step_by(positions.len()).cloned().collect::<Vec<_>>();
            html! { <AmbientGlyph key={index} {position} {characters} desktop_only={!practice && index >= MOBILE_POSITIONS} {practice} /> }
        })}
    }
}

#[function_component(AmbientField)]
pub fn ambient_field(props: &AmbientFieldProps) -> Html {
    if props.practice {
        let left = props
            .characters
            .iter()
            .step_by(2)
            .cloned()
            .collect::<Vec<_>>();
        let right = props
            .characters
            .iter()
            .skip(1)
            .step_by(2)
            .cloned()
            .collect::<Vec<_>>();
        html! {
            <div aria-hidden="true" lang="zh-Hans" class="pointer-events-none absolute inset-0 hidden overflow-hidden xl:block motion-reduce:hidden" data-practice-ambient-vocabulary="">
                <div class="absolute inset-y-0 left-0 w-[max(0px,calc((100%_-_60rem)/2))] overflow-hidden">
                    {glyphs(&left, &PRACTICE_POSITIONS[..8], true)}
                </div>
                <div class="absolute inset-y-0 right-0 w-[max(0px,calc((100%_-_60rem)/2))] overflow-hidden">
                    {glyphs(&right, &PRACTICE_POSITIONS[8..], true)}
                </div>
            </div>
        }
    } else {
        html! {
            <div aria-hidden="true" lang="zh-Hans" class="pointer-events-none absolute inset-0 overflow-hidden" data-welcome-ambient-hanzi="">
                {glyphs(&props.characters, &POSITIONS, false)}
            </div>
        }
    }
}
