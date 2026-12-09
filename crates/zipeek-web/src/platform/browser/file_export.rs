use gloo::timers::callback::Timeout;
use js_sys::Array;
use thiserror::Error;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Blob, Document, HtmlAnchorElement, Url};
use zipeek_services::{
    ServiceError,
    file_export::{ExportReceipt, ExportRequest, NativeFileExportService, QueryFileRequest},
};

use zipeek_db::query_export::QueryExportError;

#[derive(Debug, Error)]
pub enum FileExportError {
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
pub struct FileExportService {
    document: Document,
    native: NativeFileExportService,
}

impl FileExportService {
    pub fn new(document: Document, native: NativeFileExportService) -> Self {
        Self { document, native }
    }

    pub async fn desktop(&self, request: ExportRequest) -> Result<ExportReceipt, FileExportError> {
        request.validate()?;
        Ok(self.native.export(request).await?)
    }

    pub async fn desktop_query(
        &self,
        request: QueryFileRequest,
    ) -> Result<ExportReceipt, FileExportError> {
        request.statement()?;
        Ok(self.native.export_query(request).await?)
    }

    pub fn browser(&self, request: ExportRequest) -> Result<String, FileExportError> {
        request.validate()?;
        let filename = request.filename();
        let data = Array::new();
        data.push(&JsValue::from_str(&request.contents));
        let blob = Blob::new_with_str_sequence(&data)
            .map_err(|error| FileExportError::Blob(format!("{error:?}")))?;
        self.browser_blob(&blob, &filename)?;
        Ok(filename)
    }

    pub fn browser_blob(&self, blob: &Blob, filename: &str) -> Result<(), FileExportError> {
        let link: HtmlAnchorElement = self
            .document
            .create_element("a")
            .map_err(|error| FileExportError::Browser(format!("{error:?}")))?
            .unchecked_into();
        let url = Url::create_object_url_with_blob(blob)
            .map_err(|error| FileExportError::Browser(format!("{error:?}")))?;
        link.set_href(&url);
        link.set_download(filename);
        link.click();
        Timeout::new(1000, move || {
            if let Err(error) = Url::revoke_object_url(&url) {
                log::warn!("Could not release export URL: {error:?}");
            }
        })
        .forget();
        Ok(())
    }
}
