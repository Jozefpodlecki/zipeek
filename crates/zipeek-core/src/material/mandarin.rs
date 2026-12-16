pub fn contains_han(text: &str) -> bool {
    text.chars().any(|ch| {
        matches!(ch as u32, 0x3400..=0x4dbf | 0x4e00..=0x9fff | 0xf900..=0xfaff | 0x20000..=0x2ffff | 0x30000..=0x323af)
    })
}

pub fn normalized_sentence_key(text: &str) -> String {
    let mut key = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let replacement = match key.chars().last() {
        Some('.') => Some('\u{3002}'),
        Some('?') => Some('\u{ff1f}'),
        Some('!') => Some('\u{ff01}'),
        _ => None,
    };
    if let Some(replacement) = replacement {
        key.pop();
        key.push(replacement);
    }
    key
}
