mod answer_tiles;
mod available_tiles;
use self::{answer_tiles::AnswerTiles, available_tiles::AvailableTiles};
use yew::prelude::*;
use zipeek_ui::interaction::*;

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
    #[prop_or_default]
    pub answer_slots: Option<usize>,
    #[prop_or_default]
    pub group_starts: Vec<usize>,
    pub disabled: bool,
    #[prop_or_default]
    pub presentation: WordBankPresentation,
    #[prop_or_default]
    pub boundary_hints: BoundaryWordHints,
    pub on_add: Callback<usize>,
    pub on_remove: Callback<usize>,
    pub on_reorder: Callback<(usize, usize)>,
    pub on_move_to_end: Callback<usize>,
}

#[function_component(SentenceWordBank)]
pub fn sentence_word_bank(props: &SentenceWordBankProps) -> Html {
    let on_drop = {
        let selected = props.selected.clone();
        let add_end = props.on_move_to_end.clone();
        let remove = props.on_remove.clone();
        let reorder = props.on_reorder.clone();
        let capacity = props.answer_slots;
        let disabled = props.disabled;
        Callback::from(move |drop: SortDrop| {
            if disabled {
                return;
            }
            match drop.zone {
                SortZone::Pool if selected.contains(&drop.item) => remove.emit(drop.item),
                SortZone::Ordered
                    if selected.contains(&drop.item)
                        || capacity.is_none_or(|limit| selected.len() < limit) =>
                {
                    match drop.before {
                        Some(target) => reorder.emit((drop.item, target)),
                        None => add_end.emit(drop.item),
                    }
                }
                _ => {}
            }
        })
    };
    let sort = use_pointer_sort(
        !props.disabled,
        props.words.clone(),
        props.selected.clone(),
        on_drop,
    );
    html! {
        <div
            data-component="sentence-word-bank"
            class="relative flex flex-col gap-5"
            data-pointer-sort=""
            ref={sort.root.clone()}
            onpointerdown={sort.down.clone()}
            onpointermove={sort.motion.clone()}
            onpointerup={sort.up.clone()}
            onpointercancel={sort.cancel.clone()}
            onlostpointercapture={sort.cancel.clone()}
            onkeydown={sort.keydown.clone()}
            data-pointer-sort-active={sort.source.is_some().then_some("")}
        >
            <AnswerTiles
                words={props.words.clone()}
                pinyin={props.pinyin.clone()}
                transformation={props.transformation}
                exercise_sizing={props.exercise_sizing}
                target_language={props.target_language.clone()}
                selected={props.selected.clone()}
                answer_slots={props.answer_slots}
                group_starts={props.group_starts.clone()}
                disabled={props.disabled}
                presentation={props.presentation}
                boundary_hints={props.boundary_hints}
                on_remove={props.on_remove.clone()}
                on_reorder={props.on_reorder.clone()}
                click_allowed={sort.click_allowed.clone()}
                drag_source={sort.source.filter(|(zone, _)| *zone == SortZone::Ordered).map(|(_, id)| id)}
            />
            <AvailableTiles
                words={props.words.clone()}
                pinyin={props.pinyin.clone()}
                transformation={props.transformation}
                exercise_sizing={props.exercise_sizing}
                order={props.order.clone()}
                selected={props.selected.clone()}
                disabled={props.disabled}
                at_capacity={props.answer_slots.is_some_and(|count| props.selected.len() >= count)}
                on_add={props.on_add.clone()}
                click_allowed={sort.click_allowed.clone()}
                drag_source={sort.source.filter(|(zone, _)| *zone == SortZone::Pool).map(|(_, id)| id)}
                target_language={props.target_language.clone()}
                presentation={props.presentation}
                boundary_hints={props.boundary_hints}
            />
            {sort.overlay}
        </div>
    }
}
