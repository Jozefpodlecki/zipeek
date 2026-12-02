use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum FeedbackVerdict {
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
            Self::Correct => "border-green-500/40",
            Self::Partial => "border-amber-500/40",
            Self::Incorrect => "border-red-500/40",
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
pub(super) struct ExerciseFeedbackProps {
    pub verdict: FeedbackVerdict,
    #[prop_or_default]
    pub theme_neutral: bool,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(ExerciseFeedback)]
pub(super) fn exercise_feedback(props: &ExerciseFeedbackProps) -> Html {
    html! {
        <section
            class={classes!("space-y-3", "rounded-xl", "border", "bg-raised/50", "p-4", if props.theme_neutral { "border-line" } else { props.verdict.visual_class() })}
            role="status"
            aria-live="polite"
            aria-atomic="true"
            data-practice-feedback=""
            data-practice-feedback-verdict={props.verdict.status()}
        >
            <p class="flex items-center gap-2 font-semibold text-ink">
                if props.theme_neutral { <Icon data={match props.verdict { FeedbackVerdict::Correct => IconData::LUCIDE_CHECK, FeedbackVerdict::Partial => IconData::LUCIDE_MINUS, FeedbackVerdict::Incorrect => IconData::LUCIDE_X }} width="18" height="18" class="text-accent" /> }
                {props.verdict.label()}
            </p>
            {for props.children.iter()}
        </section>
    }
}

#[derive(Properties, PartialEq)]
pub(super) struct ExercisePrimaryActionProps {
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
pub(super) fn exercise_primary_action(props: &ExercisePrimaryActionProps) -> Html {
    html! {
        <button
            type="button"
            class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white hover:bg-brand-hover disabled:cursor-not-allowed disabled:opacity-40 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
            onclick={props.on_activate.clone()}
            disabled={props.disabled}
            title={props.label.clone()} aria-label={props.label.clone()}
            data-practice-primary-action=""
            data-generated-translation-check={props.translation.then_some("")}
            data-sentence-transformation-check={props.sentence_transformation.then_some("")}
            data-exercise-check={props.vocabulary.then_some("")}
        >
            if props.children.is_empty() { <Icon data={IconData::LUCIDE_CHECK} width="20" height="20" /> } else { {for props.children.iter()} }
        </button>
    }
}

#[derive(Properties, PartialEq)]
pub(super) struct ExerciseSubmitActionProps {
    pub label: AttrValue,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub spot_mistake: bool,
}

#[function_component(ExerciseSubmitAction)]
pub(super) fn exercise_submit_action(props: &ExerciseSubmitActionProps) -> Html {
    html! {
        <button
            type="submit"
            class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white hover:bg-brand-hover disabled:cursor-not-allowed disabled:opacity-40 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
            disabled={props.disabled}
            title={props.label.clone()} aria-label={props.label.clone()}
            data-practice-primary-action=""
            data-spot-mistake-check={props.spot_mistake.then_some("")}
        >
            <Icon data={IconData::LUCIDE_CHECK} width="20" height="20" />
        </button>
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ContinueExerciseKind {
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
    pub(crate) const fn key(self) -> Option<&'static str> {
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
pub(crate) struct ContinueExerciseProps {
    pub on_continue: Callback<MouseEvent>,
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub kind: ContinueExerciseKind,
}

#[function_component(ContinueExercise)]
pub(crate) fn continue_exercise(props: &ContinueExerciseProps) -> Html {
    let label = props
        .label
        .clone()
        .unwrap_or_else(|| AttrValue::from("Continue session"));

    html! {
        <div
            class="flex flex-wrap items-center justify-end gap-3 pt-1"
            data-practice-actions=""
        >
            <button
                type="button"
                class="inline-flex size-11 shrink-0 items-center justify-center rounded-lg bg-brand-action text-white hover:bg-brand-hover disabled:cursor-not-allowed disabled:opacity-40 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
                title={label.clone()}
                aria-label={label}
                onclick={props.on_continue.clone()}
                disabled={props.disabled}
                data-practice-continue=""
                data-exercise-kind={props.kind.key()}
            >
                <Icon
                    data={IconData::LUCIDE_ARROW_RIGHT}
                    width="18"
                    height="18"
                />
            </button>
        </div>
    }
}

/// A single reviewed exercise lifecycle boundary: verdict, explanation, and the
/// primary Continue action remain together. Evaluation belongs to each exercise;
/// this component does not infer correctness or attempt evidence.
#[derive(Properties, PartialEq)]
pub(super) struct ExerciseReviewProps {
    pub verdict: FeedbackVerdict,
    #[prop_or_default]
    pub theme_neutral: bool,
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
pub(super) fn exercise_review(props: &ExerciseReviewProps) -> Html {
    html! {
        <ExerciseFeedback verdict={props.verdict} theme_neutral={props.theme_neutral}>
            {for props.children.iter()}
            <ContinueExercise
                on_continue={props.on_continue.clone()}
                disabled={props.disabled}
                label={props.label.clone()}
                kind={props.kind}
            />
        </ExerciseFeedback>
    }
}

#[cfg(test)]
mod tests {
    use super::FeedbackVerdict;

    #[test]
    fn feedback_verdicts_have_distinct_accessible_labels_and_statuses() {
        let values = [
            (FeedbackVerdict::Correct, "Correct", "correct"),
            (FeedbackVerdict::Partial, "Partially correct", "partial"),
            (FeedbackVerdict::Incorrect, "Not quite", "incorrect"),
        ];
        for (verdict, expected_label, expected_status) in values {
            assert_eq!(verdict.label(), expected_label);
            assert_eq!(verdict.status(), expected_status);
        }
    }
}

#[cfg(test)]
mod continue_kind_tests {
    use std::collections::BTreeSet;
    use super::ContinueExerciseKind;

    #[test]
    fn continuation_kinds_have_stable_unique_identifiers() {
        let kinds = [
            ContinueExerciseKind::LocalQuiz,
            ContinueExerciseKind::SentenceBuilder,
            ContinueExerciseKind::WordMosaics,
            ContinueExerciseKind::CharacterBuilder,
            ContinueExerciseKind::ListeningChoice,
            ContinueExerciseKind::Speaking,
            ContinueExerciseKind::CharacterHunt,
            ContinueExerciseKind::SpotMistake,
            ContinueExerciseKind::SentenceTransformation,
        ];
        let mut identifiers = BTreeSet::new();
        for kind in kinds {
            let identifier = kind.key().expect("Named exercise has an identifier");
            assert!(identifiers.insert(identifier));
        }
        assert_eq!(ContinueExerciseKind::Generic.key(), None);
    }
}
