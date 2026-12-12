use js_sys::Array;
use std::error::Error as StdError;
use std::fmt::Debug;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result as FmtResult;
use std::net::SocketAddrV4;
use std::{cell::RefCell, rc::Rc};

use js_sys::{JSON, Reflect};
use wasm_bindgen::JsValue;
use web_sys::{Storage, Url};

const SETTINGS_KEY: &str = "zipeek.preferences.v1";
const DEFAULT_URL: &str = "http://127.0.0.1:1234/v1/";
use zipeek_local_tls::{AI_PORT, AI_URL as LOCAL_URL, is_managed_ai_url, is_previous_managed_ai_url};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternalAiEndpoint(String);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndpointError {
    InvalidUrl,
    InvalidAddress,
    InvalidPort,
    ManagedEndpoint,
}

impl Display for EndpointError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str(match self {
            Self::InvalidUrl => {
                "Use an HTTP endpoint ending in /v1/ without credentials, query or fragment."
            }
            Self::InvalidAddress => "Use a loopback or private IPv4 address.",
            Self::InvalidPort => "Use a nonzero port. Private LAN connections use port 1234.",
            Self::ManagedEndpoint => "Port 1430 is reserved for Zipeek Local AI.",
        })
    }
}
impl StdError for EndpointError {}

impl ExternalAiEndpoint {
    pub fn parse(value: &str) -> Result<Self, EndpointError> {
        let value = value
            .trim()
            .strip_prefix("http://")
            .ok_or(EndpointError::InvalidUrl)?;
        let (authority, path) = value.split_once('/').ok_or(EndpointError::InvalidUrl)?;
        if !matches!(path, "v1" | "v1/") {
            return Err(EndpointError::InvalidUrl);
        }
        let address: SocketAddrV4 = authority
            .parse()
            .map_err(|_| EndpointError::InvalidAddress)?;
        if !(address.ip().is_private() || address.ip().is_loopback()) {
            return Err(EndpointError::InvalidAddress);
        }
        if address.port() == 0 || (!address.ip().is_loopback() && address.port() != 1234) {
            return Err(EndpointError::InvalidPort);
        }
        if address.ip().is_loopback() && address.port() == AI_PORT {
            return Err(EndpointError::ManagedEndpoint);
        }
        Ok(Self(format!("http://{address}/v1/")))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AiConfigurationStore {
    storage: Storage,
    api_key: Rc<RefCell<Option<SessionKey>>>,
}

#[derive(Clone, PartialEq, Eq)]
struct SessionKey {
    endpoint: String,
    secret: String,
}

impl Debug for SessionKey {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("SessionKey").finish_non_exhaustive()
    }
}

pub struct AiConfiguration {
    pub url: String,
    pub model: String,
    pub key_present: bool,
}

fn setting(document: &JsValue, key: &str) -> String {
    Reflect::get(document, &JsValue::from_str(key))
        .ok()
        .and_then(|value| value.as_string())
        .unwrap_or_default()
}

impl AiConfigurationStore {
    pub fn new(storage: Storage) -> Self {
        Self {
            storage,
            api_key: Rc::new(RefCell::new(None)),
        }
    }

    fn settings(&self) -> Result<(Storage, JsValue), String> {
        let storage = self.storage.clone();
        let content = storage
            .get_item(SETTINGS_KEY)
            .map_err(|_| "Browser storage unavailable".to_owned())?
            .unwrap_or_else(|| "{}".to_owned());
        let document = JSON::parse(&content).map_err(|_| "Invalid settings document".to_owned())?;
        if !document.is_object() || Array::is_array(&document) || document.is_null() {
            return Err("Invalid settings document".to_owned());
        }
        Ok((storage, document))
    }

    pub fn configuration(&self) -> AiConfiguration {
        let (url, model) = self
            .settings()
            .map(|(_, document)| {
                let url = setting(&document, "ai_url");
                (
                    if url.is_empty() {
                        DEFAULT_URL.to_owned()
                    } else if is_managed_ai_url(&url) || is_previous_managed_ai_url(&url) {
                        LOCAL_URL.to_owned()
                    } else {
                        url
                    },
                    setting(&document, "ai_model"),
                )
            })
            .unwrap_or_else(|_| (DEFAULT_URL.to_owned(), String::new()));
        let key_present = !self.key_for_endpoint(&url).is_empty();
        AiConfiguration {
            url,
            model,
            key_present,
        }
    }

    pub fn external_configuration(&self) -> AiConfiguration {
        let current = self.configuration();
        if current.url != LOCAL_URL {
            return current;
        }
        let (url, model) = self
            .settings()
            .map(|(_, document)| {
                let url = setting(&document, "ai_external_url");
                let model = setting(&document, "ai_external_model");
                (
                    if url.is_empty() {
                        DEFAULT_URL.to_owned()
                    } else {
                        url
                    },
                    model,
                )
            })
            .unwrap_or_else(|_| (DEFAULT_URL.to_owned(), String::new()));
        AiConfiguration {
            url,
            model,
            key_present: false,
        }
    }

