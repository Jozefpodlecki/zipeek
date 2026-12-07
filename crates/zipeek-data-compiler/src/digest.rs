use sha2::{Digest, Sha256};

pub fn encode_hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        output.push(char::from(DIGITS[usize::from(byte >> 4)]));
        output.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
    }
    output
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    encode_hex(&Sha256::digest(bytes)[..])
}

#[cfg(test)]
mod tests {
    use super::{encode_hex, sha256_hex};

    #[test]
    fn lowercase_hex_preserves_leading_zeroes() {
        assert_eq!(encode_hex(&[0, 1, 15, 16, 255]), "00010f10ff");
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        );
    }
}
