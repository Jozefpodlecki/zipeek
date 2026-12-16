use crate::docs::build as build_docs;
use crate::pedagogy::build::pedagogy_worker;
use std::env::var_os;
use std::{
    fs::{self, File, OpenOptions},
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
    process,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::Deserialize;

use super::{libraries, toolchain::*, workflow};
use crate::{database::installed_native_dictionary, desktop::frontend::{self, BuildProfile, FrontendMode}, error::Result, integrity::hash_file};

pub const APP_ID: &str = "com.jozef.zipeek";
const APP: &str = "crates/zipeek-app";
const ANDROID: &str = "crates/zipeek-app/gen/android";

fn require_project(root: &Path) -> Result<()> {
    let project = root.join(ANDROID);
    for file in [
        "gradlew.bat",
        "gradle/wrapper/gradle-wrapper.jar",
        "settings.gradle",
        "app/build.gradle.kts",
        "app/src/main/AndroidManifest.xml",
        "app/src/main/java/com/jozef/zipeek/MainActivity.kt",
    ] {
        require_file(&project.join(file))?;
    }
    require_file(&root.join(APP).join("tauri.android.conf.json"))
}

fn regular_or_missing(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_file() => Ok(true),
        Ok(_) => Err(format!("Expected regular file at {}", path.display()).into()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

fn require_no_wal(path: &Path) -> Result<()> {
    let mut name = path.as_os_str().to_os_string();
    name.push(".wal");
    let wal = PathBuf::from(name);
    if regular_or_missing(&wal)? {
        return Err(format!("Dictionary WAL exists at {}; refusing to package or replace dictionary", wal.display()).into());
    }
    Ok(())
}

fn publish(destination: &Path, write: impl FnOnce(&mut File) -> Result<()>) -> Result<()> {
    let parent = destination.parent().ok_or("Missing Android staging parent")?;
    fs::create_dir_all(parent)?;
    regular_or_missing(destination)?;
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let pending = parent.join(format!(".android-stage-{}-{nonce}", process::id()));
    let mut file = OpenOptions::new().write(true).create_new(true).open(&pending)?;
    let result = write(&mut file).and_then(|_| {
        file.sync_all()?;
        Ok(())
    });
    drop(file);
    let result = result.and_then(|_| {
        fs::rename(&pending, destination)?;
        Ok(())
    });
    if result.is_err() && let Err(error) = fs::remove_file(&pending) {
        eprintln!("Could not remove incomplete Android staging {}: {error}", pending.display());
    }
    result
}

fn stage_file(source: &Path, destination: &Path, expected: &(u64, String)) -> Result<()> {
    if regular_or_missing(destination)? && hash_file(destination)? == *expected {
        return Ok(());
    }
    publish(destination, |file| {
        use sha2::{Digest, Sha256};
        use std::io::Read;
        let mut input = File::open(source)?;
        let mut digest = Sha256::new();
        let mut size = 0u64;
        let mut buffer = [0u8; 65536];
        loop {
            let count = input.read(&mut buffer)?;
            if count == 0 { break; }
            size += count as u64;
            if size > expected.0 { return Err("Android staging input grew during copy".into()); }
            digest.update(&buffer[..count]);
            file.write_all(&buffer[..count])?;
        }
        let checksum: String = digest
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();

        if size != expected.0 || checksum != expected.1 {
            return Err("Android staging checksum mismatch".into());
        }
        Ok(())
    })
}

pub fn prepare(root: &Path, tools: &Toolchain) -> Result<()> {
    require_project(root)?;
    libraries::verify(root)?;
    let native = libraries::directory(root);
    workflow::verify_dependencies(tools, &native)?;
    let dictionary = installed_native_dictionary(root)?;
    require_no_wal(&dictionary.path)?;
    let resources = root.join(APP).join("binaries/android/dictionary");
    let database = resources.join("hanzi.duckdb");
    require_no_wal(&database)?;
    let fingerprint = (dictionary.size_bytes, dictionary.sha256);
    stage_file(&dictionary.path, &database, &fingerprint)?;
    let manifest = serde_json::to_vec_pretty(&serde_json::json!({
        "size_bytes": fingerprint.0,
        "sha256": fingerprint.1,
    }))?;
    let manifest_path = resources.join("manifest.json");
    if !regular_or_missing(&manifest_path)? || fs::read(&manifest_path)? != manifest {
        publish(&manifest_path, |file| { file.write_all(&manifest)?; Ok(()) })?;
    }
    let jni = root.join(ANDROID).join("app/src/main/jniLibs/arm64-v8a");
    for name in ["libduckdb.so", "libc++_shared.so"] {
        let source = native.join(name);
        stage_file(&source, &jni.join(name), &hash_file(&source)?)?;
    }
    println!("Android dictionary and ARM64 JNI libraries prepared");
    Ok(())
}

pub fn build(root: &Path, tools: &Toolchain, debug: bool, bundle: bool) -> Result<()> {
    tools.check_application(root)?;
    prepare(root, tools)?;
    pedagogy_worker(root)?;
    build_docs(root)?;
    frontend::run(root, FrontendMode::Build(if debug { BuildProfile::Debug } else { BuildProfile::Release }))?;
    let mut command = tools.application_cargo(root, &libraries::directory(root))?;
    command.current_dir(root.join(APP)).args(["tauri", "android", "build", "--target", "aarch64"]);
    if bundle {
        command.arg("--aab");
    } else {
        command.args(["--apk", "--split-per-abi"]);
    }
    if debug {
        command.arg("--debug");
    }
    execute(&mut command)?;
    if bundle {
        println!("Android App Bundle outputs: {}", root.join(ANDROID).join("app/build/outputs/bundle").display());
    } else {
        println!("Android APK: {}", built_apk(root, debug)?.display());
    }
    Ok(())
}

#[derive(Deserialize)]
struct ApkMetadata {
    elements: Vec<ApkOutput>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApkOutput {
    output_file: String,
}

pub fn built_apk(root: &Path, debug: bool) -> Result<PathBuf> {
    let profile = if debug { "debug" } else { "release" };
    let directory = root.join(ANDROID).join("app/build/outputs/apk/arm64").join(profile);
    let metadata: ApkMetadata = serde_json::from_reader(File::open(directory.join("output-metadata.json"))?)?;
    let [entry] = metadata.elements.as_slice() else {
        return Err("Expected exactly one ARM64 APK output".into());
    };
    let path = Path::new(&entry.output_file);
    if path.components().count() != 1 || path.extension().and_then(|value| value.to_str()) != Some("apk") {
        return Err("Invalid Gradle APK output filename".into());
    }
    let path = directory.join(path);
    require_file(&path)?;
    Ok(path)
}

pub fn selected_apk(root: &Path, explicit: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(path) = explicit.or_else(|| var_os("ZIPEEK_ANDROID_APK").map(PathBuf::from)) {
        require_file(&path)?;
        return Ok(path.canonicalize()?);
    }
    built_apk(root, true)
}

pub fn verify(apk: &Path) -> Result<()> {
    use std::process::Command;
    use super::toolchain::{output, sdk_directory};
    let directory = sdk_directory()?.join("build-tools");
    let mut versions = Vec::new();
    for entry in fs::read_dir(&directory)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let Ok(version) = name.split('.').map(str::parse::<u32>).collect::<std::result::Result<Vec<_>, _>>() else { continue };
        if entry.path().join("aapt.exe").is_file() && entry.path().join("zipalign.exe").is_file() {
            versions.push((version, entry.path()));
        }
    }
    let (_, tools) = versions.into_iter().max_by(|left, right| left.0.cmp(&right.0))
        .ok_or("Install Android SDK Build-Tools with aapt and zipalign")?;
    let listing = output(Command::new(tools.join("aapt.exe")).arg("list").arg(apk))?;
    for required in [
        "lib/arm64-v8a/libduckdb.so",
        "lib/arm64-v8a/libc++_shared.so",
        "lib/arm64-v8a/libzipeek_app_lib.so",
        "assets/dictionary/hanzi.duckdb",
        "assets/dictionary/manifest.json",
    ] {
        if listing.lines().filter(|line| line.trim() == required).count() != 1 {
            return Err(format!("APK must contain exactly one {required}").into());
        }
    }
    if listing.lines().any(|line| {
        let line = line.trim();
        (line.starts_with("lib/") && !line.starts_with("lib/arm64-v8a/"))
            || line.ends_with(".duckdb_extension")
            || (line.ends_with(".duckdb") && line != "assets/dictionary/hanzi.duckdb")
    }) {
        return Err("APK contains unexpected ABI or database resources".into());
    }
    let badging = output(Command::new(tools.join("aapt.exe")).args(["dump", "badging"]).arg(apk))?;
    if !badging.lines().any(|line| line.starts_with("package: name='com.jozef.zipeek' "))
        || !badging.lines().any(|line| line.trim() == "sdkVersion:'28'")
    {
        return Err("APK application ID or minimum SDK does not match Zipeek Android".into());
    }
    execute(Command::new(tools.join("zipalign.exe")).args(["-c", "-P", "16", "4"]).arg(apk))?;
    println!("APK resource inventory, application identity and ZIP alignment verified: {}", apk.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_dictionary_wal_before_publication() -> Result<()> {
        let root = std::env::temp_dir().join(format!("zipeek-android-wal-{}-{}", process::id(), SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()));
        fs::create_dir(&root)?;
        let dictionary = root.join("hanzi.duckdb");
        fs::write(&dictionary, b"dictionary")?;
        assert!(require_no_wal(&dictionary).is_ok());
        let wal = root.join("hanzi.duckdb.wal");
        fs::write(&wal, b"wal")?;
        assert!(require_no_wal(&dictionary).is_err());
        assert_eq!(fs::read(&wal)?, b"wal");
        fs::remove_dir_all(root)?;
        Ok(())
    }
}
