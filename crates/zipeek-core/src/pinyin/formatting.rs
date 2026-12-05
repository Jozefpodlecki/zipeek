use super::{decode_letter, syllables};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PinyinTone {
    First,
    Second,
    Third,
    Fourth,
    Neutral,
}

impl PinyinTone {
    pub const ALL: [Self; 5] = [
        Self::First,
        Self::Second,
        Self::Third,
        Self::Fourth,
        Self::Neutral,
    ];

    pub fn from_digit(digit: char) -> Option<Self> {
        match digit {
            '1' => Some(Self::First),
            '2' => Some(Self::Second),
            '3' => Some(Self::Third),
            '4' => Some(Self::Fourth),
            '5' => Some(Self::Neutral),
            _ => None,
        }
    }
}

fn spelling(value: &str) -> Option<String> {
    let mut result = String::new();
    for ch in value.to_lowercase().replace("u:", "v").chars() {
        if ch == '\u{308}' && result.ends_with('u') {
            result.pop();
            result.push('v');
        } else if super::combining_tone(ch).is_some() && !result.is_empty() {
            continue;
        } else {
            let base = decode_letter(ch).base;
            if !base.is_ascii_lowercase() {
                return None;
            }
            result.push(base);
        }
    }
    (!result.is_empty()).then_some(result)
}

pub fn pinyin_candidates(prefix: &str, limit: usize) -> Vec<String> {
    let Some(base) = spelling(prefix) else {
        return Vec::new();
    };
    if limit == 0 {
        return Vec::new();
    }
    let mut result = Vec::new();
    if syllables::is_syllable(&base) {
        result.push(base.clone());
    }
    let remaining = limit - result.len();
    result.extend(
        syllables::inventory()
            .filter(|s| *s != base.as_str() && s.starts_with(&base))
            .take(remaining)
            .map(str::to_owned),
    );
    result
}

pub fn format_pinyin_syllable(value: &str, tone: PinyinTone) -> Option<String> {
    let base = spelling(value)?;
    if !syllables::is_syllable(&base) {
        return None;
    }
    let mut letters: Vec<char> = base
        .chars()
        .map(|ch| if ch == 'v' { 'ü' } else { ch })
        .collect();
    if tone == PinyinTone::Neutral {
        if !letters
            .iter()
            .any(|&ch| matches!(ch, 'a' | 'e' | 'i' | 'o' | 'u' | 'ü'))
        {
            return None;
        }
        return Some(letters.into_iter().collect());
    }
    let position = letters
        .iter()
        .position(|&ch| ch == 'a')
        .or_else(|| letters.iter().position(|&ch| ch == 'e'))
        .or_else(|| letters.windows(2).position(|pair| pair == ['o', 'u']))
        .or_else(|| {
            letters
                .iter()
                .rposition(|&ch| matches!(ch, 'i' | 'o' | 'u' | 'ü'))
        })
        .or_else(|| letters.iter().position(|&ch| matches!(ch, 'm' | 'n')))?;
    let index = match tone {
        PinyinTone::First => 0,
        PinyinTone::Second => 1,
        PinyinTone::Third => 2,
        PinyinTone::Fourth => 3,
        PinyinTone::Neutral => return None,
    };
    let marks = match letters[position] {
        'a' => "āáǎà",
        'e' => "ēéěè",
        'i' => "īíǐì",
        'o' => "ōóǒò",
        'u' => "ūúǔù",
        'ü' => "ǖǘǚǜ",
        _ => {
            let mark = ['\u{304}', '\u{301}', '\u{30c}', '\u{300}'][index];
            letters.insert(position + 1, mark);
            return Some(letters.into_iter().collect());
        }
    };
    letters[position] = marks.chars().nth(index)?;
    Some(letters.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::normalize_for_comparison;

    #[test]
    fn tone_marks_follow_syllable_rules_and_existing_comparison() {
        for (base, tone, marked, numeric) in [
            ("shang", PinyinTone::First, "shāng", "shang1"),
            ("di", PinyinTone::Fourth, "dì", "di4"),
            ("liu", PinyinTone::Second, "liú", "liu2"),
            ("gui", PinyinTone::Third, "guǐ", "gui3"),
            ("nv", PinyinTone::Third, "nǚ", "nv3"),
            ("nu:", PinyinTone::Fourth, "nǜ", "nv4"),
            ("ou", PinyinTone::Third, "ǒu", "ou3"),
            ("ma", PinyinTone::Neutral, "ma", "ma5"),
            ("shàng", PinyinTone::Second, "sháng", "shang2"),
        ] {
            let result = format_pinyin_syllable(base, tone).expect("valid syllable");
            assert_eq!(result, marked);
            assert_eq!(
                normalize_for_comparison(&result),
                normalize_for_comparison(numeric)
            );
        }
    }

    #[test]
    fn inventory_suggestions_are_exact_first_and_bounded() {
        assert_eq!(
            pinyin_candidates("shang", 3).first().map(String::as_str),
            Some("shang")
        );
        let candidates = pinyin_candidates("sh", 3);
        assert_eq!(candidates.len(), 3);
        assert!(
            candidates
                .iter()
                .all(|candidate| candidate.starts_with("sh"))
        );
        assert!(pinyin_candidates("xyz", 3).is_empty());
        assert!(pinyin_candidates("di", 0).is_empty());
        assert_eq!(format_pinyin_syllable("xyz", PinyinTone::First), None);
    }
}
