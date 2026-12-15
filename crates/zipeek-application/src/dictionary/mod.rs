mod criteria;
mod presentation;
pub use presentation::{LexicalEntryDescriptor, ProficiencyDescriptor, WrittenFormDescriptor};
#[cfg(test)]
mod tests;
mod filter_catalogue;
pub use criteria::*;
pub use filter_catalogue::{FilterCatalogue, FilterChoice, FilterChoices};

mod recognition;
pub use recognition::{RecognitionHit, DictionaryMatch};

mod recognition_workflow;
pub use recognition_workflow::{InputKind, RecognitionAction, RecognitionEngine, RecognitionFailure, RecognitionWorkflow};
