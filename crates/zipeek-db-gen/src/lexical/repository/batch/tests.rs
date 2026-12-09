use super::insert_stream;
use crate::bulk::BULK_ROWS;
use crate::database::GeneratorDatabase;
use crate::grammar::count as count_rows;
use crate::lexical::repository::value::{cell, row};
use std::error::Error;
use zipeek_db::native::Parameters;

#[test]
fn repeated_full_batches_and_tail_preserve_values() -> Result<(), Box<dyn Error>> {
    let database = GeneratorDatabase::open()?;
    let connection = database.connection();
    connection.execute(
        "CREATE TABLE batch_fixture (id BIGINT PRIMARY KEY, label VARCHAR)",
        Parameters::None,
    )?;
    let count = BULK_ROWS * 2 + 3;
    insert_stream(
        connection,
        "batch_fixture",
        Some(count),
        (0..count).map(|id| {
            let label = match id % 3 {
                0 => None,
                1 => Some("".to_owned()),
                _ => Some("汉字, 'quoted'\nline".to_owned()),
            };
            Ok(row![id, label])
        }),
    )?;
    assert_eq!(
        count_rows(connection, "SELECT count(*) FROM batch_fixture")?,
        count as i64
    );
    assert_eq!(
        count_rows(
            connection,
            "SELECT count(*) FROM batch_fixture WHERE (id % 3 = 0 AND label IS NULL) OR (id % 3 = 1 AND label = '') OR (id % 3 = 2 AND label = concat('汉字, ', chr(39), 'quoted', chr(39), chr(10), 'line'))"
        )?,
        count as i64
    );
    Ok(())
}
