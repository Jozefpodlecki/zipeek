use std::rc::Rc;
use yew::prelude::*;
use zipeek_pedagogy::learning::assessment::*;
use zipeek_pedagogy::writing::assessment::summarize as summarize_writing;

pub struct CharacterProgress {
    assessment: Option<ExerciseAssessment>,
}

impl CharacterProgress {
    pub fn new() -> Self {
        Self { assessment: None }
    }

    pub fn assessment(&self) -> Option<ExerciseAssessment> {
        self.assessment.clone()
    }
}

impl Reducible for CharacterProgress {
    type Action = AssessmentEvidence;

    fn reduce(self: Rc<Self>, evidence: Self::Action) -> Rc<Self> {
        if self.assessment.is_some() {
            return self;
        }
        match summarize_writing(&[evidence]) {
            Some(assessment) => Rc::new(Self { assessment: Some(assessment) }),
            None => self,
        }
    }
}
