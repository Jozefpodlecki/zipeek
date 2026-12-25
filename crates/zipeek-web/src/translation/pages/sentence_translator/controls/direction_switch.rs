use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;

use super::super::state::TranslationDirection;

#[derive(Properties, PartialEq)]
pub struct TranslationDirectionSwitchProps {
    pub direction: TranslationDirection,
    pub on_direction: Callback<TranslationDirection>,
}

#[function_component(TranslationDirectionSwitch)]
pub fn translation_direction_switch(props: &TranslationDirectionSwitchProps) -> Html {
    let (from, to, reverse) = match props.direction {
        TranslationDirection::EnglishToChinese => {
            ("English", "中文", TranslationDirection::ChineseToEnglish)
        }
        TranslationDirection::ChineseToEnglish => {
            ("中文", "English", TranslationDirection::EnglishToChinese)
        }
    };
    let onclick = {
        let change = props.on_direction.clone();
        Callback::from(move |_: MouseEvent| change.emit(reverse.clone()))
    };
    html! {
        <div
            data-translation-direction-switch=""
            class="flex items-center justify-center gap-3 text-sm font-medium"
        >
            <span>{from}</span>
            <Button
                label="Swap translation direction"
                title="Swap translation direction"
                on_click={onclick}
                class="inline-flex size-9 items-center justify-center rounded-lg text-muted hover:bg-raised focus-visible:outline-accent"
                data={DataAttributes::default().with("data-translation-direction", props.direction.code())}
            >
                <Icon
                    data={IconData::LUCIDE_REFRESH_CW}
                    width="17px"
                />
            </Button>
            <span>{to}</span>
        </div>
    }
}
