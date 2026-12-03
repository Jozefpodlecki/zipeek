use yew::prelude::*;
use crate::practice::session_ui::sentence_presentation::SentenceActions;
use crate::practice::session_ui::sentence_presentation::SentenceActionKind;

#[derive(Properties, PartialEq)]
pub(super) struct AnswerActionsProps {
    pub evaluating: bool,
    pub complete: bool,
    pub on_reset: Callback<MouseEvent>,
    pub on_check: Callback<MouseEvent>,
}

#[function_component(AnswerActions)]
pub(super) fn answer_actions(props: &AnswerActionsProps) -> Html {
    html! { <SentenceActions kind={SentenceActionKind::Translation} reset={Some(props.on_reset.clone())} check={Some(props.on_check.clone())}
        has_selection=false can_check={props.complete} evaluating={props.evaluating} /> }
}
