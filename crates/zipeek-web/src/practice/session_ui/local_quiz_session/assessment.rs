use super::state::{LocalQuizMode, QuizInteractionState};
use crate::practice::session_store::ExerciseAssessment;
use crate::practice::session_store::ExerciseVerdict;
use zipeek_exercises::local_quiz::QuizRound;
use zipeek_pedagogy::learning::{
    LearningItem,
    assessment::{AssessmentCapability, AssessmentEvidence},
};

pub fn evaluate(
    question: &QuizRound,
    interaction: &QuizInteractionState,
    mode: LocalQuizMode,
    matching_mistake_tolerance: u8,
) -> Option<ExerciseAssessment> {
    Some(match mode {
        LocalQuizMode::MultipleChoice => {
            let Some(selected) = interaction.selected else {
                return None;
            };
            let Ok(correct) = question.grade(selected) else {
                return None;
            };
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
                item_evidence: item_evidence(question, interaction, mode),
            }
        }
        LocalQuizMode::Matching => {
            if interaction.matched.len() != question.words.len() {
                return None;
            }
            let mistakes = interaction.wrong_attempts.min(u16::MAX as u32) as u16;
            ExerciseAssessment {
                verdict: matching_verdict(interaction.wrong_attempts, matching_mistake_tolerance),
                attempts: (question.words.len() as u32)
                    .saturating_add(interaction.wrong_attempts)
                    .clamp(1, u16::MAX as u32) as u16,
                mistakes,
                hints: 0,
                assisted: false,
                item_evidence: item_evidence(question, interaction, mode),
            }
        }
    })
}

fn item_evidence(
    question: &QuizRound,
    interaction: &QuizInteractionState,
    mode: LocalQuizMode,
) -> Vec<AssessmentEvidence> {
    use zipeek_core::practice::ExerciseVariant;
    let capability = match question.format {
        ExerciseVariant::MatchingHanziMeaning
        | ExerciseVariant::MultipleChoiceHanziMeaning
        | ExerciseVariant::MultipleChoiceMeaningHanzi => {
            AssessmentCapability::VocabularyMeaningMatching
        }
        ExerciseVariant::MatchingPinyinHanzi
        | ExerciseVariant::MatchingEnglishPinyin
        | ExerciseVariant::MultipleChoiceMeaningPinyin => AssessmentCapability::PinyinReading,
        _ => return Vec::new(),
    };
    question
        .words
        .iter()
        .filter(|word| mode == LocalQuizMode::Matching || word.id == question.answer_id)
        .map(|word| {
            let mistakes = if mode == LocalQuizMode::Matching {
                interaction
                    .item_mistakes
                    .get(&word.id)
                    .copied()
                    .unwrap_or(0)
            } else {
                u16::from(interaction.selected != Some(question.answer_id))
            };
            AssessmentEvidence {
                item: Some(LearningItem::Vocabulary(word.id)),
                recognition_validated: false,
                capability,
                target: word.hanzi.clone(),
                verdict: if mistakes == 0 {
                    ExerciseVerdict::Correct
                } else if mode == LocalQuizMode::Matching {
                    ExerciseVerdict::PartiallyCorrect
                } else {
                    ExerciseVerdict::Incorrect
                },
                attempts: mistakes.saturating_add(1),
                mistakes,
                hints: 0,
                assisted: false,
            }
        })
        .collect()
}

fn matching_verdict(mistakes: u32, tolerance: u8) -> ExerciseVerdict {
    if mistakes <= u32::from(tolerance.min(2)) {
        ExerciseVerdict::Correct
    } else {
        ExerciseVerdict::PartiallyCorrect
    }
}
