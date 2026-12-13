use crate::{AppServices, ServiceError, tauri::commands};

pub use zipeek_db::query_export::{
    ExportFormat, ExportPath, ExportReceipt, ExportRequest, ExportSource, QueryFileRequest,
};

#[derive(Clone, Debug, PartialEq)]
pub struct NativeFileExportService(pub(crate) AppServices);

impl NativeFileExportService {
    pub async fn export(&self, request: ExportRequest) -> Result<ExportReceipt, ServiceError> {
        self.0
            .desktop_native()?
            .execute::<commands::ExportFile>(&commands::ExportFileArgs { request })
            .await
            .map_err(ServiceError::from)
    }

    pub async fn export_query(
        &self,
        request: QueryFileRequest,
    ) -> Result<ExportReceipt, ServiceError> {
        self.0
            .desktop_native()?
            .execute::<commands::ExportDictionaryQuery>(&commands::ExportDictionaryQueryArgs {
                request,
            })
            .await
            .map_err(ServiceError::from)
    }

    pub async fn reveal(&self, path: &ExportPath) -> Result<(), ServiceError> {
        self.0
            .desktop_native()?
            .execute::<commands::RevealExport>(&commands::RevealExportArgs {
                path: path.as_str().to_owned(),
            })
            .await
            .map_err(ServiceError::from)
    }
}
