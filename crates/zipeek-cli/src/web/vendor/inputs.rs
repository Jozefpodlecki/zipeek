use crate::cli::WEB_ROOT;
use std::collections::BTreeSet;
use std::env::consts::ARCH;
use std::ffi::OsStr;
use std::path::Component;
use super::*;
use crate::error::Result;
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) fn web_root(root: &Path) -> PathBuf {
    root.join(WEB_ROOT)
}

pub(super) fn package_version(root: &Path) -> Result<String> {
    let data: Value = serde_json::from_slice(&fs::read(root.join("package.json"))?)?;
    Ok(data["version"]
        .as_str()
        .ok_or("npm package version is missing")?
        .to_string())
}

pub(super) fn check_version(root: &Path, expected: &str) -> Result<()> {
    let actual = package_version(root).unwrap_or_else(|_| "not installed".to_string());
    if actual != expected {
        return Err(format!(
            "Expected npm package {} at {}, got {actual}. Run cargo make setup",
            expected,
            root.display()
        )
        .into());
    }
    Ok(())
}

pub(super) fn module_roots(web: &Path) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    let modules = web.join("node_modules");
    (
        modules.join("@duckdb/duckdb-wasm"),
        modules.join("apache-arrow"),
        modules.join("chart.js"),
        modules.join("esbuild"),
    )
}

pub(super) fn esbuild_executable(web: &Path) -> Result<PathBuf> {
    let modules = web.join("node_modules");
    let executable = if cfg!(windows) {
        let arch = match ARCH {
            "x86" => "ia32",
            "x86_64" => "x64",
            "aarch64" => "arm64",
            other => return Err(format!("Unsupported esbuild architecture: {other}").into()),
        };
        modules.join(format!("@esbuild/win32-{arch}/esbuild.exe"))
    } else {
        modules.join("esbuild/bin/esbuild")
    };
    if !executable.is_file() {
        return Err(format!(
            "Missing esbuild executable {}. Run cargo make setup",
            executable.display()
        )
        .into());
    }
    Ok(executable)
}

pub(super) fn inputs(web: &Path, asset: Asset) -> Result<Vec<PathBuf>> {
    let (duckdb, arrow, chart, esbuild) = module_roots(web);
    check_version(&esbuild, ESBUILD_VERSION)?;
    let mut paths = vec![
        web.join("package-lock.json"),
        esbuild.join("package.json"),
        esbuild_executable(web)?,
    ];
    match asset {
        Asset::Duckdb => {
            check_version(&duckdb, DUCKDB_VERSION)?;
            paths.extend([
                web.join("vendor-src/duckdb.mjs"),
                duckdb.join("package.json"),
                duckdb.join("dist/duckdb-browser.mjs"),
                duckdb.join("dist/duckdb-base.wasm"),
                duckdb.join("dist/duckdb-browser-base.worker.js"),
                arrow.join("package.json"),
                arrow.join("NOTICE.txt"),
            ]);
            paths.push(license(
                &duckdb,
                Some(&web.join("vendor-src/DUCKDB-LICENSE.txt")),
            )?);
            paths.push(license(&arrow, None)?);
        }
        Asset::Summary => {
            check_version(&chart, CHART_VERSION)?;
            let color = web.join("node_modules/@kurkle/color");
            paths.extend([
                chart.join("package.json"),
                chart.join("dist/chart.js"),
                color.join("package.json"),
            ]);
            for module in [&chart, &esbuild, &color] {
                paths.push(license(module, None)?);
            }
        }
    }
    for path in &paths {
        if !path.is_file() {
            let action = if path.starts_with(web.join("node_modules")) {
                "Run cargo make setup"
            } else {
                "Restore the required source file"
            };
            return Err(
                format!("Missing required vendor input {}. {action}", path.display()).into(),
            );
        }
    }
    Ok(paths)
}

fn bundle_inputs(web: &Path, output: &Path) -> Result<Vec<PathBuf>> {
    let metadata: Value = serde_json::from_slice(&fs::read(output.join("bundle-meta.json"))?)?;
    let inputs = metadata["inputs"]
        .as_object()
        .ok_or("Invalid esbuild input manifest")?;
    let mut paths = Vec::new();
    for name in inputs.keys() {
        let path = Path::new(name);
        if !(path.starts_with("node_modules") || path == Path::new("vendor-src/duckdb.mjs"))
            || path
                .components()
                .any(|part| !matches!(part, Component::Normal(_)))
        {
            return Err(format!("Unexpected esbuild input: {name}").into());
        }
        paths.push(web.join(path));
    }
    Ok(paths)
}

fn dependency_notice_paths(web: &Path, output: &Path) -> Result<Vec<PathBuf>> {
    let mut packages = BTreeSet::new();
    for input in bundle_inputs(web, output)? {
        if input == web.join("vendor-src/duckdb.mjs") {
            continue;
        }
        let package = input
            .ancestors()
            .find(|path| {
                path.parent().is_some_and(|parent| {
                    let scoped = |name: &OsStr| name.to_string_lossy().starts_with('@');
                    let unscoped_package = parent
                        .file_name()
                        .is_some_and(|name| name == "node_modules")
                        && !path.file_name().is_some_and(scoped);
                    let scoped_package = parent.file_name().is_some_and(scoped)
                        && parent
                            .parent()
                            .and_then(Path::file_name)
                            .is_some_and(|name| name == "node_modules");
                    unscoped_package || scoped_package
                })
            })
            .ok_or("Cannot resolve bundled npm package")?;
        packages.insert(package.to_owned());
    }
    let mut notices = Vec::new();
    for package in packages {
        let fallback = web.join("vendor-src/DUCKDB-LICENSE.txt");
        let duckdb = package == web.join("node_modules/@duckdb/duckdb-wasm");
        notices.push(license(&package, duckdb.then_some(fallback.as_path()))?);
        for entry in fs::read_dir(&package)? {
            let path = entry?.path();
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("")
                .to_ascii_uppercase();
            if path.is_file() && (name == "NOTICE" || name.starts_with("NOTICE.")) {
                notices.push(path);
            }
        }
    }
    notices.sort();
    notices.dedup();
    Ok(notices)
}

pub(super) fn write_dependency_notices(web: &Path, output: &Path) -> Result<()> {
    let mut notices = String::new();
    for path in dependency_notice_paths(web, output)? {
        notices.push_str(&format!(
            "\n--- {} ---\n",
            path.strip_prefix(web)?.display()
        ));
        notices.push_str(&fs::read_to_string(path)?);
        notices.push('\n');
    }
    fs::write(output.join("DEPENDENCY-NOTICES.txt"), notices)?;
    Ok(())
}

pub(super) fn prepared_inputs(web: &Path, asset: Asset) -> Result<Vec<PathBuf>> {
    let output = web.join("static/vendor").join(asset.name());
    let mut paths = inputs(web, asset)?;
    paths.extend(bundle_inputs(web, &output)?);
    paths.extend(dependency_notice_paths(web, &output)?);
    paths.sort();
    paths.dedup();
    Ok(paths)
}

pub(super) fn license(module: &Path, fallback: Option<&Path>) -> Result<PathBuf> {
    if module.is_dir() {
        for entry in fs::read_dir(module)? {
            let path = entry?.path();
            let name = path
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or("")
                .to_ascii_uppercase();
            if path.is_file() && (name == "LICENSE" || name.starts_with("LICENSE.")) {
                return Ok(path);
            }
        }
    }
    if let Some(path) = fallback {
        return Ok(path.to_path_buf());
    }
    Err(format!("Missing license for {}", module.display()).into())
}
