use super::ExerciseStage;
use crate::practice::components::setup::flow_navigation::PracticeStep;

#[derive(Clone, PartialEq)]
pub struct SetupNavigation {
    pub step: PracticeStep,
    pub furthest: PracticeStep,
    pub exercise_stage: ExerciseStage,
    pub advanced: bool,
    pub active_tab: &'static str,
}

impl Default for SetupNavigation {
    fn default() -> Self {
        Self {
            step: PracticeStep::Path,
            furthest: PracticeStep::Path,
            exercise_stage: ExerciseStage::Choose,
            advanced: false,
            active_tab: "matching",
        }
    }
}

impl SetupNavigation {
    pub fn select_step(&mut self, step: PracticeStep) -> bool {
        if step.index() > self.furthest.index() {
            return false;
        }
        self.step = step;
        true
    }

    pub fn select_exercise_stage(&mut self, stage: ExerciseStage, has_exercises: bool) -> bool {
        if self.step != PracticeStep::Exercises
            || (stage == ExerciseStage::Configure && !has_exercises)
        {
            return false;
        }
        self.exercise_stage = stage;
        true
    }

    pub fn back(&mut self) {
        if self.step == PracticeStep::Exercises && self.exercise_stage == ExerciseStage::Configure {
            self.exercise_stage = ExerciseStage::Choose;
        } else if let Some(previous) = self.step.previous() {
            self.step = previous;
        }
    }

    pub fn can_continue(&self, has_exercises: bool) -> bool {
        self.step != PracticeStep::Exercises || has_exercises
    }

    pub fn continue_to_next_step(&mut self, has_exercises: bool) -> bool {
        if !self.can_continue(has_exercises) {
            return false;
        }
        if self.step == PracticeStep::Exercises {
            self.step = PracticeStep::Vocabulary;
        } else if let Some(following) = self.step.next() {
            self.step = following;
        }
        if self.step.index() > self.furthest.index() {
            self.furthest = self.step;
        }
        true
    }

    pub fn enter(&mut self, step: PracticeStep, advanced: bool) {
        self.advanced = advanced;
        self.step = step;
        self.furthest = step;
        self.exercise_stage = ExerciseStage::Choose;
    }
}
