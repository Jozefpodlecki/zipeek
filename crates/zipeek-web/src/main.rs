#[cfg(not(target_arch = "wasm32"))]
fn main() {
    eprintln!("zipeek-web runs in a browser; build for wasm32-unknown-unknown");
}

#[cfg(target_arch = "wasm32")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    zipeek_web::run()
}