    pub fn save_external_endpoint(&self, endpoint: &ExternalAiEndpoint) -> Result<(), String> {
        let current = self.configuration();
        let previous = self.external_configuration();
        if previous.url == endpoint.as_str() {
            return Ok(());
        }
        let (storage, document) = self.settings()?;
        Self::set_field(&document, "ai_external_url", endpoint.as_str())?;
        Self::set_field(&document, "ai_external_model", "")?;
        if current.url != LOCAL_URL {
            Self::set_field(&document, "ai_url", endpoint.as_str())?;
            Self::set_field(&document, "ai_model", "")?;
        }
        Self::persist(&storage, &document)?;
        self.clear_key();
        Ok(())
    }

    fn set_field(document: &JsValue, field: &str, value: &str) -> Result<(), String> {
        Reflect::set(
            document,
            &JsValue::from_str(field),
            &JsValue::from_str(value),
        )
        .map_err(|_| "Settings could not be saved".to_owned())?;
        Ok(())
    }

    fn persist(storage: &Storage, document: &JsValue) -> Result<(), String> {
        let json = JSON::stringify(document)
            .map_err(|_| "Settings could not be saved".to_owned())?
            .as_string()
            .ok_or_else(|| "Settings could not be saved".to_owned())?;
        storage
            .set_item(SETTINGS_KEY, &json)
            .map_err(|_| "Settings could not be saved".to_owned())
    }

    pub fn save_configuration(&self, url: &str, model: &str, key: &str) -> Result<(), String> {
        if model.trim().is_empty() {
            return Err("A model identifier is required".to_owned());
        }
        self.save_provider_configuration(url, model, key)
    }

    pub fn save_provider_configuration(
        &self,
        url: &str,
        model: &str,
        key: &str,
    ) -> Result<(), String> {
        let url = Self::normalized_url(url)?;
        let model = model.trim();
        let (storage, document) = self
            .settings()
            .map_err(|_| "Browser storage unavailable; settings could not be saved".to_owned())?;
        let previous = self.configuration();
        Self::set_field(&document, "ai_url", &url)?;
        Self::set_field(&document, "ai_model", model)?;
        if url != LOCAL_URL {
            Self::set_field(&document, "ai_external_url", &url)?;
            Self::set_field(&document, "ai_external_model", model)?;
        } else if previous.url != LOCAL_URL {
            Self::set_field(&document, "ai_external_url", &previous.url)?;
            Self::set_field(&document, "ai_external_model", &previous.model)?;
        }
        Self::persist(&storage, &document)?;
        if url == LOCAL_URL || previous.url != url {
            self.clear_key();
        }
        if url != LOCAL_URL && !key.trim().is_empty() {
            *self.api_key.borrow_mut() = Some(SessionKey {
                endpoint: url,
                secret: key.trim().to_owned(),
            });
        }
        Ok(())
    }

    fn normalized_url(url: &str) -> Result<String, String> {
        let parsed = Url::new(url.trim()).map_err(|_| "Invalid AI endpoint URL".to_owned())?;
        if !matches!(parsed.protocol().as_str(), "http:" | "https:") {
            return Err("Only HTTP(S) AI endpoints are supported".to_owned());
        }
        if !parsed.username().is_empty() || !parsed.password().is_empty() {
            return Err("Do not place credentials in the endpoint URL".to_owned());
        }
        let url = parsed.href();
        if is_managed_ai_url(&url) {
            Ok(LOCAL_URL.to_owned())
        } else {
            Ok(url)
        }
    }

    pub fn save_provider_endpoint(&self, url: &str) -> Result<(), String> {
        let url = Self::normalized_url(url)?;
        if url == LOCAL_URL {
            return Err(EndpointError::ManagedEndpoint.to_string());
        }
        let current = self.configuration();
        let model = if current.url == url {
            current.model.as_str()
        } else {
            ""
        };
        self.save_provider_configuration(&url, model, "")
    }

    pub fn api_key_for_request(&self) -> String {
        self.key_for_endpoint(&self.configuration().url)
    }

    pub fn key_for_endpoint(&self, endpoint: &str) -> String {
        self.api_key
            .borrow()
            .as_ref()
            .filter(|key| key.endpoint.trim_end_matches('/') == endpoint.trim_end_matches('/'))
            .map(|key| key.secret.clone())
            .unwrap_or_default()
    }

    pub fn clear_key(&self) {
        *self.api_key.borrow_mut() = None;
    }
}

#[cfg(test)]
mod endpoint_tests {
    use super::*;

    #[test]
    fn external_endpoint_respects_ownership_and_transport_limits() {
        assert_eq!(
            ExternalAiEndpoint::parse("http://127.0.0.1:1235/v1")
                .unwrap()
                .as_str(),
            "http://127.0.0.1:1235/v1/"
        );
        assert!(ExternalAiEndpoint::parse("http://192.168.1.1:1234/v1/").is_ok());
        for value in [
            "http://127.0.0.1:1430/v1/",
            "http://127.0.0.1:0/v1/",
            "http://8.8.8.8:1234/v1/",
            "http://192.168.1.1:8888/v1/",
            "http://127.0.0.1:1234/v1/?key=x",
        ] {
            assert!(ExternalAiEndpoint::parse(value).is_err(), "{value}");
        }
    }
}
