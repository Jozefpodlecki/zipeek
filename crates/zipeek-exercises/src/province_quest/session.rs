use super::{
    AnswerMode, DeckError, Difficulty, GeoDataset, LearningSupport, build_deck, deck::Question,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RoundLimit {
    Five,
    #[default]
    Ten,
    Twenty,
    Endless,
}

impl RoundLimit {
    pub const fn count(self) -> Option<usize> {
        match self {
            Self::Five => Some(5),
            Self::Ten => Some(10),
            Self::Twenty => Some(20),
            Self::Endless => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MistakeAllowance {
    Zero,
    One,
    Two,
    #[default]
    Unlimited,
}

impl MistakeAllowance {
    pub const fn count(self) -> Option<usize> {
        match self {
            Self::Zero => Some(0),
            Self::One => Some(1),
            Self::Two => Some(2),
            Self::Unlimited => None,
        }
    }

    pub fn exceeded(self, mistakes: usize) -> bool {
        self.count().is_some_and(|limit| mistakes > limit)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GameConfig {
    pub difficulty: Difficulty,
    pub support: LearningSupport,
    pub rounds: RoundLimit,
    pub mistakes: MistakeAllowance,
}

impl GameConfig {
    pub fn prepare(self, dataset: &GeoDataset, seed: u64) -> Result<Session, DeckError> {
        let questions = build_deck(
            dataset,
            self.difficulty,
            seed,
            self.rounds.count().unwrap_or(10),
        )?;
        if self
            .rounds
            .count()
            .is_some_and(|count| questions.len() != count)
        {
            return Err(DeckError::InsufficientQuestions);
        }
        Ok(Session::new(self, seed, questions))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Termination {
    RoundLimit,
    MistakeLimit,
    Manual,
    DeckUnavailable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Phase {
    Answering,
    Reviewing { selected_id: String, correct: bool },
    Complete(Termination),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    SelectMap(String),
    SelectHanzi(String),
    RevealHint,
    Finish,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub config: GameConfig,
    pub questions: Vec<Question>,
    pub round: usize,
    pub mistakes: usize,
    pub assisted_answers: usize,
    pub hint_revealed: bool,
    pub phase: Phase,
    seed: u64,
}

impl Session {
    pub fn new(config: GameConfig, seed: u64, questions: Vec<Question>) -> Self {
        let phase = if questions.is_empty() {
            Phase::Complete(Termination::RoundLimit)
        } else {
            Phase::Answering
        };
        Self {
            config,
            questions,
            round: 0,
            mistakes: 0,
            assisted_answers: 0,
            hint_revealed: false,
            phase,
            seed,
        }
    }

    pub fn current(&self) -> Option<&Question> {
        if matches!(self.phase, Phase::Complete(_)) {
            None
        } else {
            self.questions.get(self.round)
        }
    }

    pub fn apply(&mut self, action: Action) {
        match action {
            Action::RevealHint if matches!(self.phase, Phase::Answering) => {
                self.hint_revealed = true
            }
            Action::SelectMap(id) if matches!(self.phase, Phase::Answering) => {
                self.submit(id, AnswerMode::SelectMap)
            }
            Action::SelectHanzi(id) if matches!(self.phase, Phase::Answering) => {
                self.submit(id, AnswerMode::SelectHanzi)
            }
            Action::Finish if !matches!(self.phase, Phase::Complete(_)) => {
                if matches!(self.phase, Phase::Reviewing { .. }) {
                    self.round += 1;
                }
                self.phase = Phase::Complete(if self.config.mistakes.exceeded(self.mistakes) {
                    Termination::MistakeLimit
                } else if self
                    .config
                    .rounds
                    .count()
                    .is_some_and(|limit| self.round >= limit)
                {
                    Termination::RoundLimit
                } else {
                    Termination::Manual
                });
            }
            _ => {}
        }
    }

    pub fn advance(&mut self, dataset: &GeoDataset) -> Result<(), DeckError> {
        if !matches!(self.phase, Phase::Reviewing { .. }) {
            return Ok(());
        }
        if !self.config.mistakes.exceeded(self.mistakes)
            && self.config.rounds == RoundLimit::Endless
            && self.round + 1 == self.questions.len()
        {
            self.seed = self.seed.wrapping_add(0x9e3779b97f4a7c15);
            let next = build_deck(dataset, self.config.difficulty, self.seed, 10);
            match next {
                Ok(mut questions) => {
                    if let (Some(last), Some(first)) = (self.questions.last(), questions.first())
                        && first.region_id == last.region_id
                        && let Some(index) = questions.iter().position(|question| {
                            question.region_id != last.region_id
                                && question.answer_mode == first.answer_mode
                        })
                    {
                        questions.swap(0, index);
                    }
                    self.questions.extend(questions);
                }
                Err(error) => {
                    self.round += 1;
                    self.phase = Phase::Complete(Termination::DeckUnavailable);
                    return Err(error);
                }
            }
        }
        self.finish_review();
        Ok(())
    }

    fn finish_review(&mut self) {
        self.round += 1;
        self.hint_revealed = false;
        self.phase = if self.config.mistakes.exceeded(self.mistakes) {
            Phase::Complete(Termination::MistakeLimit)
        } else if self.round >= self.questions.len() {
            Phase::Complete(Termination::RoundLimit)
        } else {
            Phase::Answering
        };
    }

    fn submit(&mut self, id: String, mode: AnswerMode) {
        let Some(question) = self.current() else {
            return;
        };
        if question.answer_mode != mode {
            return;
        }
        if mode == AnswerMode::SelectHanzi && !question.options.contains(&id) {
            return;
        }
        let correct = question.region_id == id;
        if !correct {
            self.mistakes += 1;
        }
        if self.hint_revealed && correct {
            self.assisted_answers += 1;
        }
        self.phase = Phase::Reviewing {
            selected_id: id,
            correct,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::province_quest::QuestionKind;

    fn game(mode: AnswerMode) -> Session {
        Session::new(
            GameConfig::default(),
            1,
            vec![Question {
                region_id: "53".into(),
                kind: QuestionKind::FindName,
                parent_id: None,
                answer_mode: mode,
                options: if mode == AnswerMode::SelectHanzi {
                    vec!["53".into(), "64".into(), "11".into()]
                } else {
                    Vec::new()
                },
            }],
        )
    }

    #[test]
    fn wrong_answer_counts_once() {
        let mut game = game(AnswerMode::SelectMap);
        game.apply(Action::SelectMap("64".into()));
        game.apply(Action::SelectMap("64".into()));
        assert_eq!(game.mistakes, 1);
        assert!(matches!(
            game.phase,
            Phase::Reviewing { correct: false, .. }
        ));
    }

    #[test]
    fn answers_cannot_cross_question_formats() {
        let mut game = game(AnswerMode::SelectHanzi);
        game.apply(Action::SelectMap("53".into()));
        game.apply(Action::SelectHanzi("invalid".into()));
        assert_eq!(game.phase, Phase::Answering);
        game.apply(Action::SelectHanzi("64".into()));
        assert_eq!(game.mistakes, 1);
    }

    #[test]
    fn hint_is_scored_and_reset_on_advance() {
        let mut game = game(AnswerMode::SelectHanzi);
        game.apply(Action::RevealHint);
        game.apply(Action::SelectHanzi("53".into()));
        assert_eq!(game.assisted_answers, 1);
        game.finish_review();
        assert!(!game.hint_revealed);
        assert_eq!(game.phase, Phase::Complete(Termination::RoundLimit));
    }

    #[test]
    fn mistake_allowance_ends_after_review_of_first_excess_mistake() {
        for (allowance, allowed) in [
            (MistakeAllowance::Zero, 0),
            (MistakeAllowance::One, 1),
            (MistakeAllowance::Two, 2),
        ] {
            let mut session = game(AnswerMode::SelectMap);
            session.config.mistakes = allowance;
            session.questions = vec![session.questions[0].clone(); 5];
            for index in 0..=allowed {
                session.apply(Action::SelectMap("64".into()));
                assert!(matches!(
                    session.phase,
                    Phase::Reviewing { correct: false, .. }
                ));
                session.finish_review();
                assert_eq!(session.round, index + 1);
                if index < allowed {
                    assert_eq!(session.phase, Phase::Answering);
                }
            }
            assert_eq!(session.phase, Phase::Complete(Termination::MistakeLimit));
            assert_eq!(session.mistakes, allowed + 1);
        }
    }

    #[test]
    fn manual_finish_counts_review_but_not_unanswered_prompt() {
        let mut unanswered = game(AnswerMode::SelectMap);
        unanswered.apply(Action::Finish);
        assert_eq!(unanswered.round, 0);
        assert_eq!(unanswered.phase, Phase::Complete(Termination::Manual));
        let mut reviewed = game(AnswerMode::SelectMap);
        reviewed.apply(Action::SelectMap("64".into()));
        reviewed.apply(Action::Finish);
        reviewed.apply(Action::Finish);
        assert_eq!(reviewed.round, 1);
        assert_eq!(reviewed.mistakes, 1);
        assert_eq!(reviewed.phase, Phase::Complete(Termination::Manual));
    }
}
