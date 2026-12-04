mod asset;
mod compression;
mod error;

use js_sys::Uint8Array;
use web_sys::{Document, RequestCache, Url, Window};

use super::JsInteropError;
use super::http::{HttpRequest, HttpService};
use super::manifest::DictionaryManifest;
use asset::DownloadedAsset;

pub use error::{AssetIntegrityError, DecompressionError, DictionaryTransportError};

pub struct DownloadedDictionary {
    pub filename: String,
    pub native_engine: String,
    pub storage_compatibility: String,
    pub bytes: Uint8Array,
}

pub async fn download_dictionary(
    document: &Document,
    window: &Window,
) -> Result<DownloadedDictionary, DictionaryTransportError> {
    let base_uri = document
        .base_uri()
        .map_err(|error| {
            DictionaryTransportError::BaseUri(JsInteropError::new(
                "Reading document base URI",
                error,
            ))
        })?
        .ok_or(DictionaryTransportError::MissingBaseUri)?;
    let manifest_url = Url::new_with_base("hanzi.manifest.json", &base_uri).map_err(|error| {
        DictionaryTransportError::AssetUrl(JsInteropError::new("Resolving manifest URL", error))
    })?;
    let http = HttpService::new(window.clone());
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
    let asset_url = Url::new_with_base(&artifact.path, &base_uri).map_err(|error| {
        DictionaryTransportError::AssetUrl(JsInteropError::new(
            "Resolving dictionary asset URL",
            error,
        ))
    })?;
    let bytes = http
        .get(HttpRequest {
            url: &asset_url,
            cache: None,
            timeout_ms: 120_000,
            operation: "Downloading dictionary asset",
        })
        .await?;
    let wire = DownloadedAsset::new(bytes, artifact)
        .verify_integrity(window, "Dictionary download")
        .await?;
    let decoded = if selected.compressed {
        wire.decompress(original)
            .await?
            .verify_integrity(window, "Decompressed dictionary")
            .await?
    } else {
        wire
    };
    Ok(DownloadedDictionary {
        filename,
        native_engine: manifest.engine,
        storage_compatibility: manifest.storage_compatibility,
        bytes: decoded.into_bytes(),
    })
}
