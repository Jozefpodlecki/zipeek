use super::{entries, metadata, projections, sentences};
use crate::lexical::LexicalImportError;
use zipeek_data_protocol::Dictionary;
use zipeek_db::native::Connection;

pub struct LexicalRepository<'a> {
    connection: &'a Connection,
}

impl<'a> LexicalRepository<'a> {
    pub fn new(connection: &'a Connection) -> Self {
        Self { connection }
    }

    pub fn insert(&self, dictionary: &Dictionary, digest: &str) -> Result<(), LexicalImportError> {
        metadata::insert(self.connection, dictionary, digest)?;
        entries::insert(self.connection, dictionary)?;
        sentences::insert(self.connection, dictionary)?;
        projections::publish(self.connection)
    }
}
