use crate::{SqlColumn, SqlTable};

pub struct LexicalEntries;

impl LexicalEntries {
    pub const TABLE: SqlTable = SqlTable::new("lexical_entry_proficiency_projection");
    pub const BROWSE: SqlTable = SqlTable::new("lexical_entry_proficiency_projection AS w");
    pub const ID: SqlColumn = SqlColumn::new("id");
    pub const HSK2_LEVEL: SqlColumn = SqlColumn::new("hsk2_level");
    pub const HSK3_LEVEL: SqlColumn = SqlColumn::new("hsk3_level");
    pub const BROWSE_ID: SqlColumn = SqlColumn::new("w.id");
    pub const BROWSE_SIMPLIFIED: SqlColumn = SqlColumn::new("w.simplified");
}
