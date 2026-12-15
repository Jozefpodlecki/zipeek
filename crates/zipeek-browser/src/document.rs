use fmt::Display;
use fmt::Formatter;
use fmt::Result as FmtResult;
use std::{error::Error, fmt, str::FromStr};

use wasm_bindgen::JsValue;
use web_sys::{Document, Element, HtmlElement, Url, Window};

#[derive(Clone)]
pub struct Scroller {
    document: Document,
    window: Window,
}

impl Scroller {
    pub fn new(document: Document, window: Window) -> Self {
        Self { document, window }
    }

    pub fn to_top(&self) {
        self.window.scroll_to_with_x_and_y(0.0, 0.0);
    }

    pub fn to_id(&self, id: &str) -> bool {
        let Some(element) = self.document.get_element_by_id(id) else {
            return false;
        };
        element.scroll_into_view();
        true
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetPath(String);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidAssetPath;

impl Display for InvalidAssetPath {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter.write_str("Expected a relative static asset path")
    }
}

impl Error for InvalidAssetPath {}

impl FromStr for AssetPath {
    type Err = InvalidAssetPath;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let path = value.strip_suffix('/').unwrap_or(value);
        if path.is_empty()
            || path.split('/').any(|segment| {
                segment.is_empty()
                    || matches!(segment, "." | "..")
                    || !segment.bytes().all(|byte| {
                        byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.')
                    })
            })
        {
            return Err(InvalidAssetPath);
        }
        Ok(Self(value.to_owned()))
    }
}

impl AsRef<str> for AssetPath {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrowserDocumentError {
    MissingRoot,
    MissingBody,
    MissingBase,
    DomOperation {
        operation: &'static str,
        message: String,
    },
}

impl Display for BrowserDocumentError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::MissingRoot => write!(formatter, "Document root is unavailable"),
            Self::MissingBody => write!(formatter, "Document body is unavailable"),
            Self::MissingBase => write!(formatter, "Document base URI is unavailable"),
            Self::DomOperation { operation, message } => {
                write!(formatter, "Could not {operation}: {message}")
            }
        }
    }
}

impl Error for BrowserDocumentError {}

impl BrowserDocumentError {
    fn dom(operation: &'static str, error: JsValue) -> Self {
        Self::DomOperation {
            operation,
            message: error.as_string().unwrap_or_else(|| format!("{error:?}")),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BrowserDocument {
    document: Document,
    root: Element,
    body: HtmlElement,
}

impl BrowserDocument {
    pub fn new(document: Document) -> Result<Self, BrowserDocumentError> {
        let root = document
            .document_element()
            .ok_or(BrowserDocumentError::MissingRoot)?;
        let body = document.body().ok_or(BrowserDocumentError::MissingBody)?;
        Ok(Self {
            document,
            root,
            body,
        })
    }

    pub fn document(&self) -> &Document {
        &self.document
    }

    pub fn asset_url(&self, relative: &AssetPath) -> Result<String, BrowserDocumentError> {
        let base = self
            .document
            .base_uri()
            .map_err(|error| BrowserDocumentError::dom("read document base URI", error))?
            .ok_or(BrowserDocumentError::MissingBase)?;
        Url::new_with_base(relative.as_ref(), &base)
            .map(|url| url.href())
            .map_err(|error| BrowserDocumentError::dom("resolve static asset URL", error))
    }

    pub fn active_element(&self) -> Option<Element> {
        self.document.active_element()
    }

    pub fn root(&self) -> &Element {
        &self.root
    }

    pub fn body(&self) -> &HtmlElement {
        &self.body
    }

    pub fn set_root_attribute(&self, name: &str, value: &str) -> Result<(), BrowserDocumentError> {
        self.root
            .set_attribute(name, value)
            .map_err(|error| BrowserDocumentError::dom("set root attribute", error))
    }

    pub fn remove_root_attribute(&self, name: &str) -> Result<(), BrowserDocumentError> {
        self.root
            .remove_attribute(name)
            .map_err(|error| BrowserDocumentError::dom("remove root attribute", error))
    }

    pub fn toggle_root_class(
        &self,
        name: &str,
        enabled: bool,
    ) -> Result<bool, BrowserDocumentError> {
        self.root
            .class_list()
            .toggle_with_force(name, enabled)
            .map_err(|error| BrowserDocumentError::dom("toggle root class", error))
    }

    pub fn toggle_body_class(
        &self,
        name: &str,
        enabled: bool,
    ) -> Result<bool, BrowserDocumentError> {
        self.body
            .class_list()
            .toggle_with_force(name, enabled)
            .map_err(|error| BrowserDocumentError::dom("toggle body class", error))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_asset_paths_are_relative_and_unambiguous() {
        for path in [
            "courses/world.svg",
            "docs/",
            "docs/architecture/ui-architecture.md",
        ] {
            assert_eq!(path.parse::<AssetPath>().unwrap().as_ref(), path);
        }
        for path in [
            "",
            "/world.svg",
            "../world.svg",
            "docs//index.json",
            "docs/./index.json",
            "https://example.com/world.svg",
            "docs/%2e%2e/world.svg",
            "world.svg?x=1",
            "world.svg#id",
            "docs\\index.json",
        ] {
            assert!(path.parse::<AssetPath>().is_err());
        }
    }

    #[test]
    fn missing_document_parts_have_distinct_errors() {
        assert_ne!(
            BrowserDocumentError::MissingRoot,
            BrowserDocumentError::MissingBody
        );
        assert!(
            BrowserDocumentError::MissingRoot
                .to_string()
                .contains("root")
        );
        assert!(
            BrowserDocumentError::MissingBody
                .to_string()
                .contains("body")
        );
    }

    #[test]
    fn dom_operations_include_the_failed_action() {
        let error = BrowserDocumentError::DomOperation {
            operation: "set root attribute",
            message: "invalid attribute".to_owned(),
        };
        assert!(error.to_string().contains("set root attribute"));
        assert!(error.to_string().contains("invalid attribute"));
    }
}
