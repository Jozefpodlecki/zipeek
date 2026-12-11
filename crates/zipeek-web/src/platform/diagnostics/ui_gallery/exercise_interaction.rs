use crate::practice::{
    ExerciseReview, ExerciseReviewSlot, FeedbackVerdict, ReviewMode, ReviewPhase,
};
use crate::translation::{SentenceWordBank, WordBankPresentation};
use yew::prelude::*;
use zipeek_core::sentence_tiles::{TileMove, apply_tile_move};
use zipeek_ui::button::Button;
use zipeek_ui::layout::{Panel, PanelStyle};
use zipeek_ui::typography::Typography;

#[function_component(ExerciseInteractionExamples)]
pub fn exercise_interaction_examples() -> Html {
    let selected = use_state_eq(|| vec![0usize, 1, 2]);
    let phase = use_state_eq(|| ReviewPhase::Awaiting);
    let words = ["They", "went", "to", "the", "countryside", "together."]
        .map(str::to_owned)
        .to_vec();
    let move_tile = {
        let selected = selected.clone();
        let count = words.len();
        Callback::from(move |action: TileMove| {
            selected.set(apply_tile_move(&selected, count, action))
        })
    };
    let awaiting = {
        let phase = phase.clone();
        Callback::from(move |_: MouseEvent| phase.set(ReviewPhase::Awaiting))
    };
    let reviewing = {
        let phase = phase.clone();
        Callback::from(move |_: MouseEvent| phase.set(ReviewPhase::Reviewing))
    };
    let reviewed = {
        let phase = phase.clone();
        Callback::from(move |_: MouseEvent| phase.set(ReviewPhase::Reviewed))
    };
    html! {
        <Panel style={PanelStyle::Standard}>
            <h4 class={Typography::Heading.class()}> {"Word bank and review"} </h4>
            <SentenceWordBank {words} order={(0..6).collect::<Vec<_>>()} selected={(*selected).clone()} disabled=false
                presentation={WordBankPresentation::Compact} target_language="en"
                on_add={move_tile.reform(TileMove::Add)} on_remove={move_tile.reform(TileMove::Remove)}
                on_reorder={move_tile.reform(|(tile,target)| TileMove::Before {tile,target})} on_move_to_end={move_tile.reform(TileMove::End)} />
            <ExerciseReviewSlot phase={*phase} mode={ReviewMode::Ai} actions={html! { <>
                <Button class="rounded-lg border border-line px-3 py-2" on_click={reviewing}>{"Reviewing"}</Button>
                <Button class="rounded-lg border border-line px-3 py-2" on_click={reviewed}>{"Result"}</Button>
            </> }}>
                <ExerciseReview reserved=true verdict={FeedbackVerdict::Correct} on_continue={awaiting}>{"The answer conveys the intended meaning."}</ExerciseReview>
            </ExerciseReviewSlot>
        </Panel>
    }
}
