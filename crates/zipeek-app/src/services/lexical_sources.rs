use std::path::PathBuf;
use tauri::{AppHandle, Manager};
use zipeek_lexical_sources::{BaiduMode, LexicalSources, SourceConfig};

#[derive(Clone)]
pub struct NativeLexicalSources {
    sources: Result<LexicalSources, String>,
}

impl NativeLexicalSources {
    pub fn new(app: &AppHandle) -> Self {
        let sources = (|| {
            let cache_dir =
                match std::env::var_os("ZIPEEK_LEXICAL_CACHE_DIR").filter(|v| !v.is_empty()) {
                    Some(path) => PathBuf::from(path),
                    None => app
                        .path()
                        .app_local_data_dir()
                        .map_err(|error| error.to_string())?
                        .join("lexical-cache"),
                };
            let kaikki_path = std::env::var_os("ZIPEEK_KAIKKI_PATH")
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
                .or_else(|| {
                    cfg!(debug_assertions).then(|| {
                        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                            .join("../zipeek-db-gen/data/kaikki.org-dictionary-Chinese-words.jsonl")
                    })
                });
            LexicalSources::new(SourceConfig {
                cache_dir,
                kaikki_path,
                baidu_mode: BaiduMode::from_env(),
            })
            .map_err(|error| error.to_string())
        })();
        Self { sources }
    }

    pub fn sources(&self) -> Result<LexicalSources, String> {
        self.sources.clone()
    }

    pub fn start_optional_indexing(&self) {
        if !matches!(
            std::env::var("ZIPEEK_KAIKKI_AUTO_INDEX").as_deref(),
            Ok("1" | "true")
        ) {
            return;
        }
        match self.sources() {
            Ok(sources) => {
                tauri::async_runtime::spawn(async move {
                    if let Err(error) = sources.prepare_kaikki().await {
                        eprintln!("Kaikki index unavailable: {error}");
                    }
                });
            }
            Err(error) => eprintln!("Lexical source configuration unavailable: {error}"),
        }
    }
}
