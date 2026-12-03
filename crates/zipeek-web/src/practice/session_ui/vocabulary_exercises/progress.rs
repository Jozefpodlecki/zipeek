use std::rc::Rc;
use yew::Reducible;

use crate::practice::session_store::AssessmentEvidence;
use crate::practice::session_store::ExerciseAssessment;
use crate::practice::session_store::ExerciseVerdict;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct SessionProgress {
    pub round: usize,
    pub mistakes: u32,
    pub attempts: u32,
    pub correct_rounds: usize,
    pub completed: bool,
    pub item_evidence: Vec<AssessmentEvidence>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct VocabularyRoundResult {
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

pub(super) enum ProgressAction {
    Reset,
    NextRound { result: VocabularyRoundResult },
    Finish { result: VocabularyRoundResult },
}

impl Reducible for SessionProgress {
    type Action = ProgressAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        match action {
            ProgressAction::Reset => Rc::new(Self::default()),
            ProgressAction::NextRound { result } if !self.completed => Rc::new(Self {
                round: self.round.saturating_add(1),
                mistakes: self.mistakes.saturating_add(result.mistakes),
                attempts: self.attempts.saturating_add(result.attempts),
                correct_rounds: self
                    .correct_rounds
                    .saturating_add(usize::from(result.correct)),
                completed: false,
                item_evidence: self
                    .item_evidence
                    .iter()
                    .cloned()
                    .chain(result.item_evidence)
                    .collect(),
            }),
            ProgressAction::Finish { result } if !self.completed => Rc::new(Self {
                round: self.round,
                mistakes: self.mistakes.saturating_add(result.mistakes),
                attempts: self.attempts.saturating_add(result.attempts),
                correct_rounds: self
                    .correct_rounds
                    .saturating_add(usize::from(result.correct)),
                completed: true,
                item_evidence: self
                    .item_evidence
                    .iter()
                    .cloned()
                    .chain(result.item_evidence)
                    .collect(),
            }),
            _ => self,
        }
    }
}

