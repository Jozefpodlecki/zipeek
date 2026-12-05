use std::ops::Range;
use zipeek_core::{PinyinTone, format_pinyin_syllable};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub value: String,
    pub caret: u32,
}

pub fn byte_index(value: &str, caret: u32) -> usize {
    let mut units = 0;
    for (index, ch) in value.char_indices() {
        if units >= caret {
            return index;
        }
        units += ch.len_utf16() as u32;
    }
    value.len()
}

fn boundary(ch: char) -> bool {
    ch.is_whitespace() || matches!(ch, '\'' | '’' | '-')
}

pub fn syllable_range(value: &str, caret: u32) -> Range<usize> {
    let index = byte_index(value, caret);
    let start = value[..index]
        .char_indices()
        .rev()
        .find(|(_, ch)| boundary(*ch))
        .map_or(0, |(i, ch)| i + ch.len_utf8());
    let end = value[index..]
        .find(boundary)
        .map_or(value.len(), |i| index + i);
    start..end
}

pub fn replace(value: &str, range: Range<usize>, syllable: &str) -> Edit {
    let mut result = value[..range.start].to_owned();
    result.push_str(syllable);
    let suffix = &value[range.end..];
    let mut suffix = suffix;
    if let Some(separator) = suffix.chars().next().filter(|ch| boundary(*ch)) {
        result.push(separator);
        suffix = &suffix[separator.len_utf8()..];
    } else {
        result.push(' ');
    }
    let caret = result.encode_utf16().count() as u32;
    result.push_str(suffix);
    Edit {
        value: result,
        caret,
    }
}

pub fn numbered(value: &str, caret: u32) -> Edit {
    let cursor = byte_index(value, caret);
    let mut output = String::new();
    let mut token = String::new();
    let mut mapped = 0;
    for (index, ch) in value.char_indices() {
        if index == cursor {
            mapped = (output.encode_utf16().count() + token.encode_utf16().count()) as u32;
        }
        if let Some(tone) = PinyinTone::from_digit(ch) {
            if let Some(marked) = format_pinyin_syllable(&token, tone) {
                output.push_str(&marked);
                if !value[index + ch.len_utf8()..].starts_with(boundary) {
                    output.push(' ');
                }
                token.clear();
                continue;
            }
        }
        if boundary(ch) {
            output.push_str(&token);
            token.clear();
            output.push(ch);
        } else {
            token.push(ch);
        }
    }
    output.push_str(&token);
    if cursor == value.len() {
        mapped = output.encode_utf16().count() as u32;
    }
    Edit {
        value: output,
        caret: mapped,
    }
}
