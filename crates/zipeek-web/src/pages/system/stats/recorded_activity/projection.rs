use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use serde::Deserialize;
use thiserror::Error;
use zipeek_db::contracts::HistoryRow;

#[derive(Debug, Error)]
pub(super) enum RecordedStatsError {
    #[error("Invalid saved Practice evidence in session {0}")]
    InvalidEvidence(String),
    #[error("Invalid completion time in session {0}")]
    InvalidTimestamp(String),
    #[error("Invalid scored outcome in session {0}")]
    InvalidScore(String),
}

#[derive(Deserialize)]
struct SavedSession {
    completed_at_ms: i64,
    steps: Vec<SavedStep>,
}

#[derive(Deserialize)]
struct SavedStep {
    exercise_id: String,
    outcome: SavedOutcome,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum SavedOutcome {
    Assessed(SavedAssessment),
    Completed,
    Skipped,
    Scored { earned: u16, possible: u16 },
}

#[derive(Deserialize)]
struct SavedAssessment {
    verdict: SavedVerdict,
    #[serde(default)]
    item_evidence: Vec<SavedItemEvidence>,
}

#[derive(Deserialize)]
struct SavedItemEvidence {
    capability: String,
    target: String,
    verdict: SavedVerdict,
    #[serde(default)]
    mistakes: u16,
    #[serde(default)]
    hints: u16,
    #[serde(default)]
    assisted: bool,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum SavedVerdict {
    Correct,
    PartiallyCorrect,
    Incorrect,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ActivityRow {
    pub id: String,
    pub completed_at: DateTime<Utc>,
    pub exercises: usize,
    pub completed: usize,
    pub skipped: usize,
    pub scored: usize,
    pub focus: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct ExerciseSummary {
    pub id: String,
    pub attempts: usize,
    pub assessed: usize,
    pub correct: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct ItemSummary {
    pub capability: String,
    pub target: String,
    pub observations: usize,
    pub correct: usize,
    pub observed_days: usize,
    pub threshold_days: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct CapabilitySummary {
    pub id: String,
    pub items: usize,
    pub observations: usize,
    pub correct: usize,
    pub threshold_days: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DailyActivity {
    pub date: NaiveDate,
    pub sessions: usize,
    pub steps: usize,
    pub assessed: usize,
    pub correct: usize,
}

impl Default for DailyActivity {
    fn default() -> Self {
        Self {
            date: NaiveDate::MIN,
            sessions: 0,
            steps: 0,
            assessed: 0,
            correct: 0,
        }
    }
}

#[derive(Clone, Debug, Default)]
struct ItemEvidenceDay {
    correct: usize,
    sessions: BTreeSet<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct ActivitySnapshot {
    pub sessions: usize,
    pub attempts: usize,
    pub completed: usize,
    pub skipped: usize,
    pub assessed: usize,
    pub correct: usize,
    pub active_days: usize,
    pub exercises: Vec<ExerciseSummary>,
    pub items: Vec<ItemSummary>,
    pub monthly_sessions: Vec<(String, usize)>,
    pub daily_activity: Vec<DailyActivity>,
    pub capabilities: Vec<CapabilitySummary>,
    pub rows: Vec<ActivityRow>,
}

pub(super) fn decode_rows(rows: Vec<HistoryRow>) -> Result<ActivitySnapshot, RecordedStatsError> {
    let mut snapshot = ActivitySnapshot {
        sessions: rows.len(),
        ..ActivitySnapshot::default()
    };
    let mut exercise_counts = BTreeMap::<String, ExerciseSummary>::new();
    let mut item_counts = BTreeMap::<(String, String), ItemSummary>::new();
    let mut months = BTreeMap::<String, usize>::new();
    let mut days = BTreeMap::<NaiveDate, DailyActivity>::new();
    let mut item_days = BTreeMap::<(String, String), BTreeMap<NaiveDate, ItemEvidenceDay>>::new();
    let mut dates = BTreeSet::<NaiveDate>::new();

    for row in rows {
        let saved: SavedSession = serde_json::from_str(&row.evidence)
            .map_err(|_| RecordedStatsError::InvalidEvidence(row.session_id.clone()))?;
        let completed_at = DateTime::<Utc>::from_timestamp_millis(saved.completed_at_ms)
            .ok_or_else(|| RecordedStatsError::InvalidTimestamp(row.session_id.clone()))?;
        let day = completed_at.date_naive();
        dates.insert(day);
        let daily = days.entry(day).or_insert_with(|| DailyActivity {
            date: day,
            ..DailyActivity::default()
        });
        daily.sessions += 1;
        daily.steps += saved.steps.len();
        *months.entry(format!("{:04}-{:02}", completed_at.year(), completed_at.month())).or_default() += 1;

        let mut completed = 0;
        let mut skipped = 0;
        let mut scored = 0;
        let mut focus = BTreeSet::new();
        for step in &saved.steps {
            focus.insert(step.exercise_id.as_str());
            let exercise = exercise_counts.entry(step.exercise_id.clone()).or_insert_with(|| ExerciseSummary {
                id: step.exercise_id.clone(),
                ..ExerciseSummary::default()
            });
            exercise.attempts += 1;
            match &step.outcome {
                SavedOutcome::Assessed(assessment) => {
                    completed += 1;
                    scored += 1;
                    exercise.assessed += 1;
                    snapshot.assessed += 1;
                    daily.assessed += 1;
                    if matches!(assessment.verdict, SavedVerdict::Correct) {
                        exercise.correct += 1;
                        snapshot.correct += 1;
                        daily.correct += 1;
                    }
                    for evidence in &assessment.item_evidence {
                        let key = (evidence.capability.clone(), evidence.target.clone());
                        let item = item_counts.entry(key).or_insert_with(|| ItemSummary {
                            capability: evidence.capability.clone(),
                            target: evidence.target.clone(),
                            ..ItemSummary::default()
                        });
                        item.observations += 1;
                        let observation_day = item_days
                            .entry((evidence.capability.clone(), evidence.target.clone()))
                            .or_default()
                            .entry(day)
                            .or_default();
                        if matches!(evidence.verdict, SavedVerdict::Correct)
                            && evidence.mistakes == 0
                            && evidence.hints == 0
                            && !evidence.assisted
                        {
                            item.correct += 1;
                            observation_day.correct += 1;
                            observation_day.sessions.insert(row.session_id.clone());
                        }
                    }
                }
                SavedOutcome::Completed => completed += 1,
                SavedOutcome::Skipped => skipped += 1,
                SavedOutcome::Scored { earned, possible } => {
                    if earned > possible {
                        return Err(RecordedStatsError::InvalidScore(row.session_id.clone()));
                    }
                    completed += 1;
                    scored += 1;
                }
            }
        }
        snapshot.attempts += saved.steps.len();
        snapshot.completed += completed;
        snapshot.skipped += skipped;
        snapshot.rows.push(ActivityRow {
            id: row.session_id,
            completed_at,
            exercises: saved.steps.len(),
            completed,
            skipped,
            scored,
            focus: focus.into_iter().collect::<Vec<_>>().join(", "),
        });
    }

    snapshot.active_days = dates.len();
    snapshot.rows.sort_by(|a, b| b.completed_at.cmp(&a.completed_at).then(a.id.cmp(&b.id)));
    snapshot.exercises = exercise_counts.into_values().collect();
    snapshot.exercises.sort_by(|a, b| b.attempts.cmp(&a.attempts).then(a.id.cmp(&b.id)));
    for (key, days) in item_days {
        if let Some(item) = item_counts.get_mut(&key) {
            item.observed_days = days.len();
            item.threshold_days = days.values().filter(|day| {
                day.correct >= 10 && day.sessions.len() >= 3
            }).count();
        }
    }
    snapshot.items = item_counts.into_values().collect();
    let mut capabilities = BTreeMap::<String, CapabilitySummary>::new();
    for item in &snapshot.items {
        let capability = capabilities.entry(item.capability.clone()).or_insert_with(|| CapabilitySummary {
            id: item.capability.clone(),
            ..CapabilitySummary::default()
        });
        capability.items += 1;
        capability.observations += item.observations;
        capability.correct += item.correct;
        capability.threshold_days += item.threshold_days;
    }
    snapshot.capabilities = capabilities.into_values().collect();
    snapshot.capabilities.sort_by(|a, b| b.observations.cmp(&a.observations).then(a.id.cmp(&b.id)));
    snapshot.daily_activity = days.into_values().collect();
    snapshot.items.sort_by(|a, b| b.observations.cmp(&a.observations).then(a.target.cmp(&b.target)));
    if let Some(last) = snapshot.rows.first() {
        let last_month = last.completed_at.year() * 12 + last.completed_at.month0() as i32;
        snapshot.monthly_sessions = (0..6)
            .rev()
            .map(|offset| {
                let month = last_month - offset;
                let key = format!("{:04}-{:02}", month.div_euclid(12), month.rem_euclid(12) + 1);
                let count = months.get(&key).copied().unwrap_or(0);
                (key, count)
            })
            .collect();
    }
    Ok(snapshot)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "123e4567-e89b-72d3-a456-426614174001";

    #[test]
    fn assessed_evidence_is_projected_without_inventing_mastery() {
        let evidence = serde_json::json!({
            "schema_version": 2,
            "session_id": ID,
            "completed_at_ms": 1795700000000_i64,
            "steps": [{
                "step_id": format!("{ID}:0"),
                "exercise_id": "matching",
                "outcome": {"assessed": {
                    "verdict": "correct",
                    "attempts": 1,
                    "mistakes": 0,
                    "hints": 0,
                    "assisted": false,
                    "item_evidence": [{
                        "capability": "vocabulary_meaning_matching",
                        "target": "朋友",
                        "verdict": "correct",
                        "attempts": 1,
                        "mistakes": 0,
                        "hints": 0,
                        "assisted": false
                    }]
                }}
            }]
        }).to_string();
        let result = decode_rows(vec![HistoryRow { session_id: ID.to_owned(), evidence }]).unwrap();
        assert_eq!(result.sessions, 1);
        assert_eq!(result.assessed, 1);
        assert_eq!(result.correct, 1);
        assert_eq!(result.items.len(), 1);
        assert_eq!(result.items[0].target, "朋友");
        assert_eq!(result.active_days, 1);
    }

    #[test]
    fn invalid_score_is_rejected() {
        let evidence = format!(
            r#"{{"completed_at_ms":1795700000000,"steps":[{{"exercise_id":"sentence-translation","outcome":{{"scored":{{"earned":2,"possible":1}}}}}}]}}"#
        );
        assert!(decode_rows(vec![HistoryRow { session_id: ID.to_owned(), evidence }]).is_err());
    }
}

#[cfg(test)]
mod real_projection_tests {
    use super::*;

    fn evidence_for(day: i64, session: usize, attempts: usize) -> HistoryRow {
        let id = format!("123e4567-e89b-72d3-a456-{session:012x}");
        let steps = (0..attempts).map(|step| serde_json::json!({
            "step_id": format!("{id}:{step}"),
            "exercise_id": "matching",
            "outcome": {"assessed": {
                "verdict": "correct",
                "item_evidence": [{
                    "capability": "vocabulary_meaning_matching",
                    "target": "朋友",
                    "verdict": "correct"
                }]
            }}
        })).collect::<Vec<_>>();
        HistoryRow {
            session_id: id.clone(),
            evidence: serde_json::json!({
                "completed_at_ms": day,
                "steps": steps
            }).to_string(),
        }
    }

    #[test]
    fn qualification_requires_three_separate_sessions() {
        let day = 1795700000000_i64;
        let one = decode_rows(vec![evidence_for(day, 1, 10)]).unwrap();
        assert_eq!(one.items[0].threshold_days, 0);
        let three = decode_rows(vec![
            evidence_for(day, 1, 4),
            evidence_for(day + 3_600_000, 2, 3),
            evidence_for(day + 7_200_000, 3, 3),
        ]).unwrap();
        assert_eq!(three.items[0].threshold_days, 1);
        assert_eq!(three.items[0].observed_days, 1);
        assert_eq!(three.capabilities[0].threshold_days, 1);
        assert_eq!(three.daily_activity[0].sessions, 3);
        assert_eq!(three.daily_activity[0].steps, 10);
    }

    #[test]
    fn assisted_correct_item_observation_does_not_earn_threshold_credit() {
        let id = "123e4567-e89b-72d3-a456-426614174010";
        let steps = (0..10).map(|step| serde_json::json!({
            "step_id": format!("{id}:{step}"),
            "exercise_id": "matching",
            "outcome": {"assessed": {
                "verdict": "correct",
                "item_evidence": [{
                    "capability": "hanzi_recognition",
                    "target": "学",
                    "verdict": "correct",
                    "assisted": true
                }]
            }}
        })).collect::<Vec<_>>();
        let row = HistoryRow {
            session_id: id.to_owned(),
            evidence: serde_json::json!({
                "completed_at_ms": 1795700000000_i64,
                "steps": steps
            }).to_string(),
        };
        let snapshot = decode_rows(vec![row]).unwrap();
        assert_eq!(snapshot.items[0].observations, 10);
        assert_eq!(snapshot.items[0].correct, 0);
        assert_eq!(snapshot.items[0].threshold_days, 0);
    }

    #[test]
    fn incorrect_assessment_does_not_count_toward_qualified_day() {
        let row = HistoryRow {
            session_id: "123e4567-e89b-72d3-a456-426614174000".to_owned(),
            evidence: serde_json::json!({
                "completed_at_ms": 1795700000000_i64,
                "steps": [{
                    "exercise_id": "matching",
                    "outcome": {"assessed": {
                        "verdict": "incorrect",
                        "item_evidence": [{
                            "capability": "vocabulary_meaning_matching",
                            "target": "朋友",
                            "verdict": "incorrect"
                        }]
                    }}
                }]
            }).to_string(),
        };
        let snapshot = decode_rows(vec![row]).unwrap();
        assert_eq!(snapshot.items[0].correct, 0);
        assert_eq!(snapshot.items[0].threshold_days, 0);
    }
}
