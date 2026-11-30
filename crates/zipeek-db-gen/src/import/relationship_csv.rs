mod queries;

use std::{
    error::Error as StdError,
    fs::File,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
};

use sha2::{Digest, Sha256};

use zipeek_db::native::{Connection, Parameters};

use super::ImportError;

const RELATIONSHIP_SOURCE_ROWS: usize = 267_447;
const RELATIONSHIP_SOURCE_SHA256: &str =
    "3a1341c6f857481b638b249e4fc41198efa306045d0bf27464ceeecda9091bac";
const RELATIONSHIP_HEADER: &str = "word,relation,related_word";

pub(super) fn bundled_source_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data/relationships.csv")
}

pub fn import_relationship_csv(connection: &Connection) -> Result<(), ImportError> {
    let file = bundled_source_path();
    let expected = verify_bundled_source(&file)?;
    import_from_path(connection, &file, expected)
}

fn verify_bundled_source(path: &Path) -> Result<usize, ImportError> {
    let file = File::open(path).map_err(|source| ImportError::RelationshipSourceIo {
        path: path.to_owned(),
        source,
    })?;
    let mut reader = BufReader::new(file);
    let mut digest = Sha256::new();
    let mut line = Vec::new();
    let mut rows = 0;

    let size = reader
        .read_until(b'\n', &mut line)
        .map_err(|source| ImportError::RelationshipSourceIo {
            path: path.to_owned(),
            source,
        })?;
    digest.update(&line);
    let header = line.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&line);
    let header = header.strip_suffix(b"\n").unwrap_or(header);
    let header = header.strip_suffix(b"\r").unwrap_or(header);
    if size == 0 || header != RELATIONSHIP_HEADER.as_bytes() {
        return Err(ImportError::RelationshipSourceHeader {
            path: path.to_owned(),
        });
    }

    loop {
        line.clear();
        let size = reader
            .read_until(b'\n', &mut line)
            .map_err(|source| ImportError::RelationshipSourceIo {
                path: path.to_owned(),
                source,
            })?;
        if size == 0 {
            break;
        }
        digest.update(&line);
        if !line.iter().all(u8::is_ascii_whitespace) {
            rows += 1;
        }
    }

    if rows != RELATIONSHIP_SOURCE_ROWS {
        return Err(ImportError::RelationshipCountMismatch {
            expected: RELATIONSHIP_SOURCE_ROWS,
            actual: rows,
        });
    }

    let actual = hex::encode(digest.finalize());
    if actual != RELATIONSHIP_SOURCE_SHA256 {
        return Err(ImportError::RelationshipSourceChecksum {
            path: path.to_owned(),
            actual,
        });
    }

    Ok(rows)
}

