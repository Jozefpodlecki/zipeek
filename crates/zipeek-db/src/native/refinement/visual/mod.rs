mod context;
mod persistence;
mod sql;

pub use context::VisualResearch;

#[cfg(test)]
mod tests;

use serde::Deserialize;
use zipeek_data_protocol::{LexicalEntryId, SenseId};
use zipeek_data_protocol::visual::{VISUAL_METHODOLOGY_ID, VISUAL_METHODOLOGY_VERSION};

use crate::native::QueryParameters;
use super::{NativeRefinementError, RefinementRepository, error::invalid};

#[derive(Deserialize)]
struct ExistingInput {
    sense_id: SenseId,
    input_sha256: String,
    input_current: bool,
}

impl RefinementRepository<'_> {
    pub(super) fn invalidate_visual(&self, entry_id: u32) -> Result<(), NativeRefinementError> {
        let assessments = self.read::<ExistingInput>(sql::EXISTING_INPUTS, QueryParameters::new(&[
            &VISUAL_METHODOLOGY_ID, &VISUAL_METHODOLOGY_VERSION, &entry_id,
        ]))?;
        if assessments.is_empty() {
            return Ok(());
        }
        let methodology = self.pinned_visual_methodology()?;
        let entry_id = LexicalEntryId::new(entry_id).map_err(invalid)?;
        for assessment in assessments {
            let entry = self.visual_entry(entry_id, assessment.sense_id)?;
            let current = self.visual_input_digest(&entry, assessment.sense_id, &methodology)?
                == assessment.input_sha256;
            if current != assessment.input_current {
                self.execute(sql::SET_CURRENT, QueryParameters::new(&[
                    &methodology.methodology_id, &methodology.version, &assessment.sense_id.get(), &current,
                ]))?;
            }
        }
        Ok(())
    }
}
