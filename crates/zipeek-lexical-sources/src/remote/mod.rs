mod client;
mod projection;
mod settings;
mod shufa;
mod taiwan_mandarin;

#[cfg(test)]
mod tests;

pub use client::RemoteSource;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RemoteEnabled(bool);

impl RemoteEnabled {
    pub const fn new(enabled: bool) -> Self {
        Self(enabled)
    }

    pub const fn enabled(self) -> bool {
        self.0
    }
}
