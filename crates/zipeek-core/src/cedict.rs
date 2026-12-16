use crate::display_pinyin;
use crate::normalize_for_comparison;
use serde::{Deserialize, Serialize};
use std::{error::Error, fmt};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub traditional: String,
    pub simplified: String,
    pub pronunciation: String,
    pub normalized: String,
    pub display: String,
    pub glosses: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    Pronunciation,
    Forms,
    Senses,
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Pronunciation => "missing or unterminated CC-CEDICT pronunciation",
            Self::Forms => "CC-CEDICT requires traditional and simplified forms",
            Self::Senses => "CC-CEDICT requires slash-delimited nonempty senses",
        })
    }
}

impl Error for ParseError {}

pub fn normalize_pronunciation(value: &str) -> String {
    let prepared = value
        .split_whitespace()
        .map(|token| {
            if token.chars().any(|character| {
                "āáǎàēéěèīíǐìōóǒòūúǔùǖǘǚǜńňǹḿĀÁǍÀĒÉĚÈĪÍǏÌŌÓǑÒŪÚǓÙǕǗǙǛ".contains(character)
            }) {
                normalize_for_comparison(token)
            } else {
                token.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    let mut result = String::new();
    let mut syllable = String::new();
    for character in prepared.replace("u:", "v").replace('ü', "v").chars() {
        if character.is_whitespace() || matches!(character, '-' | '\'' | '’') {
            if !syllable.is_empty() {
                result.push_str(&syllable);
                result.push(' ');
                syllable.clear();
            }
        } else {
            syllable.extend(character.to_lowercase());
            if matches!(character, '0'..='5')
                && syllable
                    .chars()
                    .any(|character| character.is_ascii_alphabetic())
            {
                if character == '0' {
                    syllable.pop();
                    syllable.push('5');
                }
                result.push_str(&syllable);
                result.push(' ');
                syllable.clear();
            }
        }
    }
    result.push_str(&syllable);
    result.trim().to_owned()
}

pub fn display_pronunciation(value: &str) -> String {
    let mut result = String::new();
    let mut syllable = String::new();
    for character in value.chars() {
        if character.is_whitespace() || matches!(character, '-' | '\'' | '’') {
            result.push_str(&display_pinyin(&syllable));
            syllable.clear();
            result.push(character);
        } else {
            let tone = matches!(character, '0'..='5')
                && syllable
                    .chars()
                    .any(|character| character.is_ascii_alphabetic());
            syllable.push(if character == '0' && tone {
                '5'
            } else {
                character
            });
            if tone {
                result.push_str(&display_pinyin(&syllable));
                syllable.clear();
            }
        }
    }
    result.push_str(&display_pinyin(&syllable));
    result
}

pub fn parse(line: &str) -> Result<Record, ParseError> {
    let (forms, rest) = line.split_once('[').ok_or(ParseError::Pronunciation)?;
    let (opening, closing) = if rest.starts_with('[') {
        (1, "]]")
    } else {
        (0, "]")
    };
    let (pronunciation, senses) = rest[opening..]
        .split_once(closing)
        .ok_or(ParseError::Pronunciation)?;
    let forms: Vec<_> = forms.split_whitespace().collect();
    if forms.len() != 2 || pronunciation.trim().is_empty() {
        return Err(ParseError::Forms);
    }
    let senses = senses.trim();
    if !senses.starts_with('/') || !senses.ends_with('/') {
        return Err(ParseError::Senses);
    }
    let glosses: Vec<_> = senses[1..senses.len() - 1]
        .split('/')
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .collect();
    if glosses.is_empty() {
        return Err(ParseError::Senses);
    }
    Ok(Record {
        traditional: forms[0].to_owned(),
        simplified: forms[1].to_owned(),
        pronunciation: pronunciation.to_owned(),
        normalized: normalize_pronunciation(pronunciation),
        display: display_pronunciation(pronunciation),
        glosses,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v2_retains_display_boundaries_with_normalized_identity() {
        let record =
            parse("一刀兩斷 一刀两断 [[yi1dao1-liang3duan4]] /to make a clean break/").unwrap();
        assert_eq!(record.normalized, "yi1 dao1 liang3 duan4");
        assert_eq!(record.display, "yīdāo-liǎngduàn");
        assert_eq!(record.pronunciation, "yi1dao1-liang3duan4");
    }

    #[test]
    fn v1_neutral_tones_apostrophes_and_senses_survive() {
        let record = parse("西安 西安 [Xi1'an1] /Xi'an/ancient city; capital/").unwrap();
        assert_eq!(record.normalized, "xi1 an1");
        assert_eq!(record.display, "Xī'ān");
        assert_eq!(record.glosses.len(), 2);
        assert_eq!(normalize_pronunciation("nu:3 peng2you0"), "nv3 peng2 you5");
    }

    #[test]
    fn malformed_brackets_and_missing_senses_fail() {
        assert!(parse("字 字 [[zi4] /character/").is_err());
        assert!(parse("字 字 [zi4] //").is_err());
    }
}
