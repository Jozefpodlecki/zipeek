use std::collections::BTreeSet;
use yew::prelude::*;
use zipeek_core::Word;
use zipeek_exercises::word_mosaics::MosaicTile;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct MosaicBoardProps {
    pub tiles: Vec<MosaicTile>,
    pub words: Vec<Word>,
    pub selected: Option<usize>,
    pub matched: BTreeSet<usize>,
    pub incorrect: Vec<usize>,
    pub show_pinyin: bool,
    pub hanzi_class: Classes,
    pub on_select: Callback<usize>,
}

fn first_meaning(label: &str) -> &str {
    label.split(';').next().unwrap_or(label).trim()
}

#[function_component(MosaicBoard)]
pub fn mosaic_board(props: &MosaicBoardProps) -> Html {
    html! {
        <div
            class="grid min-w-0 grid-cols-2 gap-2 sm:grid-cols-3"
            data-mosaic-board=""
        >
            {for props.tiles.iter().enumerate().map(|(index, entry)| {
                let matched = props.matched.contains(&entry.pair);
                let selected = props.selected == Some(index);
                let incorrect = props.incorrect.contains(&index);
                let short = first_meaning(&entry.label);
                let label = if entry.is_english && !short.is_empty() && !props.tiles.iter().any(|other| {
                    other.is_english && other.pair != entry.pair && first_meaning(&other.label).eq_ignore_ascii_case(short)
                }) { short } else { &entry.label };
                let select = props.on_select.reform(move |_: MouseEvent| index);
                let style = if matched {
                    classes!("matching-tile--matched")
                } else if incorrect {
                    classes!("matching-tile--incorrect", "motion-safe:animate-match-shake")
                } else if selected {
                    classes!("matching-tile--selected", "border-brand-action", "bg-accent-soft", "ring-1", "ring-brand-action")
                } else {
                    classes!("border-line", "bg-raised", "hover:border-brand-action")
                };
                html! {
                    <div
                        key={index}
                        class="relative flex min-w-0"
                    >
                        <button
                            type="button"
                            data-mosaic-tile=""
                            data-pair={entry.pair.to_string()}
                            data-meaning={entry.is_english.to_string()}
                            data-matched={matched.to_string()}
                            aria-pressed={selected.to_string()}
                            aria-label={if matched { format!("{}, matched", entry.label) } else { entry.label.clone() }}
                            onclick={select}
                            lang={if entry.is_english { "en" } else { "zh-Hans" }}
                            class={classes!("relative", "flex", "min-h-24", "w-full", "min-w-0", "flex-col", "items-center", "justify-center", "rounded-lg", "border", "px-2", "py-6", "text-center", "text-ink", "focus-visible:outline", "focus-visible:outline-accent", "transition-[background-color,border-color,box-shadow,transform]", "duration-200", "motion-reduce:transition-none", style)}
                        >
                            <span class={if entry.is_english { classes!("text-sm", "break-normal", "[overflow-wrap:anywhere]") } else { props.hanzi_class.clone() }}>{label}</span>
                            if !entry.is_english && props.show_pinyin {
                                <span class={Typography::Caption.class()}>{&props.words[entry.pair].pinyin}</span>
                            }
                        </button>
                    </div>
                }
            })}
        </div>
    }
}
