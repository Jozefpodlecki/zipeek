pub mod service;

pub const AI_PORT: u16 = 1430;
pub const IMAGE_PORT: u16 = 1431;
pub const SPEECH_PORT: u16 = 8799;
pub const AI_URL: &str = "https://localhost:1430/v1/";
pub const IMAGE_URL: &str = "https://localhost:1431";
pub const SPEECH_URL: &str = "https://localhost:8799";
pub const SPEECH_LIVE_URL: &str = "wss://localhost:8799/v1/stt/live";

pub fn is_managed_ai_url(url: &str) -> bool {
    matches!(url.trim(), AI_URL | "https://localhost:1430/v1")
}

pub fn is_previous_managed_ai_url(url: &str) -> bool {
    matches!(url.trim(), "http://127.0.0.1:1430/v1" | "http://127.0.0.1:1430/v1/")
}

pub fn is_previous_managed_image_url(url: &str) -> bool {
    matches!(url.trim(), "http://127.0.0.1:1431" | "http://127.0.0.1:1431/")
}

#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
mod certificates;
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
mod paired_client;
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
mod transport;
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use certificates::{CertificateDirectory, LanServerTls};
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use paired_client::PairedClientTls;
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use transport::{BlockingClientStream, ClientTls, DeadlineSocket, ServerTls, TlsListener};

#[cfg(all(feature = "native", not(target_arch = "wasm32"), any(test, feature = "fixtures")))]
mod fixture;
#[cfg(all(feature = "native", not(target_arch = "wasm32"), any(test, feature = "fixtures")))]
pub use fixture::TlsFixture;
