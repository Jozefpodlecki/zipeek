use crate::dictionary::WordSpotlight;

use yew::prelude::*;

#[function_component(DailyWordCard)]
pub fn daily_word_card() -> Html {
    html! {
        <section
            aria-labelledby="daily-word-heading"
            data-component="daily-word-card"
            class="flex min-w-0 w-full flex-col rounded-xl border border-line bg-surface p-4 sm:p-5"
        >
            <div
                class="w-full pb-2"
            >
                <h2
                    id="daily-word-heading"
                    class="text-base font-semibold"
                >
                    {"Word of the Day"}
                </h2>
            </div>
            <WordSpotlight
                daily={true}
                compact={true}
            />
        </section>
    }
}
