use std::{cell::Cell, rc::Rc};

use gloo::events::EventListener;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::hanzi::HanziRepository;
use crate::platform::database::context::DatabaseStatus;
use crate::platform::database::hooks::{use_database_status, use_dictionary};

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

const MOBILE_POSITIONS: usize = 12;
const POSITIONS: [GlyphPosition; 28] = [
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
];

fn shuffled(mut pool: Vec<String>) -> Vec<String> {
    for index in (1..pool.len()).rev() {
        match crate::shared::randomness::random_index(index + 1) {
            Ok(other) => pool.swap(index, other),
            Err(error) => {
                log::warn!("Could not shuffle welcome Hanzi: {error}");
                break;
            }
        }
    }
    pool
}

#[hook]
fn use_ambient_characters() -> UseStateHandle<Vec<String>> {
    let status = use_database_status();
    let dictionary = use_dictionary();
    let database = match status {
        DatabaseStatus::Ready(_) => Some(
            dictionary
                .database()
                .expect("Ready dictionary must have a database"),
        ),
        _ => None,
    };
    let characters = use_state_eq(Vec::<String>::new);
    {
        let characters = characters.clone();
        use_effect_with(database, move |database| {
            let cancelled = Rc::new(Cell::new(false));
            characters.set(Vec::new());
            if let Some(database) = database {
                let repository = HanziRepository::new(database);
                let cancelled = cancelled.clone();
                spawn_local(async move {
                    let result = repository.ambient_characters().await;
                    if cancelled.get() {
                        return;
                    }
                    match result {
                        Ok(pool) => characters.set(shuffled(pool)),
                        Err(error) => log::warn!("Could not load welcome Hanzi: {error}"),
                    }
                });
            }
            move || cancelled.set(true)
        });
    }
    characters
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
    let glyph_classes = classes!(
        "absolute",
        "font-welcome-hanzi",
        "text-[length:clamp(22px,3vw,var(--glyph-size))]",
        "text-white",
        "opacity-0",
        "[text-shadow:0_2px_14px_#17212b]",
        "animate-welcome-breathe",
        "motion-reduce:animate-none",
        "motion-reduce:opacity-[0.15]",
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
            class={glyph_classes}
            style={format!(
                "left:{}%;top:{}%;--glyph-size:{}px;--glyph-duration:{}s;--glyph-delay:-{}s",
                i16::from(glyph.position.0) + jitter_x, i16::from(glyph.position.1) + jitter_y,
                glyph.size, glyph.duration, glyph.phase,
            )}
        >{text}</span>
    }
}

#[function_component(AmbientHanzi)]
pub fn ambient_hanzi() -> Html {
    let pool = use_ambient_characters();
    html! {
        <div aria-hidden="true" lang="zh-Hans" class="pointer-events-none absolute inset-0 overflow-hidden">
            {for POSITIONS.iter().copied().enumerate().take(pool.len()).map(|(index, position)| {
                let characters = pool.iter().skip(index).step_by(POSITIONS.len()).cloned().collect::<Vec<_>>();
                html! { <AmbientGlyph key={index} {position} {characters} desktop_only={index >= MOBILE_POSITIONS} /> }
            })}
        </div>
    }
}
