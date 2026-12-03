use std::collections::BTreeSet;
use zipeek_core::{Word, WordId, practice::PracticeFilter, round::CandidatePool};
use crate::platform::database::queries::{Database, DbError};

mod sql;

pub(super) struct PracticeRepository<'a> {
    database: &'a Database,
}

impl<'a> PracticeRepository<'a> {
    pub(super) fn new(database: &'a Database) -> Self {
        Self { database }
    }

    pub async fn hsk_union(&self, exclusions: &BTreeSet<WordId>) -> Result<Vec<Word>, DbError> {
        let (sql, parameters) = sql::hsk_union(exclusions);
        self.database.practice_eligible_from_query(&sql, parameters).await
    }

    pub async fn candidate_pool_for_set(
        &self,
        ids: &BTreeSet<WordId>,
        exclusions: &BTreeSet<WordId>,
    ) -> Result<CandidatePool, DbError> {
        let kept = ids.difference(exclusions).copied().collect::<BTreeSet<_>>();
        let words = self.database.practice_eligible_words_by_ids(&kept).await?;
        Ok(exact_set_pool(words))
    }

    pub async fn candidate_pool(
        &self,
        filter: &PracticeFilter,
        exclusions: &BTreeSet<WordId>,
    ) -> Result<CandidatePool, DbError> {
        let strict = self
            .filtered_words(filter, exclusions, false, false)
            .await?;
        let hsk_widened = self.filtered_words(filter, exclusions, true, false).await?;
        let hsk_widened_any_pos = self.filtered_words(filter, exclusions, true, true).await?;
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
        widen: bool,
        any_pos: bool,
    ) -> Result<Vec<Word>, DbError> {
        let (sql, parameters) = sql::filtered_query(filter, exclusions, widen, any_pos);
        self.database.practice_eligible_from_query(&sql, parameters).await
    }

    pub async fn page(
        &self,
        filter: &PracticeFilter,
        exclusions: &BTreeSet<WordId>,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<Word>, DbError> {
        let (sql, parameters) = sql::page(filter, exclusions, offset, limit);
        self.database.words(&sql, parameters).await
    }
}

fn exact_set_pool(words: Vec<Word>) -> CandidatePool {
    CandidatePool {
        strict: words.clone(),
        hsk_widened: words.clone(),
        hsk_widened_any_pos: words,
    }
}
