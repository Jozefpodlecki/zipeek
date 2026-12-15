use std::error::Error as StdError;
use std::{env, path::PathBuf};
use zipeek_lexical_sources::{LexicalSources, LookupRequest, Provider, SourceConfig};

#[tokio::main]
async fn main() -> Result<(), Box<dyn StdError>> {
    let mut args = env::args_os().skip(1);
    let action = args
        .next()
        .and_then(|value| value.into_string().ok())
        .ok_or(USAGE)?;
    let (kaikki_path, cache_dir) = match action.as_str() {
        "index" | "status" | "lookup" => (
            Some(PathBuf::from(args.next().ok_or(USAGE)?)),
            PathBuf::from(args.next().ok_or(USAGE)?),
        ),
        "taiwan-mandarin" | "shufa" => (None, PathBuf::from(args.next().ok_or(USAGE)?)),
        _ => return Err(USAGE.into()),
    };
    let query = if matches!(action.as_str(), "lookup" | "taiwan-mandarin" | "shufa") {
        Some(
            args.next()
                .and_then(|value| value.into_string().ok())
                .ok_or(USAGE)?,
        )
    } else {
        None
    };
    if args.next().is_some() {
        return Err(USAGE.into());
    }
    let sources = LexicalSources::new(SourceConfig {
        cache_dir,
        kaikki_path,
        taiwan_mandarin_enabled: action == "taiwan-mandarin",
        shufa_enabled: action == "shufa",
    });
    let output = match action.as_str() {
        "index" => serde_json::to_string_pretty(&sources.prepare_kaikki().await?)?,
        "status" => serde_json::to_string_pretty(&sources.status().await?)?,
        "lookup" | "taiwan-mandarin" | "shufa" => serde_json::to_string_pretty(
            &sources
                .lookup(LookupRequest {
                    provider: if action == "lookup" {
                        Provider::Kaikki
                    } else if action == "taiwan-mandarin" {
                        Provider::TaiwanMandarin
                    } else {
                        Provider::Shufa
                    },
                    query: query.ok_or(USAGE)?,
                })
                .await?,
        )?,
        _ => return Err(USAGE.into()),
    };
    println!("{output}");
    Ok(())
}

const USAGE: &str = "Usage: zipeek-lexical-sources index|status <Kaikki JSONL> <cache dir>\n       zipeek-lexical-sources lookup <Kaikki JSONL> <cache dir> <headword>\n       zipeek-lexical-sources taiwan-mandarin|shufa <cache dir> <headword>";
