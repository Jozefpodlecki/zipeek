use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::iter;
use zipeek_pedagogy::{learning::games::GAMES, local_day_number};

use zipeek_pedagogy::learning::{EventId, MAX_TIMESTAMP_MS};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HistoryPageSize {
    TwentyFive,
    #[default]
    Fifty,
    Hundred,
}

impl HistoryPageSize {
    pub const fn limit(self) -> usize {
        match self {
            Self::TwentyFive => 25,
            Self::Fifty => 50,
            Self::Hundred => 100,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HistoryCategory {
    #[default]
    All,
    Practice,
    Games,
    StudySets,
}

impl HistoryCategory {
    const fn key(self) -> Option<&'static str> {
        match self {
            Self::All => None,
            Self::Practice => Some("practice"),
            Self::Games => Some("game"),
            Self::StudySets => Some("study_set"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HistoryOrigin {
    #[default]
    All,
    Learner,
    Simulator,
}

impl HistoryOrigin {
    const fn key(self) -> Option<&'static str> {
        match self {
            Self::All => None,
            Self::Learner => Some("learner"),
            Self::Simulator => Some("simulator"),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryFilter {
    pub category: HistoryCategory,
    pub origin: HistoryOrigin,
    pub search: String,
    pub day: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryWeek {
    pub start: String,
    pub end: String,
}

impl HistoryFilter {
    fn predicates(&self, parameters: &mut Vec<Value>) -> Result<Vec<String>, String> {
        if self.search.chars().count() > 256 || self.search.chars().any(char::is_control) {
            return Err("Invalid history search (maximum 256 characters)".into());
        }
        let mut predicates = Vec::new();
        if let Some(category) = self.category.key() {
            predicates.push("e.kind = ?".into());
            parameters.push(json!(category));
        }
        if let Some(origin) = self.origin.key() {
            predicates.push("e.source = ?".into());
            parameters.push(json!(origin));
        }
        let search = self.search.trim();
        if !search.is_empty() {
            parameters.push(json!(search));
            let needle = search.to_lowercase();
            let matching_games = GAMES
                .iter()
                .filter(|game| game.title().to_lowercase().contains(&needle))
                .collect::<Vec<_>>();
            if matching_games.is_empty() {
                predicates.push("contains(lower(e.evidence_json), lower(?))".into());
            } else {
                let placeholders = iter::repeat_n("?", matching_games.len())
                    .collect::<Vec<_>>()
                    .join(", ");
                parameters.extend(matching_games.iter().map(|game| json!(game.slug())));
                predicates.push(format!(
                    "(contains(lower(e.evidence_json), lower(?)) OR EXISTS (SELECT 1 FROM learning_games g WHERE g.event_id = e.event_id AND g.game_type IN ({placeholders})))"
                ));
            }
        }
        Ok(predicates)
    }
}

pub fn history_page_sql(
    filter: &HistoryFilter,
    before: Option<&(i64, String)>,
    at_or_before: Option<&(i64, String)>,
    page_size: HistoryPageSize,
    parameters: &mut Vec<Value>,
) -> Result<String, String> {
    let mut predicates = filter.predicates(parameters)?;
    if let Some(day) = &filter.day {
        local_day_number(day).map_err(|_| "Invalid history date")?;
        predicates.push("e.local_day = CAST(? AS DATE)".into());
        parameters.push(json!(day));
    }
    if let Some((time, id)) = at_or_before {
        validate_cursor(*time, id)?;
        predicates
            .push("(e.completed_at_ms < ? OR (e.completed_at_ms = ? AND e.event_id <= ?))".into());
        parameters.extend([json!(time), json!(time), json!(id)]);
    }
    if let Some((time, id)) = before {
        validate_cursor(*time, id)?;
        predicates
            .push("(e.completed_at_ms < ? OR (e.completed_at_ms = ? AND e.event_id < ?))".into());
        parameters.extend([json!(time), json!(time), json!(id)]);
    }
    let condition = if predicates.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", predicates.join(" AND "))
    };
    let limit = page_size.limit() + 1;
    Ok(format!(
        r#"
SELECT e.event_id AS session_id, e.summary_json, e.kind,
       CAST(e.completed_at_ms AS VARCHAR) AS cursor_ms,
       CAST(e.local_day AS VARCHAR) AS local_day, e.source
FROM events e
{condition}
ORDER BY e.completed_at_ms DESC, e.event_id DESC
LIMIT {limit}
"#
    ))
}

fn validate_cursor(time: i64, id: &str) -> Result<(), String> {
    if !(1..=MAX_TIMESTAMP_MS).contains(&time) || !EventId(id.to_owned()).valid() {
        return Err("Invalid history cursor".into());
    }
    Ok(())
}

pub fn history_calendar_sql(
    filter: &HistoryFilter,
    week: &HistoryWeek,
    parameters: &mut Vec<Value>,
) -> Result<String, String> {
    let start = local_day_number(&week.start).map_err(|_| "Invalid history week start")?;
    let end = local_day_number(&week.end).map_err(|_| "Invalid history week end")?;
    if end - start != 6 {
        return Err("History calendar requires seven consecutive dates".into());
    }
    let mut predicates = filter.predicates(parameters)?;
    predicates.push("e.local_day BETWEEN CAST(? AS DATE) AND CAST(? AS DATE)".into());
    parameters.extend([json!(week.start), json!(week.end)]);
    let condition = predicates.join(" AND ");
    Ok(format!(
        r#"
SELECT CAST(e.local_day AS VARCHAR) AS day,
       count(DISTINCT e.practice_session_id) FILTER (WHERE e.kind = 'practice')::INTEGER AS practice,
       count(*) FILTER (WHERE e.kind = 'game')::INTEGER AS games,
       count(*) FILTER (WHERE e.kind = 'study_set')::INTEGER AS study_sets
FROM events e
WHERE {condition}
GROUP BY e.local_day
ORDER BY e.local_day
"#
    ))
}
