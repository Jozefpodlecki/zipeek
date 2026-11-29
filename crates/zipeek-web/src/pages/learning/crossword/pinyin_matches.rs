use yew::prelude::*;
use zipeek_exercises::crossword::PinyinTile;

#[derive(Properties, PartialEq)]
pub(super) struct PinyinMatchesProps {
    pub matches: Vec<PinyinTile>,
    pub on_select: Callback<usize>,
    pub on_close: Callback<()>,
}

#[function_component(PinyinMatches)]
pub(super) fn pinyin_matches(props: &PinyinMatchesProps) -> Html {
    html! {
        <div
            data-component="crossword-pinyin-matches"
            data-state={if props.matches.is_empty() { "empty" } else { "ready" }}
            class="mt-3 flex max-h-40 flex-wrap gap-2 overflow-y-auto"
            role="group"
            aria-label="Matching Hanzi"
        >
            {for props.matches.iter().take(12).map(|tile| {
                let index = tile.bank_index;
                let on_select = props.on_select.clone();
                let on_close = props.on_close.clone();
                let on_select_pinyin = Callback::from(move |_| {
                    on_select.emit(index);
                    on_close.emit(());
                });
                html! {
                    <button
                        type="button"
                        data-action="select-crossword-pinyin-match"
                        class="rounded-lg border border-line bg-surface px-3 py-2 text-sm hover:border-brand-action focus-visible:outline-2 focus-visible:outline-brand-action"
                        aria-label={format!("Select {}, tone {}", tile.character, tile.tone)}
                        onclick={on_select_pinyin}
                    >
                        <span class="block text-xl font-semibold">
                            {tile.character}
                        </span>
                        <span class="text-xs text-muted">
                            {format!("{}{}", tile.syllable, tile.tone)}
                        </span>
                    </button>
                }
            })}
            {if props.matches.is_empty() {
                html! {
                    <span class="text-sm text-muted">
                        {"No matching Hanzi"}
                    </span>
                }
            } else {
                Html::default()
            }}
        </div>
    }
}
