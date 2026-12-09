use super::{activity::ActivityBucket, recognition::RecognitionDistribution, records::Overview};

#[derive(Clone, Debug, PartialEq)]
pub struct LearningSummary {
    pub overview: Overview,
    pub today: Option<ActivityBucket>,
    pub recognition: RecognitionDistribution,
}

impl LearningSummary {
    pub fn is_empty(&self) -> bool {
        self.overview.active_days == 0
            && self.overview.items == 0
            && self.recognition.vocabulary.total == 0
            && self.recognition.hanzi.total == 0
    }
}

