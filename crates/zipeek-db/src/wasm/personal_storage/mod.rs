mod database;
mod error;
mod session;

pub use database::PersonalDatabase;
pub use error::PersonalDatabaseError;
pub(crate) use session::PersonalDatabaseSession;

pub(super) const PERSONAL_DATABASE_FILENAME: &str = "zipeek-personal-learning.duckdb";
