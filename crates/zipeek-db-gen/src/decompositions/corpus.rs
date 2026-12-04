use std::collections::BTreeMap;

use zipeek_core::hanzi_composition::is_component_glyph;

use super::DecompositionImportError;

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(super) enum Token {
    Glyph(char),
    Intermediate(u32),
}

impl Token {
    fn parse(value: &str) -> Option<Self> {
        if value.len() == 5 && value.bytes().all(|byte| byte.is_ascii_digit()) {
            let value = value.parse::<u32>().ok()?;
            return (10_000..=99_999)
                .contains(&value)
                .then_some(Self::Intermediate(value));
        }
        let mut chars = value.chars();
        let glyph = chars.next()?;
        (chars.next().is_none() && is_component_glyph(glyph)).then_some(Self::Glyph(glyph))
    }

    pub(super) fn text(&self) -> String {
        match self {
            Self::Glyph(glyph) => glyph.to_string(),
            Self::Intermediate(value) => value.to_string(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Record {
    pub(super) composition: String,
    pub(super) components: Vec<Token>,
}

pub(super) struct Corpus {
    pub(super) records: BTreeMap<Token, Record>,
}

impl Corpus {
    pub(super) fn parse(bytes: &[u8]) -> Result<Self, DecompositionImportError> {
        let text = std::str::from_utf8(bytes)?;
        let mut records = BTreeMap::new();
        for (index, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (token, record) =
                parse_record(line).ok_or_else(|| DecompositionImportError::InvalidRecord {
                    line: index + 1,
                    value: line.to_owned(),
                })?;
            if records.insert(token.clone(), record).is_some() {
                return Err(DecompositionImportError::DuplicateToken {
                    token: token.text(),
                    line: index + 1,
                });
            }
        }
        if records.is_empty() {
            return Err(DecompositionImportError::InvalidSource(
                "Decomposition corpus is empty".into(),
            ));
        }
        Ok(Self { records })
    }

    pub(super) fn missing_intermediates(&self) -> usize {
        self.records
            .values()
            .flat_map(|record| &record.components)
            .filter(|token| {
                matches!(token, Token::Intermediate(_)) && !self.records.contains_key(*token)
            })
            .count()
    }
}

fn parse_record(line: &str) -> Option<(Token, Record)> {
    let (token, body) = line.split_once(':')?;
    let token = Token::parse(token)?;
    let (composition, parts) = body.split_once('(')?;
    let parts = parts.strip_suffix(')')?;
    if composition.is_empty()
        || composition.len() > 32
        || !composition
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'/')
    {
        return None;
    }
    let components = if parts.is_empty() {
        Vec::new()
    } else {
        parts
            .split(',')
            .map(Token::parse)
            .collect::<Option<Vec<_>>>()?
    };
    if components.len() > 32 || (composition == "c" && !components.is_empty()) {
        return None;
    }
    if composition != "c" && components.is_empty() {
        return None;
    }
    Some((
        token,
        Record {
            composition: composition.to_owned(),
            components,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_numeric_tokens_join_modifiers_and_unknown_layouts() {
        let corpus = Corpus::parse(
            "10001:ra(㇑)\r\n㇑:c()\r\n𠀀:ctlbr/t(㇑,10001)\r\n好:a(女,子)\r\n".as_bytes(),
        )
        .unwrap();
        let record = &corpus.records[&Token::Glyph('𠀀')];
        assert_eq!(record.composition, "ctlbr/t");
        assert_eq!(
            record.components,
            vec![Token::Glyph('㇑'), Token::Intermediate(10001)]
        );
        assert_eq!(corpus.missing_intermediates(), 0);
    }

    #[test]
    fn rejects_invalid_records_and_duplicates() {
        for input in [
            "",
            "A:a(女,子)",
            "好:a(女,)",
            "好:a(女,子",
            "好:c(女)",
            "好:a(女,子)\n好:d(子,女)",
        ] {
            assert!(Corpus::parse(input.as_bytes()).is_err(), "accepted {input}");
        }
        let corpus = Corpus::parse("好:a(女,12345)".as_bytes()).unwrap();
        assert_eq!(corpus.missing_intermediates(), 1);
    }
}
