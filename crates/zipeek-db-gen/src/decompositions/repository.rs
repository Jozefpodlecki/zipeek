use serde_json::json;
use zipeek_db::native::{Connection, DatabaseSession, Parameters, QueryParameter};

use crate::bulk::{BULK_ROWS, bulk_sql};

use super::{DecompositionImportError, DecompositionSourceIndex, Projection};

pub(super) struct DecompositionRepository<'a> {
    connection: &'a Connection,
}

struct RecordRow {
    token: String,
    composition: String,
    count: i32,
}

struct ComponentRow {
    token: String,
    ordinal: i32,
    component: String,
}

struct LayoutRow {
    character: String,
    slots_json: String,
}

impl<'a> DecompositionRepository<'a> {
    pub(super) fn new(connection: &'a Connection) -> Self {
        Self { connection }
    }

    pub(super) fn insert(
        &self,
        index: &DecompositionSourceIndex,
        projection: &Projection,
    ) -> Result<(), DecompositionImportError> {
        let mut transaction = DatabaseSession::new(self.connection).transaction()?;
        let result = self
            .insert_records(index, projection)
            .and_then(|()| transaction.commit().map_err(Into::into));
        if let Err(original) = result {
            return match transaction.rollback() {
                Ok(()) => Err(original),
                Err(rollback) => Err(DecompositionImportError::Rollback {
                    original: Box::new(original),
                    rollback,
                }),
            };
        }
        Ok(())
    }

    fn insert_records(
        &self,
        index: &DecompositionSourceIndex,
        projection: &Projection,
    ) -> Result<(), DecompositionImportError> {
        let source_id = index.source_id();
        let provenance = index.provenance_url();
        self.connection.execute(
            "INSERT INTO data_sources (source_id, source_name, source_version, source_sha256, license_id, provenance_uri) VALUES ($1, 'CJK Decomposition', $2, $3, 'Apache-2.0', $4)",
            Parameters::Positional(&[&source_id, &index.revision, &index.files[0].sha256, &provenance]),
        )?;
        let records: Vec<_> = projection
            .corpus
            .records
            .iter()
            .map(|(token, record)| RecordRow {
                token: token.text(),
                composition: record.composition.clone(),
                count: record.components.len() as i32,
            })
            .collect();
        for chunk in records.chunks(BULK_ROWS) {
            let mut parameters: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 4);
            for row in chunk {
                parameters.extend_from_slice(&[
                    &row.token,
                    &row.composition,
                    &row.count,
                    &source_id,
                ]);
            }
            self.insert_batch("INSERT INTO character_decompositions (token, composition_kind, component_count, source_id)", 4, chunk.len(), &parameters)?;
        }
        let components: Vec<_> = projection
            .corpus
            .records
            .iter()
            .flat_map(|(token, record)| {
                record
                    .components
                    .iter()
                    .enumerate()
                    .map(move |(ordinal, component)| ComponentRow {
                        token: token.text(),
                        ordinal: (ordinal + 1) as i32,
                        component: component.text(),
                    })
            })
            .collect();
        for chunk in components.chunks(BULK_ROWS) {
            let mut parameters: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 3);
            for row in chunk {
                parameters.extend_from_slice(&[&row.token, &row.ordinal, &row.component]);
            }
            self.insert_batch(
                "INSERT INTO character_components (token, component_order, component_token)",
                3,
                chunk.len(),
                &parameters,
            )?;
        }
        let layouts: Vec<_> = projection
            .layouts
            .iter()
            .map(|layout| {
                let slots: Vec<_> = layout.slots().iter().map(|slot| {
                json!({"glyph": slot.glyph.to_string(), "bounds": slot.bounds.values()})
            }).collect();
                Ok(LayoutRow {
                    character: layout.character().to_string(),
                    slots_json: serde_json::to_string(&slots)?,
                })
            })
            .collect::<Result<_, serde_json::Error>>()?;
        for chunk in layouts.chunks(BULK_ROWS) {
            let mut parameters: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 2);
            for row in chunk {
                parameters.extend_from_slice(&[&row.character, &row.slots_json]);
            }
            self.insert_batch(
                "INSERT INTO hanzi_build_layouts (character, slots_json)",
                2,
                chunk.len(),
                &parameters,
            )?;
        }
        Ok(())
    }

    fn insert_batch(
        &self,
        prefix: &str,
        columns: usize,
        count: usize,
        parameters: &[&dyn QueryParameter],
    ) -> Result<(), DecompositionImportError> {
        let statement = self
            .connection
            .prepare(&bulk_sql(prefix, columns, count), true)?;
        statement
            .execute(Parameters::Positional(parameters))?
            .drain()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::artifact;

    use std::error::Error as StdError;

    use super::*;
    use crate::{database::GeneratorDatabase, schema::create_schema};

    #[test]
    fn import_preserves_intermediates_and_projects_spatial_slots() -> Result<(), Box<dyn StdError>>
    {
        let database = GeneratorDatabase::open()?;
        let connection = database.connection();
        create_schema(connection)?;
        let bytes = "超:sbl(走,召)\n召:d(刀,口)\n林:ra(木)\n好:a(女,12345)\n12345:d(刀,口)\n明:lock(日,月)\n".as_bytes();
        let projection = Projection::parse(bytes)?;
        let index = DecompositionSourceIndex::new(
            "a".repeat(40),
            bytes,
            b"Apache License\nVersion 2.0",
            b"Gavin Grover\nApache Licence",
        )?;
        let repository = DecompositionRepository::new(connection);
        repository.insert(&index, &projection)?;
        let snapshot = artifact::read_snapshot(connection)?;
        assert_eq!(snapshot.character_decompositions.len(), 6);
        assert_eq!(snapshot.character_components.len(), 11);
        assert_eq!(snapshot.hanzi_build_layouts.len(), 4);
        assert!(
            snapshot
                .hanzi_build_layouts
                .iter()
                .any(|row| row.contains('超')
                    && row.contains('走')
                    && row.contains('刀')
                    && row.contains('口'))
        );
        assert!(repository.insert(&index, &projection).is_err());
        assert_eq!(crate::artifact::read_snapshot(connection)?, snapshot);
        Ok(())
    }
}
