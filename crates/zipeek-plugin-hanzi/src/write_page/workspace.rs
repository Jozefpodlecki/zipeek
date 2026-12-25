use zipeek_hanzi_writing_web::HanziWriting;
use zipeek_plugin_web::speech::ListenButton;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_core::Word;
use zipeek_hanzi_writing::hanzi_characters;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::layout::FlowStyle;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct WritingWorkspaceProps {
    pub word: Option<Word>,
    pub character_index: usize,
    pub on_character: Callback<usize>,
}

#[function_component(WritingWorkspace)]
pub fn writing_workspace(props: &WritingWorkspaceProps) -> Html {
    let writing_workspace_content = if let Some(word) = &props.word {
        let characters = hanzi_characters(&word.simplified);
        let selected_character = characters.get(props.character_index).copied();
        let length = characters.len();
        let previous = props.character_index.saturating_sub(1);
        let next = props.character_index.saturating_add(1);
        let on_previous = {
            let on_character = props.on_character.clone();
            Callback::from(move |_: MouseEvent| on_character.emit(previous))
        };
        let on_next = {
            let on_character = props.on_character.clone();
            Callback::from(move |_: MouseEvent| on_character.emit(next))
        };
        html! {
            <div class="flex min-h-0 flex-col gap-2">
                <header
                    class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-line bg-surface px-4 py-3"
                    data-write-hanzi-selectable-header=""
                >
                    <div class="min-w-0 flex-1">
                        <div
                            class={FlowStyle::ActionRow.class()}
                            aria-label="Characters in the selected word"
                        >
                            {for characters.iter().enumerate().map(|(index, hanzi)| {
                                let on_character = props.on_character.clone();
                                let select = Callback::from(move |_: MouseEvent| on_character.emit(index));
                                html! {
                                    <Button
                                        key={index}
                                        label={format!("Practice character {}: {}", index + 1, hanzi)}
                                        pressed={(props.character_index == index).to_string()}
                                        class={classes!("rounded-md", "min-h-11", "min-w-11", "px-1", "py-0.5", "text-3xl", "transition-colors", "focus-visible:outline-2", "focus-visible:outline-accent", if props.character_index == index { "bg-accent-soft" } else { "text-ink" },
                                            (props.character_index == index).then_some("ring-1"),
                                            (props.character_index == index).then_some("ring-accent"),
                                            (props.character_index != index).then_some("hover:bg-raised"))}
                                        on_click={select}
                                        data={DataAttributes::default().with("data-write-hanzi-character", "")}
                                    >
                                        <>{hanzi}</>
                                    </Button>
                                }
                            })}
                            <ListenButton
                                hanzi={word.simplified.clone()}
                                pinyin={Some(AttrValue::from(word.pinyin_numeric.clone().unwrap_or_else(|| word.pinyin.clone())))}
                                compact={true}
                            />
                        </div>
                        <div class="mt-1 text-sm text-muted">{&word.pinyin}</div>
                        <p class="mt-1 break-words text-xs text-muted">{word.english.as_deref().unwrap_or("Meaning unavailable").replace('|', " · ")}</p>
                    </div>

                </header>
                if let Some(character) = selected_character {
                    <div
                        class="min-w-0"
                        data-write-hanzi-character-navigation=""
                    >
                        if length > 1 {
                            <IconButton
                                label="Previous character"
                                title="Previous character"
                                disabled={props.character_index == 0}
                                class="inline-flex size-11 shrink-0 items-center justify-center rounded-lg border border-line bg-raised disabled:opacity-35"
                                on_click={on_previous.clone()}
                                icon={IconData::LUCIDE_CHEVRON_LEFT}
                                width="20"
                                height="20"
                            />
                        }
                        <div class="studio-writing-board min-w-0">
                            <HanziWriting
                                key={format!("{}:{}", word.id.as_i32(), props.character_index)}
                                character={character.to_string()}
                            />
                        </div>
                        if length > 1 {
                            <IconButton
                                label="Next character"
                                title="Next character"
                                disabled={next >= length}
                                class="inline-flex size-11 shrink-0 items-center justify-center rounded-lg border border-line bg-raised disabled:opacity-35"
                                on_click={on_next.clone()}
                                icon={IconData::LUCIDE_CHEVRON_RIGHT}
                                width="20"
                                height="20"
                            />
                        }
                    </div>
                    if length > 1 {
                        <span
                            class="sr-only"
                            aria-live="polite"
                        >{format!("Character {} of {}", props.character_index + 1, length)}</span>
                    }
                } else {
                    <p
                        role="status"
                        class="rounded-xl border border-line bg-surface p-4 text-sm text-muted"
                    >
                        {"This entry contains no supported Hanzi characters."}
                    </p>
                }
            </div>
        }
    } else {
        html! {
            <div class="flex min-h-48 flex-col items-center justify-center gap-3 rounded-2xl border border-line bg-surface p-4 text-center">
                <span
                    aria-hidden="true"
                    class="text-5xl text-accent"
                >{"写"}</span>
                <h2 class={Typography::Subheading.class()}>{"Choose a word to begin"}</h2>
                <p class="max-w-sm text-sm text-muted">{"Select a word from the list or search for one."}</p>
            </div>
        }
    };
    html! {
        <section
            class="min-h-0 min-w-0"
            aria-label="Hanzi writing workspace"
        >
            {writing_workspace_content}
        </section>
    }
}
