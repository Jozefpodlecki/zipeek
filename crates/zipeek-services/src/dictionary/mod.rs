mod handle;
mod queries;
mod repository;
mod search_scope;

pub use zipeek_application::dictionary::{BrowseField, BrowseEntryType, BrowseFilterKind, BrowseFilterMetadata, BrowseFilter, LexicalFilter, LexicalCriteria, PronunciationEligibility};
pub use handle::Dictionary;
pub use queries::*;
pub use repository::*;
pub use search_scope::{DictionarySearchRequest, DictionarySearchScope};

mod word_query;
pub use word_query::{WordQueryService, WordLookupError, RecognitionHit, DictionaryMatch};

mod spotlight;
pub use spotlight::{WordSpotlightData, WordSpotlightError, WordSpotlightSelection};
