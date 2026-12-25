use yew::prelude::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct TimeWeaverCompletionProps {
    pub score: usize,
    pub total: usize,
    pub on_play_again: Callback<MouseEvent>,
}

#[function_component(TimeWeaverCompletion)]
pub fn time_weaver_completion(props: &TimeWeaverCompletionProps) -> Html {
    html! {
        <main
            data-component="time-weaver-page"
            data-state="finished"
            data-time-weaver-finished=""
            class="mx-auto flex w-full max-w-xl flex-1 items-center px-4 py-8"
        >
            <section class="w-full space-y-5 rounded-2xl border border-line bg-surface p-7 text-center shadow-lg sm:p-10">
                <p class="text-xs font-bold uppercase tracking-widest text-accent">{"Time Weaver"}</p>
                <h1 class="text-2xl font-bold text-ink">{"Round complete"}</h1>
                <p
                    class="text-5xl font-bold text-ink"
                    data-time-weaver-score=""
                >{format!("{} / {}", props.score, props.total)}</p>
                <p class={Typography::BodyMuted.class()}>{"Correct answers"}</p>
                <Button
                    on_click={props.on_play_again.clone()}
                    class="rounded-xl bg-brand-action px-6 py-3 font-semibold text-white hover:opacity-90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-action"
                    data={DataAttributes::default().with("data-action", "play-time-weaver-again")}
                >
                    {"Play again"}
                </Button>
            </section>
        </main>
    }
}
