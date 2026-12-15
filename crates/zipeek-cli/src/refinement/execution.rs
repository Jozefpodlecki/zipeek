use super::{Reasoning, RefineArgs};
use crate::{error::Result, integrity::hash_file};
use serde_json::{Value, json};
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process,
    sync::Arc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::runtime::Handle;
use zipeek_db::{
    refinement::{RefinementCapability, WorkerConfig, WorkerPhase},
    resource_settings::DatabaseResourceSettings,
};
use zipeek_native::{
    database::{
        DatabasePaths, DictionaryAccess, DictionarySource, FtsProvider, NativeDatabase,
        ResearchQuery,
    },
    lexical_sources::NativeLexicalSources,
    refinement::{NativeRefinement, RunOptions},
    services::ai::InferenceGate,
};

fn database(root: &Path, path: PathBuf, run: &Path, writable: bool) -> Result<NativeDatabase> {
    Ok(NativeDatabase::new(DatabasePaths {
        dictionary: DictionarySource::Desktop {
            resource: Some(path.clone()),
            staged: path,
        },
        personal: None,
        fts: FtsProvider::SignedExtension {
            resource: Some(root.join("crates/zipeek-app/binaries/extensions/fts.duckdb_extension")),
            development_fallback: None,
        },
        access: if writable {
            DictionaryAccess::DevelopmentWritable
        } else {
            DictionaryAccess::ReadOnly
        },
        temporary_directory: Some(run.join("spill")),
        resources: DatabaseResourceSettings::defaults(false),
        diagnostics_directory: run.join("database-logs"),
    })?)
}

pub async fn run(root: &Path, args: RefineArgs) -> Result<()> {
    if !args.status && args.limit.is_none() && args.entry.is_none() && args.entry_id.is_none() {
        return Err(
            "Select --entry, --entry-id or an explicit --limit; unbounded execution is refused"
                .into(),
        );
    }
    if env::var_os("ZIPEEK_NATIVE_DICTIONARY").is_some() {
        return Err(
            "Unset ZIPEEK_NATIVE_DICTIONARY; refinement requires the explicit --dictionary path"
                .into(),
        );
    }
    let source = args.dictionary.canonicalize()?;
    if source.with_extension("duckdb.wal").exists() {
        return Err(
            "Checkpoint and close the dictionary before CLI refinement; a WAL is present".into(),
        );
    }
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let run = root
        .join("target/refinement-runs")
        .join(format!("{nonce}-{}", process::id()));
    fs::create_dir_all(&run)?;
    let dry_run = args.dry_run || args.benchmark;
    let started = Instant::now();
    let original_hash = if dry_run {
        Some(hash_file(&source)?)
    } else {
        None
    };
    let db = if dry_run {
        let guard = database(root, source.clone(), &run, false)?;
        guard.open().await?;
        let copy = run.join("dictionary.duckdb");
        fs::copy(&source, &copy)?;
        guard.close().await?;
        database(root, copy, &run, true)?
    } else {
        database(root, source.clone(), &run, !args.status)?
    };
    db.open().await?;
    if args.status {
        let status = db.refinement_queue().await?;
        println!("{}", serde_json::to_string_pretty(&status)?);
        db.close().await?;
        return Ok(());
    }
    let entry_id = if let Some(word) = &args.entry {
        let entries = db
            .research_dictionary(ResearchQuery::Entries, word.clone())
            .await?;
        let entries = entries
            .as_array()
            .ok_or("Entry search returned an invalid result")?;
        if entries.len() != 1 {
            return Err(format!(
                "Expected one lexical entry for {word}; found {}. Select --entry-id from: {}",
                entries.len(),
                serde_json::to_string(entries)?
            )
            .into());
        }
        Some(u32::try_from(
            entries[0]["id"].as_u64().ok_or("Missing entry ID")?,
        )?)
    } else {
        args.entry_id
    };
    db.initialize_refinement().await?;
    if let Some(id) = entry_id {
        db.enqueue_refinement(id, 100).await?;
    }
    let prepared_ms = started.elapsed().as_millis();
    let sources_root = args
        .data_root
        .unwrap_or_else(|| root.join("target/refinement-services"));
    fs::create_dir_all(&sources_root)?;
    let worker = NativeRefinement::new(
        db.clone(),
        NativeLexicalSources::new(Ok(sources_root)),
        Arc::new(InferenceGate::new()),
        Handle::current(),
    );
    let capture = args
        .capture
        .map(|path| path.join(format!("{nonce}-{}", process::id())));
    worker.start_with_options(
        WorkerConfig {
            enabled_capabilities: vec![RefinementCapability::Lexical],
            endpoint: args.endpoint,
            model: args.model,
            key: env::var("ZIPEEK_AI_API_KEY").unwrap_or_default(),
            context_tokens: args.context,
            deadline_seconds: args.timeout,
        },
        RunOptions {
            limit: Some(args.limit.unwrap_or(1)),
            entry_id,
            reasoning: match args.reasoning {
                Reasoning::Auto => None,
                Reasoning::Disabled => Some(false),
                Reasoning::Enabled => Some(true),
            },
            capture_directory: capture.clone(),
        },
    )?;
    let mut last_execution_phase = None;
    let mut cancelled = false;
    let cancellation = cancellation_signal();
    tokio::pin!(cancellation);
    loop {
        let status = worker.worker_status();
        if args.verbose && status.execution_phase != last_execution_phase {
            eprintln!(
                "{} ms: {} ({})",
                started.elapsed().as_millis(),
                status.execution_phase.as_deref().unwrap_or("starting"),
                status.headword.as_deref().unwrap_or("")
            );
            last_execution_phase = status.execution_phase.clone();
        }
        if matches!(status.phase, WorkerPhase::Stopped | WorkerPhase::Failed) {
            break;
        }
        tokio::select! {
            signal = &mut cancellation, if !cancelled => {
                signal?;
                cancelled = true;
                worker.stop();
            }
            _ = tokio::time::sleep(Duration::from_millis(100)) => {}
        }
    }
    let status = worker.worker_status();
    db.close().await?;
    let unchanged = original_hash
        .map(|before| hash_file(&source).map(|after| before == after))
        .transpose()?;
    let mut timings = status
        .attempt_timings
        .iter()
        .map(|timing| timing.elapsed_ms)
        .collect::<Vec<_>>();
    timings.sort_unstable();
    let statistics = statistics(&timings);
    let report: Value = json!({
        "dry_run": dry_run, "source_unchanged": unchanged, "cancelled": cancelled,
        "preparation_ms": prepared_ms, "total_ms": started.elapsed().as_millis(),
        "run_directory": run, "capture_directory": capture, "worker": status,
        "entry_statistics": statistics,
    });
    fs::write(run.join("report.json"), serde_json::to_vec_pretty(&report)?)?;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!(
            "Completed {}; deferred {}; failed {}; elapsed {:.2}s; report {}",
            status.completed,
            status.deferred,
            status.failed,
            started.elapsed().as_secs_f64(),
            run.join("report.json").display()
        );
    }
    if unchanged == Some(false) {
        return Err("Dry-run source dictionary changed".into());
    }
    if let Some(error) = status.error {
        return Err(error.into());
    }
    if status.failed > 0 {
        return Err("One or more refinement attempts failed; inspect report.json".into());
    }
    Ok(())
}

