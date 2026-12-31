use super::material_progress as progress;
use super::material_progress::ProgressMember;
use super::mistake_vocabulary;
pub use super::mistake_vocabulary::MISTAKE_VOCABULARY_PAGE_SIZE;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use zipeek_pedagogy::learning::LearningItem;

pub const PAGE_SIZE: usize = 100;
pub const PRACTICE_ROUND_BATCH_SIZE: usize = 64;
use super::analysis::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditEntity {
    Events,
    Attempts,
    Observations,
    Games,
    StudySets,
    Recognition,
}
impl AuditEntity {
    pub const fn table(self) -> &'static str {
        match self {
            Self::Events => "learning_events",
            Self::Attempts => "learning_attempts",
            Self::Observations => "learning_observations",
            Self::Games => "learning_games",
            Self::StudySets => "learning_study_sets",
            Self::Recognition => "learning_recognition",
        }
    }
    pub const fn key(self) -> &'static str {
        match self {
            Self::Attempts => "attempt_id",
            Self::Observations => "observation_id",
            Self::Recognition => "domain || ':' || item_id",
            _ => "event_id",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportingPeriod {
    pub start_ms: Option<i64>,
    pub end_ms: Option<i64>,
}

use super::history_query::*;
pub use super::history_query::{
    HistoryCategory, HistoryFilter, HistoryOrigin, HistoryPageSize, HistoryWeek,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "query", rename_all = "snake_case")]
pub enum LearningQuery {
    MistakeVocabulary {
        newest_first: bool,
        exercise: Option<String>,
        start_ms: i64,
        end_ms: i64,
        after: Option<(i64, String)>,
    },
    MaterialAssessments {
        items: Vec<LearningItem>,
        capability: String,
    },
    PracticeRoundEvents {
        session_id: String,
        event_ids: Vec<String>,
    },
    MaterialProgressState,
    MaterialProgressRows,
    MaterialProgressDirty {
        offset: u32,
    },
    MaterialProgressLearned {
        offset: u32,
    },
    MaterialProgressCounts {
        members: Vec<ProgressMember>,
    },
    Membership {
        items: Vec<LearningItem>,
    },
    Audit {
        entity: AuditEntity,
        after: Option<String>,
    },
    VerificationRows {
        entity: AuditEntity,
        event_ids: Vec<String>,
        after: Option<String>,
    },
    VerificationCounts,
    Event {
        id: String,
    },
    Collections {
        before: Option<(i64, String)>,
    },
    Overview {
        period: ReportingPeriod,
    },
    Activity {
        period: ReportingPeriod,
    },
    Exercises {
        period: ReportingPeriod,
    },
    Items {
        period: ReportingPeriod,
        domain: Option<String>,
        offset: usize,
    },
    Skills {
        period: ReportingPeriod,
    },
    Games {
        period: ReportingPeriod,
    },
    StudySets {
        period: ReportingPeriod,
    },
    Recognition {
        as_of_ms: i64,
    },
    RecognitionManifest,
    RecognitionEvidence {
        revisions: Vec<EvidenceRevision>,
    },
    RecognitionItems {
        as_of_ms: i64,
        domain: String,
        offset: usize,
    },
    History {
        period: ReportingPeriod,
        filter: HistoryFilter,
        before: Option<(i64, String)>,
        at_or_before: Option<(i64, String)>,
        page_size: HistoryPageSize,
    },
    HistoryCalendar {
        period: ReportingPeriod,
        filter: HistoryFilter,
        week: HistoryWeek,
    },
    Evidence {
        before: Option<(i64, String)>,
    },
    ItemEvidence {
        domain: String,
        item_id: String,
        before: Option<(i64, String)>,
    },
}

pub struct QueryPlan {
    pub sql: String,
    pub parameters: Vec<Value>,
}

