#[path = "../src/services/database/error.rs"]
pub mod error;

pub use error::DbError;

#[path = "../src/services/database/stroke_reference.rs"]
mod stroke_reference;
