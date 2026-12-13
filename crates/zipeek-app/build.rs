use std::{
    env::{var, var_os},
    ffi::OsStr,
    fs,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
};

fn require_no_wal(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
        Ok(_) => Err(io::Error::other(format!(
            "Dictionary WAL exists at {}. Close Zipeek and recover/checkpoint the matching database before building. If DuckDB rejects the WAL as mismatched, back up the database and move the WAL aside before retrying. No files were removed.",
            path.display()
        ))),
    }
}

fn protect_dictionary_resources() -> io::Result<()> {
    let out_dir = PathBuf::from(var_os("OUT_DIR").expect("Cargo output directory"));
    let target = out_dir
        .ancestors()
        .find(|path| path.file_name() == Some(OsStr::new("build")))
        .and_then(Path::parent)
        .ok_or_else(|| io::Error::other("Cannot resolve Tauri resource target directory"))?;
    let manifest = PathBuf::from(var_os("CARGO_MANIFEST_DIR").expect("Cargo manifest directory"));
    let resource = if var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        "binaries/android/dictionary/hanzi.duckdb.wal"
    } else {
        "binaries/dictionary/hanzi.duckdb.wal"
    };
    require_no_wal(&manifest.join(resource))?;
    require_no_wal(&target.join("dictionary/hanzi.duckdb.wal"))
}

fn main() {
    assert!(
        var("PROFILE").as_deref() != Ok("release") || !tauri_build::is_dev(),
        "Release packages require embedded frontend assets. Use cargo tauri build, or enable --features tauri/custom-protocol with Cargo."
    );

    if var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        let target = var("TARGET").expect("Cargo target triple");

        let path = format!("$ORIGIN/../lib/zipeek:$ORIGIN/../../native/{target}/duckdb");

        println!("cargo:rustc-link-arg=-Wl,-rpath,{path}");
    }

    protect_dictionary_resources().expect("Refusing unsafe dictionary resource copy");
    tauri_build::build();
}
