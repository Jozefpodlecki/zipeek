use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::app::hooks::use_app_environment;

#[derive(Properties, PartialEq)]
pub(crate) struct ListenButtonProps {
    pub hanzi: AttrValue,
    #[prop_or_default]
    pub pinyin: Option<AttrValue>,
    #[prop_or_default]
    pub compact: bool,
}

#[function_component(ListenButton)]
pub(crate) fn listen_button(props: &ListenButtonProps) -> Html {
    let environment = use_app_environment();
    let speech = environment.speech.clone();
    let onclick = {
        let hanzi = props.hanzi.clone();
        let pinyin = props.pinyin.clone();
        Callback::from(move |_| {
            let result = match pinyin.as_deref() {
                Some(reading) => speech.speak_mandarin_with_reading(&hanzi, reading),
                None => speech.speak_mandarin(&hanzi),
            };
            if let Err(error) = result {
                log::warn!("Pronunciation request failed: {error:?}");
            }
        })
    };
    html! {
        <button
            type="button"
            data-listen=""
            aria-label="Listen"
            title="Listen"
            class={if props.compact { "grid size-9 shrink-0 place-items-center rounded-lg text-accent hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent" } else { "grid size-11 shrink-0 place-items-center rounded-lg text-accent hover:bg-raised" }}
            {onclick}
        >
            <Icon data={IconData::LUCIDE_VOLUME_2} width="18px" height="18px" />
        </button>
    }
}
