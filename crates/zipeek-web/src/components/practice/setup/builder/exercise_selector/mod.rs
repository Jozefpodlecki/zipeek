mod exercise_tile;

use zipeek_exercises::definition::is_quick_exercise;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_exercises::{definition::required_external_services, practice_draft::PracticeDraft};

use self::exercise_tile::ExerciseTile;

use crate::components::practice::descriptor::EXERCISES;

pub(in crate::components::practice::setup) fn eligible_exercise_ids(advanced: bool, skill: Option<&str>) -> Vec<&'static str> {
    EXERCISES.iter()
        .filter(|exercise| (advanced || is_quick_exercise(exercise.id))
            && skill.is_none_or(|selected| exercise.category.slug() == selected))
        .map(|exercise| exercise.id)
        .collect()
}

#[derive(Properties, PartialEq)]
pub(super) struct ExerciseSelectorProps {
    pub draft: PracticeDraft,
    pub advanced: bool,
    pub active_skill: Option<&'static str>,
    pub on_toggle: Callback<&'static str>,
}

#[function_component(ExerciseSelector)]
pub(super) fn exercise_selector(props: &ExerciseSelectorProps) -> Html {
    html! {
        <section
            class="flex min-h-0 flex-col gap-3"
            data-component="practice-builder"
        >
            <div
                role="group"
                aria-label="Choose exercise types"
                data-practice-tabs=""
                tabindex="0"
                class="rounded-xl focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
            >
                <div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                    {for EXERCISES.iter()
                        .filter(|exercise| (props.advanced || is_quick_exercise(exercise.id)) && props.active_skill.is_none_or(|selected| exercise.category.slug() == selected))
                        .map(|exercise| {
                        html! {
                            <ExerciseTile
                                key={exercise.id}
                                id={exercise.id}
                                title={exercise.title}
                                description={exercise.description}
                                icon={exercise.icon}
                                tab={exercise.tab}
                                selected={props.draft.has_exercise(exercise.id)}
                                services={required_external_services(exercise.id)}
                                on_toggle={props.on_toggle.clone()}
                            />
                        }
                        })}
                    {if cfg!(debug_assertions) && props.active_skill.is_none() {
                        html! { <ExerciseTile
                        key="test-exercise"
                        id="test-exercise"
                        title="Test Exercise"
                        description="Debug-only loading and waiting-game exercise inside Practice sessions. Unscored."
                        icon={IconData::LUCIDE_SETTINGS}
                        tab="test-exercise"
                        selected={props.draft.has_exercise("test-exercise")}
                        services={required_external_services("test-exercise")}
                        on_toggle={props.on_toggle.clone()}
                        /> }
                    } else { Html::default() }}
                </div>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn exercise_identifiers_and_tabs_are_unique() {
        let ids: HashSet<_> = EXERCISES.iter().map(|exercise| exercise.id).collect();
        let tabs: HashSet<_> = EXERCISES.iter().map(|exercise| exercise.tab).collect();

        assert_eq!(ids.len(), EXERCISES.len());
        assert_eq!(tabs.len(), EXERCISES.len());
    }

    #[test]
    fn quick_exercises_match_the_path_description() {
        assert_eq!(EXERCISES.iter().filter(|entry| is_quick_exercise(entry.id)).count(), 9);
        assert!(is_quick_exercise("write-hanzi"));
        assert!(is_quick_exercise("listening-choice"));
        assert!(!is_quick_exercise("sentence-translation"));
        assert!(!is_quick_exercise("sentence-builder"));
        assert!(!is_quick_exercise("spot-mistake"));
    }

    #[test]
    fn every_exercise_is_available_from_practice_selection() {
        assert_eq!(EXERCISES.len(), 20);
        assert!(
            EXERCISES
                .iter()
                .any(|exercise| exercise.id == "write-hanzi")
        );
        assert!(
            EXERCISES
                .iter()
                .any(|exercise| exercise.id == "listening-choice")
        );
        assert!(
            !EXERCISES
                .iter()
                .any(|exercise| exercise.id == "handwriting-recall")
        );
        assert!(
            EXERCISES
                .iter()
                .any(|exercise| exercise.id == "spot-mistake" && exercise.tab == "spot-mistake")
        );
        assert!(EXERCISES.iter().any(
            |exercise| exercise.id == "sentence-builder" && exercise.tab == "sentence-builder"
        ));
        assert!(
            EXERCISES
                .iter()
                .any(|exercise| exercise.id == "sentence-transformation"
                    && exercise.tab == "sentence-transformation")
        );
        assert!(EXERCISES.iter().any(|exercise| exercise.id == "speaking"));
        assert!(
            EXERCISES
                .iter()
                .any(|exercise| exercise.id == "image-vocabulary")
        );
    }
}
