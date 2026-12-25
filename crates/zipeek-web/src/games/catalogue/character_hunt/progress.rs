use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::typography::Typography;

use super::{context::use_hunt_session, summary::HuntSummary};
use zipeek_plugin_web::speech::ListenButton;

#[function_component(HuntProgress)]
pub fn hunt_progress() -> Html {
    let context = use_hunt_session();
    let Some(board) = context.board() else {
        return Html::default();
    };
    let found = board.found.len();
    let total = board.total_words();

    let assistance_message = {
        if context.consecutive_misses() >= 3 {
            let assistance_warning = {
                if context.consecutive_misses() >= 7 {
                    "Reveal word is available."
                } else {
                    "Use Hint to highlight an unfinished word."
                }
            };
            html! { <p
                data-hunt-assistance=""
                class="sr-only"
            >
                {assistance_warning}
            </p> }
        } else {
            Html::default()
        }
    };

    let hint_content = {
        if context.hint_visible() {
            board
                .hint()
                .map(|(first, count)| {
                    html! {
                        <p
                            data-hunt-hint-message=""
                            class="sr-only"
                        >
                            {format!("Try a {count}-character word beginning with {first}.")}
                        </p>
                    }
                })
                .unwrap_or_default()
        } else {
            Html::default()
        }
    };
    let final_hunt_round_notice =
        if !context.hosted() && board.complete() && context.is_last_round() {
            html! {<div
                class="mt-4"
            >
                <HuntSummary />
            </div>}
        } else {
            Html::default()
        };
    html! {
        <aside
            data-hunt-progress-panel=""
            class="flex h-36 min-h-0 flex-col overflow-hidden rounded-xl border border-line bg-surface sm:h-[min(42dvh,100vw)]"
        >
            <div
                class="shrink-0 border-b border-line px-3 py-2"
            >
                <div
                    class="flex items-center justify-between gap-3"
                >
                    <Icon
                        data={IconData::LUCIDE_BOOK_OPEN}
                        width="18px"
                        height="18px"
                    />
                    <span
                        class="text-sm tabular-nums"
                        data-hunt-progress=""
                        role="status"
                        aria-label={format!("{found} of {total} words found")}
                    >
                        {format!("{found} / {total}")}
                    </span>
                </div>
                {assistance_message}
                <p
                    data-hunt-feedback=""
                    role="status"
                    aria-live="polite"
                    class="sr-only"
                >
                    {context.feedback().to_owned()}
                </p>
                {hint_content}
            </div>
            <div
                data-hunt-completed-scroll=""
                class="min-h-0 flex-1 overflow-y-auto overscroll-contain p-3"
            >

                <ul
                    class="grid gap-2"
                    data-hunt-found=""
                >
                    {for board.completed_words().into_iter().map(|word| html! {
                        <li
                            key={word.hanzi.clone()}
                            class="flex items-start justify-between gap-2 border-b border-line pb-2 last:border-b-0"
                        >
                            <div
                                class="min-w-0 flex-1"
                            >
                                <span
                                    class="flex flex-wrap items-baseline gap-x-2"
                                >
                                    <span
                                        class={Typography::SectionTitle.class()}
                                        data-hunt-found-word=""
                                    >
                                        {word.hanzi.clone()}
                                    </span>
                                    {if let Some(reading) = word.pinyin {
                                        html! {<span
                                            class={Typography::Caption.class()}
                                            data-hunt-found-pinyin=""
                                        >
                                            {reading}
                                        </span>}
                                    } else { Html::default() }}
                                </span>
                                <span
                                    class="block text-sm text-muted"
                                    data-hunt-found-meaning=""
                                >
                                    {word.meaning.unwrap_or_else(|| "Definition unavailable".to_owned())}
                                </span>
                            </div>
                            <span
                                data-hunt-word-audio=""
                                class="shrink-0"
                            >
                                <ListenButton
                                    hanzi={word.hanzi}
                                    compact={true}
                                />
                            </span>
                        </li>
                    })}
                </ul>
                {final_hunt_round_notice}
            </div>
        </aside>
    }
}
