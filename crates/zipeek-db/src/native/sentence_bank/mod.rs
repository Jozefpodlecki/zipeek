mod repository;
mod admission;

pub use repository::{NativeSentenceBank, SentenceBankStorageError};
pub use admission::admit_sentence_change;

#[cfg(test)]
mod tests;
