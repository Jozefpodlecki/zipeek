use std::{fs, path::Path, process, time::{SystemTime, UNIX_EPOCH}};

use sha2::{Digest, Sha256};

use crate::error::Result;
use super::{libraries, toolchain::{API, CMAKE, NDK, TARGET, Toolchain, execute, output}};

const ENGINE_REVISION: &str = "d54cbbe3df17e8e5ce68312f483b4155836112aa";
const FTS_REVISION: &str = "2266e67d01c737cb65114e77c7c672e58869a635";

pub fn build(root: &Path, tools: &Toolchain, jobs: usize) -> Result<()> {
    tools.check_native_build()?;
    let work = root.join("target/android-duckdb");
    let source = work.join("source");
    let build = work.join("build");
    prepare_source(tools, &source)?;
    let fts = build.join("_deps/fts_extension_fc-src");
    let fingerprint = build.join("fts-source.sha256");
    if fingerprint.exists() {
        verify_fts_cache(tools, &fts, &fingerprint)?;
    } else if fts.exists() {
        return Err(format!("Unverified FTS checkout at {}; move the Android build directory aside before retrying", fts.display()).into());
    }
    configure(tools, &source, &build)?;
    verify_revision(tools, &fts, FTS_REVISION)?;
    if fingerprint.exists() {
        verify_fts_cache(tools, &fts, &fingerprint)?;
    } else {
        fs::write(&fingerprint, fts_fingerprint(tools, &fts)?)?;
    }
    execute(tools.command(&tools.cmake)
        .arg("--build").arg(&build)
        .args(["--config", "Release", "--target", "duckdb", "--parallel"])
        .arg(jobs.to_string()))?;
    verify_fts_cache(tools, &fts, &fingerprint)?;
    stage_build(root, tools, &source, &build)
}

fn prepare_source(tools: &Toolchain, source: &Path) -> Result<()> {
    if !source.exists() {
        let parent = source.parent().ok_or("Missing DuckDB source parent")?;
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let pending = parent.join(format!("source-download-{}-{nonce}", process::id()));
        fs::create_dir(&pending)?;
        let result = (|| -> Result<()> {
            execute(tools.command("git").args([
                "clone", "--no-checkout", "https://github.com/duckdb/duckdb.git",
            ]).arg(&pending))?;
            execute(tools.command("git").current_dir(&pending).args([
                "checkout", "--detach", ENGINE_REVISION,
            ]))?;
            execute(tools.command("git").current_dir(&pending).args([
                "submodule", "update", "--init", "--recursive",
            ]))?;
            verify_revision(tools, &pending, ENGINE_REVISION)?;
            fs::rename(&pending, source)?;
            Ok(())
        })();
        if result.is_err() {
            eprintln!("Interrupted source preparation retained at {}", pending.display());
        }
        result?;
    }
    verify_revision(tools, source, ENGINE_REVISION)?;
    let status = output(tools.command("git").current_dir(source).args([
        "status", "--porcelain", "--untracked-files=all",
    ]))?;
    if !status.trim().is_empty() {
        return Err("Cached DuckDB source checkout is not clean".into());
    }
    Ok(())
}

fn verify_revision(tools: &Toolchain, source: &Path, expected: &str) -> Result<()> {
    let revision = output(tools.command("git").current_dir(source).args(["rev-parse", "HEAD"]))?;
    if revision.trim() != expected {
        return Err(format!("Unexpected revision in {}: expected {expected}, got {}", source.display(), revision.trim()).into());
    }
    Ok(())
}

