use tauri::{Context, Wry};

#[test]
#[ignore = "Requires --release --features tauri/custom-protocol and a built desktop frontend"]
fn release_frontend_assets_are_embedded() {
    assert!(!tauri::is_dev(), "Release frontend must not use devUrl");
    let context: Context<Wry> = tauri::generate_context!();
    let assets: Vec<_> = context
        .assets()
        .iter()
        .map(|(name, _)| name.into_owned())
        .collect();
    assert!(assets.iter().any(|name| name.ends_with("index.html")));
    assert!(assets.iter().any(|name| name.ends_with(".js")));
    assert!(assets.iter().any(|name| name.ends_with(".wasm")));
}
