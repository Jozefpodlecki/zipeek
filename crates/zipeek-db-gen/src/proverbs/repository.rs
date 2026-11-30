use zipeek_db::native::{Connection, DatabaseSession, Parameters, QueryParameter};

use crate::bulk::{BULK_ROWS, bulk_sql};

use super::{
    ProverbImportError, SCARBOROUGH_ID, SCARBOROUGH_TITLE, WIKISOURCE_ID, WIKISOURCE_TITLE,
    parse::Proverbs, queries,
};

pub(super) struct ProverbRepository<'a> {
    connection: &'a Connection,
}

struct ProverbRecord {
    id: i64,
    traditional: String,
    english: String,
    source_id: &'static str,
}

impl<'a> ProverbRepository<'a> {
    pub(super) fn new(connection: &'a Connection) -> Self {
        Self { connection }
    }

    pub(super) fn insert(
        &self,
        entries: Proverbs,
        digest: &str,
    ) -> Result<usize, ProverbImportError> {
        let mut transaction = DatabaseSession::new(self.connection).transaction()?;
        self.insert_sources(&entries, digest)?;

        let count = entries.len();
        let mut batch = Vec::with_capacity(BULK_ROWS);
        for (index, ((traditional, english), source_id)) in entries.into_iter().enumerate() {
            batch.push(ProverbRecord {
                id: i64::try_from(index + 1).map_err(|_| ProverbImportError::IdOverflow)?,
                traditional,
                english,
                source_id,
            });
            if batch.len() == BULK_ROWS {
                self.insert_batch(&batch)?;
                batch.clear();
            }
        }
        if !batch.is_empty() {
            self.insert_batch(&batch)?;
        }
        transaction.commit()?;
        Ok(count)
    }

    fn insert_sources(&self, entries: &Proverbs, digest: &str) -> Result<(), ProverbImportError> {
        for (source_id, title, version, license, uri) in [
            (
                SCARBOROUGH_ID,
                SCARBOROUGH_TITLE,
                "1875; supplied OCR/transcription",
                "Public-domain historical text; CC-BY-SA-4.0 dataset",
                "https://archive.org/details/cu31924023892981",
            ),
            (
                WIKISOURCE_ID,
                WIKISOURCE_TITLE,
                "Wikisource revision 2680361; supplied ChatGPT translations",
                "Public-domain Chinese text; CC-BY-SA-4.0 dataset",
                "https://zh.wikisource.org/w/index.php?title=增廣昔時賢文&oldid=2680361",
            ),
        ] {
            if entries.values().any(|entry_source| *entry_source == source_id) {
                self.connection.execute(
                    queries::INSERT_SOURCE,
                    Parameters::Positional(&[&source_id, &title, &version, &digest, &license, &uri]),
                )?;
            }
        }
        Ok(())
    }

    fn insert_batch(&self, batch: &[ProverbRecord]) -> Result<(), ProverbImportError> {
        let sql = bulk_sql(queries::INSERT_PROVERBS.trim(), 4, batch.len());
        let statement = self.connection.prepare(&sql, true)?;
        let parameters: Vec<&dyn QueryParameter> = batch
            .iter()
            .flat_map(|row| {
                [
                    &row.id as &dyn QueryParameter,
                    &row.traditional,
                    &row.english,
                    &row.source_id,
                ]
            })
            .collect();
        statement.execute(Parameters::Positional(&parameters))?.drain()?;
        Ok(())
    }
}
