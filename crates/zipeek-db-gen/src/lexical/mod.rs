mod error;
mod importer;
mod pinyin;
mod repository;
mod source;

pub use error::LexicalImportError;
pub use importer::import;
pub use source::CompiledDictionary;
pub(crate) use repository::TABLES;
use pinyin::display_pinyin;

#[cfg(test)]
mod tests;
