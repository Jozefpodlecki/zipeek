#![allow(dead_code)]
#![allow(unused)]
#![allow(private_interfaces)]
#![allow(unused_imports)]

pub mod artifact;
pub mod audio;
mod bulk;
pub mod decompositions;
mod git_objects;
pub use zipeek_db::native as database;
mod courses;
mod generator;
mod grammar;
pub mod inputs;
pub mod lexical;
mod policy;
mod reference_data;
pub mod schema;
pub mod search;
pub mod strokes;
pub mod unicode;

pub use generator::{
    GenerationSummary, GeneratorError, PreparedGeneration, import_primary, prepare,
};

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};

    hex::encode(Sha256::digest(bytes))
}

#[cfg(test)]
mod digest_tests {
    #[test]
    fn sha256_hex_uses_lowercase_64_character_digest() {
        assert_eq!(
            super::sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        );
    }
}
