use std::error::Error as StdError;
use std::env::temp_dir;
use std::process::id;

use std::fs::{create_dir_all, remove_dir};
use std::process::Command;

#[test]
fn generator_cli_requires_a_subcommand() -> Result<(), Box<dyn StdError>> {
    let result = Command::new(env!("CARGO_BIN_EXE_zipeek-cli"))
        .args(["db-gen"])
        .output()?;
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("Usage:"));
    Ok(())
}

#[test]
fn generator_cli_rejects_unrecognized_flags() -> Result<(), Box<dyn StdError>> {
    let result = Command::new(env!("CARGO_BIN_EXE_zipeek-cli"))
        .args(["db-gen", "--unknown"])
        .output()?;
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("--unknown"));
    Ok(())
}

#[test]
fn generator_cli_rejects_existing_output() -> Result<(), Box<dyn StdError>> {
    let output = temp_dir().join(format!(
        "zipeek-cli-existing-artifact-{}",
        id()
    ));
    create_dir_all(&output)?;
    let result = Command::new(env!("CARGO_BIN_EXE_zipeek-cli"))
        .arg("db-gen")
        .arg("generate")
        .arg("--output")
        .arg(&output)
        .output()?;
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("already exists"));
    remove_dir(&output)?;
    Ok(())
}

#[test]
fn generator_cli_rejects_invalid_logging_configuration() -> Result<(), Box<dyn StdError>> {
    let result = Command::new(env!("CARGO_BIN_EXE_zipeek-cli"))
        .args(["db-gen", "check"])
        .env("RUST_LOG", "[")
        .output()?;
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("Invalid RUST_LOG filter"));
    Ok(())
}
