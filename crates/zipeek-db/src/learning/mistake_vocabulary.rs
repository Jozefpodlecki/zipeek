use serde_json::json;

use super::queries::QueryPlan;
use zipeek_pedagogy::learning::MAX_TIMESTAMP_MS;

pub const MISTAKE_VOCABULARY_PAGE_SIZE: usize = 100;

pub fn plan(
    newest_first: bool,
    exercise: Option<&str>,
    start_ms: i64,
    end_ms: i64,
    after: Option<&(i64, String)>,
) -> Result<QueryPlan, String> {
    if start_ms <= 0
        || end_ms < start_ms
        || end_ms > MAX_TIMESTAMP_MS
        || exercise.is_some_and(|value| {
            value.is_empty()
                || value.len() > 80
                || !value
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte == b'-')
        })
    {
        return Err("Invalid mistake vocabulary filters".into());
    }
    let mut parameters = vec![json!(start_ms), json!(end_ms)];
    let exercise_filter = if let Some(exercise) = exercise {
        parameters.push(json!(exercise));
        "AND a.exercise_id = ?"
    } else {
        ""
    };
    let cursor_filter = if let Some((time, id)) = after {
        if !(start_ms..=end_ms).contains(time)
            || !id
                .parse::<i32>()
                .is_ok_and(|value| value > 0 && value.to_string() == *id)
        {
            return Err("Invalid mistake vocabulary cursor".into());
        }
        parameters.extend([json!(time), json!(time), json!(id)]);
        if newest_first {
            "WHERE last_mistake_ms < ? OR (last_mistake_ms = ? AND word_id > ?)"
        } else {
            "WHERE last_mistake_ms > ? OR (last_mistake_ms = ? AND word_id > ?)"
        }
    } else {
        ""
    };
    let direction = if newest_first { "DESC" } else { "ASC" };
    Ok(QueryPlan {
        sql: format!(
            r#"
WITH mistakes AS (
    SELECT o.item_id AS word_id, max(o.occurred_at_ms) AS last_mistake_ms
    FROM learning_observations o
    JOIN learning_attempts a ON a.attempt_id = o.attempt_id AND a.event_id = o.event_id
    JOIN learning_events e ON e.event_id = o.event_id
    WHERE e.source = 'learner' AND e.kind = 'practice' AND a.assessed
      AND o.domain = 'vocabulary' AND o.mistakes > 0
      AND o.occurred_at_ms BETWEEN ? AND ?
      {exercise_filter}
    GROUP BY o.item_id
)
SELECT word_id, CAST(last_mistake_ms AS VARCHAR) AS last_mistake_ms
FROM mistakes
{cursor_filter}
ORDER BY last_mistake_ms {direction}, word_id ASC
LIMIT {}
"#,
            MISTAKE_VOCABULARY_PAGE_SIZE + 1
        ),
        parameters,
    })
}
