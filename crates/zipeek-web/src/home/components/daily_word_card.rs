use crate::home::components::word_spotlight::WordSpotlight;

use yew::prelude::*;

#[function_component(DailyWordCard)]
pub fn daily_word_card() -> Html {
    html! {
        <section
            aria-labelledby="daily-word-heading"
            data-component="daily-word-card"
            class="min-w-0 w-full space-y-2"
        >
            <div
                class="w-full"
            >
                <h2
                    id="daily-word-heading"
                    class="text-base font-semibold"
                >
                    {"Word of the Day"}
                </h2>
            </div>
            <WordSpotlight daily={true} compact={true} />
        </section>
    }
}
