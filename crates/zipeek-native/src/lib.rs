#[cfg(all(
    not(target_arch = "wasm32"),
    any(feature = "preferences", feature = "lan-gateway")
))]
mod atomic_file;

#[cfg(all(
    not(target_arch = "wasm32"),
    any(feature = "lan-gateway", feature = "paired-speech")
))]
pub mod pairing;

#[cfg(all(feature = "downloads", not(target_arch = "wasm32")))]
pub mod downloads;

#[cfg(all(not(target_arch = "wasm32"), feature = "lan-gateway"))]
pub mod gateway;

#[cfg(all(not(target_arch = "wasm32"), feature = "multiplayer"))]
pub mod multiplayer;
#[cfg(all(
    not(target_arch = "wasm32"),
    any(
        feature = "sidecars",
        feature = "ai",
        feature = "speech",
        feature = "image",
        feature = "remote-ai"
    )
))]
pub mod services;

#[cfg(all(feature = "database", not(target_arch = "wasm32")))]
pub mod database;
#[cfg(all(feature = "refinement", debug_assertions, not(target_arch = "wasm32")))]
pub mod lexical_sources;
#[cfg(all(feature = "refinement", debug_assertions, not(target_arch = "wasm32")))]
pub mod refinement;

#[cfg(all(target_os = "windows", any(feature = "database", feature = "speech")))]
mod desktop_paths;
#[cfg(all(feature = "preferences", not(target_arch = "wasm32")))]
pub mod preferences;