async fn cancellation_signal() -> io::Result<()> {
    #[cfg(windows)]
    {
        let mut interrupt = tokio::signal::windows::ctrl_c()?;
        let mut console_break = tokio::signal::windows::ctrl_break()?;
        tokio::select! {
            _ = interrupt.recv() => Ok(()),
            _ = console_break.recv() => Ok(()),
        }
    }
    #[cfg(not(windows))]
    {
        tokio::signal::ctrl_c().await
    }
}

fn statistics(timings: &[u64]) -> Value {
    if timings.is_empty() {
        return Value::Null;
    }
    let n = timings.len();
    let mean = timings.iter().map(|value| *value as f64).sum::<f64>() / n as f64;
    let median = if n.is_multiple_of(2) {
        (timings[n / 2 - 1] as f64 + timings[n / 2] as f64) / 2.0
    } else {
        timings[n / 2] as f64
    };
    json!({"sample_count": n, "mean_ms": mean, "median_ms": median,
        "min_ms": timings.first(), "max_ms": timings.last(),
        "p95_ms": if n >= 20 { Some(timings[(n * 95).div_ceil(100) - 1]) } else { None },
        "attempts_per_minute": if mean > 0.0 { Some(60000.0 / mean) } else { None },
        "sample_limit": 128})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn benchmark_statistics_handle_small_samples_without_percentile_claims() {
        assert_eq!(statistics(&[]), Value::Null);
        let measured = statistics(&[100, 200, 300, 800]);
        assert_eq!(measured["mean_ms"], 350.0);
        assert_eq!(measured["median_ms"], 250.0);
        assert!(measured["p95_ms"].is_null());
    }
}
