use std::iter;
use serde_json::json;
use zipeek_assets::decompositions::Token;
use zipeek_db::native::{Connection, DatabaseSession, QueryParameter, QueryParameters};

use crate::bulk::BULK_ROWS;
use crate::graphic::GraphicRepository;

use super::{DecompositionImportError, DecompositionSourceIndex, Projection};

pub struct DecompositionRepository<'a>(&'a Connection);

struct RecordRow {
    id: String,
    unit_id: String,
    token: String,
    composition: String,
    count: i32,
}

struct ComponentRow {
    decomposition_id: String,
    ordinal: i32,
    unit_id: String,
    component: String,
}

struct LayoutRow {
    character: String,
    decomposition_id: String,
    slots_json: String,
}

fn source_record_id(source_id: &str, token: &str) -> String {
    format!("{source_id}:{token}")
}

fn unit_identity(source_id: &str, token: &Token) -> (String, Option<String>) {
    match token {
        Token::Glyph(glyph) => (glyph.to_string(), Some(glyph.to_string())),
        Token::Intermediate(_) => (source_record_id(source_id, &token.text()), None),
    }
}

impl<'a> DecompositionRepository<'a> {
    pub fn new(connection: &'a Connection) -> Self {
        Self(connection)
    }

    pub fn insert(
        &self,
        index: &DecompositionSourceIndex,
        projection: &Projection,
    ) -> Result<(), DecompositionImportError> {
        let mut transaction = DatabaseSession::new(self.0).transaction()?;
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
        self.0.execute(
            "INSERT INTO data_sources (source_id, source_name, source_version, source_sha256, license_id, provenance_uri) VALUES ($1, 'CJK Decomposition', $2, $3, 'Apache-2.0', $4)",
            QueryParameters::new(&[&source_id, &index.revision, &index.files[0].sha256, &provenance]).into_driver(),
        )?;
        GraphicRepository::new(self.0).register_units(
            projection
                .corpus
                .records
                .iter()
                .flat_map(|(token, record)| iter::once(token).chain(record.components.iter()))
                .map(|token| unit_identity(&source_id, token)),
        )?;
        let records: Vec<_> = projection
            .corpus
            .records
            .iter()
            .map(|(token, record)| RecordRow {
                id: source_record_id(&source_id, &token.text()),
                unit_id: unit_identity(&source_id, token).0,
                token: token.text(),
                composition: record.composition.clone(),
                count: record.components.len() as i32,
            })
            .collect();
        for chunk in records.chunks(BULK_ROWS) {
            let mut parameters: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 6);
            for row in chunk {
                parameters.extend_from_slice(&[
                    &row.id,
                    &row.unit_id,
                    &row.token,
                    &row.composition,
                    &row.count,
                    &source_id,
                ]);
            }
            self.insert_batch("INSERT INTO graphic_decompositions (id, unit_id, source_key, source_operator_code, component_count, source_id)", 6, chunk.len(), QueryParameters::new(&parameters))?;
        }
        let components: Vec<_> = projection
            .corpus
            .records
            .iter()
            .flat_map(|(token, record)| {
                let source_id = &source_id;
                record.components.iter().enumerate().map(move |(ordinal, component)| ComponentRow {
                    decomposition_id: source_record_id(source_id, &token.text()),
                    ordinal: (ordinal + 1) as i32,
                    unit_id: unit_identity(source_id, component).0,
                    component: component.text(),
                })
            })
            .collect();
        for chunk in components.chunks(BULK_ROWS) {
            let mut parameters: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 4);
            for row in chunk {
                parameters.extend_from_slice(&[&row.decomposition_id, &row.ordinal, &row.unit_id, &row.component]);
            }
            self.insert_batch(
                "INSERT INTO graphic_decomposition_members (decomposition_id, ordinal, component_unit_id, component_source_key)",
                4,
                chunk.len(),
                QueryParameters::new(&parameters),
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
                    decomposition_id: source_record_id(&source_id, &layout.character().to_string()),
                    slots_json: serde_json::to_string(&slots)?,
                })
            })
            .collect::<Result<_, serde_json::Error>>()?;
        for chunk in layouts.chunks(BULK_ROWS) {
            let mut parameters: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 3);
            for row in chunk {
                parameters.extend_from_slice(&[&row.character, &row.decomposition_id, &row.slots_json]);
            }
            self.insert_batch(
                "INSERT INTO hanzi_build_layouts (character, decomposition_id, slots_json)",
                3,
                chunk.len(),
                QueryParameters::new(&parameters),
            )?;
        }
        Ok(())
    }

    fn insert_batch(
        &self,
        prefix: &str,
        columns: usize,
        count: usize,
        parameters: QueryParameters<'_>,
    ) -> Result<(), DecompositionImportError> {
        DatabaseSession::new(self.0).execute_insert(prefix, columns, count, "", parameters)?;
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
        assert!(snapshot.graphic["graphic_units"].iter().any(|row| row.contains(":12345")));
        assert!(!snapshot.graphic["graphic_unit_representations"].iter().any(|row| row.contains("12345")));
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
