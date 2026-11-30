use std::collections::{BTreeMap, btree_map::Entry};

use serde::Deserialize;
use zipeek_db::native::{Connection, Parameters};

use super::{
    ProverbImportError, ProverbImportSummary, SCARBOROUGH_ID, SCARBOROUGH_TITLE,
    WIKISOURCE_ID, WIKISOURCE_TITLE,
    queries,
    refinement::{normalize_whitespace, refine_translation},
};

#[derive(Deserialize)]
struct SourceRow {
    traditional: Option<String>,
    english_translation: Option<String>,
    source_title: Option<String>,
}

pub(super) type Proverbs = BTreeMap<(String, String), &'static str>;

pub(super) fn parse_rows(
    connection: &Connection,
    escaped_path: &str,
) -> Result<(Proverbs, ProverbImportSummary), ProverbImportError> {
    let query = queries::READ_CSV.replace("{path}", escaped_path);
    let mut result = connection.query(&query, Parameters::None)?;
    let mut summary = ProverbImportSummary::default();
    let mut entries = Proverbs::new();

    while let Some(chunk) = result.next_chunk()? {
        let reader = chunk.get_vector_at::<String>(0)?.reader()?;
        for value in reader.iter() {
            summary.source_rows += 1;
            let row = summary.source_rows + 1;
            let invalid = |reason: String| ProverbImportError::InvalidRow { row, reason };
            let source: SourceRow = serde_json::from_str(
                value.ok_or_else(|| invalid("missing CSV row".into()))?,
            )
            .map_err(|error| invalid(error.to_string()))?;
            let traditional = normalize_whitespace(source.traditional.as_deref().unwrap_or_default());
            let original = source.english_translation.unwrap_or_default();

            if traditional.is_empty() && original.trim().is_empty() {
                summary.empty_rows += 1;
                continue;
            }

            let english = refine_translation(&original);
            if traditional.is_empty() || english.is_empty() {
                return Err(invalid(
                    "both traditional Chinese and English translation must be nonempty after refinement".into(),
                ));
            }

            let source_id = match source.source_title.as_deref().map(str::trim) {
                Some(SCARBOROUGH_TITLE) => SCARBOROUGH_ID,
                Some(WIKISOURCE_TITLE) => WIKISOURCE_ID,
                other => return Err(invalid(format!("unknown source attribution: {other:?}"))),
            };

            if english != original {
                summary.refined_translations += 1;
            }

            match entries.entry((traditional, english)) {
                Entry::Vacant(entry) => {
                    entry.insert(source_id);
                }
                Entry::Occupied(_) => summary.duplicates += 1,
            }
        }
    }

    Ok((entries, summary))
}
