use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::button::Button;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct GameSummaryProps {
    pub rounds: usize,
    pub mistakes: u32,
    pub on_restart: Callback<MouseEvent>,
}

#[function_component(GameSummary)]
pub fn game_summary(props: &GameSummaryProps) -> Html {
    html! {
        <section
            data-game-complete=""
            class="space-y-5 rounded-2xl border border-line bg-raised p-6 text-center"
        >
            <Icon
                data={IconData::LUCIDE_TROPHY}
                width="48"
                height="48"
            />
            <h2 class={Typography::PageTitleCompact.class()}>{"Game complete"}</h2>
            <p>{format!("{} rounds completed, {} {}", props.rounds, props.mistakes, if props.mistakes == 1 { "mistake" } else { "mistakes" })}</p>
            <p class={Typography::BodyMuted.class()}>{"Game results do not affect Practice proficiency."}</p>
            <Button
                on_click={props.on_restart.clone()}
                class="min-h-11 rounded-xl bg-brand-action px-5 py-3 font-semibold text-white"
            >
                {"Play again"}
            </Button>
        </section>
    }
}
