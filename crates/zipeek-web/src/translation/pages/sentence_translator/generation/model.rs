pub use zipeek_application::practice::{SentenceTarget as TargetWord, TargetVocabulary};

pub fn display_meaning(meaning: &str) -> String {
    meaning.replace('|', " · ")
}
