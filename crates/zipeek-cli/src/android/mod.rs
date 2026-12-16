mod application;
mod device;
mod libraries;
mod toolchain;
mod workflow;

use std::env::var;
use std::{
    fs::{self, File, OpenOptions},
    io::ErrorKind,
    num::NonZeroUsize,
    path::{Path, PathBuf},
};

use clap::Subcommand;

use crate::error::Result;
use device::Adb;
use toolchain::Toolchain;

#[derive(Debug, Subcommand)]
pub enum AndroidCommand {
    Check,
    Prepare,
    Duckdb {
        #[command(subcommand)]
        command: DuckdbCommand,
    },
    Devices,
    Build { #[arg(long)] debug: bool },
    Bundle { #[arg(long)] debug: bool },
    Dev { #[arg(long)] serial: Option<String> },
    Install { #[arg(long)] apk: Option<PathBuf>, #[arg(long)] serial: Option<String> },
    Logs { #[arg(long)] serial: Option<String> },
    Verify { #[arg(long)] apk: Option<PathBuf> },
}

#[derive(Debug, Subcommand)]
pub enum DuckdbCommand {
    Build {
        #[arg(long, default_value = "4")]
        jobs: NonZeroUsize,
    },
    Import {
        #[arg(long)]
        from: PathBuf,
    },
    Verify,
}

fn external_tool_path(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        let value = path.to_string_lossy();

        if let Some(path) = value.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{path}"));
        }

        if let Some(path) = value.strip_prefix(r"\\?\") {
            return PathBuf::from(path);
        }
    }

    path.to_path_buf()
}

pub fn run(root: &Path, command: AndroidCommand) -> Result<()> {
    let root = external_tool_path(root);
    let root = root.as_path();

    let _lock = match &command {
        AndroidCommand::Check | AndroidCommand::Devices | AndroidCommand::Logs { .. } => None,
        _ => Some(workflow_lock(root)?),
    };
    match command {
        AndroidCommand::Check => {
            Toolchain::discover()?.check(root)?;
            Adb::discover()?.check()?;
            println!("Android development prerequisites verified");
            Ok(())
        }
        AndroidCommand::Devices => Adb::discover()?.list(),
        AndroidCommand::Prepare => application::prepare(root, &Toolchain::discover()?),
        AndroidCommand::Build { debug } => application::build(root, &Toolchain::discover()?, debug, false),
        AndroidCommand::Bundle { debug } => application::build(root, &Toolchain::discover()?, debug, true),
        AndroidCommand::Dev { serial } => {
            let device = select_device(serial)?;
            application::build(root, &Toolchain::discover()?, true, false)?;
            let apk = application::built_apk(root, true)?;
            application::verify(&apk)?;
            device.install(&apk)?;
            device.launch()
        }
        AndroidCommand::Install { apk, serial } => {
            let apk = application::selected_apk(root, apk)?;
            application::verify(&apk)?;
            select_device(serial)?.install(&apk)
        }
        AndroidCommand::Logs { serial } => select_device(serial)?.logs(),
        AndroidCommand::Verify { apk } => application::verify(&application::selected_apk(root, apk)?),
        AndroidCommand::Duckdb { command } => match command {
            DuckdbCommand::Import { from } => libraries::install(root, &from, "imported"),
            DuckdbCommand::Verify => libraries::verify(root),
            DuckdbCommand::Build { jobs } => {
                if libraries::directory(root).exists() {
                    libraries::verify(root)
                } else {
                    workflow::build(root, &Toolchain::discover()?, jobs.get())
                }
            }
        },
    }
}

fn select_device(serial: Option<String>) -> Result<device::Device> {
    let serial = serial.or_else(|| var("ANDROID_SERIAL").ok());
    Adb::discover()?.select(serial.as_deref())
}

fn workflow_lock(root: &Path) -> Result<File> {
    let work = root.join("target/android-duckdb");
    fs::create_dir_all(&work)?;
    let path = work.join("workflow.lock");
    match fs::symlink_metadata(&path) {
        Ok(metadata) if !metadata.is_file() || metadata.file_type().is_symlink() => {
            return Err(format!("Android workflow lock must be a regular file: {}", path.display()).into());
        }
        Ok(_) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)?;
    lock.try_lock().map_err(|error| {
        format!("Cannot acquire Android workflow lock in {}: {error}", work.display())
    })?;
    Ok(lock)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, process, time::{SystemTime, UNIX_EPOCH}};

    #[test]
    fn workflow_lock_excludes_other_handles_and_releases_on_drop() -> Result<()> {
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = env::temp_dir().join(format!("zipeek-android-lock-{}-{nonce}", process::id()));
        fs::create_dir(&root)?;
        let first = workflow_lock(&root)?;
        let excluded = workflow_lock(&root).is_err();
        drop(first);
        let second = workflow_lock(&root)?;
        drop(second);
        fs::remove_dir_all(&root)?;
        assert!(excluded);
        Ok(())
    }
}
