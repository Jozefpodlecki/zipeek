use serde_json::{Value, json};

#[derive(Clone, Copy)]
pub(super) enum NarrativeKind {
    Story,
    Reading,
    Conversation,
    DialogueResponse,
}

impl NarrativeKind {
    pub(super) fn detect(system: &str) -> Option<Self> {
        if system.starts_with("Create a cohesive Mandarin learning story.") {
            Some(Self::Story)
        } else if system.starts_with("Create a coherent beginner Mandarin reading passage") {
            Some(Self::Reading)
        } else if system.starts_with("Create one coherent Mandarin dialogue exercise.") {
            Some(Self::Conversation)
        } else if system
            .starts_with("Create exactly one independent Mandarin conversational exchange.")
        {
            Some(Self::DialogueResponse)
        } else {
            None
        }
    }

    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Story => "story-builder",
            Self::Reading => "reading-comprehension",
            Self::Conversation => "conversation-practice",
            Self::DialogueResponse => "dialogue-response",
        }
    }

    pub(super) fn response(self, prompt: &str) -> Result<Value, String> {
        if matches!(self, Self::DialogueResponse) {
            let count = prompt
                .split_once("and exactly ")
                .and_then(|(_, tail)| tail.split_once(" distinct distractors."))
                .and_then(|(value, _)| value.parse::<usize>().ok())
                .filter(|count| (1..=2).contains(count))
                .ok_or("Dialogue response fixture requires one or two distractors")?;
            return Ok(json!({
                "speaker_text": "你想喝什么？",
                "correct_response": "我想喝茶。",
                "distractors": (["今天下雨。", "苹果很甜。"][..count].to_vec()),
                "correct_translation": "I would like tea.",
                "explanation": "The question asks what to drink."
            }));
        }
        let marker = match self {
            Self::Conversation => "Create exactly ",
            _ => "Write exactly ",
        };
        let count = prompt
            .split_once(marker)
            .and_then(|(_, tail)| tail.split_whitespace().next())
            .and_then(|value| value.parse::<usize>().ok())
            .filter(|count| (1..=12).contains(count))
            .ok_or("Narrative fixture requires a bounded explicit count")?;
        match self {
            Self::Story => {
                let targets = prompt
                    .split("must contain the exact word ")
                    .skip(1)
                    .map(|tail| {
                        tail.split_once(" ONCE.")
                            .map(|(word, _)| word.to_owned())
                            .ok_or("Invalid story assignment")
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                if targets.is_empty() || targets.len() > count {
                    return Err("Story fixture requires explicit target assignments".into());
                }
                let sentences = (0..count)
                    .map(|index| {
                        targets
                            .get(index)
                            .map(|word| {
                                let suffix = ["来了。", "很好。", "在这里。"]
                                    .into_iter()
                                    .find(|suffix| !suffix.contains(word.as_str()))
                                    .unwrap();
                                format!("{word}{suffix}")
                            })
                            .unwrap_or_else(|| "大家都很高兴。".into())
                    })
                    .collect::<Vec<_>>();
                Ok(json!({"sentences":sentences}))
            }
            Self::Reading => {
                let lines = [
                    "小明今天去学校。",
                    "他在路上遇到朋友。",
                    "他们一起走进教室。",
                    "老师给他们讲故事。",
                    "放学以后他们回家。",
                ];
                Ok(
                    json!({"sentences":(0..count).map(|index| lines[index % lines.len()]).collect::<Vec<_>>(),"question_type":"circumstances","question":"小明今天去了哪里？","correct_answer":"学校","distractors":["医院","商店"],"explanation":"第一句说明小明今天去学校。"}),
                )
            }
            Self::DialogueResponse => unreachable!("Handled by the single-exchange fixture"),
            Self::Conversation => Ok(
                json!({"scenario":"Greeting a friend","turns":(0..count).map(|_| json!({"speaker_text":"你叫什么名字？","correct_response":"我叫小明。","distractors":["今天下雨。","这是一只猫。"]})).collect::<Vec<_>>()}),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dialogue_response_fixture_respects_reply_count() {
        let kind = NarrativeKind::detect(
            "Create exactly one independent Mandarin conversational exchange.",
        )
        .unwrap();
        assert_eq!(kind.key(), "dialogue-response");
        for count in 1..=2 {
            let result = kind.response(&format!("Generate one utterance, one correct reply and exactly {count} distinct distractors.")).unwrap();
            assert_eq!(result["distractors"].as_array().unwrap().len(), count);
            assert_eq!(result["correct_response"], "我想喝茶。");
        }
        assert!(
            kind.response("Generate one utterance and exactly 3 distinct distractors.")
                .is_err()
        );
    }

    #[test]
    fn narrative_counts_are_explicit_and_bounded() {
        assert!(
            NarrativeKind::Reading
                .response("Write exactly 1000000 sentences")
                .is_err()
        );
        assert!(
            NarrativeKind::Story
                .response("Write exactly 5 sentences")
                .is_err()
        );
        let reading = NarrativeKind::Reading
            .response("Write exactly 5 sentences")
            .unwrap();
        assert_eq!(reading["sentences"].as_array().unwrap().len(), 5);
        assert_eq!(reading["distractors"].as_array().unwrap().len(), 2);
        let story = NarrativeKind::Story
            .response("Write exactly 5 sentences. Sentence 1 must contain the exact word 猫 ONCE.")
            .unwrap();
        assert_eq!(story["sentences"][0], "猫来了。");
        let conversation = NarrativeKind::Conversation
            .response("Create exactly 3 connected dialogue turns")
            .unwrap();
        assert_eq!(conversation["turns"].as_array().unwrap().len(), 3);
    }
}
