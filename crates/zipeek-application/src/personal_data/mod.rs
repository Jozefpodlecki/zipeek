pub mod backup;

#[derive(Debug, thiserror::Error)]
pub enum BackupError {
    #[error("Invalid backup: {0}")]
    InvalidBackup(String),
    #[error("Unsupported personal-data category: {0}")]
    UnknownCategory(String),
}

pub mod word_sets;

mod word_set_lookup;
pub use word_set_lookup::{WordSetLookupAction, WordSetLookupRequest, WordSetLookupSuggestions, WORD_SET_LOOKUP_PAGE_SIZE};

mod word_set_state;
pub use word_set_state::{WordSetMutation, WordSetsAction, WordSetsCommand, WordSetsFeedback, WordSetsState};
