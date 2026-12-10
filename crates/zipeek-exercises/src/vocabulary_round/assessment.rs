use zipeek_pedagogy::learning::assessment::AssessmentEvidence;
use zipeek_pedagogy::learning::assessment::ExerciseAssessment;
use zipeek_pedagogy::learning::assessment::ExerciseVerdict;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VocabularyRoundResult {
    pub correct: bool,
    pub attempts: u32,
    pub mistakes: u32,
    pub item_evidence: Vec<AssessmentEvidence>,
}

impl VocabularyRoundResult {
    pub fn assessed(self) -> ExerciseAssessment {
        let hints = self
            .item_evidence
            .iter()
            .map(|item| u32::from(item.hints))
            .sum::<u32>()
            .min(u16::MAX as u32) as u16;
        let assisted = self.item_evidence.iter().any(|item| item.assisted);
        let partial_item = self
            .item_evidence
            .iter()
            .any(|item| !matches!(item.verdict, ExerciseVerdict::Correct));
        ExerciseAssessment {
            verdict: if !self.correct {
                ExerciseVerdict::Incorrect
            } else if self.mistakes > 0 || hints > 0 || assisted || partial_item {
                ExerciseVerdict::PartiallyCorrect
            } else {
                ExerciseVerdict::Correct
            },
            attempts: self.attempts.clamp(1, u16::MAX as u32) as u16,
            mistakes: self.mistakes.min(u16::MAX as u32) as u16,
            hints,
            assisted,
            item_evidence: self.item_evidence,
        }
    }
}
