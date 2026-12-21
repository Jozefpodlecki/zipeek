use serde::Deserialize;

use super::SentenceBankStorageError;
use crate::dictionary::*;
use crate::native::*;
use crate::sentence_bank::*;

#[derive(Deserialize)]
struct ReferenceCheck {
    valid: bool,
}

pub fn admit_sentence_change(
    dictionary: &Connection,
    change: &SentenceBankMutation,
) -> Result<(), SentenceBankStorageError> {
    let Some((_, assessment)) = change.content() else {
        return Ok(());
    };
    let session = DatabaseSession::new(dictionary);
    let mut rows: Vec<DictionaryWritingProfileRow> = session.read_rows(
        DICTIONARY_WRITING_PROFILE,
        QueryParameters::new(&[]),
        Some(1),
    )?;
    let profile = rows
        .pop()
        .ok_or(SentenceBankError::ReadBack)?
        .profile()
        .map_err(SentenceBankError::Invalid)?;
    change.validate_registry(&profile)?;
    if let Some(assessment) = assessment {
        let references = assessment
            .analysis
            .vocabulary
            .iter()
            .filter_map(|item| item.lexical_reference.as_ref())
            .collect::<Vec<_>>();
        if !references.is_empty() {
            let statement = lexical_reference_check(&references);
            let owned = owned_parameters(&statement.parameters)
                .map_err(|_| SentenceBankStorageError::InvalidParameter)?;
            let borrowed = owned.iter().map(|value| value.as_ref()).collect::<Vec<_>>();
            let rows: Vec<ReferenceCheck> =
                session.read_rows(&statement.sql, QueryParameters::new(&borrowed), Some(1))?;
            if !matches!(rows.as_slice(), [row] if row.valid) {
                return Err(SentenceBankError::Invalid(
                    "Canonical lexical reference ownership does not match the installed dictionary"
                        .into(),
                )
                .into());
            }
        }
    }
    Ok(())
}
