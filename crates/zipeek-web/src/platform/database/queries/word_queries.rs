use crate::dictionary::{BrowseRelation, DictionaryRepository, TextReadingCandidates};
use std::{collections::BTreeSet, rc::Rc};

use zipeek_ai_protocol::sentence_analysis::VocabularyObservation;
use zipeek_core::{HskLevel, Word, WordId, WordIdError};
use zipeek_exercises::practice_draft::DictionaryFilters;

use super::{
    BrowsePage, BrowseSearch, Database, DbError, DictionaryMeaning,
    VerifiedVocabulary,
};

#[derive(Debug, thiserror::Error)]
pub enum WordLookupError {
    #[error("Invalid dictionary word ID: {0}")]
    InvalidWordId(#[from] WordIdError),
    #[error("Dictionary lookup failed: {0}")]
    Database(#[from] DbError),
}

fn parse_raw_word_ids(raw_ids: &[i32]) -> Result<BTreeSet<WordId>, WordIdError> {
    raw_ids
        .iter()
        .map(|&id| WordId::try_from(i64::from(id)))
        .collect()
}

#[derive(Clone)]
pub struct WordQueryService(Rc<Database>);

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
        DictionaryRepository::new(&self.0)
    }

    pub async fn resolve_recognition_hits(
        &self,
        candidates: Vec<String>,
    ) -> Result<Vec<RecognitionHit>, DbError> {
        let mut hits = Vec::new();
        for candidate in candidates {
            let words = self
                .write_hanzi_search(&candidate, "", 20)
                .await?;
            let dictionary = words
                .into_iter()
                .find(|word| word.simplified == candidate || word.traditional.as_deref() == Some(candidate.as_str()))
                .map(|word| DictionaryMatch {
                    id: word.id.as_i32(),
                    pinyin: word.pinyin,
                    english: word.english.unwrap_or_default(),
                });
            hits.push(RecognitionHit { candidate, dictionary });
        }
        Ok(hits)
    }


    pub async fn ambient_vocabulary(&self) -> Result<Vec<String>, DbError> {
        self.repository().ambient_vocabulary().await
    }

    pub async fn grammar_catalogue(&self) -> Result<Vec<super::GrammarPatternRow>, DbError> {
        self.0.grammar_catalogue().await
    }
    pub async fn build_hanzi_catalogue(&self, characters: &BTreeSet<char>) -> Result<(Vec<zipeek_core::hanzi_composition::Decomposition>, Vec<char>), DbError> {
        self.0.build_hanzi_catalogue(characters).await
    }

    pub async fn recognition_stroke_references(
        &self, stroke_count: usize,
    ) -> Result<Vec<super::RecognitionStrokeReference>, DbError> {
        self.0.recognition_stroke_references(stroke_count).await
    }
    pub async fn stroke_reference(
        &self,
        character: char,
    ) -> Result<super::GlyphReference, DbError> {
        self.0.stroke_reference(character).await
    }
    pub fn new(database: Database) -> Self {
        Self(Rc::new(database))
    }

    pub async fn simulator_radicals(&self,limit:usize)->Result<Vec<super::CourseRadical>,DbError> {self.0.simulator_radicals(limit).await}
    pub async fn simulator_vocabulary(&self, limit: usize) -> Result<Vec<Word>, DbError> {
        self.0.simulator_vocabulary(limit).await
    }

    pub async fn simulator_characters(
        &self,
        limit: usize,
    ) -> Result<Vec<super::SimulatorCharacter>, DbError> {
        self.0.simulator_characters(limit).await
    }

    pub async fn character_region_page(
        &self,
        region: usize,
        page: usize,
    ) -> Result<super::CharacterRegionPage, DbError> {
        self.0.character_region_page(region, page).await
    }

    pub async fn browse_search(&self, query: &BrowseSearch) -> Result<BrowsePage, DbError> {
        self.0.browse_search(query).await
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

    pub async fn meanings(&self, id: WordId) -> Result<Vec<DictionaryMeaning>, DbError> {
        self.0.word_meanings(id).await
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

    pub async fn practice_for_filters(
        &self,
        filters: &DictionaryFilters,
        limit: u32,
    ) -> Result<Vec<Word>, DbError> {
        self.0.practice_words_for_filters(filters, limit).await
    }

    pub async fn translation_for_hsk(&self, level: HskLevel) -> Result<Vec<Word>, DbError> {
        self.repository().translation_words_for_hsk(level).await
    }

    pub async fn category_suggestions(&self, prefix: &str) -> Result<Vec<String>, DbError> {
        self.0.practice_category_suggestions(prefix).await
    }

    pub async fn verify_sentence_vocabulary(
        &self,
        observations: &[VocabularyObservation],
    ) -> Result<Vec<VerifiedVocabulary>, DbError> {
        self.0.verify_sentence_vocabulary(observations).await
    }

    pub async fn practice_eligible_by_ids(
        &self,
        ids: &BTreeSet<WordId>,
    ) -> Result<Vec<Word>, DbError> {
        self.0.practice_eligible_words_by_ids(ids).await
    }

    pub async fn practice_eligible_for_filters(
        &self,
        filters: &DictionaryFilters,
        limit: u32,
    ) -> Result<Vec<Word>, DbError> {
        self.0
            .practice_eligible_words_for_filters(filters, limit)
            .await
    }

    pub async fn by_ids(&self, ids: &BTreeSet<WordId>) -> Result<Vec<Word>, DbError> {
        self.repository().words_by_ids(ids).await
    }

    pub async fn by_raw_ids(&self, raw_ids: &[i32]) -> Result<Vec<Word>, WordLookupError> {
        let ids = parse_raw_word_ids(raw_ids)?;
        Ok(self.by_ids(&ids).await?)
    }


    pub async fn character_hunt_for_filters(
        &self,
        filters: &DictionaryFilters,
    ) -> Result<Vec<Word>, DbError> {
        self.0.character_hunt_words_for_filters(filters).await
    }

    pub async fn crossword_for_filters(
        &self,
        filters: &DictionaryFilters,
    ) -> Result<Vec<Word>, DbError> {
        self.0.crossword_words_for_filters(filters).await
    }

    pub async fn write_hanzi_search(
        &self,
        query: &str,
        folded_pinyin: &str,
        limit: u32,
    ) -> Result<Vec<Word>, DbError> {
        self.0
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
        self.0 == other.0
    }
}


