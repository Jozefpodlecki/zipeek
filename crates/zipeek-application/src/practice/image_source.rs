use serde::{Deserialize, Deserializer, Serialize, de::Error as DeserializeError};
use std::net::Ipv6Addr;
use thiserror::Error;
use uuid::Uuid;

const IMAGE_RESOURCE_PREFIX: &str = "/v1/images/";
const LEGACY_MANAGED_IMAGE_PORT: u16 = 1431;
const MAX_IMAGE_URL_BYTES: usize = 2048;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct ImageId(String);

impl ImageId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ImageId {
    type Error = ImageSourceError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let id = Uuid::parse_str(&value).map_err(|_| ImageSourceError::InvalidId)?;
        let canonical = id.to_string();
        if !canonical.eq_ignore_ascii_case(&value) {
            return Err(ImageSourceError::InvalidId);
        }
        Ok(Self(canonical))
    }
}

impl From<ImageId> for String {
    fn from(value: ImageId) -> Self {
        value.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct ExternalImageUrl(String);

impl ExternalImageUrl {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ExternalImageUrl {
    type Error = ImageSourceError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let parts = ImageUrlParts::parse(&value)?;
        if parts.is_legacy_managed() {
            return Err(ImageSourceError::ManagedUrl);
        }
        Ok(Self(value))
    }
}

impl From<ExternalImageUrl> for String {
    fn from(value: ExternalImageUrl) -> Self {
        value.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ImageSource {
    Managed { id: ImageId },
    External { url: ExternalImageUrl },
    ExpiredPreview,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum ImageSourceError {
    #[error("Generated image has an invalid UUID")]
    InvalidId,
    #[error("Generated image has an invalid persistent URL")]
    InvalidUrl,
    #[error("Managed images must be stored by UUID, not URL")]
    ManagedUrl,
}

impl ImageSource {
    pub fn from_generated_url(url: String, managed_origin: &str) -> Result<Self, ImageSourceError> {
        Self::from_persistent_url(url, Some(managed_origin))
    }

    pub fn resolve_url(&self, managed_origin: &str) -> Option<String> {
        match self {
            Self::Managed { id } => Some(format!(
                "{}{IMAGE_RESOURCE_PREFIX}{}",
                managed_origin.trim_end_matches('/'),
                id.as_str()
            )),
            Self::External { url } => Some(url.as_str().to_owned()),
            Self::ExpiredPreview => None,
        }
    }

    fn from_persistent_url(
        url: String,
        managed_origin: Option<&str>,
    ) -> Result<Self, ImageSourceError> {
        let parts = ImageUrlParts::parse(&url)?;
        if parts.is_legacy_managed()
            || managed_origin.is_some_and(|origin| {
                parts.origin.eq_ignore_ascii_case(origin.trim_end_matches('/'))
            })
        {
            let id = parts
                .resource
                .strip_prefix(IMAGE_RESOURCE_PREFIX)
                .ok_or(ImageSourceError::InvalidId)?;
            return Ok(Self::Managed {
                id: ImageId::try_from(id.to_owned())?,
            });
        }
        Ok(Self::External {
            url: ExternalImageUrl(url),
        })
    }

    fn from_legacy_url(url: String) -> Result<Self, ImageSourceError> {
        if valid_url_text(&url)
            && [
                "blob:http://tauri.localhost/",
                "blob:https://localhost:1421/",
                "blob:tauri://localhost/",
            ]
            .iter()
            .any(|prefix| url.starts_with(*prefix))
        {
            return Ok(Self::ExpiredPreview);
        }
        Self::from_persistent_url(url, None)
    }
}

struct ImageUrlParts<'a> {
    origin: &'a str,
    host: &'a str,
    port: Option<u16>,
    resource: &'a str,
}

impl<'a> ImageUrlParts<'a> {
    fn parse(url: &'a str) -> Result<Self, ImageSourceError> {
        if !valid_url_text(url) {
            return Err(ImageSourceError::InvalidUrl);
        }
        let (scheme, rest) = url.split_once("://").ok_or(ImageSourceError::InvalidUrl)?;
        if !matches!(scheme, "http" | "https") {
            return Err(ImageSourceError::InvalidUrl);
        }
        let authority_end = rest.find(['/', '?']).unwrap_or(rest.len());
        let authority = &rest[..authority_end];
        let resource = &rest[authority_end..];
        let (host, port) = parse_authority(authority)?;
        let origin = &url[..scheme.len() + 3 + authority_end];
        Ok(Self {
            origin,
            host,
            port,
            resource,
        })
    }

    fn is_legacy_managed(&self) -> bool {
        self.port == Some(LEGACY_MANAGED_IMAGE_PORT)
            && (self.host.eq_ignore_ascii_case("localhost")
                || self.host.eq_ignore_ascii_case("localhost.")
                || self.host == "127.0.0.1"
                || self
                    .host
                    .parse::<Ipv6Addr>()
                    .is_ok_and(|ip| ip.is_loopback()))
    }
}

fn parse_authority(authority: &str) -> Result<(&str, Option<u16>), ImageSourceError> {
    let (host, port) = if let Some(ipv6) = authority.strip_prefix('[') {
        let (host, suffix) = ipv6.split_once(']').ok_or(ImageSourceError::InvalidUrl)?;
        host.parse::<Ipv6Addr>()
            .map_err(|_| ImageSourceError::InvalidUrl)?;
        let port = if suffix.is_empty() {
            None
        } else {
            Some(
                suffix
                    .strip_prefix(':')
                    .ok_or(ImageSourceError::InvalidUrl)?,
            )
        };
        (host, port)
    } else {
        let (host, port) = match authority.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        };
        if host.is_empty()
            || !host.chars().all(|ch| ch.is_alphanumeric() || matches!(ch, '.' | '-' | '_'))
        {
            return Err(ImageSourceError::InvalidUrl);
        }
        (host, port)
    };
    let port = port
        .map(|port| {
            if port.is_empty() || !port.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(ImageSourceError::InvalidUrl);
            }
            port.parse::<u16>().map_err(|_| ImageSourceError::InvalidUrl)
        })
        .transpose()?;
    Ok((host, port))
}

fn valid_url_text(url: &str) -> bool {
    !url.is_empty()
        && url.len() <= MAX_IMAGE_URL_BYTES
        && !url.chars().any(|ch| ch.is_whitespace() || ch.is_control())
        && !url.contains(['@', '#', '\\'])
}

#[derive(Deserialize)]
#[serde(untagged)]
enum SavedImageSource {
    Typed(ImageSource),
    Legacy(String),
}

pub(super) fn deserialize_image_source<'de, D>(deserializer: D) -> Result<ImageSource, D::Error>
where
    D: Deserializer<'de>,
{
    match SavedImageSource::deserialize(deserializer)? {
        SavedImageSource::Typed(source) => Ok(source),
        SavedImageSource::Legacy(url) => ImageSource::from_legacy_url(url).map_err(D::Error::custom),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, from_value, json, to_value};

    use super::{ImageSource, ImageSourceError};
    use crate::practice::GeneratedInstance;

    const ID: &str = "01234567-89ab-cdef-0123-456789abcdef";
    const MANAGED_ORIGIN: &str = "https://localhost:1431";

    fn saved_picture(url: &str) -> Value {
        json!({
            "kind": "image_vocabulary",
            "choices": [
                {"id": 1, "hanzi": "猫", "english": "cat"},
                {"id": 2, "hanzi": "狗", "english": "dog"},
                {"id": 3, "hanzi": "书", "english": "book"},
                {"id": 4, "hanzi": "桌子", "english": "table"}
            ],
            "correct_ids": [1],
            "grid_size": 2,
            "image_url": url,
            "scene": "A cat"
        })
    }

    #[test]
    fn managed_images_store_only_canonical_identity() {
        let url = format!("{MANAGED_ORIGIN}/v1/images/{}", ID.to_uppercase());
        let source = ImageSource::from_generated_url(url, MANAGED_ORIGIN).unwrap();
        let wire = to_value(&source).unwrap();
        assert_eq!(wire, json!({"kind": "managed", "id": ID}));
        let restored: ImageSource = from_value(wire).unwrap();
        assert_eq!(restored, source);
        assert_eq!(
            restored.resolve_url("https://localhost:9443/"),
            Some(format!("https://localhost:9443/v1/images/{ID}"))
        );
    }

    #[test]
    fn legacy_managed_urls_round_trip_without_transport() {
        for origin in [
            "http://127.0.0.1:1431",
            "http://localhost:1431",
            "http://[::1]:1431",
            "https://LOCALHOST:1431",
            "https://localhost.:1431",
            MANAGED_ORIGIN,
        ] {
            let legacy = saved_picture(&format!("{origin}/v1/images/{ID}"));
            let restored = GeneratedInstance::decode(&legacy.to_string(), "image-vocabulary").unwrap();
            let canonical = to_value(&restored).unwrap();
            assert_eq!(canonical["image"], json!({"kind": "managed", "id": ID}));
            assert!(canonical.get("image_url").is_none());
            assert_eq!(canonical["choices"], legacy["choices"]);
            assert_eq!(canonical["correct_ids"], legacy["correct_ids"]);
            assert_eq!(canonical["scene"], legacy["scene"]);
            assert_eq!(
                GeneratedInstance::decode(&canonical.to_string(), "image-vocabulary").unwrap(),
                restored
            );
        }
    }

    #[test]
    fn external_service_urls_keep_their_own_origin() {
        for origin in [
            "http://127.0.0.1:53112",
            "https://images.example.org",
            "https://localhost.example.org:1431",
        ] {
            let url = format!("{origin}/v1/images/{ID}");
            let source = ImageSource::from_generated_url(url.clone(), MANAGED_ORIGIN).unwrap();
            assert_eq!(to_value(&source).unwrap(), json!({"kind": "external", "url": url}));
            assert_eq!(source.resolve_url("https://localhost:9443"), Some(url.clone()));
            let legacy = saved_picture(&url);
            let decoded = GeneratedInstance::decode(&legacy.to_string(), "image-vocabulary").unwrap();
            assert_eq!(to_value(decoded).unwrap()["image"], to_value(&source).unwrap());
        }
    }

    #[test]
    fn invalid_or_misclassified_image_references_are_rejected() {
        for url in [
            "https://localhost:1431/v1/images/../../secret",
            "https://localhost:1431/v1/images/not-a-uuid",
            "https://localhost:1431/v1/images/01234567-89ab-cdef-0123-456789abcdef?token=x",
            "https://localhost:1431/v1/images/01234567-89ab-cdef-0123-456789abcdef#fragment",
            "https://user@example.org/image.png",
            "https://example.org:wrong/image.png",
            "https:///image.png",
            "file:///image.png",
        ] {
            assert!(ImageSource::from_generated_url(url.to_owned(), MANAGED_ORIGIN).is_err());
            assert!(GeneratedInstance::decode(&saved_picture(url).to_string(), "image-vocabulary").is_err());
        }
        assert!(from_value::<ImageSource>(json!({"kind": "managed", "id": "../secret"})).is_err());
        assert!(from_value::<ImageSource>(json!({
            "kind": "external", "url": format!("{MANAGED_ORIGIN}/v1/images/{ID}")
        })).is_err());
        let mut duplicate = saved_picture(&format!("{MANAGED_ORIGIN}/v1/images/{ID}"));
        duplicate["image"] = json!({"kind": "managed", "id": ID});
        assert!(GeneratedInstance::decode(&duplicate.to_string(), "image-vocabulary").is_err());
    }

    #[test]
    fn legacy_blob_is_regenerable_but_cannot_be_a_new_persistent_image() {
        let url = "blob:https://localhost:1421/01234567-89ab-cdef-0123-456789abcdef";
        let restored = GeneratedInstance::decode(&saved_picture(url).to_string(), "image-vocabulary").unwrap();
        let GeneratedInstance::ImageVocabulary { image, .. } = &restored else {
            panic!("Expected saved image exercise");
        };
        assert_eq!(*image, ImageSource::ExpiredPreview);
        assert_eq!(image.resolve_url(MANAGED_ORIGIN), None);
        let canonical = to_value(restored).unwrap();
        assert_eq!(canonical["image"], json!({"kind": "expired_preview"}));
        assert!(canonical.get("image_url").is_none());
        assert_eq!(
            ImageSource::from_generated_url(url.to_owned(), MANAGED_ORIGIN),
            Err(ImageSourceError::InvalidUrl)
        );
    }
}
