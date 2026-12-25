use yew::prelude::*;
use yew_icons::IconData;
use zipeek_exercises::image_questions::ImageQuestionMode;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;
use zipeek_ui::typography::Typography;

use super::answer_choices::AnswerChoices;
use super::state::ImageVocabularyState;

#[derive(Properties, PartialEq)]
pub struct ImageQuestionPanelProps {
    pub session: ImageVocabularyState,
    pub on_toggle: Callback<i32>,
    pub on_check: Callback<MouseEvent>,
}

#[function_component(ImageQuestionPanel)]
pub fn image_question_panel(props: &ImageQuestionPanelProps) -> Html {
    let session = &props.session;
    let title = match session.mode {
        ImageQuestionMode::OneOfThree => "Which Hanzi matches the scene?",
        ImageQuestionMode::SelectAll => "Select every Hanzi shown in the scene",
        ImageQuestionMode::Grid(_) => "Which words are shown?",
    };
    let verdict = if session.checked {
        session
            .question
            .as_ref()
            .and_then(|question| question.grade(&session.selected).ok())
    } else {
        None
    };
    html! {
        <div class="space-y-4">
            <h2 class={Typography::SectionTitle.class()}>{title}</h2>
            if let Some(question) = &session.question {
                <AnswerChoices
                    question={question.clone()}
                    selected={session.selected.clone()}
                    checked={session.checked}
                    on_toggle={props.on_toggle.clone()}
                />
            }
            if let Some(correct) = verdict {
                <p
                    role="status"
                    class={if correct {"text-green-500"} else {"text-red-400"}}
                >
                    {if correct {"Correct!"} else {"Not quite. Review the correct answers."}}
                </p>
            }
            <IconButton
                disabled={session.checked || session.selected.is_empty()}
                on_click={props.on_check.clone()}
                class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white disabled:opacity-50"
                title="Check answer"
                label="Check answer"
                data={DataAttributes::default().with("data-image-check-answer", "true")}
                icon={IconData::LUCIDE_CHECK}
                width="20"
                height="20"
            />
        </div>
    }
}
