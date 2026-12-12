use std::collections::BTreeSet;
use std::str;

use super::{
    CharacterRadical, CharacterStrokes, RADICAL_SOURCE, RadicalForm, UNIHAN_MEMBER_NAME,
    UnicodeImportError,
};

fn invalid(
    source_name: &'static str,
    line: usize,
    reason: impl Into<String>,
) -> UnicodeImportError {
    UnicodeImportError::InvalidLine {
        source_name,
        line,
        reason: reason.into(),
    }
}

pub(super) fn radical_number(key: &str) -> Option<i32> {
    let numeric = key.trim_end_matches('\'');
    if key.is_empty() || key.len() - numeric.len() > 3 || numeric.starts_with('0') {
        return None;
    }
    numeric
        .parse::<i32>()
        .ok()
        .filter(|number| (1..=214).contains(number))
}

fn codepoint(hex: &str) -> Option<String> {
    let number = u32::from_str_radix(hex, 16).ok()?;
    char::from_u32(number).map(|character| character.to_string())
}

pub(super) fn parse_radicals(bytes: &[u8]) -> Result<Vec<RadicalForm>, UnicodeImportError> {
    let text =
        str::from_utf8(bytes).map_err(|error| UnicodeImportError::Utf8(RADICAL_SOURCE, error))?;
    let mut result = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<_> = line.split(';').map(str::trim).collect();
        if parts.len() != 3 {
            return Err(invalid(
                RADICAL_SOURCE,
                index + 1,
                "expected radical key, symbol and ideograph",
            ));
        }
        let number = radical_number(parts[0])
            .ok_or_else(|| invalid(RADICAL_SOURCE, index + 1, "invalid radical number"))?;
        let symbol = if parts[1].is_empty() {
            None
        } else {
            Some(codepoint(parts[1]).ok_or_else(|| {
                invalid(RADICAL_SOURCE, index + 1, "invalid radical symbol scalar")
            })?)
        };
        let ideograph = codepoint(parts[2]).ok_or_else(|| {
            invalid(
                RADICAL_SOURCE,
                index + 1,
                "invalid unified ideograph scalar",
            )
        })?;
        result.push(RadicalForm {
            number,
            key: parts[0].to_owned(),
            symbol,
            ideograph,
        });
    }
    let keys: BTreeSet<_> = result.iter().map(|form| form.key.as_str()).collect();
    if keys.len() != result.len()
        || (1..=214).any(|number| !keys.contains(number.to_string().as_str()))
    {
        return Err(invalid(
            RADICAL_SOURCE,
            0,
            "missing canonical Unicode radical forms",
        ));
    }
    Ok(result)
}

pub(super) fn parse_unihan(
    bytes: &[u8],
    forms: &[RadicalForm],
) -> Result<(Vec<CharacterRadical>, Vec<CharacterStrokes>), UnicodeImportError> {
    let text = str::from_utf8(bytes)
        .map_err(|error| UnicodeImportError::Utf8(UNIHAN_MEMBER_NAME, error))?;
    let known: BTreeSet<_> = forms.iter().map(|form| form.key.as_str()).collect();
    let mut radicals = Vec::new();
    let mut strokes = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<_> = line.split('\t').collect();
        if parts.len() != 3 || !parts[0].starts_with("U+") {
            return Err(invalid(
                UNIHAN_MEMBER_NAME,
                index + 1,
                "invalid Unihan property record",
            ));
        }
        if parts[1] != "kRSUnicode" && parts[1] != "kTotalStrokes" {
            continue;
        }
        let character = codepoint(&parts[0][2..])
            .ok_or_else(|| invalid(UNIHAN_MEMBER_NAME, index + 1, "invalid code point"))?;
        if parts[1] == "kTotalStrokes" {
            let count = parts[2]
                .parse::<i32>()
                .ok()
                .filter(|count| *count > 0)
                .ok_or_else(|| invalid(UNIHAN_MEMBER_NAME, index + 1, "invalid total strokes"))?;
            strokes.push(CharacterStrokes {
                character,
                strokes: count,
            });
        } else {
            for (position, value) in parts[2].split_ascii_whitespace().enumerate() {
                let (key, residual) = value.split_once('.').ok_or_else(|| {
                    invalid(
                        UNIHAN_MEMBER_NAME,
                        index + 1,
                        "invalid radical-stroke token",
                    )
                })?;
                let number = radical_number(key).ok_or_else(|| {
                    invalid(UNIHAN_MEMBER_NAME, index + 1, "invalid radical identifier")
                })?;
                if !known.contains(key) {
                    return Err(invalid(
                        UNIHAN_MEMBER_NAME,
                        index + 1,
                        format!("unknown radical form {key}"),
                    ));
                }
                let residual = residual.parse::<i32>().ok().ok_or_else(|| {
                    invalid(UNIHAN_MEMBER_NAME, index + 1, "invalid residual strokes")
                })?;
                radicals.push(CharacterRadical {
                    character: character.clone(),
                    number,
                    key: key.to_owned(),
                    residual,
                    kind: if position == 0 {
                        "dictionary_radical"
                    } else {
                        "other_radical"
                    },
                });
            }
        }
    }
    if radicals.is_empty() || strokes.is_empty() {
        return Err(invalid(
            UNIHAN_MEMBER_NAME,
            0,
            "no Unihan character properties found",
        ));
    }
    Ok((radicals, strokes))
}
