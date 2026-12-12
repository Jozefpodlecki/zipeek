#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveryScene {
    pub subject: String,
    pub prompt: String,
}

impl DiscoveryScene {
    pub fn for_gloss(gloss: &str, parts_of_speech: &[String]) -> Option<Self> {
        let subject = gloss.trim();
        if subject.is_empty()
            || subject.chars().count() > 160
            || subject.chars().any(char::is_control)
        {
            return None;
        }
        if !parts_of_speech.is_empty()
            && parts_of_speech.iter().all(|kind| {
                matches!(
                    kind.as_str(),
                    "particle"
                        | "modal_particle"
                        | "classifier"
                        | "conjunction"
                        | "preposition"
                        | "auxiliary"
                        | "prefix"
                        | "suffix"
                        | "symbol_punctuation"
                        | "pronoun"
                        | "pronoun_morpheme"
                )
            })
        {
            return None;
        }
        let normalized = subject.to_ascii_lowercase();
        if [
            "classifier",
            "measure word",
            "particle",
            "surname",
            "variant of",
            "abbreviation for",
        ]
        .iter()
        .any(|prefix| normalized.starts_with(*prefix))
        {
            return None;
        }

        let words: Vec<_> = normalized
            .split(|c: char| !c.is_ascii_alphabetic())
            .filter(|w| !w.is_empty())
            .collect();
        let cue = if words
            .iter()
            .any(|w| matches!(*w, "economy" | "economics" | "economic"))
        {
            "Show interconnected production, trade and consumption in a town, if appropriate to the exact meaning."
        } else if words
            .iter()
            .any(|w| matches!(*w, "politics" | "political" | "governance"))
        {
            "Show neutral civic institutions, public deliberation or collective decision-making appropriate to the meaning; no real politicians, party emblems or slogans."
        } else if words
            .iter()
            .any(|w| matches!(*w, "finance" | "financial" | "banking" | "investment"))
        {
            "Show a concrete transaction, budgeting or financial institution appropriate to the meaning; no legible figures or invented market data."
        } else {
            "Show a recognizable object, action, quality or everyday situation; use a contextual metaphor only when the meaning is abstract."
        };
        Some(Self {
            subject: subject.to_owned(),
            prompt: format!(
                "Neutral educational illustration, no text, logos or data labels. Meaning: {subject}. {cue} One coherent scene, clear focal point."
            ),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conceptual_and_action_senses_are_illustratable() {
        for (meaning, cue) in [
            ("economy", "production"),
            ("politics", "civic"),
            ("finance", "transaction"),
            ("to rebel", "action"),
        ] {
            let scene = DiscoveryScene::for_gloss(meaning, &[]).unwrap();
            assert!(scene.prompt.contains(cue));
            assert_eq!(scene.subject, meaning);
            assert!(scene.prompt.chars().count() <= 500);
        }
    }
    #[test]
    fn rejects_function_words_and_invalid_glosses() {
        assert!(DiscoveryScene::for_gloss("of", &["particle".into()]).is_none());
        assert!(DiscoveryScene::for_gloss("classifier for books", &[]).is_none());
        assert!(DiscoveryScene::for_gloss("", &[]).is_none());
    }
}
