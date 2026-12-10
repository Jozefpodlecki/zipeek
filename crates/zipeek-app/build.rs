use std::env::var;

fn main() {
    if var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        let target = var("TARGET").expect("Cargo target triple");

        let path = format!(
            "$ORIGIN/../lib/zipeek:$ORIGIN/../../native/{target}/duckdb"
        );

        println!("cargo:rustc-link-arg=-Wl,-rpath,{path}");
    }

    tauri_build::build();
}