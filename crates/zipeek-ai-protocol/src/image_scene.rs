use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::error::Error as StdError;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result as FmtResult;
use zipeek_exercises::image_questions::ImageQuestion;

use crate::structured_schema::JsonShape;
use crate::prompts::image_scene as prompt;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SceneResponse {
    scene_lines: Vec<String>,
}

const MAX_IMAGE_PROMPT_CHARS: usize = 500;
const MAX_SCENE_LINES: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SceneValidationError {
    UnfinishedReasoning,
    EmptyResponse,
    InvalidJson,
    InvalidLines,
    MissingSubject,
    DistractorPresent,
    NegatedSubject,
    PromptTooLong,
}

impl SceneValidationError {
    pub const fn category(&self) -> &'static str {
        match self {
            Self::UnfinishedReasoning => "unfinished_reasoning",
            Self::EmptyResponse => "missing_final_json",
            Self::InvalidJson => "invalid_json_contract",
            Self::InvalidLines => "invalid_scene_lines",
            Self::MissingSubject => "missing_required_subject",
            Self::DistractorPresent => "distractor_conflict",
            Self::NegatedSubject => "negated_subject",
            Self::PromptTooLong => "prompt_length_limit",
        }
    }

    pub const fn retriable(&self) -> bool {
        matches!(
            self,
            Self::UnfinishedReasoning
                | Self::EmptyResponse
                | Self::InvalidJson
                | Self::InvalidLines
                | Self::MissingSubject
                | Self::DistractorPresent
                | Self::NegatedSubject
                | Self::PromptTooLong
        )
    }
}

impl Display for SceneValidationError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter.write_str(match self {
            Self::UnfinishedReasoning => {
                "AI scene returned unfinished reasoning without a final JSON response"
            }
            Self::EmptyResponse => "AI scene returned no final JSON response",
            Self::InvalidJson => "AI scene did not follow its JSON contract",
            Self::InvalidLines => {
                "AI scene must contain one concise, concrete description line per depicted subject"
            }
            Self::MissingSubject => "AI scene omitted a required visual subject",
            Self::DistractorPresent => "AI scene accidentally depicted a distractor",
            Self::NegatedSubject => "AI scene negated a required visual subject",
            Self::PromptTooLong => "AI scene is too long for image generation",
        })
    }
}

impl StdError for SceneValidationError {}

pub fn json_schema() -> Value {
    JsonShape::object([(
        "scene_lines",
        JsonShape::bounded_array(JsonShape::string(), 1, MAX_SCENE_LINES),
    )])
    .as_value()
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "lowercase")]
enum SceneRole {
    System,
    User,
}

#[derive(Clone, Serialize)]
pub struct SceneMessage {
    role: SceneRole,
    content: String,
}


pub fn messages(question: &ImageQuestion) -> Vec<SceneMessage> {
    let subjects = subject_names(question);
    let distractors = question
        .options
        .iter()
        .filter(|word| !question.correct_ids.contains(&word.id))
        .map(|word| word.subject())
        .collect::<Vec<_>>();
    vec![
        SceneMessage {
            role: SceneRole::System,
            content: prompt::SYSTEM.to_owned(),
        },
        SceneMessage {
            role: SceneRole::User,
            content: format!(
                "VISIBLE SUBJECTS (one line each, in order): {}. DO NOT DEPICT: {}. Keep total scene text under 420 characters.",
                subjects.join("; "),
                distractors.join("; "),
            ),
        },
    ]
}

fn subject_names(question: &ImageQuestion) -> Vec<&str> {
    question
        .options
        .iter()
        .filter(|word| question.correct_ids.contains(&word.id))
        .map(|word| word.subject())
        .collect()
}

fn scene_json(raw: &str) -> Result<&str, SceneValidationError> {
    let content = raw.trim();
    let content = if let Some(reasoning) = content.strip_prefix("<think>") {
        let (_, final_content) = reasoning
            .split_once("</think>")
            .ok_or(SceneValidationError::UnfinishedReasoning)?;
        final_content.trim()
    } else {
        content
    };
    if content.is_empty() {
        return Err(SceneValidationError::EmptyResponse);
    }
    Ok(content)
}

