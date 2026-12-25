mod config;
mod controller;
mod layout;
mod lifecycle;
mod scene;

pub use config::AmbientMode;

use web_sys::Element;
use yew::prelude::*;

use self::lifecycle::FieldLifecycle;
use crate::platform::browser::use_browser_window;
use crate::shared::randomness::*;

pub fn shuffle_ambient_pool(mut pool: Vec<String>) -> Vec<String> {
    for index in (1..pool.len()).rev() {
        match random_index(index + 1) {
            Ok(other) => pool.swap(index, other),
            Err(error) => {
                log::warn!("Could not shuffle ambient Hanzi: {error}");
                break;
            }
        }
    }
    pool
}

#[derive(Properties, PartialEq)]
pub struct AmbientFieldProps {
    pub characters: Vec<String>,
    #[prop_or_default]
    pub panel: Option<Element>,
    #[prop_or_default]
    pub panel_ref: NodeRef,
    pub mode: AmbientMode,
}

#[function_component(AmbientField)]
pub fn ambient_field(props: &AmbientFieldProps) -> Html {
    let window = use_browser_window();
    let node = use_node_ref();
    {
        let node = node.clone();
        use_effect_with(
            (
                props.characters.clone(),
                props.panel.clone(),
                props.panel_ref.clone(),
                props.mode,
            ),
            move |(pool, panel, panel_ref, mode)| {
                let lifecycle = (|| {
                    if pool.is_empty() {
                        return None;
                    }
                    let field = node.cast::<Element>()?;
                    let panel = panel.clone().or_else(|| panel_ref.cast::<Element>())?;
                    let seed = match random_seed() {
                        Ok(seed) => seed,
                        Err(error) => {
                            log::warn!("Could not seed ambient Hanzi: {error}");
                            return None;
                        }
                    };
                    Some(FieldLifecycle::mount(
                        &window,
                        field,
                        panel,
                        pool.clone(),
                        *mode,
                        seed,
                    ))
                })();
                move || drop(lifecycle)
            },
        );
    }
    let practice = props.mode == AmbientMode::Practice;
    let class = classes!(
        "pointer-events-none",
        "absolute",
        "inset-0",
        "overflow-hidden",
        practice.then_some("hidden"),
        practice.then_some("motion-safe:xl:block"),
    );
    html! {
        <div
            ref={node}
            aria-hidden="true"
            lang="zh-Hans"
            {class}
            data-welcome-ambient-hanzi={(!practice).then_some("")}
            data-practice-ambient-vocabulary={practice.then_some("")}
        />
    }
}