fn fts_fingerprint(tools: &Toolchain, source: &Path) -> Result<String> {
    verify_revision(tools, source, FTS_REVISION)?;
    let untracked = output(tools.command("git").current_dir(source).args([
        "ls-files", "--others", "--exclude-standard",
    ]))?;
    if !untracked.trim().is_empty() {
        return Err(format!("Unexpected untracked FTS sources in {}", source.display()).into());
    }
    let diff = output(tools.command("git").current_dir(source).args([
        "-c", "core.autocrlf=false", "diff", "--binary", "--no-ext-diff", "HEAD", "--",
    ]))?;
    Ok(Sha256::digest(diff.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

fn verify_fts_cache(tools: &Toolchain, source: &Path, fingerprint: &Path) -> Result<()> {
    if fs::read_to_string(fingerprint)? != fts_fingerprint(tools, source)? {
        return Err("Cached patched FTS source changed; inspect or move the Android build directory aside".into());
    }
    Ok(())
}

fn configure(tools: &Toolchain, source: &Path, build: &Path) -> Result<()> {
    execute(tools.command(&tools.cmake)
        .arg("-S").arg(source).arg("-B").arg(build)
        .args(["-G", "Ninja"])
        .arg(format!("-DCMAKE_TOOLCHAIN_FILE={}", tools.ndk.join("build/cmake/android.toolchain.cmake").display()))
        .arg(format!("-DCMAKE_MAKE_PROGRAM={}", tools.ninja.display()))
        .arg(format!("-DANDROID_PLATFORM=android-{API}"))
        .args([
            "-DANDROID_ABI=arm64-v8a",
            "-DANDROID_STL=c++_shared",
            "-DCMAKE_BUILD_TYPE=Release",
            "-DCMAKE_C_FLAGS_RELEASE=-O3 -DNDEBUG -g0",
            "-DCMAKE_CXX_FLAGS_RELEASE=-O3 -DNDEBUG -g0",
            "-DCMAKE_SHARED_LINKER_FLAGS_RELEASE=-Wl,--gc-sections -Wl,--strip-debug",
            "-DDUCKDB_EXPLICIT_PLATFORM=linux_arm64_android",
            "-DDUCKDB_EXTRA_LINK_FLAGS=-llog",
            "-DBUILD_JEMALLOC=0",
            "-DBUILD_UNITTESTS=0",
            "-DBUILD_SHELL=0",
            "-DVCPKG_BUILD=OFF",
            "-DBUILD_EXTENSIONS=core_functions;fts;json",
            "-DSTATICALLY_LINK_EXTENSIONS=core_functions;fts;json",
        ]))
}

fn stage_build(root: &Path, tools: &Toolchain, source: &Path, build: &Path) -> Result<()> {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let stage = root.join("target/android-duckdb").join(format!("stage-{}-{nonce}", process::id()));
    fs::create_dir(&stage)?;
    let result = (|| -> Result<()> {
        for name in libraries::FILES {
            let input = match name {
                "libduckdb.so" => build.join("src/libduckdb.so"),
                "libc++_shared.so" => tools.bin.join("../sysroot/usr/lib/aarch64-linux-android/libc++_shared.so"),
                _ => source.join("src/include").join(name),
            };
            let output = stage.join(name);
            fs::copy(input, &output)?;
            if name.ends_with(".so") {
                execute(tools.command(tools.bin.join("llvm-strip.exe")).arg("--strip-unneeded").arg(output))?;
            }
        }
        verify_dependencies(tools, &stage)?;
        let provenance = format!("engine={ENGINE_REVISION};fts={FTS_REVISION};ndk={NDK};cmake={CMAKE};api={API};target={TARGET};release=-O3,-g0;static=core_functions,fts,json;strip=unneeded");
        libraries::install(root, &stage, &provenance)
    })();
    if let Err(error) = fs::remove_dir_all(&stage) {
        eprintln!("Could not remove native build staging {}: {error}", stage.display());
    }
    result
}

pub(super) fn verify_dependencies(tools: &Toolchain, stage: &Path) -> Result<()> {
    for name in ["libduckdb.so", "libc++_shared.so"] {
        let entries = output(
            tools.command(tools.bin.join("llvm-readelf.exe"))
                .arg("-d")
                .arg(stage.join(name)),
        )?;
        validate_dependencies(name, &entries)?;
    }
    Ok(())
}

fn validate_dependencies(name: &str, entries: &str) -> Result<()> {
    let mut libc = false;
    let mut shared_cpp = false;
    for line in entries.lines().filter(|line| line.contains("(NEEDED)")) {
        let dependency = line
            .split_once('[')
            .and_then(|(_, tail)| tail.split_once(']'))
            .map(|(name, _)| name)
            .ok_or("Invalid ELF dependency output")?;
        match dependency {
            "libc.so" => libc = true,
            "libc++_shared.so" if name == "libduckdb.so" => shared_cpp = true,
            "libm.so" | "libdl.so" | "liblog.so" | "libandroid.so" => {}
            _ => return Err(format!("Unexpected native dependency {dependency} in {name}").into()),
        }
    }
    if !libc || (name == "libduckdb.so" && !shared_cpp) {
        return Err(format!("Missing expected Android runtime dependencies in {name}").into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_known_android_dependency_set() {
        let entries = "(NEEDED) Shared library: [libdl.so]\n(NEEDED) Shared library: [libm.so]\n(NEEDED) Shared library: [libc++_shared.so]\n(NEEDED) Shared library: [libc.so]";
        assert!(validate_dependencies("libduckdb.so", entries).is_ok());
        assert!(validate_dependencies("libduckdb.so", "(NEEDED) [libc.so.6]").is_err());
        assert!(validate_dependencies("libduckdb.so", "(NEEDED) [libc.so]").is_err());
        assert!(validate_dependencies("libc++_shared.so", "(NEEDED) [libc.so]").is_ok());
        assert!(validate_dependencies("libc++_shared.so", "").is_err());
    }
}
