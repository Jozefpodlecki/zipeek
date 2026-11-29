use std::collections::BTreeSet;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct HanziFont {
    pub key: &'static str,
    pub name: &'static str,
}

pub(crate) const HANZI_FONTS: [HanziFont; 10] = [
    HanziFont {
        key: "system",
        name: "System",
    },
    HanziFont {
        key: "sans",
        name: "Sans-serif",
    },
    HanziFont {
        key: "serif",
        name: "Serif",
    },
    HanziFont {
        key: "calligraphy",
        name: "Calligraphy",
    },
    HanziFont {
        key: "lxgw-wenkai",
        name: "LXGW WenKai",
    },
    HanziFont {
        key: "ma-shan-zheng",
        name: "Ma Shan Zheng",
    },
    HanziFont {
        key: "zcool-xiaowei",
        name: "ZCOOL XiaoWei",
    },
    HanziFont {
        key: "long-cang",
        name: "Long Cang",
    },
    HanziFont {
        key: "noto-serif-sc",
        name: "Noto Serif SC",
    },
    HanziFont {
        key: "zcool-kuaile",
        name: "ZCOOL KuaiLe",
    },
];

impl HanziFont {
    pub(crate) fn from_key(key: &str) -> Self {
        HANZI_FONTS
            .iter()
            .find(|font| font.key == key)
            .copied()
            .unwrap_or(HANZI_FONTS[0])
    }
}

pub(crate) fn font_name(key: &str) -> &'static str {
    HANZI_FONTS
        .iter()
        .find(|font| font.key == key)
        .map(|font| font.name)
        .unwrap_or("System")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_font_has_distinct_persisted_key() {
        let mut keys = BTreeSet::new();
        for font in HANZI_FONTS {
            assert!(keys.insert(font.key));
            assert!(!font.name.is_empty());
        }
        assert_eq!(keys.len(), 10);
    }

    #[test]
    fn unknown_font_is_not_misrepresented() {
        assert_eq!(font_name("invalid"), "System");
        assert_eq!(font_name("lxgw-wenkai"), "LXGW WenKai");
    }
}

pub(crate) const CHARACTER_SIZES: [(&str, &str); 3] = [
    ("normal", "Standard"),
    ("large", "Large"),
    ("extra-large", "Extra large"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CharacterSize {
    Normal,
    Large,
    ExtraLarge,
}

impl CharacterSize {
    pub(crate) fn from_key(key: &str) -> Self {
        match key {
            "large" => Self::Large,
            "extra-large" => Self::ExtraLarge,
            _ => Self::Normal,
        }
    }

    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Large => "large",
            Self::ExtraLarge => "extra-large",
        }
    }
}

pub(crate) fn character_size(value: &str) -> &'static str {
    CHARACTER_SIZES
        .iter()
        .find(|(key, _)| *key == value)
        .map(|(key, _)| *key)
        .unwrap_or("normal")
}

#[cfg(test)]
mod size_tests {
    use super::*;

    #[test]
    fn unsupported_sizes_return_safe_default() {
        assert_eq!(character_size("huge"), "normal");
        assert_eq!(character_size("large"), "large");
    }
}
