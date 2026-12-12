use std::{env, path::PathBuf};
use tokio::runtime::Handle;
use zipeek_lexical_sources::{BaiduMode, LexicalSources, SourceConfig};

#[derive(Clone)]
pub struct NativeLexicalSources {
    configured: Result<ConfiguredSources, String>,
}

#[derive(Clone)]
struct ConfiguredSources {
    sources: LexicalSources,
    baidu_settings: PathBuf,
}

impl NativeLexicalSources {
    pub fn new(data_root: Result<PathBuf, String>) -> Self {
        let configured = (|| {
            let data_root = data_root?;
            let baidu_settings = data_root.join("baidu-provider-settings.json");
            let baidu_mode = match BaiduMode::load(&baidu_settings) {
                Ok(mode) => mode,
                Err(error) => {
                    eprintln!(
                        "Cannot read Baidu provider settings; configure the provider again: {error}"
                    );
                    BaiduMode::Disabled
                }
            };
            let cache_dir = match env::var_os("ZIPEEK_LEXICAL_CACHE_DIR").filter(|v| !v.is_empty())
            {
                Some(path) => PathBuf::from(path),
                None => data_root.join("lexical-cache"),
            };
            let kaikki_path = env::var_os("ZIPEEK_KAIKKI_PATH")
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
                .or_else(|| {
                    cfg!(debug_assertions).then(|| {
                        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                            .join("../zipeek-db-gen/data/kaikki.org-dictionary-Chinese-words.jsonl")
                    })
                });
            let sources = LexicalSources::new(SourceConfig {
                cache_dir,
                kaikki_path,
                baidu_mode,
            })
            .map_err(|error| error.to_string())?;
            Ok(ConfiguredSources {
                sources,
                baidu_settings,
            })
        })();
        Self { configured }
    }

    pub fn sources(&self) -> Result<LexicalSources, String> {
        self.configured
            .as_ref()
            .map(|value| value.sources.clone())
            .map_err(Clone::clone)
    }

    pub async fn set_baidu_mode(&self, mode: BaiduMode) -> Result<BaiduMode, String> {
        let configured = self.configured.as_ref().map_err(Clone::clone)?;
        configured
            .sources
            .set_baidu_mode(mode, configured.baidu_settings.clone())
            .await
            .map_err(|error| error.to_string())?;
        Ok(mode)
    }

    pub fn start_optional_indexing(&self, runtime: &Handle) {
        if !matches!(
            env::var("ZIPEEK_KAIKKI_AUTO_INDEX").as_deref(),
            Ok("1" | "true")
        ) {
            return;
        }
        match self.sources() {
            Ok(sources) => {
                runtime.spawn(async move {
                    if let Err(error) = sources.prepare_kaikki().await {
                        eprintln!("Kaikki index unavailable: {error}");
                    }
                });
            }
            Err(error) => eprintln!("Lexical source configuration unavailable: {error}"),
        }
    }
}
