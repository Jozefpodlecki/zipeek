pub(super) fn normalize_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(super) fn refine_translation(text: &str) -> String {
    let text = normalize_whitespace(text);
    let mut refined = String::with_capacity(text.len());
    let mut start = 0;
    for (index, marker) in text.match_indices("Lit.") {
        let before = text[..index].chars().next_back();
        let after = &text[index + marker.len()..];
        let begins_label = before.is_none_or(|character| {
            character.is_whitespace() || matches!(character, '(' | '"' | '“')
        });
        let ends_label = after
            .chars()
            .next()
            .is_none_or(|character| character.is_whitespace() || matches!(character, ':' | ';'));
        if begins_label && ends_label {
            refined.push_str(&text[start..index]);
            let mut remaining = after.trim_start();
            if let Some(translation) = remaining.strip_prefix([':', ';']) {
                remaining = translation.trim_start();
            }
            start = text.len() - remaining.len();
        }
    }
    refined.push_str(&text[start..]);
    normalize_whitespace(&refined)
}
