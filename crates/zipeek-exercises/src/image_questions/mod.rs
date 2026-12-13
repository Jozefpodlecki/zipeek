mod eligibility;
mod generation;
mod model;

pub(crate) use eligibility::confusable;
pub use eligibility::{
    candidates_from_dictionary, visual_prompt_for_subject, visual_subject_for_gloss,
};
pub use generation::{compatible_candidates, prepare};
pub use model::{
    ImageQuestion, ImageQuestionError, ImageQuestionMode, ImageVocabularyOptions, VisualWord,
    toggle_selection,
};

#[cfg(test)]
mod tests;
