use super::catalog::PINYIN_LESSONS;
use super::curriculum::authored_grammar_region;
use super::grammar_expansion::expanded_course_by_id;
use super::grammar_learning_flow::step_count;

use super::curriculum_registry::GRAMMAR_REGISTRY;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use web_sys::Storage;

const STORAGE_KEY: &str = "zipeek.courses.progress.v1";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CourseProgress {
    #[serde(default)]
    pub pinyin_passed: BTreeSet<String>,
    #[serde(default)]
    pub grammar_steps: BTreeMap<String, usize>,
    #[serde(default)]
    pub grammar_assessments: BTreeMap<String, GrammarAssessmentRecord>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrammarAssessmentRecord {
    pub correct: usize,
    pub total: usize,
}

impl CourseProgress {
    pub fn mark_pinyin_passed(&mut self, slug: &str) -> Result<(), String> {
        if !PINYIN_LESSONS
            .iter()
            .any(|lesson| lesson.slug == slug)
        {
            return Err("Unknown Pinyin module".to_owned());
        }
        self.pinyin_passed.insert(slug.to_owned());
        Ok(())
    }

    pub fn mark_grammar_step(
        &mut self,
        course: &str,
        step: usize,
        total: usize,
    ) -> Result<(), String> {
        let authored_total = GRAMMAR_REGISTRY
            .iter()
            .find(|item| item.id == course)
            .and_then(|entry| authored_grammar_region(entry.region))
            .map(|(course, checks)| course.points.len() + checks.len() + 2);
        let expected_total = authored_total.or_else(|| {
            expanded_course_by_id(course)
                .map(|item| step_count(item.points.len()))
        });
        if expected_total != Some(total) || step >= total {
            return Err("Invalid grammar checkpoint".to_owned());
        }
        self.grammar_steps.insert(course.to_owned(), step);
        Ok(())
    }

    pub fn record_grammar_assessment(
        &mut self,
        course: &str,
        correct: usize,
        total: usize,
    ) -> Result<(), String> {
        let Some(entry) = GRAMMAR_REGISTRY
            .iter()
            .find(|entry| entry.id == course)
        else {
            return Err("Unknown grammar course".to_owned());
        };
        if total == 0 || correct > total || total != entry.point_ids.len() {
            return Err("Invalid grammar assessment score".to_owned());
        }
        let record = GrammarAssessmentRecord { correct, total };
        let best = self
            .grammar_assessments
            .entry(course.to_owned())
            .or_insert(record.clone());
        if correct * best.total > best.correct * total {
            *best = record;
        }
        Ok(())
    }

    pub fn validated(&self) -> bool {
        self.pinyin_passed.iter().all(|slug| {
            PINYIN_LESSONS
                .iter()
                .any(|lesson| lesson.slug == slug)
        }) && self.grammar_steps.iter().all(|(id, step)| {
            GRAMMAR_REGISTRY
                .iter()
                .any(|entry| {
                    entry.id == id
                        && authored_grammar_region(entry.region).is_some_and(
                            |(course, checks)| *step < course.points.len() + checks.len() + 2,
                        )
                })
                || expanded_course_by_id(id).is_some_and(|course| {
                    *step < step_count(course.points.len())
                })
        }) && self.grammar_assessments.iter().all(|(id, score)| {
            GRAMMAR_REGISTRY
                .iter()
                .any(|entry| entry.id == id && entry.point_ids.len() == score.total)
                && score.correct <= score.total
                && score.total > 0
        })
    }
}

#[derive(Clone)]
pub struct CourseProgressStore {
    storage: Storage,
}

impl CourseProgressStore {
    pub fn new(storage: Storage) -> Self {
        Self { storage }
    }

    pub fn clear(&self) -> Result<(), String> {
        self.storage.remove_item(STORAGE_KEY).map_err(|_| "Cannot clear course progress".to_owned())
    }

    pub fn load(&self) -> Result<CourseProgress, String> {
        let Some(value) = self
            .storage
            .get_item(STORAGE_KEY)
            .map_err(|_| "Cannot read course progress")?
        else {
            return Ok(CourseProgress::default());
        };
        let progress: CourseProgress =
            serde_json::from_str(&value).map_err(|_| "Saved course progress is invalid")?;
        if !progress.validated() {
            return Err("Saved course progress contains invalid identifiers or scores".to_owned());
        }
        Ok(progress)
    }

    pub fn update(
        &self,
        change: impl FnOnce(&mut CourseProgress) -> Result<(), String>,
    ) -> Result<(), String> {
        let mut progress = self.load()?;
        change(&mut progress)?;
        if !progress.validated() {
            return Err("Course progress contains invalid identifiers or scores".to_owned());
        }
        let serialized =
            serde_json::to_string(&progress).map_err(|_| "Cannot encode course progress")?;
        self.storage
            .set_item(STORAGE_KEY, &serialized)
            .map_err(|_| "Cannot save course progress".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_forged_curriculum_identifiers_and_invalid_scores() {
        let mut progress = CourseProgress::default();
        assert!(progress.mark_pinyin_passed("invented").is_err());
        assert!(progress.mark_grammar_step("grammar-1", 999, 10).is_err());
        assert!(
            progress
                .record_grammar_assessment("grammar-1", 5, 4)
                .is_err()
        );
        assert!(
            progress
                .record_grammar_assessment("grammar-100", 4, 4)
                .is_err()
        );
        assert!(progress.validated());
    }

    #[test]
    fn expanded_grammar_checkpoints_are_bounded_and_validated() {
        let mut progress = CourseProgress::default();
        assert!(progress.mark_grammar_step("grammar-6", 9, 10).is_ok());
        assert_eq!(progress.grammar_steps["grammar-6"], 9);
        assert!(progress.validated());
        assert!(progress.mark_grammar_step("grammar-6", 10, 10).is_err());
        assert!(progress.mark_grammar_step("grammar-21", 1, 12).is_ok());
        assert!(progress.mark_grammar_step("grammar-100", 9, 10).is_ok());
        assert!(progress.mark_grammar_step("grammar-101", 1, 10).is_err());
    }

    #[test]
    fn records_only_best_valid_grammar_attempt() {
        let mut progress = CourseProgress::default();
        progress
            .record_grammar_assessment("grammar-1", 3, 4)
            .unwrap();
        progress
            .record_grammar_assessment("grammar-1", 2, 4)
            .unwrap();
        assert_eq!(progress.grammar_assessments["grammar-1"].correct, 3);
        progress
            .record_grammar_assessment("grammar-1", 4, 4)
            .unwrap();
        assert_eq!(progress.grammar_assessments["grammar-1"].correct, 4);
    }
}
