use super::filter_catalogue::FilterCatalogue;
use crate::dictionary::{
    BrowsePage, BrowseRelation, BrowseSearch, DictionaryEntryDetail, DictionaryEntrySummary,
    DictionaryMeaning, DictionaryRepository, LexicalCriteria, PronunciationEligibility,
    TextReadingCandidates, VerifiedVocabulary,
};
use futures::{
    FutureExt,
    future::{LocalBoxFuture, Shared},
};
use std::{cell::RefCell, collections::BTreeSet, rc::Rc};

use zipeek_ai_protocol::sentence_analysis::VocabularyObservation;
use zipeek_core::{HskLevel, Word, WordId, WordIdError};
use zipeek_db::contracts::DictionaryRequestIdentity;

use zipeek_services::dictionary::{Database, DbError, LexicalGloss};

#[derive(Debug, thiserror::Error)]
pub enum WordLookupError {
    #[error("Invalid dictionary word ID: {0}")]
    InvalidWordId(#[from] WordIdError),
    #[error("Dictionary lookup failed: {0}")]
    Database(#[from] DbError),
}

#[derive(Clone)]
pub struct WordQueryService {
    database: Rc<Database>,
    catalogue: Rc<RefCell<Option<CatalogueRequest>>>,
}

type CatalogueRequest = Shared<LocalBoxFuture<'static, Result<Rc<FilterCatalogue>, Rc<DbError>>>>;

#[derive(Clone, PartialEq)]
pub struct RecognitionHit {
    pub candidate: String,
    pub dictionary: Option<DictionaryMatch>,
}

#[derive(Clone, PartialEq)]
pub struct DictionaryMatch {
    pub id: i32,
    pub pinyin: String,
    pub english: String,
}

impl WordQueryService {
    fn repository(&self) -> DictionaryRepository<'_> {
        DictionaryRepository::new(&self.database)
    }

    pub async fn resolve_recognition_hits(
        &self,
        candidates: Vec<String>,
    ) -> Result<Vec<RecognitionHit>, DbError> {
        let mut hits = Vec::new();
        for candidate in candidates {
            let words = self.write_hanzi_search(&candidate, "", 20).await?;
            let dictionary = words
                .into_iter()
                .find(|word| {
                    word.simplified == candidate
                        || word.traditional.as_deref() == Some(candidate.as_str())
                })
                .map(|word| DictionaryMatch {
                    id: word.id.as_i32(),
                    pinyin: word.pinyin,
                    english: word.english.unwrap_or_default(),
                });
            hits.push(RecognitionHit {
                candidate,
                dictionary,
            });
        }
        Ok(hits)
    }

    pub async fn hsk_member_ids(&self, level: HskLevel) -> Result<Vec<WordId>, DbError> {
        self.repository().hsk_member_ids(level).await
    }

    pub async fn ambient_vocabulary(&self) -> Result<Vec<String>, DbError> {
        self.repository().ambient_vocabulary().await
    }

    pub fn new(database: Database) -> Self {
        Self {
            database: Rc::new(database),
            catalogue: Rc::default(),
        }
    }

    pub async fn filter_catalogue(&self, retry: bool) -> Result<Rc<FilterCatalogue>, Rc<DbError>> {
        let request = {
            let mut cached = self.catalogue.borrow_mut();
            if retry
                && cached
                    .as_ref()
                    .and_then(|request| request.peek())
                    .is_some_and(Result::is_err)
            {
                *cached = None;
            }
            cached
                .get_or_insert_with(|| {
                    let database = self.database.clone();
                    async move {
                        DictionaryRepository::new(&database)
                            .browse_filter_metadata()
                            .await
                            .map(|items| Rc::new(FilterCatalogue::from_metadata(&items)))
                            .map_err(Rc::new)
                    }
                    .boxed_local()
                    .shared()
                })
                .clone()
        };
        request.await
    }

    pub async fn random_lexical_word(
        &self,
        criteria: &LexicalCriteria,
        eligibility: Option<PronunciationEligibility>,
        previous: Option<WordId>,
    ) -> Result<Option<Word>, DbError> {
        self.repository()
            .random_lexical_word(criteria, eligibility, previous)
            .await
    }

    pub async fn entry_summary(&self, word: Word) -> Result<DictionaryEntrySummary, DbError> {
        self.repository()
            .entry_summaries(vec![word])
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| DbError::Decode("Missing lexical entry summary".to_owned()))
    }

