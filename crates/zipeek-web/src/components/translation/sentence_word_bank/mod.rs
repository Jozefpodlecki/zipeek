mod answer_tiles;
mod available_tiles;
use self::{answer_tiles::AnswerTiles, available_tiles::AvailableTiles};
use yew::prelude::*;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum WordBankPresentation {
    #[default]
    Guided,
    Compact,
    Builder,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct BoundaryWordHints {
    pub first: Option<usize>,
    pub last: Option<usize>,
}

impl BoundaryWordHints {
    pub fn contains_first(self, index: usize) -> bool {
        self.first == Some(index)
    }

    pub fn contains_last(self, index: usize) -> bool {
        self.last == Some(index)
    }
}

#[derive(Properties, PartialEq)]
pub struct SentenceWordBankProps {
    pub words: Vec<String>,
    #[prop_or_default]
    pub pinyin: Vec<String>,
    #[prop_or_default]
    pub transformation: bool,
    #[prop_or_default]
    pub exercise_sizing: bool,
    #[prop_or_default]
    pub target_language: String,
    pub order: Vec<usize>,
    pub selected: Vec<usize>,
    pub disabled: bool,
    #[prop_or_default]
    pub presentation: WordBankPresentation,
    #[prop_or_default]
    pub boundary_hints: BoundaryWordHints,
    pub on_add: Callback<usize>,
    pub on_remove: Callback<usize>,
    pub on_reorder: Callback<(usize, usize)>,
    #[prop_or_default]
    pub on_move_to_end: Option<Callback<usize>>,
}

#[function_component(SentenceWordBank)]
pub fn sentence_word_bank(props: &SentenceWordBankProps) -> Html {
    let dragging = use_state(|| None::<usize>);
    html! {
        <div
            data-component="sentence-word-bank"
            class="flex flex-col gap-5"
        >
            <AnswerTiles
                words={props.words.clone()}
                pinyin={props.pinyin.clone()} transformation={props.transformation} exercise_sizing={props.exercise_sizing}
                target_language={props.target_language.clone()}
                selected={props.selected.clone()}
                disabled={props.disabled}
                presentation={props.presentation}
                boundary_hints={props.boundary_hints}
                on_add={props.on_add.clone()}
                on_remove={props.on_remove.clone()}
                on_reorder={props.on_reorder.clone()}
                on_move_to_end={props.on_move_to_end.clone()}
                dragging={dragging.clone()}
            />
            <AvailableTiles
                words={props.words.clone()}
                pinyin={props.pinyin.clone()} transformation={props.transformation} exercise_sizing={props.exercise_sizing}
                order={props.order.clone()}
                selected={props.selected.clone()}
                disabled={props.disabled}
                on_add={props.on_add.clone()}
                on_remove={props.on_remove.clone()}
                dragging={dragging}
                target_language={props.target_language.clone()}
                presentation={props.presentation}
                boundary_hints={props.boundary_hints}
            />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::BoundaryWordHints;

    #[test]
    fn hints_are_opt_in_and_preserve_tile_identity() {
        let none = BoundaryWordHints::default();
        assert!(!none.contains_first(0));
        assert!(!none.contains_last(0));
        let hints = BoundaryWordHints {
            first: Some(2),
            last: Some(4),
        };
        assert!(hints.contains_first(2));
        assert!(hints.contains_last(4));
        assert!(!hints.contains_first(4));
    }

    #[test]
    fn one_word_answer_may_have_both_hints() {
        let hints = BoundaryWordHints {
            first: Some(0),
            last: Some(0),
        };
        assert!(hints.contains_first(0) && hints.contains_last(0));
    }
}
