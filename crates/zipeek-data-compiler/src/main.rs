mod editorial;
mod error;
mod jsonl;
mod sources;

use std::{env, ffi::OsString, path::PathBuf, process::ExitCode};

use zipeek_data_protocol::LexicalEntryId;

use crate::error::{CompilerError, Result};

const USAGE: &str = "zipeek-data-compiler validate|audit [--data DIR] [--source-root DIR | --offline]\n\
zipeek-data-compiler compile OUTPUT.pb [--data DIR] [--source-root DIR | --offline] [--wip]\n\
zipeek-data-compiler export INPUT.pb NEW_DIRECTORY\n\
zipeek-data-compiler inspect INPUT.pb [ENTRY_ID]";

struct EditorialOptions {
    directory: PathBuf,
    source_root: Option<PathBuf>,
    wip: bool,
}

fn usage() -> CompilerError {
    CompilerError::Usage(USAGE.into())
}

fn editorial_options(
    args: impl IntoIterator<Item = OsString>,
    allow_wip: bool,
) -> Result<EditorialOptions> {
    let crate_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut directory = None;
    let mut source_root = None;
    let mut offline = false;
    let mut wip = false;
    let mut args = args.into_iter();
    while let Some(flag) = args.next() {
        match flag.to_str() {
            Some("--data") if directory.is_none() => {
                directory = Some(PathBuf::from(args.next().ok_or_else(usage)?))
            }
            Some("--source-root") if source_root.is_none() && !offline => {
                source_root = Some(PathBuf::from(args.next().ok_or_else(usage)?));
            }
            Some("--offline") if !offline && source_root.is_none() => offline = true,
            Some("--wip") if allow_wip && !wip => wip = true,
            _ => return Err(usage()),
        }
    }
    Ok(EditorialOptions {
        directory: directory.unwrap_or_else(|| crate_root.join("data")),
        source_root: if offline {
            None
        } else {
            Some(source_root.unwrap_or_else(|| crate_root.join("../zipeek-db-gen/data")))
        },
        wip,
    })
}

fn run(args: impl IntoIterator<Item = OsString>) -> Result<()> {
    let mut args = args.into_iter();
    let command = args.next().ok_or_else(usage)?;
    match command.to_str() {
        Some("--help" | "-h" | "help") => {
            if args.next().is_some() {
                return Err(usage());
            }
            println!("{USAGE}");
        }
        Some("validate" | "audit") => {
            let options = editorial_options(args, false)?;
            let dictionary = editorial::load(&options.directory, options.source_root.as_deref())?;
            println!(
                "Structural validation passed. Original sources: {}",
                if options.source_root.is_some() {
                    "verified"
                } else {
                    "not checked (offline)"
                }
            );
            if command == "audit" {
                editorial::print_audit(&dictionary)?;
            }
        }
        Some("compile") => {
            let output = PathBuf::from(args.next().ok_or_else(usage)?);
            let options = editorial_options(args, true)?;
            let dictionary = editorial::load(&options.directory, options.source_root.as_deref())?;
            println!(
                "Original sources: {}",
                if options.source_root.is_some() {
                    "verified"
                } else {
                    "not checked (offline)"
                }
            );
            editorial::print_audit(&dictionary)?;
            if options.wip {
                println!("Explicit WIP compilation; this does not authorize publication.");
            }
            editorial::compile(dictionary, &output, options.wip)?;
        }
        Some("export") => {
            let input = PathBuf::from(args.next().ok_or_else(usage)?);
            let directory = PathBuf::from(args.next().ok_or_else(usage)?);
            if args.next().is_some() {
                return Err(usage());
            }
            editorial::export(editorial::read_binary(&input)?, &directory)?;
        }
        Some("inspect") => {
            let input = PathBuf::from(args.next().ok_or_else(usage)?);
            let id = args.next();
            if args.next().is_some() {
                return Err(usage());
            }
            let dictionary = editorial::read_binary(&input)?;
            if let Some(id) = id {
                let id = id
                    .to_str()
                    .and_then(|value| value.parse::<u32>().ok())
                    .ok_or_else(usage)?;
                let id = LexicalEntryId::new(id)?;
                let entry = dictionary
                    .entries
                    .binary_search_by_key(&id, |entry| entry.id)
                    .map_err(|_| CompilerError::EntryNotFound(id.get()))?;
                let json = serde_json::to_string_pretty(&dictionary.entries[entry])
                    .map_err(|source| jsonl::json_error(&input, source))?;
                println!("{json}");
            } else {
                editorial::print_audit(&dictionary)?;
            }
        }
        _ => return Err(usage()),
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(env::args_os().skip(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests;
