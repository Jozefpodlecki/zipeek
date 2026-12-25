use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;

#[derive(Properties, PartialEq)]
pub(super) struct SpotlightHistoryProps {
    pub can_previous: bool,
    pub can_next: bool,
    pub on_previous: Callback<MouseEvent>,
    pub on_next: Callback<MouseEvent>,
}

#[function_component(SpotlightHistory)]
pub(super) fn spotlight_history(props: &SpotlightHistoryProps) -> Html {
    let previous_data = DataAttributes::default().with("data-discover-previous", "");
    let next_data = DataAttributes::default()
        .with("data-next-random-word", "")
        .with("data-action", "refresh-spotlight-word");
    html! {
        <div
            class="mt-4 flex items-center justify-center gap-3 border-t border-line pt-3"
            aria-label="Discovery history"
        >
            <IconButton
                label="Previous discovery"
                title="Previous discovery"
                disabled={!props.can_previous}
                on_click={props.on_previous.clone()}
                variant={ButtonVariant::CompactIconOutline}
                data={previous_data}
                icon={IconData::LUCIDE_CHEVRON_LEFT}
                width="18px"
                height="18px"
            />
            <Button
                label="Next discovery"
                title="Next discovery"
                disabled={!props.can_next}
                on_click={props.on_next.clone()}
                variant={ButtonVariant::CompactPrimary}
                data={next_data}
            >
                <span class="inline-flex items-center gap-2">
                    <Icon
                        data={IconData::LUCIDE_DICE_5}
                        width="18px"
                        height="18px"
                    />
                    {"Next"}
                </span>
            </Button>
        </div>
    }
}