fn contains_concept(text: &str, concept: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    let needle = concept.to_ascii_lowercase();
    lower.match_indices(&needle).any(|(start, _)| {
        let before = lower[..start].chars().next_back();
        let after = lower[start + needle.len()..].chars().next();
        !before.is_some_and(|ch| ch.is_ascii_alphabetic())
            && !after.is_some_and(|ch| ch.is_ascii_alphabetic())
    })
}

pub fn validate_scene(
    question: &ImageQuestion,
    raw: &str,
) -> Result<(String, String), SceneValidationError> {
    let response: SceneResponse =
        serde_json::from_str(scene_json(raw)?).map_err(|_| SceneValidationError::InvalidJson)?;
    let targets = subject_names(question);
    if targets.is_empty()
        || response.scene_lines.len() != targets.len()
        || response.scene_lines.len() > MAX_SCENE_LINES
        || response.scene_lines.iter().any(|line| {
            line.trim().is_empty()
                || line.chars().count() > 300
                || line.chars().any(char::is_control)
                || line.contains('<')
                || line.contains('>')
        })
    {
        return Err(SceneValidationError::InvalidLines);
    }
    let lines = response
        .scene_lines
        .iter()
        .map(|line| line.trim())
        .collect::<Vec<_>>();
    for (line, subject) in lines.iter().zip(&targets) {
        if !contains_concept(line, subject) {
            return Err(SceneValidationError::MissingSubject);
        }
        for prefix in [
            "no ", "without ", "missing ", "absent ", "not a ", "not an ",
        ] {
            if contains_concept(line, &format!("{prefix}{subject}")) {
                return Err(SceneValidationError::NegatedSubject);
            }
        }
    }
    let scene = lines.join("\n");
    if question
        .options
        .iter()
        .filter(|word| !question.correct_ids.contains(&word.id))
        .any(|word| contains_concept(&scene, word.subject()))
    {
        return Err(SceneValidationError::DistractorPresent);
    }
    let prompt = format!(
        "Photorealistic educational scene, clear visible subjects:\n{}\nNo text, signs or watermarks.",
        scene
    );
    if scene.chars().count() > 400 || prompt.chars().count() > MAX_IMAGE_PROMPT_CHARS {
        return Err(SceneValidationError::PromptTooLong);
    }
    Ok((scene, prompt))
}

