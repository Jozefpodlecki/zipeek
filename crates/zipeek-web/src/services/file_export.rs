use gloo::timers::callback::Timeout;
use js_sys::Array;
use thiserror::Error;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Blob, Document, HtmlAnchorElement, Url};
use zipeek_services::{AppServices, ServiceError, file_export::{ExportReceipt, ExportRequest, QueryFileRequest}};

use zipeek_db::query_export::QueryExportError;

#[derive(Debug, Error)]
pub(crate) enum FileExportError {
    #[error(transparent)]
    Payload(#[from] QueryExportError),
    #[error("Could not construct export file: {0}")]
    Blob(String),
    #[error("Could not initiate browser download: {0}")]
    Browser(String),
    #[error(transparent)]
    Native(#[from] ServiceError),
}

#[derive(Clone)]
pub(crate) struct FileExportService {
    document: Document,
    services: AppServices,
}

impl FileExportService {
    pub fn new(document: Document, services: AppServices) -> Self {
        Self { document, services }
    }

    pub async fn desktop(&self, request: ExportRequest) -> Result<ExportReceipt, FileExportError> {
        request.validate()?;
        Ok(self.services.file_export().export(request).await?)
    }

    pub async fn desktop_query(&self, request: QueryFileRequest) -> Result<ExportReceipt, FileExportError> {
        request.statement()?;
        Ok(self.services.file_export().export_query(request).await?)
    }

    pub fn browser(&self, request: ExportRequest) -> Result<String, FileExportError> {
        request.validate()?;
        let filename = request.filename();
        let data = Array::new();
        data.push(&JsValue::from_str(&request.contents));
        let blob = Blob::new_with_str_sequence(&data).map_err(|error| FileExportError::Blob(format!("{error:?}")))?;
        let link: HtmlAnchorElement = self.document.create_element("a")
            .map_err(|error| FileExportError::Browser(format!("{error:?}")))?
            .dyn_into().map_err(|_| FileExportError::Browser("Download element unavailable".into()))?;
        let url = Url::create_object_url_with_blob(&blob).map_err(|error| FileExportError::Browser(format!("{error:?}")))?;
        link.set_href(&url);
        link.set_download(&filename);
        link.click();
        Timeout::new(1000, move || {
            if let Err(error) = Url::revoke_object_url(&url) {
                log::warn!("Could not release export URL: {error:?}");
            }
        }).forget();
        Ok(filename)
    }
}
