use super::Asset;
use super::fingerprint::{stamp, verify, verify_all};
use super::inputs::{inputs, license, module_roots, web_root};
use crate::error::Result;
use std::{fs, path::Path, process::Command};

fn bundle(web: &Path, entry: &Path, output: &Path, filename: &str) -> Result<()> {
    let executable = super::inputs::esbuild_executable(web)?;
    let relative_output = output.strip_prefix(web)?;
    let status = Command::new(executable)
        .current_dir(web)
        .arg(entry.strip_prefix(web)?)
        .args([
            "--bundle",
            "--format=esm",
            "--platform=browser",
            "--target=es2022",
            "--minify",
            "--legal-comments=eof",
        ])
        .arg(format!(
            "--outfile={}",
            relative_output.join(filename).display()
        ))
        .arg(format!(
            "--metafile={}",
            relative_output.join("bundle-meta.json").display()
        ))
        .status()?;
    if !status.success() {
        return Err(format!("esbuild failed for {}", entry.display()).into());
    }
    super::inputs::write_dependency_notices(web, output)
}

pub(super) fn prepare_duckdb(root: &Path, output: &Path) -> Result<()> {
    let web = web_root(root);
    let (duckdb, arrow, _, _) = module_roots(&web);
    fs::create_dir_all(output)?;
    for name in ["duckdb-base.wasm", "duckdb-browser-base.worker.js"] {
        fs::copy(duckdb.join("dist").join(name), output.join(name))?;
    }
    bundle(
        &web,
        &duckdb.join("dist/duckdb-browser.mjs"),
        output,
        "duckdb-browser.mjs",
    )?;
    fs::copy(
        license(
            &duckdb,
            Some(&web.join("static/notices/DUCKDB-LICENSE.txt")),
        )?,
        output.join("DUCKDB-LICENSE.txt"),
    )?;
    fs::copy(license(&arrow, None)?, output.join("ARROW-LICENSE.txt"))?;
    fs::copy(arrow.join("NOTICE.txt"), output.join("ARROW-NOTICE.txt"))?;
    Ok(())
}

pub(super) fn prepare_summary(root: &Path, output: &Path) -> Result<()> {
    let web = web_root(root);
    let (_, _, chart, esbuild) = module_roots(&web);
    bundle(&web, &chart.join("dist/chart.js"), output, "summary.mjs")?;
    for (module, name) in [
        (chart, "CHARTJS-LICENSE.txt"),
        (web.join("node_modules/@kurkle/color"), "COLOR-LICENSE.txt"),
        (esbuild, "ESBUILD-LICENSE.txt"),
    ] {
        fs::copy(license(&module, None)?, output.join(name))?;
    }
    Ok(())
}

pub(super) fn publish(stage: &Path, destination: &Path) -> Result<()> {
    let previous = destination.with_extension("zipeek-previous");
    if previous.exists() {
        fs::remove_dir_all(&previous)?;
    }
    let had_previous = destination.exists();
    if had_previous {
        fs::rename(destination, &previous)?;
    }
    if let Err(error) = fs::rename(stage, destination) {
        if had_previous {
            fs::rename(&previous, destination)?;
        }
        return Err(error.into());
    }
    if had_previous {
        fs::remove_dir_all(&previous)?;
    }
    Ok(())
}

pub fn prepare(root: &Path, asset: Asset) -> Result<()> {
    if verify(root, asset).is_ok() {
        println!("{} assets already current", asset.name());
        return Ok(());
    }
    let web = web_root(root);
    inputs(&web, asset)?;
    let output = web.join("static/vendor").join(asset.name());
    fs::create_dir_all(output.parent().ok_or("Missing vendor directory")?)?;
    let stage = output.with_extension("zipeek-staging");
    if stage.exists() {
        fs::remove_dir_all(&stage)?;
    }
    fs::create_dir_all(&stage)?;
    let result = match asset {
        Asset::Duckdb => prepare_duckdb(root, &stage),
        Asset::Summary => prepare_summary(root, &stage),
    };
    if let Err(error) = result {
        fs::remove_dir_all(&stage)?;
        return Err(error);
    }
    for name in asset.files() {
        if !stage.join(name).is_file() {
            fs::remove_dir_all(&stage)?;
            return Err(format!("Prepared {} is missing {name}", asset.name()).into());
        }
    }
    publish(&stage, &output)?;
    stamp(root, asset)?;
    println!("Prepared {} assets", asset.name());
    Ok(())
}

pub fn prepare_all(root: &Path) -> Result<()> {
    for asset in [Asset::Duckdb, Asset::Summary] {
        prepare(root, asset)?;
    }
    verify_all(root)
}
