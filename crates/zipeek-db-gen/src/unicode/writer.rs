use std::collections::BTreeMap;

use zipeek_db::native::{Connection, Parameters, QueryParameter};

use crate::{
    bulk::{BULK_ROWS, bulk_sql},
    inputs::VerifiedInputs,
};

use super::{
    RADICAL_ID, RADICAL_SOURCE, UNIHAN_ARCHIVE_SOURCE, UNIHAN_ID, RadicalForm,
    UnicodeImportError,
    archive::read_unihan_member,
    parse::{parse_radicals, parse_unihan},
};

type ParameterRow = Vec<Box<dyn QueryParameter>>;

fn source<'a>(
    inputs: &'a VerifiedInputs,
    name: &'static str,
) -> Result<&'a [u8], UnicodeImportError> {
    inputs
        .sources()
        .iter()
        .find(|source| source.name() == name)
        .map(|source| source.file().bytes())
        .ok_or(UnicodeImportError::MissingSource(name))
}

fn insert_rows(
    connection: &Connection,
    prefix: &str,
    columns: usize,
    rows: &[ParameterRow],
) -> Result<(), UnicodeImportError> {
    for chunk in rows.chunks(BULK_ROWS) {
        let statement = connection.prepare(&bulk_sql(prefix, columns, chunk.len()), true)?;
        let parameters: Vec<&dyn QueryParameter> = chunk
            .iter()
            .flat_map(|row| row.iter().map(|value| value.as_ref()))
            .collect();
        statement
            .execute(Parameters::Positional(&parameters))?
            .drain()?;
    }
    Ok(())
}

fn insert_sources(
    connection: &Connection,
    radical_bytes: &[u8],
    unihan_archive: &[u8],
) -> Result<(), UnicodeImportError> {
    let rows: Vec<ParameterRow> = vec![
        vec![
            Box::new(RADICAL_ID.to_owned()),
            Box::new("Unicode CJKRadicals.txt".to_owned()),
            Box::new("17.0.0".to_owned()),
            Box::new(crate::sha256_hex(radical_bytes)),
            Box::new("Unicode License V3".to_owned()),
            Box::new("https://www.unicode.org/Public/17.0.0/ucd/CJKRadicals.txt".to_owned()),
        ],
        vec![
            Box::new(UNIHAN_ID.to_owned()),
            Box::new("Unicode Unihan.zip".to_owned()),
            Box::new("17.0.0".to_owned()),
            Box::new(crate::sha256_hex(unihan_archive)),
            Box::new("Unicode License V3".to_owned()),
            Box::new("https://www.unicode.org/Public/17.0.0/ucd/Unihan.zip".to_owned()),
        ],
    ];
    insert_rows(
        connection,
        "INSERT INTO data_sources (source_id, source_name, source_version, source_sha256, license_id, provenance_uri)",
        6,
        &rows,
    )
}

fn insert_radical_forms(
    connection: &Connection,
    forms: Vec<RadicalForm>,
) -> Result<(), UnicodeImportError> {
    let mut canonical = BTreeMap::new();
    for form in &forms {
        if form.key == form.number.to_string() {
            canonical.insert(form.number, form.ideograph.clone());
        }
    }

    let radicals: Vec<ParameterRow> = canonical
        .into_iter()
        .map(|(number, glyph)| {
            vec![
                Box::new(number) as Box<dyn QueryParameter>,
                Box::new(glyph),
                Box::new(RADICAL_ID.to_owned()),
            ]
        })
        .collect();
    insert_rows(
        connection,
        "INSERT INTO radicals (radical_number, radical_glyph, source_id)",
        3,
        &radicals,
    )?;

    let forms: Vec<ParameterRow> = forms
        .into_iter()
        .map(|form| {
            let kind = if form.key == form.number.to_string() {
                "canonical"
            } else {
                "variant"
            };
            vec![
                Box::new(form.number) as Box<dyn QueryParameter>,
                Box::new(form.key),
                Box::new(form.symbol),
                Box::new(form.ideograph),
                Box::new(kind.to_owned()),
                Box::new(RADICAL_ID.to_owned()),
            ]
        })
        .collect();
    insert_rows(
        connection,
        "INSERT INTO radical_forms (radical_number, source_radical_key, radical_symbol, unified_ideograph, form_kind, source_id)",
        6,
        &forms,
    )
}

