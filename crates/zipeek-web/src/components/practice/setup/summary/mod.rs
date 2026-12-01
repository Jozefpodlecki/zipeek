mod launch;
mod mode;
mod profile;
mod review;

use yew::prelude::*;
use zipeek_core::practice::ExerciseVariant;
use zipeek_exercises::practice_draft::VocabularySource;

use launch::PracticeLaunchNotice;
use mode::PracticeSummaryMode;
use profile::PracticeSummaryProfile;
use review::PracticeSummaryReview;

pub(crate) use launch::LaunchProps;
pub(crate) use mode::ModeProps;
pub(crate) use profile::ProfileProps;
pub(crate) use review::ReviewProps;

#[derive(Properties, Clone, PartialEq)]
pub(crate) struct PracticeSetupSummaryProps {
    pub launch: LaunchProps,
    pub review: ReviewProps,
    pub mode: ModeProps,
    pub profile: ProfileProps,
}

#[function_component(PracticeSetupSummary)]
pub(crate) fn summary(props: &PracticeSetupSummaryProps) -> Html {
    html! {
        <section
            role="tabpanel"
            data-practice-step-panel="summary"
            class="space-y-3"
        >
            <div
                class="rounded-2xl border border-line bg-surface p-3 space-y-3 sm:p-4"
            >
                <PracticeLaunchNotice
                    can_start={props.launch.can_start}
                    start_failed={props.launch.start_failed}
                    gate_message={props.launch.gate_message.clone()}
                    missing_service={props.launch.missing_service}
                    on_retry_image={props.launch.on_retry_image.clone()}
                    image_checking={props.launch.image_checking}
                />
                <PracticeSummaryReview
                    draft={props.review.draft.clone()}
                    variants={props.review.variants.clone()}
                    matching_pairs={props.review.matching_pairs}
                    on_edit_exercises={props.review.on_edit_exercises.clone()}
                />
                <PracticeSummaryMode
                    draft={props.mode.draft.clone()}
                    on_length={props.mode.on_length.clone()}
                />
                <PracticeSummaryProfile
                    draft={props.profile.draft.clone()}
                    profile_name={props.profile.profile_name.clone()}
                    profile_error={props.profile.profile_error.clone()}
                    profile_saved_notice={props.profile.profile_saved_notice.clone()}
                    loaded_profile={props.profile.loaded_profile.clone()}
                    profile_advanced={props.profile.profile_advanced}
                    profile_options={props.profile.profile_options}
                    on_profile_name={props.profile.on_profile_name.clone()}
                    on_save_profile={props.profile.on_save_profile.clone()}
                />
            </div>
        </section>
    }
}

fn exercise_label(id: &str) -> &str {
    match id {
        "matching" => "Matching",
        #[cfg(debug_assertions)]
        "test-exercise" => "Test Exercise",
        "multiple-choice" => "Multiple choice",
        "sentence-translation" => "Sentence translation",
        "story-builder" => "Story Builder",
        "reading-comprehension" => "Reading Comprehension",
        "conversation-practice" => "Conversation Practice",
        "speaking" => "Pronunciation",
        "listening-choice" => "Listening",
        "image-vocabulary" => "Picture vocabulary",
        "character-hunt" => "Character Hunt",
        "type" => "Type exercise",
        "character-builder" => "Character builder",
        "word-mosaics" => "Word mosaics",
        "fill-blank" => "Fill in the Blank",
        "audio-dictation" => "Audio Dictation",
        "sentence-builder" => "Sentence Builder",
        "sentence-transformation" => "Sentence Transformation",
        "spot-mistake" => "Spot the Mistake",
        "build-hanzi" => "Build Hanzi",
        "write-hanzi" => "Write Hanzi",
        _ => "Unknown exercise",
    }
}

fn format_label(variant: ExerciseVariant) -> &'static str {
    variant.label()
}

fn vocabulary_label(source: &VocabularySource) -> String {
    match source {
        VocabularySource::PersonalSet { reference } => format!("Word Set {reference}"),
        VocabularySource::Dictionary(filters) => {
            let mut parts = Vec::new();
            if !filters.hsk.is_empty() {
                let bands = filters.hsk.len();
                parts.push(format!(
                    "{bands} HSK {}",
                    if bands == 1 { "band" } else { "bands" }
                ));
            }
            if !filters.categories.is_empty() {
                let count = filters.categories.len();
                parts.push(format!(
                    "{count} {}",
                    if count == 1 { "category" } else { "categories" }
                ));
            }
            if !filters.parts_of_speech.is_empty() {
                let count = filters.parts_of_speech.len();
                parts.push(format!(
                    "{count} {}",
                    if count == 1 {
                        "part of speech"
                    } else {
                        "parts of speech"
                    }
                ));
            }
            if parts.is_empty() {
                "Dictionary".to_owned()
            } else {
                format!("Dictionary · {}", parts.join(" · "))
            }
        }
    }
}

#[cfg(test)]
mod catalog_tests {
    use super::exercise_label;
    use zipeek_exercises::definition::DEFINITIONS;

    #[test]
    fn every_registered_exercise_has_a_summary_label() {
        for exercise in DEFINITIONS {
            assert_ne!(
                exercise_label(exercise.id),
                "Unknown exercise",
                "{}",
                exercise.id
            );
        }
    }
}
