use super::{
    candidate::CandidateDirectory,
    manifest::{
        MANIFEST, ValidatedBundle, checked_file, dictionary_bundle_name, installed_database_name,
        validate,
    },
    preload::update_html,
};
use crate::error::Result;
use chrono::Utc;
use serde_json::Value;
use std::{
    collections::BTreeSet,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    process::id,
    time::{SystemTime, UNIX_EPOCH},
};

fn existing_file(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            Err(format!("Refusing symlinked dictionary target: {}", path.display()).into())
        }
        Ok(metadata) if !metadata.is_file() => {
            Err(format!("Dictionary target is not a file: {}", path.display()).into())
        }
        Ok(_) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

pub fn install_dictionary_files(
    stage: &Path,
    dest: &Path,
    backup: &Path,
    html_path: &Path,
    next_html: &str,
    names: &[String],
) -> Result<()> {
    if dest.is_symlink() || html_path.is_symlink() {
        return Err("Refusing symlinked installation target".into());
    }
    if dest.exists() && !dest.is_dir() {
        return Err("Dictionary installation target must be a directory".into());
    }
    let mut published = BTreeSet::new();
    for name in names {
        if !dictionary_bundle_name(name) {
            return Err(format!("Unexpected dictionary install artifact: {name}").into());
        }
        checked_file(stage, name)?;
        let relative = Path::new(name);
        let mut parent = dest.to_path_buf();
        for component in relative
            .parent()
            .into_iter()
            .flat_map(|parent| parent.components())
        {
            parent.push(component.as_os_str());
            if parent.is_symlink() || (parent.exists() && !parent.is_dir()) {
                return Err(
                    format!("Unsafe dictionary target parent: {}", parent.display()).into(),
                );
            }
        }
        existing_file(&dest.join(relative))?;
        if !published.insert(relative.to_path_buf()) {
            return Err(format!("Duplicate dictionary install artifact: {name}").into());
        }
    }
    let mut obsolete = BTreeSet::new();
    if dest.exists() {
        for entry in fs::read_dir(dest)? {
            let entry = entry?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            if installed_database_name(name) && !published.contains(Path::new(name)) {
                existing_file(&entry.path())?;
                obsolete.insert(PathBuf::from(name));
            }
        }
    }
    let temp_html = html_path.with_extension("html.part");
    if existing_file(&temp_html)? {
        return Err("Previous HTML installation temporary file exists".into());
    }
    let saved_html = backup.join("index.web.html");
    fs::create_dir_all(backup)?;
    fs::write(&temp_html, next_html)?;
    let mut backed_up = Vec::new();
    let mut installed = Vec::new();
    let mut html_backed_up = false;
    let result = (|| -> Result<()> {
        fs::create_dir_all(dest)?;
        for relative in published.iter().chain(obsolete.iter()) {
            let current = dest.join(relative);
            if existing_file(&current)? {
                let saved = backup.join(relative);
                fs::create_dir_all(saved.parent().ok_or("Missing backup parent")?)?;
                fs::rename(&current, &saved)?;
                backed_up.push(relative.clone());
            }
        }
        for relative in &published {
            let destination = dest.join(relative);
            fs::create_dir_all(destination.parent().ok_or("Missing artifact parent")?)?;
            fs::rename(stage.join(relative), &destination)?;
            installed.push(relative.clone());
        }
        if existing_file(html_path)? {
            fs::rename(html_path, &saved_html)?;
            html_backed_up = true;
        }
        fs::rename(&temp_html, html_path)?;
        Ok(())
    })();
    if let Err(error) = result {
        if html_backed_up {
            fs::rename(&saved_html, html_path)?;
        }
        for relative in installed.iter().rev() {
            fs::remove_file(dest.join(relative))?;
        }
        for relative in backed_up.iter().rev() {
            fs::rename(backup.join(relative), dest.join(relative))?;
        }
        let _ = fs::remove_file(&temp_html);
        return Err(error);
    }
    Ok(())
}

pub fn install(root: &Path, require_enrichment: bool) -> Result<()> {
    let candidate = CandidateDirectory::latest(root)?;
    install_candidate(root, candidate.path(), require_enrichment)
}

pub fn install_candidate(root: &Path, candidate: &Path, require_enrichment: bool) -> Result<()> {
    let work = root.join(crate::cli::DATABASE_WORKFLOW_ROOT);
    let ValidatedBundle {
        report,
        database,
        compressed,
        files,
    } = validate(root, candidate, require_enrichment)?;
    if compressed.is_none() {
        return Err("Dictionary bundle has no verified .duckdb.gz; run cargo make db-compress before installation".into());
    }
    let stamp = Utc::now().format("%Y%m%d-%H%M%S").to_string();
    let stamped = format!("hanzi-{stamp}.duckdb");
    let selected = compressed
        .as_ref()
        .map(|_| format!("{stamped}.gz"))
        .unwrap_or_else(|| stamped.clone());
    let web = root.join(crate::cli::WEB_ROOT);
    let html_path = web.join("index.web.html");
    let previous_html = fs::read_to_string(web.join("index.html"))?;
    let next_html = update_html(&previous_html, &selected)?;
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let unique = format!("{}-{}-{nonce}", stamp, id());
    let stage = work.join("staging").join(&unique);
    let backup = work.join("backups").join(&unique);
    fs::create_dir_all(&stage)?;
    for name in &files {
        let source = checked_file(candidate, name)?;
        let destination = stage.join(name);
        fs::create_dir_all(destination.parent().ok_or("Missing destination parent")?)?;
        fs::copy(source, destination)?;
    }
    fs::copy(checked_file(candidate, MANIFEST)?, stage.join(MANIFEST))?;
    if database != stamped {
        fs::rename(stage.join(&database), stage.join(&stamped))?;
    }
    if let Some(gzip) = &compressed {
        if gzip != &selected {
            fs::rename(stage.join(gzip), stage.join(&selected))?;
        }
    }
    let mut report = report;
    for item in report["files"]
        .as_array_mut()
        .ok_or("Malformed artifact entries")?
    {
        if item["path"].as_str() == Some(database.as_str()) {
            item["path"] = Value::String(stamped.clone());
        }
        if compressed
            .as_ref()
            .is_some_and(|gzip| item["path"].as_str() == Some(gzip.as_str()))
        {
            item["path"] = Value::String(selected.clone());
        }
    }
    fs::write(
        stage.join(MANIFEST),
        format!("{}\n", serde_json::to_string_pretty(&report)?),
    )?;
    validate(root, &stage, require_enrichment)?;
    let dest = root.join(crate::cli::STATIC_ROOT);
    fs::create_dir_all(backup.parent().ok_or("Invalid backup destination")?)?;
    let mut installed_names = files;
    for name in &mut installed_names {
        if *name == database {
            *name = stamped.clone();
        } else if compressed.as_ref() == Some(name) {
            *name = selected.clone();
        }
    }
    installed_names.push(MANIFEST.to_owned());
    install_dictionary_files(
        &stage,
        &dest,
        &backup,
        &html_path,
        &next_html,
        &installed_names,
    )?;
    println!("Installed dictionary: {}", dest.join(&stamped).display());
    println!("HTML preload: {selected}");
    println!("Previous dictionary backup: {}", backup.display());
    Ok(())
}
