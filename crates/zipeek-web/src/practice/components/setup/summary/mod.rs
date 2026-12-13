mod launch;
mod mode;
mod profile;
mod review;

use crate::practice::components::descriptor::descriptor;
use yew::{Html, Properties, function_component, html};
use zipeek_core::practice::ExerciseVariant;
use zipeek_exercises::practice_draft::VocabularySource;

use launch::PracticeLaunchNotice;
use mode::PracticeSummaryMode;
use profile::PracticeSummaryProfile;
use review::PracticeSummaryReview;

pub use launch::LaunchProps;
pub use mode::ModeProps;
pub use profile::ProfileProps;
pub use review::ReviewProps;

#[derive(Properties, Clone, PartialEq)]
pub struct PracticeSetupSummaryProps {
    pub launch: LaunchProps,
    pub review: ReviewProps,
    pub mode: ModeProps,
    pub profile: ProfileProps,
}

#[function_component(PracticeSetupSummary)]
pub fn summary(props: &PracticeSetupSummaryProps) -> Html {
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
                    start_error={props.launch.start_error.clone()}
                    gate_message={props.launch.gate_message.clone()}
                    missing_service={props.launch.missing_service}
                    on_retry_image={props.launch.on_retry_image.clone()}
                    image_checking={props.launch.image_checking}
                />
                <PracticeSummaryReview
                    draft={props.review.draft.clone()}
                    personal_sets={props.review.personal_sets.clone()}
                    resolution={props.review.resolution.clone()}
                    variants={props.review.variants.clone()}
                    matching_pairs={props.review.matching_pairs}
                    selection_counts={props.review.selection_counts}
                    sentence_source_label={props.review.sentence_source_label.clone()}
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
    if id == "test-exercise" {
        return "Test Exercise";
    }
    descriptor(id).map_or("Unknown exercise", |entry| entry.title)
}

fn format_label(variant: ExerciseVariant) -> &'static str {
    variant.label()
}

fn vocabulary_label(source: &VocabularySource) -> String {
    match source {
        VocabularySource::Composed(material) => format!(
            "{} collections · {} individual words{}{}",
            material.collections.len(),
            material.individual_words.len(),
            if material.dictionary.is_some() {
                " · Dictionary filters"
            } else {
                ""
            },
            if material.include_recall {
                " · Recall"
            } else {
                ""
            }
        ),
        VocabularySource::AcquiredSet(_) => "Acquired vocabulary".to_owned(),
        VocabularySource::RecallReview => "Recall review".to_owned(),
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
