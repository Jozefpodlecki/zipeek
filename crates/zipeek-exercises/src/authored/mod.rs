mod configuration;
mod state;

pub use configuration::AuthoredOptions;
pub use state::{AuthoredAction, AuthoredState};

use super::{audio_dictation, fill_blank};
use zipeek_pedagogy::learning::assessment::{ExerciseAssessment, ExerciseVerdict};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthoredExerciseMode {
    FillBlank,
    AudioDictation,
}

impl AuthoredExerciseMode {
    pub fn grade(self, options: AuthoredOptions, seed: u64, input: &str) -> bool {
        match self {
            Self::FillBlank => fill_blank::grade(
                fill_blank::select_prompt(seed, options.cloze_grammar),
                input,
            ),
            Self::AudioDictation => {
                let prompt =
                    &audio_dictation::PROMPTS[seed as usize % audio_dictation::PROMPTS.len()];
                audio_dictation::grade(prompt, input)
                    && (!options.dictation_strict || input.trim().ends_with('\u{3002}'))
            }
        }
    }
}

impl AuthoredState {
    pub fn assessment(correct: bool) -> ExerciseAssessment {
        ExerciseAssessment {
            verdict: if correct {
                ExerciseVerdict::Correct
            } else {
                ExerciseVerdict::Incorrect
            },
            attempts: 1,
            mistakes: u16::from(!correct),
            hints: 0,
            assisted: false,
            item_evidence: Vec::new(),
        }
    }
}
