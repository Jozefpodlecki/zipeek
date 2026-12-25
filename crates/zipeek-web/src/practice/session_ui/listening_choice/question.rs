use zipeek_plugin_web::practice::feedback::AnswerState;
use crate::settings::use_preferences_service;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_exercises::listening_choice::ListeningQuestion;
use zipeek_ui::button::*;
use zipeek_ui::layout::GridStyle;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct QuestionViewProps {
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
    appearance: AnswerState,
    disabled: bool,
    on_choose: Callback<i32>,
}

#[function_component(AnswerChoice)]
fn answer_choice(props: &AnswerChoiceProps) -> Html {
    let typography = use_preferences_service().exercise_typography();
    let id = props.id;
    let on_choose = {
        let on_choose = props.on_choose.clone();
        Callback::from(move |_| on_choose.emit(id))
    };
    let class = classes!(
        "min-h-20",
        "rounded-xl",
        "border-2",
        "p-4",
        "font-semibold",
        typography.tile(),
        props.appearance.class(),
    );
    html! {
        <Button
            disabled={props.disabled}
            pressed={props.chosen.to_string()}
            class={class}
            on_click={on_choose}
        >
            <>{&props.hanzi}</>
        </Button>
    }
}

#[function_component(QuestionView)]
pub fn question_view(props: &QuestionViewProps) -> Html {
    let verdict = props.answer.and_then(|id| props.question.grade(id).ok());
    html! {
        <div class="space-y-4">
            <IconButton
                class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white focus-visible:outline-2 focus-visible:outline-accent"
                title="Play Mandarin audio"
                label="Play Mandarin audio"
                on_click={props.on_play.clone()}
                icon={IconData::LUCIDE_VOLUME_2}
                width="20"
                height="20"
            />
            <div
                role="group"
                aria-label="Choose the correct answer"
                class={GridStyle::ThreeColumns.class()}
            >
                {for props.question.choices.iter().map(|choice| html! {
                    <AnswerChoice
                        key={choice.id}
                        id={choice.id}
                        hanzi={choice.hanzi.clone()}
                        chosen={props.answer == Some(choice.id)}
                        appearance={AnswerState::for_choice(verdict, props.answer == Some(choice.id), choice.id == props.question.correct_id)}
                        disabled={props.answer.is_some()}
                        on_choose={props.on_choose.clone()}
                    />
                })}
            </div>
            {if let Some(correct) = verdict {
                html! {
                    <p
                        role="status"
                        class={Typography::Heading.class()}
                    >
                        {if correct { "Correct!" } else { "Not quite." }}
                        {format!(" The answer is {}.", props.question.spoken_hanzi)}
                    </p>
                }
            } else { Html::default() }}
        </div>
    }
}
