use std::collections::BTreeMap;

use zipeek_db::native::{Connection, DatabaseSession, Parameters, QueryParameter, Transaction};

use crate::{
    bulk::{BULK_ROWS, bulk_sql},
    sha256_hex,
};

use super::{
    CharacterRadical, CharacterStrokes, RADICAL_ID, RadicalForm, UNIHAN_ID, UnicodeImportError,
    queries,
};

pub(super) struct UnicodeRepository<'a> {
    connection: &'a Connection,
}

pub(super) struct ImportedCounts {
    pub radicals: usize,
    pub strokes: usize,
}

impl<'a> UnicodeRepository<'a> {
    pub(super) fn new(connection: &'a Connection) -> Self {
        Self { connection }
    }

    pub(super) fn import(
        &self,
        radical_bytes: &[u8],
        unihan_archive: &[u8],
        forms: &[RadicalForm],
        radicals: &[CharacterRadical],
        strokes: &[CharacterStrokes],
    ) -> Result<ImportedCounts, UnicodeImportError> {
        let mut transaction = DatabaseSession::new(self.connection).transaction()?;
        let result = self
            .insert_sources(radical_bytes, unihan_archive)
            .and_then(|()| self.insert_radical_forms(forms))
            .and_then(|()| self.insert_character_radicals(radicals))
            .and_then(|()| self.insert_character_strokes(strokes))
            .and_then(|()| transaction.commit().map_err(Into::into));

        result.or_else(|error| rollback(&mut transaction, error))?;

        Ok(ImportedCounts {
            radicals: radicals.len(),
            strokes: strokes.len(),
        })
    }

    fn insert_sources(
        &self,
        radical_bytes: &[u8],
        unihan_archive: &[u8],
    ) -> Result<(), UnicodeImportError> {
        for (source_id, name, uri, bytes) in [
            (
                RADICAL_ID,
                "Unicode CJKRadicals.txt",
                "https://www.unicode.org/Public/17.0.0/ucd/CJKRadicals.txt",
                radical_bytes,
            ),
            (
                UNIHAN_ID,
                "Unicode Unihan.zip",
                "https://www.unicode.org/Public/17.0.0/ucd/Unihan.zip",
                unihan_archive,
            ),
        ] {
            let digest = sha256_hex(bytes);
            self.connection.execute(
                queries::INSERT_SOURCE,
                Parameters::Positional(&[
                    &source_id,
                    &name,
                    &"17.0.0",
                    &digest,
                    &"Unicode License V3",
                    &uri,
                ]),
            )?;
        }
        Ok(())
    }

    fn insert_radical_forms(&self, forms: &[RadicalForm]) -> Result<(), UnicodeImportError> {
        let canonical: BTreeMap<i32, &str> = forms
            .iter()
            .filter(|form| form.key == form.number.to_string())
            .map(|form| (form.number, form.ideograph.as_str()))
            .collect();

        let canonical: Vec<_> = canonical.into_iter().collect();
        for chunk in canonical.chunks(BULK_ROWS) {
            let mut parameters: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 3);
            for (number, glyph) in chunk {
                parameters.extend_from_slice(&[number, glyph, &RADICAL_ID]);
            }
            self.insert_batch(queries::INSERT_RADICAL, 3, chunk.len(), &parameters)?;
        }

        for chunk in forms.chunks(BULK_ROWS) {
            let kinds: Vec<&str> = chunk
                .iter()
                .map(|form| {
                    if form.key == form.number.to_string() {
                        "canonical"
                    } else {
                        "variant"
                    }
                })
                .collect();
            let mut parameters: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 6);
            for (form, kind) in chunk.iter().zip(&kinds) {
                parameters.extend_from_slice(&[
                    &form.number,
                    &form.key,
                    &form.symbol,
                    &form.ideograph,
                    kind,
                    &RADICAL_ID,
                ]);
            }
            self.insert_batch(queries::INSERT_RADICAL_FORM, 6, chunk.len(), &parameters)?;
        }
        Ok(())
    }

    fn insert_character_radicals(
        &self,
        radicals: &[CharacterRadical],
    ) -> Result<(), UnicodeImportError> {
        self.connection
            .execute(queries::CREATE_RADICAL_STAGE, Parameters::None)?;
        for chunk in radicals.chunks(BULK_ROWS) {
            let mut parameters: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 5);
            for radical in chunk {
                parameters.extend_from_slice(&[
                    &radical.character,
                    &radical.number,
                    &radical.key,
                    &radical.residual,
                    &radical.kind,
                ]);
            }
            self.insert_batch(queries::INSERT_RADICAL_STAGE, 5, chunk.len(), &parameters)?;
        }
        self.connection.execute(
            queries::INSERT_CHARACTER_RADICALS,
            Parameters::Positional(&[&UNIHAN_ID]),
        )?;
        self.connection
            .execute(queries::DROP_RADICAL_STAGE, Parameters::None)?;
        Ok(())
    }

    fn insert_character_strokes(
        &self,
        strokes: &[CharacterStrokes],
    ) -> Result<(), UnicodeImportError> {
        self.connection
            .execute(queries::CREATE_STROKE_STAGE, Parameters::None)?;
        for chunk in strokes.chunks(BULK_ROWS) {
            let mut parameters: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 2);
            for stroke in chunk {
                parameters.extend_from_slice(&[&stroke.character, &stroke.strokes]);
            }
            self.insert_batch(queries::INSERT_STROKE_STAGE, 2, chunk.len(), &parameters)?;
        }
        self.connection.execute(
            queries::INSERT_CHARACTER_STROKES,
            Parameters::Positional(&[&UNIHAN_ID]),
        )?;
        self.connection
            .execute(queries::DROP_STROKE_STAGE, Parameters::None)?;
        Ok(())
    }

    fn insert_batch(
        &self,
        prefix: &str,
        columns: usize,
        rows: usize,
        parameters: &[&dyn QueryParameter],
    ) -> Result<(), UnicodeImportError> {
        let statement = self
            .connection
            .prepare(&bulk_sql(prefix, columns, rows), true)?;
        statement
            .execute(Parameters::Positional(parameters))?
            .drain()?;
        Ok(())
    }
}

fn rollback<T>(
    transaction: &mut Transaction<'_>,
    original: UnicodeImportError,
) -> Result<T, UnicodeImportError> {
    match transaction.rollback() {
        Ok(()) => Err(original),
        Err(rollback) => Err(UnicodeImportError::Rollback {
            original: Box::new(original),
            rollback,
        }),
    }
}
