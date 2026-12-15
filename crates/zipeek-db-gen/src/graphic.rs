use std::collections::BTreeMap;
use zipeek_db::native::{
    Connection, DatabaseSession, QueryParameter, QueryParameters, StatementError,
};

use crate::bulk::BULK_ROWS;

pub struct GraphicRepository<'a>(DatabaseSession<'a>);

impl<'a> GraphicRepository<'a> {
    pub fn new(connection: &'a Connection) -> Self {
        Self(DatabaseSession::new(connection))
    }

    pub fn register_units(
        &self,
        units: impl IntoIterator<Item = (String, Option<String>)>,
    ) -> Result<(), StatementError> {
        let units: BTreeMap<_, _> = units.into_iter().collect();
        let ids: Vec<_> = units.keys().collect();
        for chunk in ids.chunks(BULK_ROWS) {
            let parameters: Vec<&dyn QueryParameter> = chunk
                .iter()
                .map(|id| *id as &dyn QueryParameter)
                .collect();
            self.0.execute_insert(
                "INSERT INTO graphic_units (id)",
                1,
                chunk.len(),
                " ON CONFLICT DO NOTHING",
                QueryParameters::new(&parameters),
            )?;
        }
        let representations: Vec<_> = units
            .iter()
            .filter_map(|(id, text)| {
                let text = text.as_ref()?;
                let mut chars = text.chars();
                let first = chars.next();
                let scalar = first.filter(|_| chars.next().is_none()).map(|ch| ch as i32);
                Some((id, text, scalar))
            })
            .collect();
        let ordinal = 1_i32;
        for chunk in representations.chunks(BULK_ROWS) {
            let mut parameters: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 4);
            for (id, text, scalar) in chunk {
                parameters.extend_from_slice(&[*id, &ordinal, *text, scalar]);
            }
            self.0.execute_insert(
                "INSERT INTO graphic_unit_representations (unit_id, ordinal, text, unicode_scalar)",
                4,
                chunk.len(),
                " ON CONFLICT DO NOTHING",
                QueryParameters::new(&parameters),
            )?;
        }
        Ok(())
    }
}
