use crate::dictionary::{DictionaryRepository, TextReadingCandidates};
use crate::platform::database::hooks::use_dictionary;
mod filters;
mod quiz_vocabulary;
mod sql;

use std::collections::BTreeSet;

use zipeek_core::{Word, WordId, practice::PracticeFilter, round::CandidatePool};

use crate::platform::database::queries::{Database, DbError};

use sql::{PracticeSelectionPolicy, PracticeVocabularyQuery};

#[derive(Clone, PartialEq)]
pub struct PracticeRepository(Database);

impl PracticeRepository {
    pub fn new(database: &Database) -> Self {
        Self(database.clone())
    }

    pub async fn text_reading_candidates(
        &self,
        text: &str,
    ) -> Result<TextReadingCandidates, DbError> {
        DictionaryRepository::new(&self.0)
            .text_reading_candidates(text)
            .await
    }

    pub async fn hsk_union(&self, exclusions: &BTreeSet<WordId>) -> Result<Vec<Word>, DbError> {
        let statement = PracticeVocabularyQuery::hsk_union(exclusions).select();
        self.practice_eligible_from_query(statement).await
    }

    pub async fn candidate_pool_for_set(
        &self,
        ids: &BTreeSet<WordId>,
        exclusions: &BTreeSet<WordId>,
    ) -> Result<CandidatePool, DbError> {
        let kept = ids.difference(exclusions).copied().collect::<BTreeSet<_>>();
        let words = self.practice_eligible_words_by_ids(&kept).await?;
        Ok(exact_set_pool(words))
    }

    pub async fn candidate_pool(
        &self,
        filter: &PracticeFilter,
        exclusions: &BTreeSet<WordId>,
    ) -> Result<CandidatePool, DbError> {
        let strict = self
            .filtered_words(filter, exclusions, PracticeSelectionPolicy::Strict)
            .await?;
        let hsk_widened = self
            .filtered_words(filter, exclusions, PracticeSelectionPolicy::AdjacentLevels)
            .await?;
        let hsk_widened_any_pos = self
            .filtered_words(
                filter,
                exclusions,
                PracticeSelectionPolicy::AdjacentLevelsAndAnyPartOfSpeech,
            )
            .await?;
        Ok(CandidatePool {
            strict,
            hsk_widened,
            hsk_widened_any_pos,
        })
    }

    async fn filtered_words(
        &self,
        filter: &PracticeFilter,
        exclusions: &BTreeSet<WordId>,
        policy: PracticeSelectionPolicy,
    ) -> Result<Vec<Word>, DbError> {
        let statement = PracticeVocabularyQuery::new(filter, exclusions, policy).select();
        self.practice_eligible_from_query(statement).await
    }

    pub async fn page(
        &self,
        filter: &PracticeFilter,
        exclusions: &BTreeSet<WordId>,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<Word>, DbError> {
        let statement =
            PracticeVocabularyQuery::new(filter, exclusions, PracticeSelectionPolicy::Strict)
                .page(offset, limit);
        self.0.words(&statement.sql, statement.parameters).await
    }
}

fn exact_set_pool(words: Vec<Word>) -> CandidatePool {
    CandidatePool {
        strict: words.clone(),
        hsk_widened: words.clone(),
        hsk_widened_any_pos: words,
    }
}

#[yew::hook]
pub fn use_practice_repository() -> PracticeRepository {
    let dictionary = use_dictionary();
    let database = dictionary
        .database()
        .expect("PracticeRepository requires a ready DatabaseBoundary");
    PracticeRepository::new(&database)
}
