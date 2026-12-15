#[cfg(target_arch = "wasm32")]
mod contribution;
#[cfg(target_arch = "wasm32")]
mod exercises;
#[cfg(target_arch = "wasm32")]
mod recognition;
#[cfg(target_arch = "wasm32")]
mod studio;
#[cfg(target_arch = "wasm32")]
mod write_page;

#[cfg(target_arch = "wasm32")]
pub use contribution::HANZI_PLUGIN;
