use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MosaicOptions {
    pub pairs: u8,
    pub length: u8,
    pub pinyin: bool,
}
impl Default for MosaicOptions {
    fn default() -> Self {
        Self {
            pairs: 8,
            length: 0,
            pinyin: false,
        }
    }
}
impl MosaicOptions {
    pub fn valid(self) -> bool {
        (2..=8).contains(&self.pairs) && self.length <= 4
    }
}
