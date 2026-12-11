use super::PronunciationRequest;

/// Orthographic comparison of an unconstrained ASR transcript with a known target.
/// This is not acoustic, syllable, tone or proficiency evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetVerification {
    Match,
    DifferentTranscript,
    NoRecognizedText,
    UnsupportedTarget,
}

impl TargetVerification {
    /// Compare recognised and expected Mandarin text, using the existing Record
    /// punctuation and whitespace policy. No reading, script or sound inference.
    pub fn compare_mandarin(expected: &str, transcript: &str) -> Self {
        let expected = comparison_text(expected);
        if expected.is_empty() {
            return Self::UnsupportedTarget;
        }
        let recognized = comparison_text(transcript);
        if recognized.is_empty() {
            Self::NoRecognizedText
        } else if expected == recognized {
            Self::Match
        } else {
            Self::DifferentTranscript
        }
    }
}

impl PronunciationRequest {
    /// Compare an unconstrained transcript with this target, not its acoustic
    /// pronunciation. A text match never establishes that the reading was correct.
    pub fn verify_transcript(&self, transcript: &str) -> TargetVerification {
        if self.language() != "zh-CN" {
            return TargetVerification::UnsupportedTarget;
        }
        TargetVerification::compare_mandarin(self.text(), transcript)
    }
}

fn comparison_text(text: &str) -> String {
    text.chars()
        .filter(|character| {
            !character.is_whitespace()
                && !character.is_ascii_punctuation()
                && !matches!(
                    character,
                    '。' | '，' | '！' | '？' | '、' | '；' | '：' | '“' | '”' | '（' | '）'
                )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_sentence_punctuation_and_spacing_only() {
        let target = PronunciationRequest::new("你好，世界！", "zh-CN", None).unwrap();
        assert_eq!(target.verify_transcript("你好 世界。"), TargetVerification::Match);
        assert_eq!(target.verify_transcript("你好"), TargetVerification::DifferentTranscript);
        assert_eq!(target.verify_transcript("你好世介"), TargetVerification::DifferentTranscript);
        assert_eq!(target.verify_transcript("！？"), TargetVerification::NoRecognizedText);
    }

    #[test]
    fn record_comparison_does_not_require_a_playback_request() {
        let sentence = "你好".repeat(100);
        assert_eq!(TargetVerification::compare_mandarin(&sentence, &sentence), TargetVerification::Match);
        assert_eq!(TargetVerification::compare_mandarin("", ""), TargetVerification::UnsupportedTarget);
        assert_eq!(TargetVerification::compare_mandarin("你好（世界）", "你好世界"), TargetVerification::Match);
    }

    #[test]
    fn does_not_claim_reading_or_script_equivalence() {
        let target = PronunciationRequest::new("银行", "zh-CN", Some("yin2 hang2")).unwrap();
        assert_eq!(target.verify_transcript("銀行"), TargetVerification::DifferentTranscript);
        assert_eq!(target.verify_transcript("银航"), TargetVerification::DifferentTranscript);
        let unsupported = PronunciationRequest::new("hello", "en", None).unwrap();
        assert_eq!(unsupported.verify_transcript("hello"), TargetVerification::UnsupportedTarget);
        let punctuation = PronunciationRequest::new("。", "zh-CN", None).unwrap();
        assert_eq!(punctuation.verify_transcript("。"), TargetVerification::UnsupportedTarget);
    }
}