    pub async fn browse_search(&self, query: &BrowseSearch) -> Result<BrowsePage, DbError> {
        self.repository().browse_search(query).await
    }

    pub(super) fn with_search_scope(&self, identity: DictionaryRequestIdentity) -> Self {
        Self {
            database: Rc::new(self.database.with_search_scope(identity)),
            catalogue: self.catalogue.clone(),
        }
    }

    pub(super) async fn cancel_dictionary_query(&self, identity: DictionaryRequestIdentity) -> Result<(), DbError> {
        self.database.cancel_dictionary_query(identity).await
    }

    pub async fn english_recording_spellings(
        &self,
        text: &str,
    ) -> Result<BTreeSet<String>, DbError> {
        self.repository().english_recording_spellings(text).await
    }

    pub async fn suggest_words(&self, query: &str, limit: u32) -> Result<Vec<Word>, DbError> {
        self.repository().suggest_words(query, limit).await
    }

    pub async fn text_reading_candidates(
        &self,
        text: &str,
    ) -> Result<TextReadingCandidates, DbError> {
        self.repository().text_reading_candidates(text).await
    }

    pub async fn by_simplified(&self, spellings: &[&str]) -> Result<Vec<Word>, DbError> {
        self.repository().words_by_simplified(spellings).await
    }

    pub async fn entry_detail(&self, id: WordId) -> Result<Option<DictionaryEntryDetail>, DbError> {
        self.repository().entry_detail(id).await
    }

    pub async fn lexical_glosses(
        &self,
        id: WordId,
        criteria: &LexicalCriteria,
    ) -> Result<Vec<LexicalGloss>, DbError> {
        self.repository()
            .lexical_glosses(
                &BTreeSet::from([id.as_i32()]),
                &criteria.categories,
                &criteria.part_of_speech,
            )
            .await
    }

    pub async fn meanings(&self, id: WordId) -> Result<Vec<DictionaryMeaning>, DbError> {
        self.repository().word_meanings(id).await
    }

    pub async fn relations(&self, id: WordId) -> Result<Vec<BrowseRelation>, DbError> {
        self.repository().word_relations(id).await
    }

    pub async fn display_definition(&self, id: WordId) -> Result<Option<String>, DbError> {
        self.repository().word_display_definition(id).await
    }

    pub async fn count_words(&self, exclusions: &BTreeSet<WordId>) -> Result<u32, DbError> {
        self.repository().count_words(exclusions).await
    }

    pub async fn word_at_offset(
        &self,
        offset: u32,
        exclusions: &BTreeSet<WordId>,
    ) -> Result<Option<Word>, DbError> {
        self.repository().word_at_offset(offset, exclusions).await
    }

    pub async fn translation_for_hsk(&self, level: HskLevel) -> Result<Vec<Word>, DbError> {
        self.repository().translation_words_for_hsk(level).await
    }

    pub async fn verify_sentence_vocabulary(
        &self,
        observations: &[VocabularyObservation],
    ) -> Result<Vec<VerifiedVocabulary>, DbError> {
        self.repository()
            .verify_sentence_vocabulary(observations)
            .await
    }

    pub async fn by_ids(
        &self,
        ids: impl IntoIterator<Item = impl Into<i64>>,
    ) -> Result<Vec<Word>, WordLookupError> {
        let ids = ids
            .into_iter()
            .map(|id| WordId::try_from(id.into()))
            .collect::<Result<BTreeSet<_>, _>>()?;
        Ok(self.repository().words_by_ids(&ids).await?)
    }

    pub async fn write_hanzi_search(
        &self,
        query: &str,
        folded_pinyin: &str,
        limit: u32,
    ) -> Result<Vec<Word>, DbError> {
        self.repository()
            .write_hanzi_unified_search(query, folded_pinyin, limit)
            .await
    }

    pub async fn by_id(&self, id: WordId) -> Result<Option<Word>, DbError> {
        self.repository().word_by_id(id).await
    }

    pub async fn game_words_for_hsk(&self, standard: u8, level: u8) -> Result<Vec<Word>, DbError> {
        self.repository().game_words_for_hsk(standard, level).await
    }
}

impl PartialEq for WordQueryService {
    fn eq(&self, other: &Self) -> bool {
        self.database == other.database
    }
}
