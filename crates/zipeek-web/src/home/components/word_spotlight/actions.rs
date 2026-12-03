use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub(super) struct ActionsProps {
    pub daily: bool,
    pub on_refresh: Callback<MouseEvent>,
    pub dictionary_link: String,
    pub writing_link: String,
    pub sentences_link: String,
    pub ai_configured: bool,
}

#[function_component(SpotlightActions)]
pub(super) fn spotlight_actions(props: &ActionsProps) -> Html {
    let on_refresh = props.on_refresh.clone();
    let spotlight_refresh_action = if !props.daily {
        html! {
            <button
                type="button"
                data-next-random-word=""
                data-action="refresh-spotlight-word"
                onclick={on_refresh}
                class="inline-flex min-h-10 items-center justify-center gap-2 rounded-lg bg-brand-action px-4 text-sm font-semibold text-white transition-colors hover:bg-brand-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
            >
                <Icon
                    data={IconData::LUCIDE_DICE_5}
                    width="18px"
                    height="18px"
                />{"Surprise me"}
            </button>
        }
    } else {
        Html::default()
    };
    let action_grid_classes = classes!(
        "mt-2",
        "grid",
        "w-full",
        "grid-cols-1",
        "gap-2",
        if props.daily {
            "sm:grid-cols-3"
        } else {
            "sm:grid-cols-4"
        },
    );
    html! {
        <div
            class={action_grid_classes}
            data-spotlight-actions=""
        >
            {spotlight_refresh_action}
            <a
                class="inline-flex min-h-10 items-center justify-center gap-2 rounded-lg border border-line bg-raised px-4 text-sm font-semibold text-ink transition-colors hover:border-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
                href={props.dictionary_link.clone()}
            >
                <Icon
                    data={IconData::LUCIDE_BOOK_OPEN}
                    width="18px"
                    height="18px"
                />{"Dictionary"}
            </a>
            <a
                data-write-hanzi-action=""
                class="inline-flex min-h-10 items-center justify-center gap-2 rounded-lg border border-line bg-raised px-4 text-sm font-semibold text-ink transition-colors hover:border-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
                href={props.writing_link.clone()}
            >
                <Icon
                    data={IconData::LUCIDE_FILE_TEXT}
                    width="18px"
                    height="18px"
                />{"Write Hanzi"}
            </a>
            if props.ai_configured {
                <a
                    data-example-sentence=""
                    href={props.sentences_link.clone()}
                    class="inline-flex min-h-10 items-center justify-center gap-2 rounded-lg border border-line bg-raised px-4 text-sm font-semibold text-ink no-underline hover:border-accent focus-visible:outline-2 focus-visible:outline-accent"
                >
                    <Icon data={IconData::LUCIDE_FILE_TEXT} width="16px" height="16px" />
                    {"Sentences"}
                </a>
            } else {
                <span
                    data-sentences-unavailable=""
                    title="Choose an AI model in Settings to generate sentences"
                    role="note"
                    aria-label="Sentences unavailable until an AI model is configured"
                    class="inline-flex min-h-10 cursor-not-allowed items-center justify-center gap-2 rounded-lg border border-line bg-raised px-4 text-sm font-semibold text-muted opacity-50"
                >
                    <Icon data={IconData::LUCIDE_FILE_TEXT} width="16px" height="16px" />
                    {"Sentences"}
                </span>
            }
        </div>
    }
}
