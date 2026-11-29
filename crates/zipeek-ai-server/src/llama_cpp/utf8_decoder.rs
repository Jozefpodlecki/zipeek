use std::str::from_utf8;

use zipeek_ai_core::GenerationError;

#[derive(Default)]
pub(super) struct Utf8Decoder {
    pending: Vec<u8>,
}

impl Utf8Decoder {
    pub(super) fn push(&mut self, piece: &[u8]) -> Result<Option<String>, GenerationError> {
        self.pending.extend_from_slice(piece);
        match from_utf8(&self.pending) {
            Ok(text) => {
                let complete = text.to_owned();
                self.pending.clear();
                Ok(Some(complete))
            }
            Err(error) if error.error_len().is_none() && self.pending.len() <= 8_192 => Ok(None),
            Err(_) => Err(GenerationError::Backend(
                "Invalid model UTF-8 output".into(),
            )),
        }
    }

    pub(super) fn is_complete(&self) -> bool {
        self.pending.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::Utf8Decoder;

    #[test]
    fn joins_multibyte_utf8_across_tokens() {
        let mut decoder = Utf8Decoder::default();
        assert_eq!(decoder.push(&[0xe7, 0x8c]).unwrap(), None);
        assert_eq!(decoder.push(&[0xab]).unwrap(), Some("猫".into()));
        assert!(decoder.is_complete());
    }

    #[test]
    fn rejects_invalid_utf8_instead_of_emitting_replacement_characters() {
        let mut decoder = Utf8Decoder::default();
        assert!(decoder.push(&[0xff]).is_err());
        assert_eq!(
            Utf8Decoder::default().push(b"plain").unwrap(),
            Some("plain".into())
        );
    }

    #[test]
    fn detects_incomplete_trailing_codepoint() {
        let mut decoder = Utf8Decoder::default();
        assert_eq!(decoder.push(&[0xe7, 0x8c]).unwrap(), None);
        assert!(!decoder.is_complete());
    }
}
