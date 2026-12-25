use yew::prelude::*;
use zipeek_ui::button::Button;
use zipeek_ui::typography::Typography;

use zipeek_pedagogy::learning::study_sets::CharacterStudySet;

#[derive(Properties, PartialEq)]
pub struct ReviewProps {
    pub set: CharacterStudySet,
    pub on_close: Callback<MouseEvent>,
}

#[function_component(CharacterReview)]
pub fn character_review(props: &ReviewProps) -> Html {
    let position = use_state(|| 0_usize);
    let revealed = use_state(|| false);
    let current = (*position).min(props.set.items.len() - 1);
    let item = &props.set.items[current];
    let on_reveal = {
        let revealed = revealed.clone();
        Callback::from(move |_: MouseEvent| revealed.set(true))
    };
    let on_next = {
        let revealed = revealed.clone();
        let position = position.clone();
        let len = props.set.items.len();
        Callback::from(move |_: MouseEvent| {
            revealed.set(false);
            position.set((*position + 1) % len);
        })
    };
    html! {
        <section
            data-character-review=""
            aria-label="Study set review"
            class="space-y-3 rounded-xl border border-line bg-raised p-3"
        >
            <div class="flex items-center justify-between gap-2">
                <h3 class="truncate text-sm font-bold text-ink">{&props.set.title}</h3>
                <Button
                    on_click={props.on_close.clone()}
                    label="Close review"
                    class="rounded-lg border border-line px-2 py-1 text-sm text-ink"
                >{"Close"}</Button>
            </div>
            <p class={Typography::Caption.class()}>{format!("Item {} of {}", current + 1, props.set.items.len())}</p>
            <p
                data-character-review-prompt=""
                class="text-center text-5xl font-semibold text-ink"
            >{&item.glyph}</p>
            if *revealed {
                <p
                    data-character-review-answer=""
                    role="status"
                    class="text-center text-sm text-ink"
                >{&item.answer}</p>
                <Button
                    on_click={on_next}
                    class="w-full rounded-lg bg-brand-action px-3 py-2 text-sm font-semibold text-white"
                >{"Next item"}</Button>
            } else {
                <Button
                    on_click={on_reveal}
                    class="w-full rounded-lg bg-brand-action px-3 py-2 text-sm font-semibold text-white"
                >{"Reveal answer"}</Button>
            }
        </section>
    }
}
