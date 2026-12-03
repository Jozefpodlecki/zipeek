#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(any(target_arch = "wasm32", test))]
mod error;
#[cfg(any(target_arch = "wasm32", test))]
mod evidence;
#[cfg(any(target_arch = "wasm32", test))]
mod runtime;
#[cfg(any(target_arch = "wasm32", test))]
mod wire;

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    eprintln!("The pedagogy worker requires wasm32-unknown-unknown");
}

#[cfg(target_arch = "wasm32")]
fn main() {}
