use crate::lexical::LexicalImportError;
use serde::Serialize;
use serde_json::Value;
use zipeek_data_protocol::difficulty::{
    AssessmentMethod, DifficultyAssessmentOrigin, DifficultyEntity,
};
use zipeek_data_protocol::{
    EntryKind, ExpressionSubtype, FormKind, GrammarRole, GrammaticalClass, Hsk2Band, Hsk3Band,
    RelationKind, ReviewStatus, SentenceSourceKind, SourceKind, SourceLicenseStatus,
    UsageQualifier,
};
use zipeek_db::native::QueryParameter;

#[derive(Clone)]
pub enum Cell {
    Text(Option<String>),
    Integer(i64),
    Boolean(bool),
}

pub type Row = Vec<Cell>;

impl Cell {
    pub fn parameter(&self) -> &dyn QueryParameter {
        match self {
            Self::Text(value) => value,
            Self::Integer(value) => value,
            Self::Boolean(value) => value,
        }
    }
}

pub trait SqlCell {
    fn into_cell(self) -> Result<Cell, LexicalImportError>;
}

impl SqlCell for &str {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        Ok(Cell::Text(Some(self.to_owned())))
    }
}
impl SqlCell for &String {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        self.as_str().into_cell()
    }
}
impl SqlCell for String {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        Ok(Cell::Text(Some(self)))
    }
}
impl SqlCell for bool {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        Ok(Cell::Boolean(self))
    }
}
impl SqlCell for u32 {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        Ok(Cell::Integer(i64::from(self)))
    }
}
impl SqlCell for usize {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        Ok(Cell::Integer(
            i64::try_from(self).map_err(|_| LexicalImportError::IntegerRange)?,
        ))
    }
}
impl<T: SqlCell> SqlCell for Option<T> {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        match self {
            Some(value) => value.into_cell(),
            None => Ok(Cell::Text(None)),
        }
    }
}
impl SqlCell for &Option<String> {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        self.as_deref().into_cell()
    }
}

pub fn label(value: impl Serialize) -> Result<Cell, LexicalImportError> {
    match serde_json::to_value(value)? {
        Value::String(text) => Ok(Cell::Text(Some(text))),
        _ => Err(LexicalImportError::InvalidLabel),
    }
}

macro_rules! enum_cells {
    ($($name:ident),+ $(,)?) => {$(
        impl SqlCell for $name {
            fn into_cell(self) -> Result<Cell, LexicalImportError> { label(self) }
        }
        impl SqlCell for &$name {
            fn into_cell(self) -> Result<Cell, LexicalImportError> { (*self).into_cell() }
        }
    )+};
}
enum_cells!(
    EntryKind,
    ExpressionSubtype,
    FormKind,
    GrammaticalClass,
    UsageQualifier,
    GrammarRole,
    RelationKind,
    SourceKind,
    ReviewStatus,
    SourceLicenseStatus,
    SentenceSourceKind
);

impl SqlCell for Hsk2Band {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        Ok(Cell::Integer(self as i64))
    }
}
impl SqlCell for Hsk3Band {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        Ok(Cell::Integer(self as i64))
    }
}
pub fn cell(value: impl SqlCell) -> Result<Cell, LexicalImportError> {
    value.into_cell()
}

macro_rules! row {
    ($($value:expr),+ $(,)?) => { vec![$(cell($value)?),+] };
}

pub(super) use row;

impl SqlCell for DifficultyEntity {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        label(self)
    }
}
impl SqlCell for AssessmentMethod {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        label(self)
    }
}
impl SqlCell for DifficultyAssessmentOrigin {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        label(self)
    }
}
