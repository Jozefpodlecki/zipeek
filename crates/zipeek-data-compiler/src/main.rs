mod classifiers;
mod difficulty;
mod digest;
mod editorial;
mod error;
mod jsonl;
mod lookup;
mod refinement;
mod sources;
mod visual;

use std::{env, ffi::OsString, path::PathBuf, process::ExitCode, rc::Rc, time::Instant};

use zipeek_data_protocol::LexicalEntryId;

use crate::error::{CompilerError, Result};

const USAGE: &str = "zipeek-data-compiler validate|audit [--data DIR] [--source-root DIR | --offline]\n\
zipeek-data-compiler compile OUTPUT.pb [--data DIR] [--source-root DIR | --offline] [--wip]\n\
zipeek-data-compiler export INPUT.pb NEW_DIRECTORY\n\
zipeek-data-compiler inspect INPUT.pb [ENTRY_ID]\n\
zipeek-data-compiler difficulty-validate [DIRECTORY]\n\
zipeek-data-compiler visual-enrich WORKSPACE FIRST_SENSE_ID COUNT [--data DIR] [--source-root DIR]\n\
zipeek-data-compiler visual-materialize WORKSPACE NEW_DIRECTORY [--data DIR] [--source-root DIR]\n\
zipeek-data-compiler classifiers-export|classifiers-check|classifiers-review|classifiers-validate DIRECTORY [--data DIR] [--source-root DIR]\n\
zipeek-data-compiler classifiers-suggest OUTPUT_ROOT ENTRY_ID [--data DIR] [--source-root DIR]\n\
zipeek-data-compiler classifiers-accept REVIEW_DIRECTORY NEW_DIRECTORY [--data DIR] [--source-root DIR] (requires ZIPEEK_CLASSIFIER_REVIEWED_SHA256)\n\
zipeek-data-compiler lookup TOOL JSON [--data DIR] [--source-root DIR]\n\
zipeek-data-compiler lookup-tools [--data DIR] [--source-root DIR]\n\
zipeek-data-compiler refine-check\n\
zipeek-data-compiler corpus-init|corpus-reset|corpus-refine|corpus-enrich|corpus-materialize|corpus-status|corpus-validate WORKSPACE [--data DIR] [--source-root DIR]\n\
zipeek-data-compiler corpus-upgrade WORKSPACE NEW_WORKSPACE [--data DIR] [--source-root DIR]\n\
zipeek-data-compiler corpus-accept WORKSPACE NEW_DIRECTORY [--data DIR] [--source-root DIR] (requires ZIPEEK_REVIEWED_SHA256)\n\
zipeek-data-compiler refine OUTPUT_DIRECTORY START_RECORD COUNT [--data DIR] [--source-root DIR]\n\
zipeek-data-compiler proposal-validate INPUT.json [--data DIR] [--source-root DIR]\n\
zipeek-data-compiler proposal-accept INPUT.json NEW_DIRECTORY REVIEWED_SHA256 [--data DIR] [--source-root DIR]";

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
        Some("classifiers-suggest") => {
            let output = PathBuf::from(args.next().ok_or_else(usage)?);
            let id = args
                .next()
                .and_then(|value| value.to_str().and_then(|value| value.parse::<u32>().ok()))
                .ok_or_else(usage)?;
            let entry_id = LexicalEntryId::new(id)?;
            let options = editorial_options(args, false)?;
            let sources = options.source_root.ok_or_else(usage)?;
            let index = Rc::new(lookup::SourceIndex::load(&options.directory, &sources)?);
            let report =
                classifiers::suggest(index, &options.directory, &sources, &output, entry_id)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(CompilerError::Serialization)?
            );
        }
        Some(
            "classifiers-export"
            | "classifiers-check"
            | "classifiers-review"
            | "classifiers-validate"
            | "classifiers-accept",
        ) => {
            let directory = PathBuf::from(args.next().ok_or_else(usage)?);
            let output = if command == "classifiers-accept" {
                Some(PathBuf::from(args.next().ok_or_else(usage)?))
            } else {
                None
            };
            let options = editorial_options(args, false)?;
            let sources = options.source_root.ok_or_else(usage)?;
            let data = &options.directory;
            let index = lookup::SourceIndex::load(data, &sources)?;
            let report = match command.to_str() {
                Some("classifiers-export") => {
                    classifiers::export_sources(&index, data, &sources, &directory)?
                }
                Some("classifiers-check") => classifiers::check_sources(&index, &directory)?,
                Some("classifiers-review") => {
                    classifiers::create_review(&index, data, &sources, &directory)?
                }
                Some("classifiers-validate") => {
                    classifiers::validate_review(&index, data, &sources, &directory)?
                }
                Some("classifiers-accept") => {
                    let digest = env::var("ZIPEEK_CLASSIFIER_REVIEWED_SHA256").map_err(|_| {
                        CompilerError::Usage("Set ZIPEEK_CLASSIFIER_REVIEWED_SHA256 to the explicitly reviewed classifier digest".into())
                    })?;
                    classifiers::accept_review(
                        &index,
                        data,
                        &sources,
                        &directory,
                        &output.ok_or_else(usage)?,
                        &digest,
                    )?
                }
                _ => return Err(usage()),
            };
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(CompilerError::Serialization)?
            );
        }
        Some("lookup" | "lookup-tools") => {
            let invocation = if command == "lookup" {
                let name = args
                    .next()
                    .ok_or_else(usage)?
                    .into_string()
                    .map_err(|_| usage())?;
                let value = args
                    .next()
                    .ok_or_else(usage)?
                    .into_string()
                    .map_err(|_| usage())?;
                let value = serde_json::from_str(&value)
                    .map_err(|error| CompilerError::Usage(error.to_string()))?;
                Some((name, value))
            } else {
                None
            };
            let options = editorial_options(args, false)?;
            let source_root = options.source_root.ok_or_else(usage)?;
            let index = Rc::new(lookup::SourceIndex::load(&options.directory, &source_root)?);
            let output = if let Some((name, value)) = invocation {
                lookup::invoke(&index, &name, value)
                    .map_err(|error| CompilerError::Usage(error.to_string()))?
            } else {
                let registry = lookup::registry(Rc::clone(&index))
                    .map_err(|error| CompilerError::Usage(error.to_string()))?;
                serde_json::json!({"baseline":index.baseline,"tools":registry.definitions()})
            };
            println!(
                "{}",
                serde_json::to_string_pretty(&output)
                    .map_err(|error| CompilerError::Usage(error.to_string()))?
            );
        }
        Some("refine-check") => {
            if args.next().is_some() {
                return Err(usage());
            }
            let result = refinement::refine_check()?;
            println!(
                "{}",
                serde_json::to_string_pretty(&result)
                    .map_err(|error| CompilerError::Usage(error.to_string()))?
            );
        }
        Some(
            "corpus-init" | "corpus-reset" | "corpus-refine" | "corpus-upgrade"
            | "corpus-materialize" | "corpus-enrich" | "corpus-status" | "corpus-validate"
            | "corpus-accept",
        ) => {
            let workspace = PathBuf::from(args.next().ok_or_else(usage)?);
            let acceptance_output = if command == "corpus-accept" || command == "corpus-upgrade" {
                Some(PathBuf::from(args.next().ok_or_else(usage)?))
            } else {
                None
            };
            let options = editorial_options(args, false)?;
            let source_root = options.source_root.ok_or_else(usage)?;
            let data = &options.directory;
            let result = match command.to_str() {
                Some("corpus-init") => refinement::corpus_init(&workspace, data, &source_root)?,
                Some("corpus-reset") => refinement::corpus_reset(&workspace, data, &source_root)?,
                Some("corpus-refine") => refinement::corpus_refine(&workspace, data, &source_root)?,
                Some("corpus-enrich") => refinement::corpus_enrich(&workspace, data, &source_root)?,
                Some("corpus-materialize") => {
                    refinement::corpus_materialize(&workspace, data, &source_root)?
                }
                Some("corpus-upgrade") => refinement::corpus_upgrade(
                    &workspace,
                    &acceptance_output.ok_or_else(usage)?,
                    data,
                    &source_root,
                )?,
                Some("corpus-status") => refinement::corpus_status(&workspace, data, &source_root)?,
                Some("corpus-validate") => {
                    refinement::corpus_validate(&workspace, data, &source_root)?
                }
                Some("corpus-accept") => {
                    let output = acceptance_output.ok_or_else(usage)?;
                    let digest = env::var("ZIPEEK_REVIEWED_SHA256")
                        .map_err(|_| CompilerError::Usage("Set ZIPEEK_REVIEWED_SHA256 to the explicitly reviewed corpus-validate digest".into()))?;
                    if digest.len() != 64
                        || !digest
                            .bytes()
                            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
                    {
                        return Err(CompilerError::Usage(
                            "ZIPEEK_REVIEWED_SHA256 must be a lowercase SHA-256 digest".into(),
                        ));
                    }
                    refinement::corpus_accept(&workspace, data, &source_root, &output, &digest)?
                }
                _ => return Err(usage()),
            };
            println!(
                "{}",
                serde_json::to_string_pretty(&result)
                    .map_err(|error| jsonl::json_error(&workspace, error))?
            );
        }
        Some("refine") => {
            let output = PathBuf::from(args.next().ok_or_else(usage)?);
            let start = args
                .next()
                .and_then(|value| value.to_str().and_then(|value| value.parse::<u32>().ok()))
                .ok_or_else(usage)?;
            let count = args
                .next()
                .and_then(|value| value.to_str().and_then(|value| value.parse::<u32>().ok()))
                .ok_or_else(usage)?;
            let options = editorial_options(args, false)?;
            let source_root = options.source_root.ok_or_else(usage)?;
            let started = Instant::now();
            tracing::info!(
                stage = "source_index",
                "Loading pinned sources and canonical index"
            );
            let index = Rc::new(lookup::SourceIndex::load(&options.directory, &source_root)?);
            tracing::info!(
                stage = "source_index",
                elapsed_ms = started.elapsed().as_millis() as u64,
                "Source index ready"
            );
            let result = refinement::refine(
                index,
                &options.directory,
                &source_root,
                &output,
                start,
                count,
            )?;
            println!(
                "{}",
                serde_json::to_string_pretty(&result)
                    .map_err(|error| CompilerError::Usage(error.to_string()))?
            );
        }
        Some("proposal-validate" | "proposal-accept") => {
            let input = PathBuf::from(args.next().ok_or_else(usage)?);
            let acceptance = if command == "proposal-accept" {
                Some((
                    PathBuf::from(args.next().ok_or_else(usage)?),
                    args.next()
                        .ok_or_else(usage)?
                        .into_string()
                        .map_err(|_| usage())?,
                ))
            } else {
                None
            };
            let options = editorial_options(args, false)?;
            let source_root = options.source_root.ok_or_else(usage)?;
            let index = lookup::SourceIndex::load(&options.directory, &source_root)?;
            let output = if let Some((directory, digest)) = acceptance {
                refinement::accept(
                    &input,
                    &index,
                    &options.directory,
                    &source_root,
                    &directory,
                    &digest,
                )?
            } else {
                refinement::validate(&input, &index)?
            };
            println!(
                "{}",
                serde_json::to_string_pretty(&output)
                    .map_err(|error| CompilerError::Usage(error.to_string()))?
            );
        }
        Some("visual-enrich") => {
            let workspace = PathBuf::from(args.next().ok_or_else(usage)?);
            let first_sense = args.next().and_then(|value| value.to_str().and_then(|value| value.parse::<u32>().ok())).ok_or_else(usage)?;
            let count = args.next().and_then(|value| value.to_str().and_then(|value| value.parse::<u32>().ok())).ok_or_else(usage)?;
            let options = editorial_options(args, false)?;
            let source_root = options.source_root.ok_or_else(usage)?;
            let index = Rc::new(lookup::SourceIndex::load(&options.directory, &source_root)?);
            let report = refinement::visual_enrich(index, &options.directory, &source_root, &workspace, first_sense, count)?;
            println!("{}", serde_json::to_string_pretty(&report).map_err(CompilerError::Serialization)?);
        }
        Some("visual-materialize") => {
            let workspace = PathBuf::from(args.next().ok_or_else(usage)?);
            let output = PathBuf::from(args.next().ok_or_else(usage)?);
            let options = editorial_options(args, false)?;
            let source_root = options.source_root.ok_or_else(usage)?;
            let index = lookup::SourceIndex::load(&options.directory, &source_root)?;
            let count = refinement::visual_materialize(&index, &options.directory, &source_root, &workspace, &output)?;
            println!("Materialized {count} pending visual proposals; active editorial data unchanged");
        }
        Some("difficulty-validate") => {
            let directory = args.next().map(PathBuf::from).unwrap_or_else(|| {
                PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/difficulty")
            });
            if args.next().is_some() {
                return Err(usage());
            }
            difficulty::validate(&directory)?;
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
    let _logging = match zipeek_logging::init(
        "warn,zipeek_data_compiler=info,zipeek_ai_client=info,zipeek_ai_tools=info",
    ) {
        Ok(guard) => guard,
        Err(error) => {
            eprintln!("Cannot initialize compiler tracing: {error}");
            return ExitCode::FAILURE;
        }
    };
    let args: Vec<_> = env::args_os().skip(1).collect();
    let command = args.first().and_then(|arg| arg.to_str()).unwrap_or("");
    let refinement_run = matches!(
        command,
        "corpus-refine" | "corpus-enrich" | "corpus-reset" | "refine-check"
    );
    let started = Instant::now();
    if refinement_run {
        tracing::info!(command, "Compiler refinement command started");
    }
    match run(args) {
        Ok(()) => {
            if refinement_run {
                tracing::info!(
                    elapsed_ms = started.elapsed().as_millis() as u64,
                    "Compiler refinement command completed"
                );
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            tracing::error!(
                %error,
                elapsed_ms = started.elapsed().as_millis() as u64,
                "Compiler command failed"
            );
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests;
