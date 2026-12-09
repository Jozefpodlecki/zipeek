use serde::Deserialize;
use std::array::from_fn;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct RecognitionBucket {
    pub domain: String,
    pub stage: usize,
    pub items: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecognitionStage {
    pub stage: usize,
    pub items: usize,
    pub height_percent: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecognitionSubject {
    pub label: &'static str,
    pub total: usize,
    pub stages: [RecognitionStage; 8],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecognitionDistribution {
    pub vocabulary: RecognitionSubject,
    pub hanzi: RecognitionSubject,
}

impl Default for RecognitionDistribution {
    fn default() -> Self {
        Self {
            vocabulary: RecognitionSubject::empty("Vocabulary"),
            hanzi: RecognitionSubject::empty("Hanzi"),
        }
    }
}

impl RecognitionSubject {
    fn empty(label: &'static str) -> Self {
        Self {
            label,
            total: 0,
            stages: from_fn(|stage| RecognitionStage {
                stage,
                items: 0,
                height_percent: 0,
            }),
        }
    }
    fn accumulate(&mut self, row: RecognitionBucket) -> Result<(), String> {
        let stage = self
            .stages
            .get_mut(row.stage)
            .ok_or("Invalid recognition stage")?;
        stage.items = stage
            .items
            .checked_add(row.items)
            .ok_or("Recognition count overflow")?;
        self.total = self
            .total
            .checked_add(row.items)
            .ok_or("Recognition total overflow")?;
        Ok(())
    }
    fn prepare(&mut self) {
        for stage in &mut self.stages {
            stage.height_percent = (stage.items as u128 * 100)
                .checked_div(self.total as u128)
                .unwrap_or_default() as u8;
        }
    }
}

impl RecognitionDistribution {
    pub fn prepare(rows: Vec<RecognitionBucket>) -> Result<Self, String> {
        let mut result = Self::default();
        for row in rows {
            match row.domain.as_str() {
                "vocabulary" => result.vocabulary.accumulate(row)?,
                "hanzi" => result.hanzi.accumulate(row)?,
                _ => return Err("Unknown recognition subject".into()),
            }
        }
        result.vocabulary.prepare();
        result.hanzi.prepare();
        Ok(result)
    }
}
