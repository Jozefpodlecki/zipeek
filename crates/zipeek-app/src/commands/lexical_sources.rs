use zipeek_native::lexical_sources::NativeLexicalSources;
use tauri::{State, command};
use zipeek_lexical_sources::{BaiduMode, Evidence, IndexManifest, LookupRequest, SourceStatus};

#[command]
pub async fn lexical_sources_status(
    service: State<'_, NativeLexicalSources>,
) -> Result<SourceStatus, String> {
    service
        .sources()?
        .status()
        .await
        .map_err(|error| error.to_string())
}

#[command]
pub async fn lexical_sources_prepare_kaikki(
    service: State<'_, NativeLexicalSources>,
) -> Result<IndexManifest, String> {
    service
        .sources()?
        .prepare_kaikki()
        .await
        .map_err(|error| error.to_string())
}

#[command]
pub async fn lexical_sources_lookup(
    request: LookupRequest,
    service: State<'_, NativeLexicalSources>,
) -> Result<Evidence, String> {
    service
        .sources()?
        .lookup(request)
        .await
        .map_err(|error| error.to_string())
}

#[command]
pub async fn lexical_sources_set_baidu_mode(
    mode: BaiduMode,
    service: State<'_, NativeLexicalSources>,
) -> Result<BaiduMode, String> {
    service.set_baidu_mode(mode).await
}
