use super::{entries, metadata, projections, sentences, visual};
use crate::lexical::LexicalImportError;
use zipeek_data_protocol::Dictionary;
use zipeek_db::native::Connection;

pub struct LexicalRepository<'a>(&'a Connection);

impl<'a> LexicalRepository<'a> {
    pub fn new(connection: &'a Connection) -> Self {
        Self(connection)
    }

    pub fn insert(&self, dictionary: &Dictionary, digest: &str) -> Result<(), LexicalImportError> {
        metadata::insert(self.0, dictionary, digest)?;
        entries::insert(self.0, dictionary)?;
        sentences::insert(self.0, dictionary)?;
        visual::insert(self.0, dictionary)?;
        projections::publish(self.0)
    }
}
