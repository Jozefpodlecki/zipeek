use super::assessment::AssessmentItem;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AssessmentError {
    InvalidQuestion,
    InvalidChoice,
    AlreadySubmitted,
    Incomplete,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssessmentSession {
    authored_items: Vec<AssessmentItem>,
    answers: Vec<Option<usize>>,
    submitted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PointReview {
    pub item_id: &'static str,
    pub point_id: &'static str,
    pub chosen: usize,
    pub expected: usize,
    pub correct: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssessmentReview {
    pub points: Vec<PointReview>,
    pub correct: usize,
    pub total: usize,
}

impl AssessmentSession {
    pub fn for_items(items: &[&AssessmentItem]) -> Self {
        Self {
            authored_items: items.iter().map(|item| **item).collect(),
            answers: vec![None; items.len()],
            submitted: false,
        }
    }

    pub fn answer(&mut self, question: usize, choice: usize) -> Result<(), AssessmentError> {
        if self.submitted {
            return Err(AssessmentError::AlreadySubmitted);
        }
        let choice_count = self
            .authored_items
            .get(question)
            .ok_or(AssessmentError::InvalidQuestion)?
            .choices
            .len();
        if choice >= choice_count {
            return Err(AssessmentError::InvalidChoice);
        }
        let response = self
            .answers
            .get_mut(question)
            .ok_or(AssessmentError::InvalidQuestion)?;
        *response = Some(choice);
        Ok(())
    }

    pub fn submit(&mut self) -> Result<(), AssessmentError> {
        if self.submitted {
            return Err(AssessmentError::AlreadySubmitted);
        }
        if self.answers.is_empty() || self.answers.iter().any(Option::is_none) {
            return Err(AssessmentError::Incomplete);
        }
        self.submitted = true;
        Ok(())
    }

    pub fn response(&self, question: usize) -> Option<usize> {
        self.answers.get(question).copied().flatten()
    }

    pub fn answered_count(&self) -> usize {
        self.answers.iter().flatten().count()
    }

    pub fn is_submitted(&self) -> bool {
        self.submitted
    }

    pub fn review(&self, items: &[&AssessmentItem]) -> Option<AssessmentReview> {
        if !self.submitted || items.len() != self.authored_items.len() || items.is_empty() {
            return None;
        }
        if !items
            .iter()
            .zip(&self.authored_items)
            .all(|(item, original)| **item == *original)
        {
            return None;
        }
        let points = items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let chosen = self.answers[index]?;
                Some(PointReview {
                    item_id: item.id,
                    point_id: item.point_id,
                    chosen,
                    expected: item.correct,
                    correct: chosen == item.correct,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let correct = points.iter().filter(|point| point.correct).count();
        Some(AssessmentReview {
            total: points.len(),
            correct,
            points,
        })
    }

    pub fn score(&self, items: &[&AssessmentItem]) -> Option<usize> {
        self.review(items).map(|review| review.correct)
    }
}

