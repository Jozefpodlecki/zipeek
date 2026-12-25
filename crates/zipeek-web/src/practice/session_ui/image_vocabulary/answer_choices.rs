use std::collections::BTreeSet;

use yew::prelude::*;
use zipeek_exercises::image_questions::*;

use crate::practice::components::image_answer_grid::ImageAnswerGrid;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub question: ImageQuestion,
    pub selected: BTreeSet<i32>,
    pub checked: bool,
    pub on_toggle: Callback<i32>,
}

#[function_component(AnswerChoices)]
pub fn answer_choices(props: &Props) -> Html {
    let columns = match props.question.mode {
        ImageQuestionMode::Grid(options) => options.grid_size,
        ImageQuestionMode::OneOfThree | ImageQuestionMode::SelectAll => 3,
    };
    html! {
        <ImageAnswerGrid
            words={props.question.options.clone()}
            selected={props.selected.clone()}
            columns={columns}
            checked={props.checked}
            disabled={false}
            on_toggle={props.on_toggle.clone()}
        />
    }
}
