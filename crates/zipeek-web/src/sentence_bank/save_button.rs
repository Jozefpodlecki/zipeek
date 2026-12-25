use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_core::material::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;

use crate::shared::ui::Drawer;

use super::page::SentenceBankWorkspace;

#[derive(Properties, PartialEq)]
pub struct SaveSentenceButtonProps {
    pub hanzi: String,
    pub origin: SentenceOrigin,
}

#[function_component(SaveSentenceButton)]
pub fn save_sentence_button(props: &SaveSentenceButtonProps) -> Html {
    let open = use_state_eq(|| false);
    let saved = use_state_eq(|| false);
    let on_open = {
        let open = open.clone();
        Callback::from(move |_: MouseEvent| open.set(true))
    };
    let on_close = {
        let open = open.clone();
        Callback::from(move |()| open.set(false))
    };
    let on_saved = {
        let open = open.clone();
        let saved = saved.clone();
        let hanzi = props.hanzi.clone();
        Callback::from(move |text: String| {
            if text == hanzi {
                saved.set(true);
            }
            open.set(false);
        })
    };
    let valid = SentenceDraft::new_mandarin(&props.hanzi, None).is_ok();
    let label = if *saved {
        "Saved sentence — manage sets"
    } else {
        "Save to Sentence Bank"
    };
    html! {
        <>
            <Button
                label={label}
                title={label}
                disabled={!valid}
                on_click={on_open}
                class={classes!("rounded-lg", "p-2", "hover:bg-surface", "disabled:opacity-40", if *saved {"text-accent"} else {"text-muted"})}
                data={DataAttributes::default().with("data-save-sentence", "")}
            >
                <Icon
                    data={if *saved {IconData::LUCIDE_BOOKMARK} else {IconData::LUCIDE_BOOKMARK_PLUS}}
                    width="18px"
                />
            </Button>
            if *open {
                <Drawer
                    title="Save sentence"
                    on_close={on_close}
                >
                    <SentenceBankWorkspace origin={props.origin} initial_text={props.hanzi.clone()} compact=true {on_saved} />
                </Drawer>
            }
        </>
    }
}
