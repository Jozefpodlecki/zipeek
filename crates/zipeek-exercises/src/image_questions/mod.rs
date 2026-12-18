mod eligibility;
mod generation;
mod model;

pub(crate) use eligibility::confusable;
pub use eligibility::{
    candidates_from_dictionary, visual_prompt_for_subject, visual_subject_for_gloss,
};
pub use generation::{compatible_candidates, prepare, prepare_assessed};
pub use model::{
    AssessedVisual,
    ASSESSED_VISUAL_SEARCH_LIMIT,
    ImageQuestion, ImageQuestionError, ImageQuestionMode, ImageVocabularyOptions, VisualWord,
    toggle_selection,
};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod assessed_tests;
