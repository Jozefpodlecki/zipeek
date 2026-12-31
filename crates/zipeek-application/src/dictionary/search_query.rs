use std::{error::Error, fmt};
use zipeek_exercises::definition::{DEFINITIONS, ExerciseId};

const MAX_QUERY_CHARS: usize = 512;
const MAX_TERMS: usize = 32;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MistakeSearchOrder {
    #[default]
    Newest,
    Oldest,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VocabularySearchQuery {
    pub text: String,
    pub mistakes: bool,
    pub exercise: Option<ExerciseId>,
    pub since_days: Option<u16>,
    pub order: MistakeSearchOrder,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchQueryError(String);

impl fmt::Display for SearchQueryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for SearchQueryError {}

impl VocabularySearchQuery {
    pub fn parse(input: &str) -> Result<Self, SearchQueryError> {
        if input.chars().count() > MAX_QUERY_CHARS
            || input
                .chars()
                .any(|character| character.is_control() && !character.is_whitespace())
        {
            return Err(SearchQueryError(
                "Search supports at most 512 characters without control characters.".into(),
            ));
        }
        let mut query = Self::default();
        let mut text = Vec::new();
        let mut contains = false;
        let mut sorted = false;
        for (index, term) in terms(input, false)?
            .into_iter()
            .map(|term| term.text)
            .enumerate()
        {
            if index >= MAX_TERMS {
                return Err(SearchQueryError("Search supports at most 32 terms.".into()));
            }
            let Some((field, value)) = term.split_once(':') else {
                text.push(term.to_owned());
                continue;
            };
            if ["u", "nu", "lu"].contains(&field)
                && (value.is_empty()
                    || value == "e"
                    || value.bytes().all(|byte| matches!(byte, b'1'..=b'5'))
                    || value
                        .strip_prefix('e')
                        .is_some_and(|tone| tone.bytes().all(|byte| matches!(byte, b'1'..=b'5'))))
            {
                text.push(term.to_owned());
                continue;
            }
            match field {
                "sort" => {
                    if sorted {
                        return Err(SearchQueryError("Use sort only once.".into()));
                    }
                    query.order = match value {
                        "newest" => MistakeSearchOrder::Newest,
                        "oldest" => MistakeSearchOrder::Oldest,
                        _ => {
                            return Err(SearchQueryError(
                                "Use sort:newest or sort:oldest for saved mistakes.".into(),
                            ));
                        }
                    };
                    sorted = true;
                }
                "contains" => {
                    if contains || value.trim().is_empty() {
                        return Err(SearchQueryError("Use contains once with a nonempty value, such as contains:water or contains:\"cost of living\".".into()));
                    }
                    contains = true;
                    text.push(value.to_owned());
                }
                "history" => {
                    if query.mistakes {
                        return Err(SearchQueryError("Use history only once.".into()));
                    }
                    if value != "mistakes" {
                        return Err(SearchQueryError(
                            "Use history:mistakes to find saved Practice mistakes.".into(),
                        ));
                    }
                    query.mistakes = true;
                }
                "exercise" => {
                    if query.exercise.is_some() {
                        return Err(SearchQueryError("Use exercise only once.".into()));
                    }
                    query.exercise = Some(exercises().find(|exercise| exercise.as_str() == value)
                        .ok_or_else(|| SearchQueryError(format!("Unsupported exercise: {value}. Choose an exercise from the suggestions.")))?);
                }
                "since" => {
                    if query.since_days.is_some() {
                        return Err(SearchQueryError("Use since only once.".into()));
                    }
                    let days = value
                        .strip_suffix('d')
                        .and_then(|value| value.parse::<u16>().ok())
                        .filter(|days| (1..=3650).contains(days))
                        .ok_or_else(|| {
                            SearchQueryError(
                                "Use since:7d, or another whole number from 1 to 3650 days.".into(),
                            )
                        })?;
                    query.since_days = Some(days);
                }
                _ => {
                    return Err(SearchQueryError(format!(
                        "Unknown search field: {field}. Available fields: contains, history, exercise, since, sort."
                    )));
                }
            }
        }
        if !query.mistakes && (query.exercise.is_some() || query.since_days.is_some() || sorted) {
            return Err(SearchQueryError(
                "Add history:mistakes before filtering exercise, time or order.".into(),
            ));
        }
        query.text = text.join(" ");
        Ok(query)
    }

    pub fn start_ms(&self, now_ms: i64) -> i64 {
        self.since_days.map_or(1, |days| {
            now_ms.saturating_sub(i64::from(days) * 86_400_000).max(1)
        })
    }
}

fn exercises() -> impl Iterator<Item = ExerciseId> {
    DEFINITIONS
        .iter()
        .map(|definition| definition.identity)
        .filter(|identity| *identity != ExerciseId::TestExercise)
}

struct QueryTerm {
    start: usize,
    end: usize,
    text: String,
}

fn terms(input: &str, incomplete: bool) -> Result<Vec<QueryTerm>, SearchQueryError> {
    let mut result = Vec::new();
    let mut start = None;
    let mut text = String::new();
    let mut quoted = false;
    let mut escaped = false;
    for (index, character) in input.char_indices() {
        if !quoted && character.is_whitespace() {
            if let Some(start) = start.take() {
                result.push(QueryTerm {
                    start,
                    end: index,
                    text: std::mem::take(&mut text),
                });
            }
            continue;
        }
        start.get_or_insert(index);
        if escaped {
            if character != '"' && character != '\\' {
                return Err(SearchQueryError(
                    "Only quotes and backslashes can be escaped in a quoted value.".into(),
                ));
            }
            text.push(character);
            escaped = false;
        } else if quoted && character == '\\' {
            escaped = true;
        } else if character == '"' {
            quoted = !quoted;
        } else {
            text.push(character);
        }
    }
    if !incomplete && (quoted || escaped) {
        return Err(SearchQueryError("Close the quoted search value.".into()));
    }
    if let Some(start) = start {
        result.push(QueryTerm {
            start,
            end: input.len(),
            text,
        });
    }
    Ok(result)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchQuerySuggestion {
    pub token: String,
    pub query: String,
    pub caret: usize,
    pub description: &'static str,
}

pub fn vocabulary_query_suggestions(input: &str, caret: usize) -> Vec<SearchQuerySuggestion> {
    if input.chars().count() > MAX_QUERY_CHARS
        || input
            .chars()
            .any(|character| character.is_control() && !character.is_whitespace())
        || !input.is_char_boundary(caret)
    {
        return Vec::new();
    }
    let Ok(terms) = terms(input, true) else {
        return Vec::new();
    };
    let active = terms
        .iter()
        .find(|term| term.start <= caret && caret <= term.end);
    let (start, end) = active.map_or((caret, caret), |term| (term.start, term.end));
    let current = &input[start..caret];
    let others = terms
        .iter()
        .filter(|term| term.start != start || term.end != end)
        .collect::<Vec<_>>();
    let mut candidates = vec![
        (
            "contains:".to_owned(),
            "Match Hanzi, Pinyin or meaning; quote phrases",
        ),
        (
            "history:mistakes".to_owned(),
            "Words with saved Practice mistakes",
        ),
        (
            "exercise:".to_owned(),
            "Choose the exercise that recorded a mistake",
        ),
        (
            "since:".to_owned(),
            "Choose a time window, such as since:7d",
        ),
        ("sort:".to_owned(), "Order saved mistakes by recency"),
    ];
    if current.starts_with("sort:") {
        candidates = vec![
            ("sort:newest".into(), "Most recent mistake first (default)"),
            ("sort:oldest".into(), "Words whose latest mistake is oldest"),
        ];
    } else if current.starts_with("exercise:") {
        candidates = exercises()
            .map(|exercise| {
                (
                    format!("exercise:{}", exercise.as_str()),
                    "Exercise that recorded the mistake",
                )
            })
            .collect();
    } else if current.starts_with("since:") {
        candidates = vec![
            ("since:1d".into(), "Last 24 hours"),
            ("since:7d".into(), "Last 7 days"),
            ("since:30d".into(), "Last 30 days"),
        ];
    }
    candidates
        .into_iter()
        .filter(|(token, _)| {
            let field = token
                .split_once(':')
                .map(|(field, _)| field)
                .unwrap_or_default();
            token.starts_with(current)
                && token != current
                && !others.iter().any(|term| {
                    term.text
                        .split_once(':')
                        .is_some_and(|(existing, _)| existing == field)
                })
        })
        .take(8)
        .map(|(token, description)| {
            let needs_history = (token.starts_with("exercise:")
                || token.starts_with("since:")
                || token.starts_with("sort:"))
                && !others.iter().any(|term| term.text == "history:mistakes");
            let scope = if needs_history {
                "history:mistakes "
            } else {
                ""
            };
            let separator = if token.ends_with(':') { "" } else { " " };
            let query = format!(
                "{scope}{}{token}{separator}{}",
                &input[..start],
                &input[end..]
            );
            let caret = scope.len() + start + token.len() + separator.len();
            SearchQuerySuggestion {
                token,
                query,
                caret,
                description,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn end_suggestions(input: &str) -> Vec<SearchQuerySuggestion> {
        vocabulary_query_suggestions(input, input.len())
    }

    #[test]
    fn structured_filters_keep_text_and_use_registered_exercise_identity() {
        let query =
            VocabularySearchQuery::parse("history:mistakes exercise:matching since:7d \u{5b66} xi")
                .unwrap();
        assert!(query.mistakes);
        assert_eq!(query.exercise, Some(ExerciseId::Matching));
        assert_eq!(query.since_days, Some(7));
        assert_eq!(query.text, "\u{5b66} xi");
        assert_eq!(query.order, MistakeSearchOrder::Newest);
        assert_eq!(
            VocabularySearchQuery::parse("history:mistakes sort:oldest")
                .unwrap()
                .order,
            MistakeSearchOrder::Oldest
        );
        assert_eq!(
            VocabularySearchQuery::parse("contains:\"cost of living\" history:mistakes\nsince:7d")
                .unwrap()
                .text,
            "cost of living"
        );
        assert_eq!(
            VocabularySearchQuery::parse("contains:\u{5b66}")
                .unwrap()
                .text,
            "\u{5b66}"
        );
        assert_eq!(query.start_ms(10 * 86_400_000), 3 * 86_400_000);
        assert_eq!(query.start_ms(1), 1);
        assert_eq!(
            VocabularySearchQuery::parse("nu:3 lu:e4").unwrap().text,
            "nu:3 lu:e4"
        );
    }

    #[test]
    fn invalid_filters_fail_instead_of_becoming_dictionary_text() {
        for input in [
            "history:wrong",
            "history:mistakes history:mistakes",
            "exercise:matching",
            "history:mistakes exercise:unknown",
            "history:mistakes since:0d",
            "history:mistakes since:3651d",
            "history:mistakes since:7h",
            "history:mistakes since:7d since:1d",
            "mistake:tone",
            "since:7d",
            "abc\u{0}",
            "contains:",
            "contains:\u{5b66} contains:\u{5b57}",
            "contains:\"unclosed",
            "sort:newest",
            "history:mistakes sort:relevance",
            "history:mistakes sort:newest sort:oldest",
        ] {
            assert!(VocabularySearchQuery::parse(input).is_err(), "{input}");
        }
        assert!(VocabularySearchQuery::parse(&"x".repeat(513)).is_err());
        assert!(VocabularySearchQuery::parse(&"a ".repeat(33)).is_err());
    }

    #[test]
    fn completions_preserve_unicode_and_add_required_history_scope() {
        let suggestions = end_suggestions("\u{5b66} exercise:mat");
        assert_eq!(suggestions.len(), 1);
        assert_eq!(
            suggestions[0].query,
            "history:mistakes \u{5b66} exercise:matching "
        );
        assert!(VocabularySearchQuery::parse(&suggestions[0].query).is_ok());
        let suggestions = end_suggestions("history:mistakes exercise:matching since:");
        assert_eq!(suggestions.len(), 3);
        assert!(
            suggestions
                .iter()
                .all(|suggestion| VocabularySearchQuery::parse(&suggestion.query).is_ok())
        );
        assert!(
            !end_suggestions("history:mistakes ")
                .iter()
                .any(|suggestion| suggestion.token.starts_with("history:"))
        );
        let input = "\u{5b57} exercise:mat since:7d";
        let suggestion =
            vocabulary_query_suggestions(input, input.find("mat").unwrap() + 3).remove(0);
        assert_eq!(
            suggestion.query,
            "history:mistakes \u{5b57} exercise:matching  since:7d"
        );
        assert!(suggestion.query.is_char_boundary(suggestion.caret));
        assert!(VocabularySearchQuery::parse(&suggestion.query).is_ok());
        assert!(end_suggestions("history:mistakes").is_empty());
        assert!(
            end_suggestions("con")
                .iter()
                .any(|suggestion| suggestion.token == "contains:"
                    && !suggestion.query.contains("history:"))
        );
        assert!(end_suggestions("mistake:").is_empty());
    }
}
