use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::{ButtonVariant, IconButton};

use crate::platform::browser::use_browser_window;
use zipeek_plugin_web::speech::ListenButton;

#[derive(Properties, PartialEq)]
pub(super) struct DiscoveryControlsProps {
    pub hanzi: String,
    pub pinyin: String,
    pub revealed: bool,
    pub recording: bool,
    pub has_audio: bool,
    pub on_reveal: Callback<MouseEvent>,
    pub on_record: Callback<MouseEvent>,
    pub on_copy: Callback<MouseEvent>,
}

#[function_component(DiscoveryControls)]
pub(super) fn discovery_controls(props: &DiscoveryControlsProps) -> Html {
    let browser = use_browser_window();
    let reveal_icon = if props.revealed {
        IconData::LUCIDE_EYE_OFF
    } else {
        IconData::LUCIDE_EYE
    };
    let reveal_label = if props.revealed {
        "Hide Pinyin and meaning"
    } else {
        "Reveal Pinyin and meaning"
    };
    html! {
        <>
            <IconButton
                variant={ButtonVariant::CompactIconOutline}
                icon={reveal_icon}
                label={reveal_label}
                title={reveal_label}
                pressed={props.revealed.to_string()}
                on_click={props.on_reveal.clone()}
                data={DataAttributes::default().with("data-discover-reveal", "")}
            />
            if !props.has_audio && !props.recording {
                <ListenButton
                    hanzi={props.hanzi.clone()}
                    pinyin={Some(AttrValue::from(props.pinyin.clone()))}
                    compact=true
                    outlined=true
                />
            }
            if browser.is_secure_context() && browser.navigator().media_devices().is_ok() {
                <IconButton
                    variant={ButtonVariant::CompactIconOutline}
                    icon={IconData::LUCIDE_MIC}
                    label="Try pronunciation"
                    title="Try pronunciation"
                    expanded={props.recording.to_string()}
                    on_click={props.on_record.clone()}
                    data={DataAttributes::default().with("data-discover-pronunciation", "")}
                />
            }
            <IconButton
                variant={ButtonVariant::CompactIconOutline}
                icon={IconData::LUCIDE_COPY}
                label="Copy Chinese characters"
                title="Copy Chinese characters"
                on_click={props.on_copy.clone()}
                data={DataAttributes::default().with("data-copy-hanzi", "").with("data-action", "copy-spotlight-hanzi")}
            />
        </>
    }
}
