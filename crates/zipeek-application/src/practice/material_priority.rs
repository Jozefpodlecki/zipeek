use std::collections::BTreeSet;
use zipeek_pedagogy::learning::{LearningItem, assessment::*, material_selection::*};

use super::session::PracticeSession;

impl PracticeSession {
    pub fn material_priorities(&self, capability: AssessmentCapability) -> MaterialPriorities {
        let mut priorities = MaterialPriorities::default();
        for step in self.steps.iter().take(self.current) {
            let Some(ExerciseOutcome::Assessed(assessment)) = &step.outcome else {
                continue;
            };
            let items = assessment
                .item_evidence
                .iter()
                .filter(|evidence| evidence.capability == capability && evidence.valid())
                .filter_map(|evidence| evidence.item.clone())
                .collect::<BTreeSet<LearningItem>>();
            if items.is_empty() {
                continue;
            }
            priorities.presented(
                &items.into_iter().collect::<Vec<_>>(),
                MaterialSelectionPolicy::default(),
            );
            priorities.assess(&step.id, &assessment.item_evidence, capability);
        }
        priorities
    }
}
