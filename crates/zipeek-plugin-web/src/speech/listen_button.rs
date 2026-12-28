use super::audio_menu::*;
use crate::contexts::speech::use_speech_service;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::{attributes::DataAttributes, button::*, overlay::*};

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

impl ListenButtonProps {
    fn variant(&self) -> ButtonVariant {
        if self.outlined {
            ButtonVariant::CompactIconOutline
        } else {
            ButtonVariant::Existing
        }
    }

    fn button_class(&self) -> Classes {
        let base = if self.outlined {
            "text-accent"
        } else if self.compact {
            "grid size-9 shrink-0 place-items-center rounded-lg text-accent hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
        } else {
            "grid size-11 shrink-0 place-items-center rounded-lg text-accent hover:bg-raised"
        };
        classes!(base, self.class.clone())
    }
}

#[function_component(ListenButton)]
pub fn listen_button(props: &ListenButtonProps) -> Html {
    let speech = use_speech_service();
    let anchor = use_node_ref();
    let play = {
        let hanzi = props.hanzi.clone();
        let pinyin = props.pinyin.clone();
        Callback::from(move |()| {
            let result = match pinyin.as_deref() {
                Some(reading) => speech.speak_mandarin_with_reading(&hanzi, reading),
                None => speech.speak_mandarin(&hanzi),
            };
            if let Err(error) = result {
                log::warn!("Pronunciation request failed: {error:?}");
            }
        })
    };
    let download = use_download_item(DownloadTarget::Mandarin {
        hanzi: props.hanzi.clone(),
        pinyin: props.pinyin.clone(),
    });
    let regenerate = use_regenerate_item(props.hanzi.clone(), props.pinyin.clone());
    let items = vec![
        ContextMenuItem::new("Play audio", IconData::LUCIDE_PLAY, play.clone()),
        download,
        regenerate,
    ];
    html! {
        <>
            <IconButton
                label="Listen"
                title="Listen"
                variant={props.variant()}
                class={props.button_class()}
                node_ref={anchor.clone()}
                on_click={play.reform(|_: MouseEvent| ())}
                data={DataAttributes::default().with("data-listen", "")}
                icon={IconData::LUCIDE_VOLUME_2}
                width="18px"
                height="18px"
            />
            <ContextMenu
                {anchor}
                label="Pronunciation actions"
                {items}
            />
        </>
    }
}
