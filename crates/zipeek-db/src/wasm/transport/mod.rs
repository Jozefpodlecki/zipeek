mod asset;
mod compression;
mod error;

use js_sys::Uint8Array;
use crate::contracts::DictionaryDownload;
use web_sys::{RequestCache, Url};

use super::http::{HttpRequest, HttpService};
use super::manifest::DictionaryManifest;
use super::SubtleCryptoService;
use zipeek_browser::js_interop::JsInteropError;
use asset::DownloadedAsset;

pub use error::{AssetIntegrityError, DecompressionError, DictionaryTransportError};

pub struct DownloadedDictionary {
    pub filename: String,
    pub download: DictionaryDownload,
    pub native_engine: String,
    pub storage_compatibility: String,
    pub bytes: Uint8Array,
}

pub async fn download_dictionary(
    http: &HttpService,
    crypto: &SubtleCryptoService,
    base_uri: &str,
) -> Result<DownloadedDictionary, DictionaryTransportError> {
    let manifest_url = Url::new_with_base("hanzi.manifest.json", base_uri).map_err(|error| {
        DictionaryTransportError::AssetUrl(JsInteropError::new("Resolving manifest URL", error))
    })?;
    let manifest_bytes = http
        .get(HttpRequest {
            url: &manifest_url,
            cache: Some(RequestCache::NoStore),
            timeout_ms: 30_000,
            operation: "Downloading dictionary manifest",
        })
        .await?;
    let manifest: DictionaryManifest =
        serde_json::from_slice(&manifest_bytes).map_err(DictionaryTransportError::ManifestJson)?;
    let selected = manifest.select()?;
    let filename = selected.filename.to_owned();
    let artifact = selected.download.clone();
    let original = selected.original.clone();
    let asset_url = Url::new_with_base(&artifact.path, base_uri).map_err(|error| {
        DictionaryTransportError::AssetUrl(JsInteropError::new(
            "Resolving dictionary asset URL",
            error,
        ))
    })?;
    let download = DictionaryDownload {
        url: asset_url.href(),
        filename: artifact.path.clone(),
        size_bytes: artifact.size_bytes,
    };
    let bytes = http
        .get(HttpRequest {
            url: &asset_url,
            cache: None,
            timeout_ms: 120_000,
            operation: "Downloading dictionary asset",
        })
        .await?;
    let wire = DownloadedAsset::new(bytes, artifact)
        .verify_integrity(crypto, "Dictionary download")
        .await?;
    let decoded = if selected.compressed {
        wire.decompress(original)
            .await?
            .verify_integrity(crypto, "Decompressed dictionary")
            .await?
    } else {
        wire
    };
    Ok(DownloadedDictionary {
        filename,
        download,
        native_engine: manifest.engine,
        storage_compatibility: manifest.storage_compatibility,
        bytes: decoded.into_bytes(),
    })
}
