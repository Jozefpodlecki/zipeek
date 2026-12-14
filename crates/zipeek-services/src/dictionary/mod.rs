mod queries;
mod repository;

pub use zipeek_application::dictionary::{BrowseField, BrowseEntryType, BrowseFilterKind, BrowseFilterMetadata, BrowseFilter, LexicalFilter, LexicalCriteria, PronunciationEligibility};
pub use queries::*;
pub use repository::*;

mod word_query;
pub use word_query::{WordQueryService, WordLookupError, RecognitionHit, DictionaryMatch};

mod spotlight;
pub use spotlight::{WordSpotlightData, WordSpotlightError, WordSpotlightSelection};
