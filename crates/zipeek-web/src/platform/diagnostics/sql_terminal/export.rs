use crate::platform::browser::use_browser_document;
use crate::platform::diagnostics::use_database_debug_service;
use crate::platform::service_hooks::{use_is_desktop, use_native_file_export};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::file_export::{ExportFormat, ExportSource, QueryFileRequest};

use crate::platform::browser::file_export::FileExportService;
use crate::shared::notifications::ExportOperation;
use crate::shared::notifications::Notification;
use crate::shared::notifications::NotificationKind;
use crate::shared::notifications::use_notification_service;

#[derive(Properties, PartialEq)]
pub struct ExportButtonsProps {
    pub statement: String,
    pub name: String,
    pub columns: Vec<String>,
    pub source: ExportSource,
}

#[function_component(ExportButtons)]
pub fn export_buttons(props: &ExportButtonsProps) -> Html {
    let cap_document = use_browser_document();
    let cap_is_desktop = use_is_desktop();
    let cap_native_file_export = use_native_file_export();
    let notifications = use_notification_service();
    let busy = use_state_eq(|| false);
    let queries = use_database_debug_service();
    let export = {
        let service = FileExportService::new(cap_document, cap_native_file_export.clone());
        let desktop = cap_is_desktop;
        let statement = props.statement.clone();
        let name = props.name.clone();
        let columns = props.columns.clone();
        let source = props.source;
        let busy = busy.clone();
        Callback::from(move |format: ExportFormat| {
            if *busy {
                return;
            }
            busy.set(true);
            let operation = ExportOperation::new();
            let mut pending = Notification::new(
                NotificationKind::Progress,
                format!("Exporting {}", format.label()),
                None,
            );
            pending.operation = Some(operation);
            notifications.publish(pending);
            let service = service.clone();
            let notifications = notifications.clone();
            let busy = busy.clone();
            let queries = queries.clone();
            let statement = statement.clone();
            let name = name.clone();
            let columns = columns.clone();
            spawn_local(async move {
                let result: Result<Notification, String> = async {
                    let timestamp = chrono::Utc::now().format("%Y%m%d-%H%M%S").to_string();
                    let request = QueryFileRequest::new(
                        source, format, &name, &timestamp, statement, columns,
                    )
                    .map_err(|error| error.to_string())?;
                    if desktop {
                        let receipt = service
                            .desktop_query(request)
                            .await
                            .map_err(|error| error.to_string())?;
                        let mut notice = Notification::new(
                            NotificationKind::Export,
                            format!("{} exported", format.label()),
                            Some(receipt.filename.clone()),
                        );
                        notice.receipt = Some(receipt);
                        Ok(notice)
                    } else {
                        let request = queries
                            .export_file(&request)
                            .await
                            .map_err(|error| error.to_string())?;
                        let filename = service
                            .browser(request)
                            .map_err(|error| error.to_string())?;
                        Ok(Notification::new(
                            NotificationKind::Information,
                            "Download requested",
                            Some(filename),
                        ))
                    }
                }
                .await;
                let mut notification = result.unwrap_or_else(|error| {
                    Notification::new(NotificationKind::Error, "Export failed", Some(error))
                });
                notification.operation = Some(operation);
                notifications.publish(notification);
                busy.set(false);
            });
        })
    };
    html! {
        <div class="flex items-center gap-1">
            {for [ExportFormat::Csv, ExportFormat::Json].into_iter().map(|format| {
                let export = export.clone();
                let onclick = Callback::from(move |_: MouseEvent| export.emit(format));
                let label = format!("Export full result as {}", format.label());
                html! {
                    <button type="button" key={format.label()} data-debug-sql-export={format.extension()} title={label.clone()} aria-label={label} disabled={*busy} {onclick}
                        class="relative grid size-9 shrink-0 place-items-center rounded-lg border border-line pt-0 pb-2 hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50">
                        <Icon data={IconData::LUCIDE_DOWNLOAD} width="15" height="15" />
                        <span aria-hidden="true" class="absolute inset-x-0 bottom-0.5 text-center text-[8px] font-semibold leading-none">{format.label()}</span>
                    </button>
                }
            })}
        </div>
    }
}
