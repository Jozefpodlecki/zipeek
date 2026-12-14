use crate::speech::use_speech_service;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::{ButtonVariant, IconButton};

#[derive(Properties, PartialEq)]
pub struct ListenButtonProps {
    pub hanzi: AttrValue,
    #[prop_or_default]
    pub pinyin: Option<AttrValue>,
    #[prop_or_default]
    pub compact: bool,
    #[prop_or_default]
    pub outlined: bool,
    #[prop_or_default]
    pub class: Classes,
}

#[function_component(ListenButton)]
pub fn listen_button(props: &ListenButtonProps) -> Html {
    let cap_speech = use_speech_service();
    let speech = cap_speech.clone();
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
        <IconButton label="Listen" title="Listen" variant={if props.outlined { ButtonVariant::CompactIconOutline } else { ButtonVariant::Existing }} class={classes!(if props.outlined { "text-accent" } else if props.compact { "grid size-9 shrink-0 place-items-center rounded-lg text-accent hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent" } else { "grid size-11 shrink-0 place-items-center rounded-lg text-accent hover:bg-raised" }, props.class.clone())} on_click={onclick} data={DataAttributes::default().with("data-listen", "")} icon={IconData::LUCIDE_VOLUME_2} width="18px" height="18px" />
    }
}
