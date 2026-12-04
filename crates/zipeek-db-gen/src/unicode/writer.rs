use zipeek_db::native::Connection;

use zipeek_assets::inputs::VerifiedInputs;

use super::{
    RADICAL_SOURCE, UNIHAN_ARCHIVE_SOURCE, UnicodeImportError,
    archive::read_unihan_member,
    parse::{parse_radicals, parse_unihan},
    repository::UnicodeRepository,
};

fn source<'a>(
    inputs: &'a VerifiedInputs,
    name: &'static str,
) -> Result<&'a [u8], UnicodeImportError> {
    inputs
        .source(name)
        .map(|source| source.file().bytes())
        .ok_or(UnicodeImportError::MissingSource(name))
}

pub async fn import_unicode(
    connection: &Connection,
    inputs: &VerifiedInputs,
) -> Result<(), UnicodeImportError> {
    let radical_bytes = source(inputs, RADICAL_SOURCE)?;
    let unihan_archive = source(inputs, UNIHAN_ARCHIVE_SOURCE)?;
    let unihan_bytes = read_unihan_member(unihan_archive).await?;
    let forms = parse_radicals(radical_bytes)?;
    let (radicals, strokes) = parse_unihan(&unihan_bytes, &forms)?;

    let counts = UnicodeRepository::new(connection).import(
        radical_bytes,
        unihan_archive,
        &forms,
        &radicals,
        &strokes,
    )?;

    tracing::info!(
        radical_records = counts.radicals,
        stroke_records = counts.strokes,
        "Unicode radical and stroke data imported"
    );
    Ok(())
}
