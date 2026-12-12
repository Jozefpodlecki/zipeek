use std::rc::Rc;
use yew::prelude::*;
use zipeek_pedagogy::learning::assessment::{
    AssessmentCapability, AssessmentEvidence, ExerciseAssessment,
};
use zipeek_pedagogy::writing::assessment::summarize as summarize_writing;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CharacterPosition {
    Writing(usize),
    Finished,
}

pub struct CharacterProgress {
    position: CharacterPosition,
    total: usize,
    evidence: Vec<AssessmentEvidence>,
}

impl CharacterProgress {
    pub fn new(total: usize) -> Self {
        Self {
            position: CharacterPosition::Writing(0),
            total,
            evidence: Vec::new(),
        }
    }
    pub fn position(&self) -> CharacterPosition {
        self.position
    }
    pub fn assessment(&self) -> Option<ExerciseAssessment> {
        if self.position != CharacterPosition::Finished {
            return None;
        }
        summarize_writing(&self.evidence)
    }
}

impl Reducible for CharacterProgress {
    type Action = (usize, AssessmentEvidence);
    fn reduce(self: Rc<Self>, (completed, evidence): Self::Action) -> Rc<Self> {
        if self.position != CharacterPosition::Writing(completed)
            || completed >= self.total
            || evidence.capability != AssessmentCapability::HandwritingStrokeCompletion
            || !evidence.valid()
        {
            return self;
        }
        let position = if completed + 1 == self.total {
            CharacterPosition::Finished
        } else {
            CharacterPosition::Writing(completed + 1)
        };
        let mut collected = self.evidence.clone();
        collected.push(evidence);
        Rc::new(Self {
            position,
            total: self.total,
            evidence: collected,
        })
    }
}
