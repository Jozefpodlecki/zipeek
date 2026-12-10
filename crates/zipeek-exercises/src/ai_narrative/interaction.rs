#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConversationState {
    pub turn_index: usize,
    pub correct_count: usize,
    pub selection: Option<usize>,
    pub submitted: bool,
}

pub enum ConversationAction {
    Select(usize),
    Advance {
        correct_index: usize,
        total_turns: usize,
    },
}

impl ConversationState {
    pub fn final_score_after_advance(
        &self,
        correct_index: usize,
        total_turns: usize,
    ) -> Option<bool> {
        if self.submitted || self.turn_index + 1 != total_turns {
            return None;
        }
        self.selection
            .map(|answer| self.correct_count + usize::from(answer == correct_index) == total_turns)
    }

    pub fn apply(&mut self, action: ConversationAction) {
        match action {
            ConversationAction::Select(answer) if !self.submitted => self.selection = Some(answer),
            ConversationAction::Select(_) => {}
            ConversationAction::Advance {
                correct_index,
                total_turns,
            } => {
                if !self.submitted && self.turn_index < total_turns {
                    if let Some(answer) = self.selection {
                        self.correct_count += usize::from(answer == correct_index);
                        self.turn_index += 1;
                        self.selection = None;
                        self.submitted = self.turn_index == total_turns;
                    }
                }
            }
        }
    }
}
