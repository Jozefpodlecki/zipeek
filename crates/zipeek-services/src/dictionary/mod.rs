mod handle;
mod queries;
mod repository;
mod search_scope;

pub use handle::Dictionary;
pub use queries::*;
pub use repository::*;
pub use search_scope::{DictionarySearchRequest, DictionarySearchScope};
pub use zipeek_application::dictionary::{
    BrowseEntryType, BrowseField, BrowseFilter, BrowseFilterKind, BrowseFilterMetadata,
    LexicalCriteria, LexicalFilter, PronunciationEligibility,
};

mod word_query;
pub use word_query::{DictionaryMatch, RecognitionHit, WordLookupError, WordQueryService};

mod spotlight;
pub use spotlight::{WordSpotlightData, WordSpotlightError, WordSpotlightSelection};

#[cfg(all(feature = "practice", feature = "learning"))]
mod vocabulary_search;
#[cfg(all(feature = "practice", feature = "learning"))]
pub use vocabulary_search::{
    VocabularySearchCursor, VocabularySearchError, VocabularySearchPage, VocabularySearchService,
};
