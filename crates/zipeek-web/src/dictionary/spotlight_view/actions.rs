use crate::app::*;
use crate::word_sets::use_word_sets;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;
use zipeek_core::WordId;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;

#[derive(Clone, Properties, PartialEq)]
pub struct ActionsProps {
    pub daily: bool,
    #[prop_or_default]
    pub compact: bool,
    pub word_id: WordId,
    pub dictionary_link: String,
    pub sentences_link: String,
    pub ai_configured: bool,
    #[prop_or_default]
    pub leading: Html,
}

#[derive(Properties, PartialEq)]
struct WordSetActionProps {
    word_id: WordId,
}

#[function_component(SpotlightWordSetAction)]
fn spotlight_word_set_action(props: &WordSetActionProps) -> Html {
    let sets = use_word_sets();
    if let Some(set) = sets.selected_set() {
        let id = props.word_id.as_i32();
        let included = set.word_ids.contains(&id);
        let title = if included {
            format!("Remove from {}", set.name)
        } else {
            format!("Save to {}", set.name)
        };
        let set_id = set.id.clone();
        let word = props.word_id;
        let busy = sets.busy();
        let toggle = Callback::from(move |_: MouseEvent| {
            sets.set_membership(set_id.clone(), word, !included)
        });
        html! {
            <IconButton
                title={title.clone()}
                label={title}
                pressed={included.to_string()}
                disabled={busy}
                on_click={toggle}
                variant={ButtonVariant::CompactIconOutline}
                class="text-accent"
                data={DataAttributes::default().with("data-discover-bookmark", "")}
                icon={if included { IconData::LUCIDE_BOOKMARK_MINUS } else { IconData::LUCIDE_BOOKMARK_PLUS }}
                width="18px"
                height="18px"
            />
        }
    } else {
        html! {
            <Link<Route> to={Route::Profile} classes="grid size-9 place-items-center rounded-lg border border-line text-muted hover:text-accent focus-visible:outline-2 focus-visible:outline-accent">
                <span class="sr-only">{"Choose a Word Set"}</span>
                <Icon
                    data={IconData::LUCIDE_BOOKMARK_PLUS}
                    width="18px"
                    height="18px"
                />
            </Link<Route>>
        }
    }
}

#[function_component(SpotlightActions)]
pub fn spotlight_actions(props: &ActionsProps) -> Html {
    let action_classes = classes!(
        "inline-flex",
        if props.daily { "min-h-10" } else { "min-h-9" },
        if props.daily { "min-w-10" } else { "min-w-9" },
        "items-center",
        "justify-center",
        "gap-2",
        "rounded-lg",
        "border",
        "border-line",
        "text-accent",
        "hover:bg-raised",
        "focus-visible:outline-2",
        "focus-visible:outline-accent",
        if props.daily && !props.compact {
            "px-3"
        } else {
            "px-2"
        },
    );
    let labels = props.daily && !props.compact;
    let lexical_actions = with_web_plugins(|registry| {
        registry.lexical_entry_actions(props.word_id.as_i32()).collect::<Vec<_>>()
    });
    html! {
        <div
            class={classes!("flex", "flex-wrap", "items-center", "justify-center", "gap-2", if props.daily { "mt-2" } else { "" })}
            data-spotlight-actions=""
        >
            {props.leading.clone()}
            if !props.daily {
                <SpotlightWordSetAction word_id={props.word_id} />
            }
            <a
                class={action_classes.clone()}
                href={props.dictionary_link.clone()}
                aria-label="Open dictionary entry"
                title="Dictionary"
            >
                <Icon
                    data={IconData::LUCIDE_BOOK_OPEN}
                    width="18px"
                    height="18px"
                />
                if labels { {"Dictionary"} }
            </a>
            {for lexical_actions.into_iter().map(|action| html! {
                <a
                    key={action.id.clone()}
                    data-lexical-entry-action={action.id}
                    class={action_classes.clone()}
                    href={action.href}
                    aria-label={action.label}
                    title={action.label}
                >
                    <Icon
                        data={action.icon}
                        width="18px"
                        height="18px"
                    />
                    if labels { {action.label} }
                </a>
            })}
            if props.ai_configured {
                <a
                    data-example-sentence=""
                    href={props.sentences_link.clone()}
                    aria-label="Generate sentences"
                    title="Generate sentences"
                    class={action_classes.clone()}
                >
                    <Icon
                        data={IconData::LUCIDE_WAND_2}
                        width="18px"
                        height="18px"
                    />
                    if labels { {"Sentences"} }
                </a>
            } else if props.daily {
                <span
                    data-sentences-unavailable=""
                    title="Choose an AI model in Settings to generate sentences"
                    role="note"
                    aria-label="Sentences unavailable until an AI model is configured"
                    class="grid size-10 place-items-center rounded-lg border border-line text-muted opacity-50"
                >
                    <Icon
                        data={IconData::LUCIDE_WAND_2}
                        width="18px"
                        height="18px"
                    />
                </span>
            }
        </div>
    }
}
