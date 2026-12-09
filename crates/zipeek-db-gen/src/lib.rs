#![allow(dead_code)]
#![allow(unused)]
#![allow(private_interfaces)]
#![allow(unused_imports)]

pub mod artifact;
mod bulk;
mod decompositions;
pub use zipeek_db::native as database;
mod generator;
mod grammar;
pub mod lexical;
mod reference_data;
pub mod schema;
pub mod search;
mod staged_csv;
mod strokes;
pub mod unicode;
pub mod world;

pub use generator::{
    GenerationSummary, GeneratorError, PreparedGeneration, import_primary, prepare,
};

use zipeek_assets::sha256_hex;
