pub(crate) const BULK_ROWS: usize = 2_048;

pub(crate) fn bulk_sql(prefix: &str, columns: usize, rows: usize) -> String {
    let mut sql = String::from(prefix);
    sql.push_str(" VALUES ");
    for row in 0..rows {
        if row != 0 {
            sql.push(',');
        }
        sql.push('(');
        for column in 0..columns {
            if column != 0 {
                sql.push(',');
            }
            sql.push('$');
            sql.push_str(&(row * columns + column + 1).to_string());
        }
        sql.push(')');
    }
    sql
}

#[cfg(test)]
mod tests {
    use super::{BULK_ROWS, bulk_sql};

    #[test]
    fn full_batch_has_unique_sequential_parameters() {
        let sql = bulk_sql("INSERT INTO t", 10, BULK_ROWS);
        let parameters: Vec<usize> = sql
            .split(|c: char| !c.is_ascii_digit())
            .filter(|value| !value.is_empty())
            .map(|value| value.parse().unwrap())
            .collect();
        assert_eq!(parameters, (1..=10 * BULK_ROWS).collect::<Vec<_>>());
    }
}
