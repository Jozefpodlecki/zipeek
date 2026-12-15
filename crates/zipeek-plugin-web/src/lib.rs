#[cfg(all(
    target_arch = "wasm32",
    any(
        feature = "ai-context",
        feature = "appearance-context",
        feature = "browser-context",
        feature = "dictionary-context",
        feature = "hanzi-context",
        feature = "notifications-context",
        feature = "preferences-context",
        feature = "speech-context",
        feature = "word-set-context",
    )
))]
pub mod contexts;

#[cfg(all(target_arch = "wasm32", feature = "presentation"))]
pub mod presentation;

#[cfg(all(target_arch = "wasm32", feature = "speech-controls"))]
pub mod speech;

#[cfg(all(target_arch = "wasm32", feature = "product-composition"))]
mod product;
#[cfg(all(target_arch = "wasm32", feature = "product-composition"))]
pub use product::ProductComposition;

#[cfg(all(target_arch = "wasm32", feature = "practice"))]
pub mod practice;

mod contribution;
mod registry;

pub use contribution::*;
pub use registry::*;