fn import_from_path(
    connection: &Connection,
    file: &Path,
    expected: usize,
) -> Result<(), ImportError> {
    let path = file
        .to_string_lossy()
        .replace('\\', "/")
        .replace('\'', "''");
    let sql = queries::INSERT_RELATIONSHIPS.replace("{path}", &path);
    connection
        .execute(&sql, Parameters::None)
        .map_err(|source| ImportError::Insert {
            word_id: None,
            source,
        })?;

    let mut result = connection
        .query(queries::RELATIONSHIP_COUNTS, Parameters::None)
        .map_err(|source| ImportError::Insert { word_id: None, source })?;
    let chunk = result
        .next_chunk()
        .map_err(|source| ImportError::Insert {
            word_id: None,
            source,
        })?
        .ok_or(ImportError::RelationshipVerification)?;
    let mut values = Vec::with_capacity(5);
    for index in 0..5 {
        let vector =
            chunk
                .get_vector_at::<String>(index)
                .map_err(|source| ImportError::Insert {
                    word_id: None,
                    source,
                })?;
        let reader = vector.reader().map_err(|source| ImportError::Insert {
            word_id: None,
            source,
        })?;
        let value = reader
            .iter()
            .next()
            .flatten()
            .ok_or(ImportError::RelationshipVerification)?;
        values.push(
            value
                .parse::<usize>()
                .map_err(|_| ImportError::RelationshipVerification)?,
        );
    }
    if values[0] != expected {
        return Err(ImportError::RelationshipCountMismatch {
            expected,
            actual: values[0],
        });
    }
    if values[1..].iter().sum::<usize>() != values[0] {
        return Err(ImportError::RelationshipVerification);
    }
    tracing::info!(
        total = values[0],
        fully_resolved = values[1],
        ambiguous_only = values[2],
        missing_only = values[3],
        ambiguous_and_missing = values[4],
        "Word relationships imported and mutually exclusive resolution totals verified"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::search::count as count_search;
    use std::env::temp_dir;
    use std::process::id;
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    use zipeek_db::native::{Connection, Parameters};

    use crate::{database::GeneratorDatabase, schema::create_schema};

    use super::*;

    #[test]
    fn relationship_source_is_bundled_with_generator() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/relationships.csv");
        assert_eq!(verify_bundled_source(&path).unwrap(), RELATIONSHIP_SOURCE_ROWS);
    }

    #[test]
    fn bundled_source_rejects_modified_content() -> Result<(), Box<dyn StdError>> {
        let path = temp_dir().join(format!(
            "zipeek-relationships-source-{}-{}.csv",
            id(),
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos(),
        ));
        fs::write(&path, "word,relation,related_word\n猫,synonym,狗\n")?;
        let result = verify_bundled_source(&path);
        let _ = fs::remove_file(&path);
        assert!(matches!(
            result,
            Err(ImportError::RelationshipCountMismatch { .. })
        ));
        Ok(())
    }

    #[test]
    fn bundled_source_rejects_same_length_modification() -> Result<(), Box<dyn StdError>> {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/relationships.csv");
        let mut bytes = fs::read(source)?;
        let index = bytes
            .windows(b"synonym".len())
            .position(|window| window == b"synonym")
            .ok_or("expected synonym relation")?;
        bytes[index] = b'X';

        let path = temp_dir().join(format!(
            "zipeek-relationships-tampered-{}-{}.csv",
            id(),
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos(),
        ));
        fs::write(&path, bytes)?;
        let result = verify_bundled_source(&path);
        let _ = fs::remove_file(&path);
        assert!(matches!(
            result,
            Err(ImportError::RelationshipSourceChecksum { .. })
        ));
        Ok(())
    }

    #[test]
    fn relationship_import_preserves_ambiguous_and_missing_endpoints()
    -> Result<(), Box<dyn StdError>> {
        let db = GeneratorDatabase::open()?;
        let connection = db.connection();
        create_schema(connection)?;
        connection.execute(
            "INSERT INTO words (id, simplified, pinyin) VALUES \
             (1, '行', 'xíng'), (2, '行', 'háng'), (3, '银行', 'yínháng'), (4, '猫', 'māo')",
            Parameters::None,
        )?;
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let path = temp_dir().join(format!(
            "zipeek-relations-{}-{nonce}.csv",
            id()
        ));
        fs::write(
            &path,
            "\u{feff}word,relation,related_word\n行,synonym,银行\n银行,synonym,猫\n猫,cross_reference,未收录\n行,antonym,未收录\n",
        )?;
        let imported = import_from_path(connection, &path, 4);
        let _ = fs::remove_file(&path);
        imported?;
        let count = |query: &'static str| count_search(connection, query);
        assert_eq!(count("SELECT count(*) FROM word_relations")?, 4);
        assert_eq!(
            count(
                "SELECT count(*) FROM word_relations WHERE source_spelling = '行' AND source_resolution = 'ambiguous' AND source_word_id IS NULL"
            )?,
            2
        );
        assert_eq!(
            count(
                "SELECT count(*) FROM word_relations WHERE source_spelling = '行' AND target_spelling = '银行' AND target_word_id = 3"
            )?,
            1
        );
        assert_eq!(
            count(
                "SELECT count(*) FROM word_relations WHERE target_spelling = '未收录' AND target_resolution = 'missing' AND target_word_id IS NULL"
            )?,
            2
        );
        assert_eq!(
            count(
                "SELECT count(*) FROM word_relations WHERE source_spelling = '银行' AND source_resolution = 'resolved' AND source_word_id = 3 AND target_spelling = '猫' AND target_resolution = 'resolved' AND target_word_id = 4"
            )?,
            1
        );
        assert_eq!(
            count(
                "SELECT count(*) FROM word_relations WHERE source_resolution = 'resolved' AND target_resolution = 'resolved'"
            )?,
            1
        );
        Ok(())
    }

    #[test]
    fn relationship_import_rejects_truncated_inputs() -> Result<(), Box<dyn StdError>> {
        let db = GeneratorDatabase::open()?;
        let connection = db.connection();
        create_schema(connection)?;
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let path = temp_dir().join(format!(
            "zipeek-relations-truncated-{}-{nonce}.csv",
            id()
        ));
        fs::write(&path, "word,relation,related_word\n猫,synonym,狗\n")?;
        let result = import_from_path(connection, &path, 2);
        let _ = fs::remove_file(&path);
        assert!(matches!(
            result,
            Err(ImportError::RelationshipCountMismatch {
                expected: 2,
                actual: 1
            })
        ));
        Ok(())
    }
}