fn insert_character_radicals(
    connection: &Connection,
    radicals: Vec<super::CharacterRadical>,
) -> Result<usize, UnicodeImportError> {
    connection.execute(
        "CREATE TEMP TABLE unicode_radical_stage (character VARCHAR, radical_number INTEGER, source_radical_key VARCHAR, residual_strokes INTEGER, relation_kind VARCHAR)",
        Parameters::None,
    )?;

    let rows: Vec<ParameterRow> = radicals
        .into_iter()
        .map(|radical| {
            vec![
                Box::new(radical.character) as Box<dyn QueryParameter>,
                Box::new(radical.number),
                Box::new(radical.key),
                Box::new(radical.residual),
                Box::new(radical.kind.to_owned()),
            ]
        })
        .collect();
    insert_rows(
        connection,
        "INSERT INTO unicode_radical_stage (character, radical_number, source_radical_key, residual_strokes, relation_kind)",
        5,
        &rows,
    )?;

    connection.execute(
        &format!(
            "INSERT INTO character_radicals (character, radical_number, source_radical_key, residual_strokes, relation_kind, source_id) SELECT s.character, s.radical_number, s.source_radical_key, s.residual_strokes, s.relation_kind, '{UNIHAN_ID}' FROM unicode_radical_stage s JOIN characters c ON c.character = s.character"
        ),
        Parameters::None,
    )?;
    connection.execute("DROP TABLE unicode_radical_stage", Parameters::None)?;
    Ok(rows.len())
}

fn insert_character_strokes(
    connection: &Connection,
    strokes: Vec<super::CharacterStrokes>,
) -> Result<usize, UnicodeImportError> {
    connection.execute(
        "CREATE TEMP TABLE unicode_strokes_stage (character VARCHAR, stroke_count INTEGER)",
        Parameters::None,
    )?;

    let rows: Vec<ParameterRow> = strokes
        .into_iter()
        .map(|entry| vec![
            Box::new(entry.character) as Box<dyn QueryParameter>,
            Box::new(entry.strokes),
        ])
        .collect();
    insert_rows(
        connection,
        "INSERT INTO unicode_strokes_stage (character, stroke_count)",
        2,
        &rows,
    )?;
    connection.execute(
        &format!(
            "INSERT INTO character_stroke_counts (character, stroke_count, source_id) SELECT s.character, s.stroke_count, '{UNIHAN_ID}' FROM unicode_strokes_stage s JOIN characters c ON c.character = s.character"
        ),
        Parameters::None,
    )?;
    connection.execute("DROP TABLE unicode_strokes_stage", Parameters::None)?;
    Ok(rows.len())
}

pub fn import_unicode(
    connection: &Connection,
    inputs: &VerifiedInputs,
) -> Result<(), UnicodeImportError> {
    let radical_bytes = source(inputs, RADICAL_SOURCE)?;
    let unihan_archive = source(inputs, UNIHAN_ARCHIVE_SOURCE)?;
    let unihan_bytes = read_unihan_member(unihan_archive)?;
    let forms = parse_radicals(radical_bytes)?;
    let (radicals, strokes) = parse_unihan(&unihan_bytes, &forms)?;

    insert_sources(connection, radical_bytes, unihan_archive)?;
    insert_radical_forms(connection, forms)?;
    let radical_records = insert_character_radicals(connection, radicals)?;
    let stroke_records = insert_character_strokes(connection, strokes)?;

    tracing::info!(
        radical_records,
        stroke_records,
        "Unicode radical and stroke data imported"
    );
    Ok(())
}