pub fn image_prompt(question: &ImageQuestion, raw: &str) -> Result<(String, String), String> {
    validate_scene(question, raw).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use zipeek_exercises::image_questions::*;

    fn question() -> ImageQuestion {
        ImageQuestion {
            mode: ImageQuestionMode::SelectAll,
            options: vec![
                VisualWord {
            assessed: None,
                    id: 1,
                    hanzi: "猫".into(),
                    english: "cat".into(),
                },
                VisualWord {
            assessed: None,
                    id: 2,
                    hanzi: "狗".into(),
                    english: "dog".into(),
                },
                VisualWord {
            assessed: None,
                    id: 3,
                    hanzi: "车".into(),
                    english: "car".into(),
                },
            ],
            correct_ids: BTreeSet::from([1, 2]),
            prompt: String::new(),
        }
    }

    fn valid() -> &'static str {
        r#"{"scene_lines":["At left a cat sits on a blue rug.","At right a dog stands near a red bench."]}"#
    }

    #[test]
    fn schema_bounds_multiline_scene() {
        let schema = json_schema();
        assert_eq!(schema["properties"]["scene_lines"]["minItems"], 1);
        assert_eq!(schema["properties"]["scene_lines"]["maxItems"], 8);
        let messages = serde_json::to_value(messages(&question())).unwrap();
        assert_eq!(messages[0]["role"], "system");
        assert_eq!(messages[1]["role"], "user");
        assert!(
            messages[1]["content"]
                .as_str()
                .unwrap()
                .contains("cat; dog")
        );
    }

    #[test]
    fn completed_reasoning_does_not_leak_into_scene() {
        let raw = format!("<think>private</think>\n{}", valid());
        let (scene, prompt) = image_prompt(&question(), &raw).unwrap();
        assert!(scene.contains('\n'));
        assert!(!prompt.contains("private"));
        assert!(prompt.len() <= 500);
    }

    #[test]
    fn rejects_incomplete_reasoning_invalid_json_or_missing_subjects() {
        assert_eq!(
            validate_scene(&question(), "<think>private").unwrap_err(),
            SceneValidationError::UnfinishedReasoning
        );
        assert_eq!(
            validate_scene(&question(), r#"{"sentence":"a cat and dog"}"#).unwrap_err(),
            SceneValidationError::InvalidJson
        );
        assert_eq!(
            validate_scene(
                &question(),
                r#"{"scene_lines":["A cat sits.","A bench stands."]}"#
            )
            .unwrap_err(),
            SceneValidationError::MissingSubject
        );
        assert_eq!(
            validate_scene(
                &question(),
                r#"{"scene_lines":["A cat sits.","A dog stands.","A tree grows."]}"#
            )
            .unwrap_err(),
            SceneValidationError::InvalidLines
        );
    }

    #[test]
    fn rejects_distractors_negation_and_word_fragments() {
        assert_eq!(
            validate_scene(
                &question(),
                r#"{"scene_lines":["A cat sits in a garden.","A dog stands next to a car."]}"#
            )
            .unwrap_err(),
            SceneValidationError::DistractorPresent
        );
        assert_eq!(
            validate_scene(
                &question(),
                r#"{"scene_lines":["No cat is visible.","A dog stands nearby."]}"#
            )
            .unwrap_err(),
            SceneValidationError::NegatedSubject
        );
        assert_eq!(
            validate_scene(
                &question(),
                r#"{"scene_lines":["A category is shown.","A dog stands nearby."]}"#
            )
            .unwrap_err(),
            SceneValidationError::MissingSubject
        );
    }

    #[test]
    fn large_grid_supports_four_compact_spatial_lines() {
        let mut question = question();
        question.mode = ImageQuestionMode::Grid(ImageVocabularyOptions {
            grid_size: 4,
            correct_count: 4,
        });
        question.options = (0..16)
            .map(|id| VisualWord {
            assessed: None,
                id: id + 1,
                hanzi: format!("字{id}"),
                english: format!("item{}", (b'a' + id as u8) as char),
            })
            .collect();
        question.correct_ids = (1..=4).collect();
        let lines = question.options[..4]
            .iter()
            .map(|word| format!("A {} sits at the edge of a sunny park.", word.english))
            .collect::<Vec<_>>();
        let raw = serde_json::json!({"scene_lines":lines}).to_string();
        let (scene, prompt) = validate_scene(&question, &raw).unwrap();
        assert_eq!(scene.lines().count(), 4);
        assert!(prompt.chars().count() <= MAX_IMAGE_PROMPT_CHARS);
    }

    #[test]
    fn oversized_multiline_prompt_is_rejected() {
        let lines = vec![
            format!("A cat watches {}", "flowers ".repeat(30)),
            format!("A dog watches {}", "leaves ".repeat(30)),
        ];
        let raw = serde_json::json!({"scene_lines": lines}).to_string();
        assert_eq!(
            validate_scene(&question(), &raw).unwrap_err(),
            SceneValidationError::PromptTooLong
        );
        let raw=serde_json::json!({"scene_lines":["x".repeat(301),"A dog sits nearby"]}).to_string();
        assert_eq!(validate_scene(&question(),&raw).unwrap_err(),SceneValidationError::InvalidLines);
    }

    #[test]
    fn canonical_subject_longer_than_a_short_gloss_reaches_scene_validation() {
        use zipeek_exercises::image_questions::AssessedVisual;
        let mut question=question();
        let correct=*question.correct_ids.iter().next().unwrap();
        let subject="A person carefully carrying a large wooden box across a narrow bridge above a flowing river while another person waits beside the bridge";
        question.options.iter_mut().find(|word|word.id==correct).unwrap().assessed=Some(AssessedVisual {
            sense_id:1,representation_id:"a".repeat(64),subject:subject.into(),family_ids:vec!["b".repeat(64)],contextual:false,
        });
        let lines=subject_names(&question).iter().map(|subject|format!("{subject} in soft daylight.")).collect::<Vec<_>>();
        let (_,prompt)=validate_scene(&question,&serde_json::json!({"scene_lines":lines}).to_string()).unwrap();
        assert!(prompt.contains(subject));
    }
}
