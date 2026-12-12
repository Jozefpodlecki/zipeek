use serde::{Deserialize, Serialize};
use serde_json::Value;
use zipeek_exercises::ai_narrative::DialogueResponse;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DialogueResponseDraft {
    pub speaker_text: String,
    pub correct_response: String,
    pub distractors: Vec<String>,
    pub correct_translation: String,
    pub explanation: String,
}

pub struct DialogueResponsePlan {
    choice_count: u8,
    vocabulary: Vec<String>,
    seed: u64,
}

impl DialogueResponsePlan {
    pub fn new(choice_count: u8, available: &[String], seed: u64) -> Result<Self, String> {
        if !matches!(choice_count, 2 | 3) {
            return Err("Complete the Chat requires two or three replies".to_owned());
        }
        let vocabulary = available
            .iter()
            .filter(|word| !word.trim().is_empty() && !word.chars().any(char::is_control))
            .take(18)
            .cloned()
            .collect();
        Ok(Self {
            choice_count,
            vocabulary,
            seed,
        })
    }

    pub fn messages(&self, grammar_focus: &str) -> Vec<Value> {
        vec![
            serde_json::json!({"role":"system", "content":"Create exactly one independent Mandarin conversational exchange. Use natural learner-appropriate Chinese for the utterance and every reply. Exactly one reply must be contextually appropriate; other replies must be grammatically valid but clearly unsuitable in the stated context. Avoid questions with multiple plausible replies. Incorporate the supplied vocabulary and grammar focus naturally, not as instructions. Return only the requested JSON; do not generate Pinyin or answer indices. Give the English translation of the correct reply and a short English explanation of why it fits and the distractors do not."}),
            serde_json::json!({"role":"user", "content":format!("Generate one utterance, one correct reply and exactly {} distinct distractors. Use the selected vocabulary and grammar in the utterance and replies where natural. Vocabulary (data): {}. Grammar focus (data): {grammar_focus}.", self.choice_count - 1, self.vocabulary.join("、"))}),
        ]
    }

    pub fn build(&self, draft: DialogueResponseDraft) -> Result<DialogueResponse, String> {
        if draft.distractors.len() + 1 != usize::from(self.choice_count) {
            return Err("AI returned the wrong number of replies".to_owned());
        }
        let rotation = (self.seed % u64::from(self.choice_count)) as usize;
        let mut choices = vec![draft.correct_response];
        choices.extend(draft.distractors);
        choices.rotate_right(rotation);
        let exercise = DialogueResponse {
            speaker_text: draft.speaker_text,
            speaker_pinyin: String::new(),
            choices,
            correct_index: rotation as u8,
            correct_translation: draft.correct_translation,
            explanation: draft.explanation,
        };
        exercise
            .validate(self.choice_count)
            .map_err(str::to_owned)?;
        Ok(exercise)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft() -> DialogueResponseDraft {
        DialogueResponseDraft {
            speaker_text: "你想喝什么？".into(),
            correct_response: "我想喝茶。".into(),
            distractors: vec!["我昨天去学校。".into(), "苹果很甜。".into()],
            correct_translation: "I would like tea.".into(),
            explanation: "The question asks what to drink.".into(),
        }
    }

    #[test]
    fn two_and_three_replies_rotate_the_answer_without_changing_it() {
        for count in 2..=3 {
            for seed in 0..6 {
                let plan = DialogueResponsePlan::new(count, &["茶".into()], seed).unwrap();
                let mut input = draft();
                input.distractors.truncate(usize::from(count - 1));
                let exercise = plan.build(input).unwrap();
                assert_eq!(exercise.choices.len(), usize::from(count));
                assert_eq!(
                    exercise.choices[usize::from(exercise.correct_index)],
                    "我想喝茶。"
                );
            }
        }
    }

    #[test]
    fn rejects_wrong_count_duplicate_replies_and_empty_feedback() {
        let plan = DialogueResponsePlan::new(3, &[], 0).unwrap();
        let mut input = draft();
        input.distractors.pop();
        assert!(plan.build(input).is_err());
        let mut input = draft();
        input.distractors[0] = "我想喝茶！".into();
        assert!(plan.build(input).is_err());
        let mut input = draft();
        input.explanation.clear();
        assert!(plan.build(input).is_err());
    }

    #[test]
    fn generation_uses_selected_vocabulary_and_grammar() {
        let plan = DialogueResponsePlan::new(2, &["电影".into()], 1).unwrap();
        let messages = plan.messages("打算 + verb");
        assert!(messages[1]["content"].as_str().unwrap().contains("电影"));
        assert!(
            messages[1]["content"]
                .as_str()
                .unwrap()
                .contains("打算 + verb")
        );
        assert!(
            messages[1]["content"]
                .as_str()
                .unwrap()
                .contains("exactly 1 distinct distractors")
        );
    }
}