impl LearningQuery {
    pub fn plan(&self) -> Result<QueryPlan, String> {
        match self {
            Self::MistakeVocabulary { newest_first, exercise, start_ms, end_ms, after } => {
                return mistake_vocabulary::plan(*newest_first, exercise.as_deref(), *start_ms, *end_ms, after.as_ref());
            }
            Self::MaterialAssessments { items, capability } => {
                if items.is_empty() || items.len() > 128 || items.iter().any(|item| !item.valid())
                    || capability.is_empty() || capability.len() > 80 || !capability.bytes().all(|byte| byte.is_ascii_lowercase() || byte == b'_') {
                    return Err("Invalid material assessment query".into());
                }
                let mut parameters = vec![json!(capability)];
                let conditions = items.iter().map(|item| {
                    parameters.extend([json!(item.domain()), json!(item.key())]);
                    "(o.domain = ? AND o.item_id = ?)"
                }).collect::<Vec<_>>().join(" OR ");
                return Ok(QueryPlan {
                    sql: format!("SELECT o.observation_id, o.details_json FROM learning_observations o JOIN learning_attempts a ON a.attempt_id = o.attempt_id WHERE a.assessed AND o.capability = ? AND ({conditions}) QUALIFY row_number() OVER (PARTITION BY o.domain, o.item_id ORDER BY o.occurred_at_ms DESC, o.event_id DESC, a.sequence DESC, o.observation_id DESC) = 1 ORDER BY o.domain, o.item_id LIMIT 128"),
                    parameters,
                });
            }
            Self::PracticeRoundEvents { session_id, event_ids } => {
                let prefix = format!("{session_id}/round/");
                if session_id.is_empty() || session_id.len() > 160
                    || event_ids.is_empty() || event_ids.len() > PRACTICE_ROUND_BATCH_SIZE
                    || event_ids.iter().any(|id| {
                        id.len() > 160 || id.strip_prefix(prefix.as_str()).is_none_or(|ordinal| {
                            !ordinal.parse::<u64>().is_ok_and(|value| value.to_string() == ordinal)
                        })
                    })
                {
                    return Err("Invalid Practice round acknowledgement request".into());
                }
                let placeholders = vec!["?"; event_ids.len()].join(",");
                let mut parameters = vec![json!(session_id)];
                parameters.extend(event_ids.iter().map(|id| json!(id)));
                return Ok(QueryPlan {
                    sql: format!("SELECT event_id, evidence_json AS evidence FROM learning_events WHERE practice_session_id = ? AND kind='practice' AND event_id IN ({placeholders}) ORDER BY event_id"),
                    parameters,
                });
            }
            Self::MaterialProgressState => return Ok(QueryPlan { sql: progress::STATE.into(), parameters: vec![] }),
            Self::MaterialProgressRows => return Ok(QueryPlan { sql: progress::READ.into(), parameters: vec![] }),
            Self::MaterialProgressDirty { offset } => return Ok(QueryPlan { sql: progress::DIRTY.into(), parameters: vec![json!(progress::DIRTY_PAGE_SIZE), json!(offset)] }),
            Self::MaterialProgressLearned { offset } => return Ok(QueryPlan { sql: progress::LEARNED.into(), parameters: vec![json!(progress::MEMBER_BATCH_SIZE), json!(offset)] }),
            Self::MaterialProgressCounts { members } => return progress::count_plan(members),
            Self::VerificationRows { entity, event_ids, after } => {
                if *entity == AuditEntity::Recognition
                    || event_ids.is_empty()
                    || event_ids.len() > 16
                    || event_ids.iter().any(|id| id.is_empty() || id.len() > 160)
                {
                    return Err("Invalid verification group".into());
                }
                let placeholders = vec!["?"; event_ids.len()].join(",");
                let mut parameters = event_ids.iter().map(|id| json!(id)).collect::<Vec<_>>();
                parameters.push(json!(after.as_deref().unwrap_or_default()));
                let limit = if *entity == AuditEntity::Events { 4 } else { PAGE_SIZE };
                return Ok(QueryPlan {
                    sql: format!("SELECT {key} AS record_id, to_json(r)::VARCHAR AS record FROM {table} r WHERE event_id IN ({placeholders}) AND {key} > ? ORDER BY {key} LIMIT {limit}", key=entity.key(), table=entity.table()),
                    parameters,
                });
            }
            Self::VerificationCounts => return Ok(QueryPlan {
                sql: "SELECT (SELECT count(*)::INTEGER FROM learning_events) AS events, (SELECT count(*)::INTEGER FROM learning_attempts) AS attempts, (SELECT count(*)::INTEGER FROM learning_observations) AS observations, (SELECT count(*)::INTEGER FROM learning_games) AS games, (SELECT count(*)::INTEGER FROM learning_study_sets) AS study_sets".into(),
                parameters: Vec::new(),
            }),
            Self::RecognitionManifest => return Ok(manifest_plan()),
            Self::RecognitionEvidence { revisions } => return evidence_plan(revisions),
            _ => {}
        }
        let all = ReportingPeriod::default();
        let period = match self {
            Self::Overview { period }
            | Self::Activity { period }
            | Self::Exercises { period }
            | Self::Items { period, .. }
            | Self::Skills { period }
            | Self::Games { period }
            | Self::StudySets { period }
            | Self::History { period, .. }
            | Self::HistoryCalendar { period, .. } => period,
            _ => &all,
        };
        let start = period.start_ms.unwrap_or(1);
        let end = period
            .end_ms
            .unwrap_or(zipeek_pedagogy::learning::MAX_TIMESTAMP_MS);
        if start <= 0 || end < start {
            return Err("Invalid reporting period".into());
        }
        let mut parameters = vec![json!(start), json!(end)];
        let scope = r#"
WITH reporting_period AS (
    SELECT ?::BIGINT AS start_ms, ?::BIGINT AS end_ms
), events AS (
    SELECT e.*
    FROM learning_events e
    CROSS JOIN reporting_period p
    WHERE e.completed_at_ms >= p.start_ms
      AND e.completed_at_ms <= p.end_ms
), attempts AS (
    SELECT a.*
    FROM learning_attempts a
    CROSS JOIN reporting_period p
    WHERE a.occurred_at_ms >= p.start_ms
      AND a.occurred_at_ms <= p.end_ms
), observations AS (
    SELECT o.*
    FROM learning_observations o
    CROSS JOIN reporting_period p
    WHERE o.occurred_at_ms >= p.start_ms
      AND o.occurred_at_ms <= p.end_ms
)
"#;
        let query = match self {
            Self::MistakeVocabulary { .. } | Self::MaterialAssessments { .. } | Self::PracticeRoundEvents { .. } => unreachable!("Practice round queries have their own plan"),
            Self::MaterialProgressState | Self::MaterialProgressRows | Self::MaterialProgressDirty { .. }
            | Self::MaterialProgressLearned { .. } | Self::MaterialProgressCounts { .. } => unreachable!("material progress queries have their own plans"),
            Self::Membership {items} => {
                if items.len()>20_000 || items.iter().any(|item|!item.valid()){return Err("Invalid course membership".into());}
                if items.is_empty(){"SELECT 0::INTEGER AS total,0::INTEGER AS encountered,0::INTEGER AS practised,0::INTEGER AS recognized".into()}else{
                    let distinct=items.iter().collect::<BTreeSet<_>>();
                    let members=distinct.iter().map(|item|{parameters.extend([json!(item.domain()),json!(item.key())]);"(?,?)"}).collect::<Vec<_>>().join(",");
                    format!("SELECT count(*)::INTEGER AS total, count(*) FILTER (WHERE EXISTS (SELECT 1 FROM learning_observations o WHERE o.domain=m.domain AND o.item_id=m.item_id))::INTEGER AS encountered, count(*) FILTER (WHERE EXISTS (SELECT 1 FROM learning_observations o WHERE o.domain=m.domain AND o.item_id=m.item_id))::INTEGER AS practised, count(*) FILTER (WHERE EXISTS (SELECT 1 FROM learning_recognition r WHERE r.domain=m.domain AND r.item_id=m.item_id AND r.acquired))::INTEGER AS recognized FROM (VALUES {members}) m(domain,item_id)")
                }
            }
            Self::Audit {entity,after} => {
                parameters.push(json!(after.clone().unwrap_or_default()));
                format!("SELECT {} AS record_id, to_json(r)::VARCHAR AS record FROM {} r WHERE {} > ? ORDER BY {} LIMIT {PAGE_SIZE}",entity.key(),entity.table(),entity.key(),entity.key())
            }
            Self::VerificationRows { .. } | Self::VerificationCounts => unreachable!("Verification queries handled before reporting scope"),
            Self::Event { id } => {
                if id.is_empty() || id.len()>160 {return Err("Invalid event identity".into());}
                parameters.push(json!(id));
                "SELECT event_id AS session_id, evidence_json AS evidence FROM events WHERE event_id=?".into()
            }
            Self::RecognitionManifest | Self::RecognitionEvidence { .. } => unreachable!("analysis queries have their own plans"),
            Self::Recognition { as_of_ms } => {
                if *as_of_ms<=0 {return Err("Invalid recognition reporting time".into());}
                parameters.push(json!(as_of_ms));
                "SELECT domain, effective_stage AS stage, count(*)::INTEGER AS items FROM (SELECT domain, CASE WHEN acquired THEN 7 WHEN last_qualified_day IS NULL THEN 0 WHEN CAST(FLOOR((? + timezone_offset_minutes * 60000.0) / 86400000.0) AS BIGINT) > date_diff('day', DATE '1970-01-01', CAST(last_qualified_day AS DATE)) + 1 THEN 0 ELSE stage END AS effective_stage FROM learning_recognition) GROUP BY domain,effective_stage ORDER BY domain,effective_stage".into()
            }
            Self::RecognitionItems { as_of_ms,domain,offset } => {
                parameters.extend([json!(as_of_ms),json!(domain),json!(offset)]);
                format!("SELECT domain,item_id,stage,acquired,needs_review,last_qualified_day,current_correct,projected_at_ms::DOUBLE AS projected_at_ms, CASE WHEN NOT acquired AND last_qualified_day IS NOT NULL AND CAST(FLOOR((? + timezone_offset_minutes * 60000.0) / 86400000.0) AS BIGINT) > date_diff('day', DATE '1970-01-01',CAST(last_qualified_day AS DATE))+1 THEN true ELSE false END AS interrupted FROM learning_recognition WHERE domain=? ORDER BY item_id LIMIT {PAGE_SIZE} OFFSET ?")
            }
            Self::Overview { .. } => "SELECT (SELECT count(DISTINCT practice_session_id)::INTEGER FROM events WHERE kind='practice') AS sessions, (SELECT count(*)::INTEGER FROM attempts) AS attempts, (SELECT count(*)::INTEGER FROM attempts WHERE assessed) AS assessed, (SELECT count(*)::INTEGER FROM attempts WHERE correct) AS correct, (SELECT count(*)::INTEGER FROM (SELECT local_day FROM events UNION SELECT local_day FROM attempts) AS active_dates) AS active_days, (SELECT count(*)::INTEGER FROM events WHERE kind='game') AS games, (SELECT count(*)::INTEGER FROM events WHERE kind='study_set') AS study_sets, (SELECT count(DISTINCT (domain,item_id))::INTEGER FROM observations) AS items".into(),
            Self::Activity { .. } => r#"
, event_days AS (
    SELECT local_day, count(*)::INTEGER AS events,
           count(DISTINCT practice_session_id) FILTER (WHERE kind = 'practice')::INTEGER AS sessions,
           count(*) FILTER (WHERE kind = 'game')::INTEGER AS games
    FROM events GROUP BY local_day
), attempt_days AS (
    SELECT local_day, count(*)::INTEGER AS attempts,
           count(*) FILTER (WHERE assessed)::INTEGER AS assessed,
           count(*) FILTER (WHERE correct)::INTEGER AS correct
    FROM attempts GROUP BY local_day
)
SELECT CAST(coalesce(e.local_day, a.local_day) AS VARCHAR) AS day,
       coalesce(e.events, 0) AS events, coalesce(e.sessions, 0) AS sessions,
       coalesce(e.games, 0) AS games, coalesce(a.attempts, 0) AS attempts,
       coalesce(a.assessed, 0) AS assessed, coalesce(a.correct, 0) AS correct
FROM event_days e FULL OUTER JOIN attempt_days a ON e.local_day = a.local_day
ORDER BY day
"#.into(),
            Self::Exercises { .. } => "SELECT exercise_id AS name, count(*)::INTEGER AS attempts, count(*) FILTER (WHERE assessed)::INTEGER AS assessed, count(*) FILTER (WHERE correct)::INTEGER AS correct FROM attempts GROUP BY exercise_id ORDER BY attempts DESC, name".into(),
            Self::Skills { .. } => "SELECT capability AS name, count(*)::INTEGER AS observations, count(*) FILTER (WHERE correct)::INTEGER AS correct, count(DISTINCT (domain,item_id))::INTEGER AS items FROM observations GROUP BY capability ORDER BY observations DESC, name".into(),
            Self::Items { domain, offset, .. } => {
                if *offset > 10_000_000 { return Err("Item offset exceeds query limit".into()); }
                parameters.push(json!(domain)); parameters.push(json!(domain)); parameters.push(json!(offset));
                format!("SELECT domain, item_id, arg_max(label, occurred_at_ms) AS label, count(*)::INTEGER AS observations, count(*) FILTER (WHERE correct)::INTEGER AS correct, sum(mistakes)::INTEGER AS mistakes, count(*) FILTER (WHERE assisted)::INTEGER AS assisted, max(occurred_at_ms)::DOUBLE AS last_seen_ms FROM observations WHERE (? IS NULL OR domain=?) GROUP BY domain,item_id ORDER BY last_seen_ms DESC,domain,item_id LIMIT {PAGE_SIZE} OFFSET ?")
            }
            Self::Games { .. } => "SELECT g.game_type AS name, count(*)::INTEGER AS sessions, sum(g.rounds)::INTEGER AS rounds, sum(g.correct_rounds)::INTEGER AS correct FROM learning_games g JOIN events e ON e.event_id=g.event_id GROUP BY g.game_type ORDER BY sessions DESC,name".into(),
            Self::StudySets { .. } => format!("SELECT s.set_id, s.title, s.set_kind, s.item_count, e.completed_at_ms::DOUBLE AS completed_at_ms FROM learning_study_sets s JOIN events e ON e.event_id=s.event_id ORDER BY e.completed_at_ms DESC,e.event_id DESC LIMIT {PAGE_SIZE}"),
            Self::History { before, at_or_before, page_size, filter, .. } => {
                history_page_sql(
                    filter,
                    before.as_ref(),
                    at_or_before.as_ref(),
                    *page_size,
                    &mut parameters,
                )?
            }
            Self::HistoryCalendar { filter, week, .. } => {
                history_calendar_sql(filter, week, &mut parameters)?
            }
            Self::Evidence { before } | Self::Collections { before } => {
                let (time, id) = before.clone().unwrap_or((zipeek_pedagogy::learning::MAX_TIMESTAMP_MS, "~".into()));
                parameters.extend([json!(time),json!(time),json!(id)]);
                let filter=if matches!(self,Self::Collections {..}) {"kind='study_set' AND "}else{""};
                format!("SELECT event_id AS session_id, evidence_json AS evidence FROM events WHERE {filter}(completed_at_ms < ? OR (completed_at_ms = ? AND event_id < ?)) ORDER BY completed_at_ms DESC,event_id DESC LIMIT {PAGE_SIZE}")
            }
            Self::ItemEvidence { domain, item_id, before } => {
                if !matches!(domain.as_str(), "vocabulary" | "hanzi" | "radical" | "grammar") || item_id.is_empty() { return Err("Invalid learning item query".into()); }
                let (time, id) = before.clone().unwrap_or((zipeek_pedagogy::learning::MAX_TIMESTAMP_MS,"~".into()));
                parameters.extend([json!(domain),json!(item_id),json!(time),json!(time),json!(id)]);
                format!("SELECT observation_id, attempt_id, event_id, occurred_at_ms::DOUBLE AS occurred_at_ms, CAST(local_day AS VARCHAR) AS local_day, details_json FROM observations WHERE domain=? AND item_id=? AND (occurred_at_ms < ? OR (occurred_at_ms=? AND observation_id < ?)) ORDER BY occurred_at_ms DESC, observation_id DESC LIMIT {PAGE_SIZE}")
            }
        };
        Ok(QueryPlan {
            sql: format!("{scope}{query}"),
            parameters,
        })
    }
}

#[cfg(test)]
mod material_assessment_tests {
    use super::*;

    #[test]
    fn material_assessments_are_bounded_assessments_with_bound_identity_parameters() {
        let query = LearningQuery::MaterialAssessments {
            items: vec![LearningItem::Vocabulary(1)],
            capability: "vocabulary_meaning_matching".into(),
        };
        let plan = query.plan().unwrap();
        assert!(plan.sql.contains("a.assessed"));
        assert!(plan.sql.contains("PARTITION BY o.domain, o.item_id"));
        assert!(plan.sql.ends_with("LIMIT 128"));
        assert_eq!(
            plan.parameters,
            vec![
                json!("vocabulary_meaning_matching"),
                json!("vocabulary"),
                json!("1")
            ]
        );
        assert!(
            LearningQuery::MaterialAssessments {
                items: vec![LearningItem::Vocabulary(1); 129],
                capability: "hanzi_typing".into()
            }
            .plan()
            .is_err()
        );
        assert!(
            LearningQuery::MaterialAssessments {
                items: vec![LearningItem::Vocabulary(1)],
                capability: "' OR true".into()
            }
            .plan()
            .is_err()
        );
    }
}
