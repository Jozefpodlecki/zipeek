use std::collections::HashMap;

use yew::Callback;
use zipeek_application::practice::ExerciseConfiguration;
use zipeek_pedagogy::learning::assessment::ExerciseAssessment;

pub struct ExerciseRenderRequest<'a> {
    pub configuration: &'a ExerciseConfiguration,
    pub step_id: &'a str,
    pub seed: u64,
    pub session_seed: u64,
    pub configuration_ordinal: usize,
    pub vocabulary: HashMap<String, String>,
    pub on_assessed: Callback<ExerciseAssessment>,
    pub on_ready_change: Callback<bool>,
}

impl ExerciseRenderRequest<'_> {
    pub fn binary_score_callback(&self) -> Callback<bool> {
        let on_assessed = self.on_assessed.clone();
        Callback::from(move |correct| on_assessed.emit(ExerciseAssessment::binary(correct)))
    }
}
