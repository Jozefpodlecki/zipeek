use std::{env, path::PathBuf};
use tokio::runtime::Handle;
use zipeek_lexical_sources::*;

const TAIWAN_SETTINGS: &str = "taiwan-mandarin-provider-settings.json";
const SHUFA_SETTINGS: &str = "shufa-provider-settings.json";

#[derive(Clone)]
pub struct NativeLexicalSources(Result<ConfiguredSources, String>);

#[derive(Clone)]
struct ConfiguredSources {
    sources: LexicalSources,
    data_root: PathBuf,
}

impl NativeLexicalSources {
    #[cfg(test)]
    pub(crate) fn refinement_fixture(sources: LexicalSources, data_root: PathBuf) -> Self {
        Self(Ok(ConfiguredSources { sources, data_root }))
    }
    pub fn new(data_root: Result<PathBuf, String>) -> Self {
        let configured = (|| {
            let data_root = data_root?;
            let load = |name: &str| {
                match RemoteEnabled::load(&data_root.join(name)) {
                    Ok(setting) => setting.enabled(),
                    Err(error) => {
                        eprintln!("Cannot read remote provider settings ({name}): {error}");
                        false
                    }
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
                taiwan_mandarin_enabled: load(TAIWAN_SETTINGS),
                shufa_enabled: load(SHUFA_SETTINGS),
            });
            Ok(ConfiguredSources { sources, data_root })
        })();
        Self(configured)
    }

    pub fn sources(&self) -> Result<LexicalSources, String> {
        self.0
            .as_ref()
            .map(|value| value.sources.clone())
            .map_err(Clone::clone)
    }

    pub async fn set_remote_enabled(
        &self,
        provider: Provider,
        enabled: bool,
    ) -> Result<bool, String> {
        let filename = match provider {
            Provider::TaiwanMandarin => TAIWAN_SETTINGS,
            Provider::Shufa => SHUFA_SETTINGS,
            Provider::Kaikki => return Err("Kaikki is not a remote provider".into()),
        };
        let configured = self.0.as_ref().map_err(Clone::clone)?;
        configured
            .sources
            .set_remote_enabled(provider, enabled, configured.data_root.join(filename))
            .await
            .map_err(|error| error.to_string())?;
        Ok(enabled)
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
