use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AnswerState {
    Neutral,
    Selected,
    Correct,
    Incorrect,
    Inactive,
}

impl AnswerState {
    pub fn for_choice(verdict: Option<bool>, selected: bool, correct: bool) -> Self {
        match verdict {
            Some(_) if correct => Self::Correct,
            Some(false) if selected => Self::Incorrect,
            Some(_) => Self::Inactive,
            None if selected => Self::Selected,
            None => Self::Neutral,
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Self::Neutral => {
                "border-line bg-raised text-ink hover:border-brand-action hover:bg-accent-soft"
            }
            Self::Selected => "border-brand-action bg-accent-soft text-ink",
            Self::Correct => "border-practice-correct bg-practice-correct/15 text-ink",
            Self::Incorrect => "border-practice-incorrect bg-practice-incorrect/15 text-ink",
            Self::Inactive => "border-line bg-raised/60 text-muted",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FeedbackVerdict {
    Correct,
    Partial,
    Incorrect,
}

impl FeedbackVerdict {
    fn label(self) -> &'static str {
        match self {
            Self::Correct => "Correct",
            Self::Partial => "Partially correct",
            Self::Incorrect => "Not quite",
        }
    }

    fn visual_class(self) -> &'static str {
        match self {
            Self::Correct => "border-practice-correct/50",
            Self::Partial => "border-practice-partial/50",
            Self::Incorrect => "border-practice-incorrect/50",
        }
    }

    fn status(self) -> &'static str {
        match self {
            Self::Correct => "correct",
            Self::Partial => "partial",
            Self::Incorrect => "incorrect",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct ExerciseFeedbackProps {
    pub verdict: FeedbackVerdict,
    #[prop_or_default]
    pub theme_neutral: bool,
    #[prop_or_default]
    pub reserved: bool,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(ExerciseFeedback)]
pub fn exercise_feedback(props: &ExerciseFeedbackProps) -> Html {
    html! {
        <section
            class={classes!(if props.reserved { "flex min-h-0 flex-1 flex-col gap-2" } else { "space-y-3 rounded-xl border bg-raised/50 p-4" }, (!props.reserved).then_some(if props.theme_neutral { "border-line" } else { props.verdict.visual_class() }))}
            role="status"
            aria-live="polite"
            aria-atomic="true"
            data-practice-feedback=""
            data-practice-feedback-verdict={props.verdict.status()}
        >
            <p class="flex shrink-0 items-center gap-2 font-semibold text-ink">
                if props.theme_neutral || props.reserved { <Icon data={match props.verdict { FeedbackVerdict::Correct => IconData::LUCIDE_CHECK, FeedbackVerdict::Partial => IconData::LUCIDE_MINUS, FeedbackVerdict::Incorrect => IconData::LUCIDE_X }} width="18" height="18" class={if props.theme_neutral { "text-accent" } else { match props.verdict { FeedbackVerdict::Correct => "text-practice-correct", FeedbackVerdict::Partial => "text-practice-partial", FeedbackVerdict::Incorrect => "text-practice-incorrect" } }} /> }
                {props.verdict.label()}
            </p>
            {for props.children.iter()}
        </section>
    }
}

#[derive(Properties, PartialEq)]
pub struct ExercisePrimaryActionProps {
    pub label: AttrValue,
    #[prop_or_default]
    pub translation: bool,
    #[prop_or_default]
    pub sentence_transformation: bool,
    #[prop_or_default]
    pub vocabulary: bool,
    pub on_activate: Callback<MouseEvent>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(ExercisePrimaryAction)]
pub fn exercise_primary_action(props: &ExercisePrimaryActionProps) -> Html {
    html! {
        <Button
            class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white hover:bg-brand-hover disabled:cursor-theme-disabled disabled:opacity-40 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
            on_click={props.on_activate.clone()}
            disabled={props.disabled}
            title={props.label.clone()}
            label={props.label.clone()}
            data={DataAttributes::default().with("data-practice-primary-action", "").with("data-generated-translation-check", props.translation.then_some("")).with("data-sentence-transformation-check", props.sentence_transformation.then_some("")).with("data-exercise-check", props.vocabulary.then_some(""))}
        >
            if props.children.is_empty() { <Icon data={IconData::LUCIDE_CHECK} width="20" height="20" /> } else { {for props.children.iter()} }
        </Button>
    }
}

#[derive(Properties, PartialEq)]
pub struct ExerciseSubmitActionProps {
    pub label: AttrValue,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub spot_mistake: bool,
}

#[function_component(ExerciseSubmitAction)]
pub fn exercise_submit_action(props: &ExerciseSubmitActionProps) -> Html {
    html! {
        <button
            type="submit"
            class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white hover:bg-brand-hover disabled:cursor-theme-disabled disabled:opacity-40 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
            disabled={props.disabled}
            title={props.label.clone()}
            aria-label={props.label.clone()}
            data-practice-primary-action=""
            data-spot-mistake-check={props.spot_mistake.then_some("")}
        >
            <Icon
                data={IconData::LUCIDE_CHECK}
                width="20"
                height="20"
            />
        </button>
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContinueExerciseKind {
    #[default]
    Generic,
    LocalQuiz,
    SentenceBuilder,
    WordMosaics,
    CharacterBuilder,
    ListeningChoice,
    Speaking,
    CharacterHunt,
    SpotMistake,
    SentenceTransformation,
}

impl ContinueExerciseKind {
    pub const fn key(self) -> Option<&'static str> {
        match self {
            Self::Generic => None,
            Self::LocalQuiz => Some("local-quiz"),
            Self::SentenceBuilder => Some("sentence-builder"),
            Self::WordMosaics => Some("word-mosaics"),
            Self::CharacterBuilder => Some("character-builder"),
            Self::ListeningChoice => Some("listening-choice"),
            Self::Speaking => Some("speaking"),
            Self::CharacterHunt => Some("character-hunt"),
            Self::SpotMistake => Some("spot-mistake"),
            Self::SentenceTransformation => Some("sentence-transformation"),
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct ContinueExerciseProps {
    pub on_continue: Callback<MouseEvent>,
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub kind: ContinueExerciseKind,
    #[prop_or_default]
    pub reserved: bool,
}

#[function_component(ContinueExercise)]
pub fn continue_exercise(props: &ContinueExerciseProps) -> Html {
    let label = props
        .label
        .clone()
        .unwrap_or_else(|| AttrValue::from("Continue session"));

    html! {
        <div
            class="flex shrink-0 flex-wrap items-center justify-end gap-3"
            data-practice-actions=""
            data-exercise-review-actions={props.reserved.then_some("")}
        >
            <IconButton
                class="inline-flex size-11 shrink-0 items-center justify-center rounded-lg bg-brand-action text-white hover:bg-brand-hover disabled:cursor-theme-disabled disabled:opacity-40 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
                title={label.clone()}
                label={label}
                on_click={props.on_continue.clone()}
                disabled={props.disabled}
                data={DataAttributes::default().with("data-practice-continue", "").with("data-exercise-kind", props.kind.key())}
                icon={IconData::LUCIDE_ARROW_RIGHT}
                width="18"
                height="18"
            />
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct ExerciseReviewProps {
    pub verdict: FeedbackVerdict,
    #[prop_or_default]
    pub theme_neutral: bool,
    #[prop_or_default]
    pub reserved: bool,
    pub on_continue: Callback<MouseEvent>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub kind: ContinueExerciseKind,
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(ExerciseReview)]
pub fn exercise_review(props: &ExerciseReviewProps) -> Html {
    html! {
        <ExerciseFeedback
            verdict={props.verdict}
            theme_neutral={props.theme_neutral}
            reserved={props.reserved}
        >
            if props.reserved {
                <div
                    class="min-h-0 flex-1 space-y-1 overflow-y-auto break-words pr-1"
                    tabindex="0"
                    role="region"
                    aria-label="Answer feedback"
                    data-exercise-review-body=""
                >{for props.children.iter()}</div>
            } else {
                {for props.children.iter()}
            }
            <ContinueExercise
                on_continue={props.on_continue.clone()}
                disabled={props.disabled}
                label={props.label.clone()}
                kind={props.kind}
                reserved={props.reserved}
            />
        </ExerciseFeedback>
    }
}
