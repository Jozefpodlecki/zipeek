pub mod audio;
pub mod decomposition_source;
pub mod decompositions;
mod git_objects;
mod git_provider;
pub mod hsk_source;
pub mod inputs;
pub mod policy;
pub mod strokes;

pub fn sha256_hex(bytes: &[u8]) -> String {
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
