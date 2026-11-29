use yew::prelude::*;
use zipeek_exercises::listening_choice::ListeningQuestion;

#[derive(Properties, PartialEq)]
pub(super) struct QuestionViewProps {
    pub question: ListeningQuestion,
    pub answer: Option<i32>,
    pub on_play: Callback<MouseEvent>,
    pub on_choose: Callback<i32>,
}

#[derive(Properties, PartialEq)]
struct AnswerChoiceProps {
    id: i32,
    hanzi: String,
    chosen: bool,
    correct: bool,
    disabled: bool,
    on_choose: Callback<i32>,
}

#[function_component(AnswerChoice)]
fn answer_choice(props: &AnswerChoiceProps) -> Html {
    let id = props.id;
    let on_choose = {
        let on_choose = props.on_choose.clone();
        Callback::from(move |_| on_choose.emit(id))
    };
    let class = classes!(
        "min-h-20", "rounded-xl", "border-2", "p-4", "text-2xl", "font-semibold",
        if props.correct { "border-green-600" }
        else if props.chosen { "border-brand-action" }
        else { "border-line" },
    );
    html! {
        <button
            type="button"
            disabled={props.disabled}
            aria-pressed={props.chosen.to_string()}
            class={class}
            onclick={on_choose}
        >
            {&props.hanzi}
        </button>
    }
}

#[function_component(QuestionView)]
pub(super) fn question_view(props: &QuestionViewProps) -> Html {
    let verdict = props.answer.and_then(|id| props.question.grade(id).ok());
    html! {
        <div class="space-y-4">
            <button
                type="button"
                class="rounded-lg bg-brand-action px-5 py-3 font-semibold text-white"
                onclick={props.on_play.clone()}
            >
                {"▶ Play Mandarin audio"}
            </button>
            <div role="group" aria-label="Choose the word you heard" class="grid gap-3 sm:grid-cols-3">
                {for props.question.choices.iter().map(|choice| html! {
                    <AnswerChoice
                        key={choice.id}
                        id={choice.id}
                        hanzi={choice.hanzi.clone()}
                        chosen={props.answer == Some(choice.id)}
                        correct={verdict.is_some() && choice.id == props.question.correct_id}
                        disabled={props.answer.is_some()}
                        on_choose={props.on_choose.clone()}
                    />
                })}
            </div>
            {if let Some(correct) = verdict {
                html! {
                    <p role="status" class="font-semibold">
                        {if correct { "Correct!" } else { "Not quite." }}
                        {format!(" The answer is {}.", props.question.spoken_hanzi)}
                    </p>
                }
            } else { Html::default() }}
        </div>
    }
}
