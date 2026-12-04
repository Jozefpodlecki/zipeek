pub(super) fn display_pinyin(value: &str) -> String {
    value
        .split_whitespace()
        .map(display_syllable)
        .collect::<Vec<_>>()
        .join(" ")
}

fn display_syllable(syllable: &str) -> String {
    let Some(tone) = syllable
        .chars()
        .last()
        .and_then(|c| c.to_digit(10))
        .filter(|tone| (1..=5).contains(tone))
    else {
        return syllable.to_owned();
    };
    let base = &syllable[..syllable.len() - 1];
    if base.is_empty()
        || !base
            .chars()
            .all(|c| c.is_ascii_alphabetic() || matches!(c, 'ü' | 'Ü' | ':'))
    {
        return syllable.to_owned();
    }
    let base = base
        .replace("u:", "ü")
        .replace("U:", "Ü")
        .replace('v', "ü")
        .replace('V', "Ü");
    let mut chars: Vec<char> = base.chars().collect();
    let lower = chars
        .iter()
        .map(|c| c.to_lowercase().next().unwrap_or(*c))
        .collect::<Vec<_>>();
    let index = lower
        .iter()
        .position(|c| *c == 'a')
        .or_else(|| lower.iter().position(|c| *c == 'e'))
        .or_else(|| lower.windows(2).position(|c| c == ['o', 'u']))
        .or_else(|| {
            lower
                .iter()
                .rposition(|c| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'ü'))
        });
    let Some(index) = index else {
        return syllable.to_owned();
    };
    if tone == 5 {
        return base;
    }
    let variants = match chars[index] {
        'a' => "āáǎà",
        'e' => "ēéěè",
        'i' => "īíǐì",
        'o' => "ōóǒò",
        'u' => "ūúǔù",
        'ü' => "ǖǘǚǜ",
        'A' => "ĀÁǍÀ",
        'E' => "ĒÉĚÈ",
        'I' => "ĪÍǏÌ",
        'O' => "ŌÓǑÒ",
        'U' => "ŪÚǓÙ",
        'Ü' => "ǕǗǙǛ",
        _ => return syllable.to_owned(),
    };
    chars[index] = variants
        .chars()
        .nth((tone - 1) as usize)
        .unwrap_or(chars[index]);
    chars.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn marks_numeric_pinyin_without_changing_acronyms_or_numbers() {
        assert_eq!(display_pinyin("B xing2 chao1 sheng1"), "B xíng chāo shēng");
        assert_eq!(display_pinyin("nv3 peng2 you5"), "nǚ péng you");
        assert_eq!(display_pinyin("Ai4 yin1 si1 tan3"), "Ài yīn sī tǎn");
        assert_eq!(display_pinyin("21 san1"), "21 sān");
    }
}
