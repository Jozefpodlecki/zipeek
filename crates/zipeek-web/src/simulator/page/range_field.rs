use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::input::ConfigRangeField;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RangeFieldIcon {
    History,
    Vocabulary,
    Hanzi,
    Radical,
    Grammar,
    Exercise,
    Game,
}

impl RangeFieldIcon {
    fn icon(self) -> IconData {
        match self {
            Self::History => IconData::LUCIDE_CLOCK,
            Self::Vocabulary => IconData::LUCIDE_BOOK_OPEN,
            Self::Hanzi => IconData::LUCIDE_PENCIL,
            Self::Radical => IconData::LUCIDE_PUZZLE,
            Self::Grammar => IconData::LUCIDE_GRADUATION_CAP,
            Self::Exercise => IconData::LUCIDE_SLIDERS_HORIZONTAL,
            Self::Game => IconData::LUCIDE_GAMEPAD_2,
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct RangeFieldProps {
    pub label: AttrValue,
    pub icon: RangeFieldIcon,
    pub min: usize,
    pub max: usize,
    pub step: usize,
    pub value: usize,
    pub on_change: Callback<usize>,
    #[prop_or_default]
    pub compact: bool,
    #[prop_or_default]
    pub field_id: AttrValue,
}

#[function_component(RangeField)]
pub fn range_field(props: &RangeFieldProps) -> Html {
    html! {
        <div
            data-simulator-range={props.field_id.clone()}
            class="border-b border-line"
        >
            <ConfigRangeField
                label={props.label.clone()}
                icon={props.icon.icon()}
                slider_id={format!("simulator-slider-{}", props.field_id)}
                min={props.min}
                max={props.max}
                step={props.step}
                value={props.value}
                on_change={props.on_change.clone()}
                compact={props.compact}
            />
        </div>
    }
}
