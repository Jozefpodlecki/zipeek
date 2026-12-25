use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_exercises::province_quest::MapRegion;
use zipeek_ui::button::IconButton;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct ProvinceReviewProps {
    pub correct: bool,
    pub region: MapRegion,
    pub on_continue: Callback<MouseEvent>,
}

#[function_component(ProvinceReview)]
pub fn province_review(props: &ProvinceReviewProps) -> Html {
    let status = if props.correct {
        "Correct"
    } else {
        "Not quite"
    };
    html! {
        <section
            aria-live="polite"
            class="mt-2 flex items-center justify-between gap-2 rounded-lg border border-line bg-raised p-2"
            data-province-review=""
            data-correct={props.correct.to_string()}
            aria-label={status}
        >
            <div class="space-y-1">
                <p class="flex items-center gap-2 font-semibold"><Icon data={if props.correct { IconData::LUCIDE_CHECK } else { IconData::LUCIDE_X }} width="18px" height="18px" /><span class="sr-only">{status}</span>{&props.region.hanzi}</p>
                <p class={Typography::BodyMuted.class()}>{&props.region.pinyin}{" · "}{&props.region.english}</p>
            </div>
            <IconButton
                class="grid size-10 shrink-0 place-items-center rounded-lg bg-brand-action text-white"
                label="Continue"
                title="Continue"
                on_click={props.on_continue.clone()}
                icon={IconData::LUCIDE_ARROW_RIGHT}
                width="20px"
                height="20px"
            />
        </section>
    }
}
