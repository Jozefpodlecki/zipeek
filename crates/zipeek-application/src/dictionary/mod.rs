mod criteria;
mod presentation;
pub use presentation::{LexicalEntryDescriptor, ProficiencyDescriptor, WrittenFormDescriptor};
mod filter_catalogue;
#[cfg(test)]
mod tests;
pub use criteria::*;
pub use filter_catalogue::{FilterCatalogue, FilterChoice, FilterChoices};

mod recognition;
pub use recognition::{DictionaryMatch, RecognitionHit};

mod recognition_workflow;
pub use recognition_workflow::{
    InputKind, RecognitionAction, RecognitionEngine, RecognitionFailure, RecognitionWorkflow,
};

#[cfg(feature = "practice")]
mod search_query;
#[cfg(feature = "practice")]
pub use search_query::{
    MistakeSearchOrder, SearchQueryError, SearchQuerySuggestion, VocabularySearchQuery,
    vocabulary_query_suggestions,
};
