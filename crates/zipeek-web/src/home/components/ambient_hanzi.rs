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

const POSITIONS: [GlyphPosition; 12] = [
    GlyphPosition {
        position: (12, 13),
        size: 64,
        duration: 12,
        phase: 3,
    },
    GlyphPosition {
        position: (31, 19),
        size: 48,
        duration: 15,
        phase: 9,
    },
    GlyphPosition {
        position: (66, 12),
        size: 70,
        duration: 14,
        phase: 2,
    },
    GlyphPosition {
        position: (86, 20),
        size: 50,
        duration: 11,
        phase: 6,
    },
    GlyphPosition {
        position: (9, 44),
        size: 54,
        duration: 16,
        phase: 8,
    },
    GlyphPosition {
        position: (92, 51),
        size: 60,
        duration: 13,
        phase: 4,
    },
    GlyphPosition {
        position: (17, 72),
        size: 45,
        duration: 11,
        phase: 7,
    },
    GlyphPosition {
        position: (84, 75),
        size: 54,
        duration: 15,
        phase: 11,
    },
    GlyphPosition {
        position: (29, 88),
        size: 60,
        duration: 14,
        phase: 5,
    },
    GlyphPosition {
        position: (70, 86),
        size: 65,
        duration: 16,
        phase: 12,
    },
    GlyphPosition {
        position: (48, 8),
        size: 42,
        duration: 13,
        phase: 10,
    },
    GlyphPosition {
        position: (52, 94),
        size: 48,
        duration: 12,
        phase: 1,
    },
];

#[hook]
fn use_ambient_characters() -> UseStateHandle<Vec<String>> {
    let status = use_database_status();
    let dictionary = use_dictionary();
    let database = match status {
        DatabaseStatus::Ready(_) => Some(
            dictionary.database().expect("Ready dictionary must have a database"),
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
                        Ok(pool) => characters.set(pool),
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
    html! {
        <span ref={node}
            class="absolute text-[length:clamp(28px,5vw,var(--glyph-size))] text-white opacity-0 [text-shadow:0_2px_14px_#17212b] animate-welcome-breathe motion-reduce:animate-none motion-reduce:opacity-[0.15] motion-reduce:-translate-x-1/2 motion-reduce:-translate-y-1/2"
            style={format!(
                "left:{}%;top:{}%;--glyph-size:{}px;--glyph-duration:{}s;--glyph-delay:-{}s",
                glyph.position.0, glyph.position.1, glyph.size, glyph.duration, glyph.phase,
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
                html! { <AmbientGlyph key={index} {position} {characters} /> }
            })}
        </div>
    }
}
