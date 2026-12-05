mod repository;

pub use repository::{NativeSentenceBank, SentenceBankStorageError};

#[cfg(test)]
mod tests;
