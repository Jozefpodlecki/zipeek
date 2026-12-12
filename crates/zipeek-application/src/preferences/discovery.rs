use serde::{Deserialize, Serialize};
use zipeek_core::seeded_random::SeededRandom;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscoveryMode {
    Image,
    Audio,
    Text,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DiscoveryPreferences {
    pub images: bool,
    pub audio: bool,
    pub text: bool,
    pub reveal_meaning: bool,
    pub reveal_pinyin: bool,
    pub autoplay: bool,
}

impl Default for DiscoveryPreferences {
    fn default() -> Self {
        Self {
            images: true,
            audio: true,
            text: false,
            reveal_meaning: false,
            reveal_pinyin: false,
            autoplay: false,
        }
    }
}

impl DiscoveryPreferences {
    pub fn modes(self, seed: u64) -> Vec<DiscoveryMode> {
        let mut modes = Vec::new();
        if self.images {
            modes.push(DiscoveryMode::Image);
        }
        if self.audio {
            modes.push(DiscoveryMode::Audio);
        }
        if self.text {
            modes.push(DiscoveryMode::Text);
        }
        SeededRandom::new(seed).shuffle(&mut modes);
        if !modes.contains(&DiscoveryMode::Text) {
            modes.push(DiscoveryMode::Text);
        }
        modes
    }
}

#[cfg(test)]
mod tests {
    use super::{DiscoveryMode, DiscoveryPreferences};

    #[test]
    fn disabled_media_never_appear_and_text_is_always_a_fallback() {
        let preferences = DiscoveryPreferences {
            images: false,
            audio: false,
            text: false,
            ..Default::default()
        };
        assert_eq!(preferences.modes(42), vec![DiscoveryMode::Text]);
        let preferences = DiscoveryPreferences {
            images: false,
            audio: true,
            text: false,
            ..Default::default()
        };
        assert_eq!(
            preferences.modes(42),
            vec![DiscoveryMode::Audio, DiscoveryMode::Text]
        );
    }

    #[test]
    fn mixed_mode_order_is_reproducible() {
        let preferences = DiscoveryPreferences::default();
        assert_eq!(preferences.modes(42), preferences.modes(42));
        assert!((0..100).all(|seed| preferences.modes(seed).last() == Some(&DiscoveryMode::Text)));
        for mode in [DiscoveryMode::Image, DiscoveryMode::Audio] {
            assert!((0..100).any(|seed| preferences.modes(seed).first() == Some(&mode)));
        }
    }
}
