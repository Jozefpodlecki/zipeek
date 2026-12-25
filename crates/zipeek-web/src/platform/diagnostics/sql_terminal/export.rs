use crate::platform::browser::use_browser_document;
use crate::platform::diagnostics::use_database_debug_service;
use crate::platform::service_hooks::*;
use chrono::Utc;
use wasm_bindgen_futures::spawn_local;
use web_sys::Element;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::file_export::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;

use zipeek_plugin_web::contexts::notifications::use_notification_service;
use zipeek_application::notifications::*;
use zipeek_services::file_export::FileExportService;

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
    let menu = use_node_ref();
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
                    let timestamp = Utc::now().format("%Y%m%d-%H%M%S").to_string();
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
    let menu_position = match props.source {
        ExportSource::TablePreview => "bottom-full mb-1",
        ExportSource::QueryResults => "top-full mt-1",
    };
    html! {
        <details
            ref={menu.clone()}
            class="relative z-20 shrink-0"
        >
            <summary
                data-debug-sql-export-menu=""
                aria-label="Export results"
                title="Export results"
                class="grid size-8 cursor-theme-pointer list-none place-items-center rounded-md border border-line hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-accent"
            >
                <Icon
                    data={IconData::LUCIDE_DOWNLOAD}
                    width="16"
                    height="16"
                />
            </summary>
            <div class={classes!("absolute", "right-0", "min-w-28", "rounded-md", "border", "border-line", "bg-raised", "p-1", "shadow-lg", menu_position)}>
                {for [ExportFormat::Csv, ExportFormat::Json].into_iter().map(|format| {
                    let export = export.clone();
                    let menu = menu.clone();
                    let onclick = Callback::from(move |_: MouseEvent| {
                        if let Some(element) = menu.cast::<Element>() {
                            let _ = element.remove_attribute("open");
                        }
                        export.emit(format);
                    });
                    let label = format!("Export full result as {}", format.label());
                    html! {
                        <Button
                            key={format.label()}
                            title={label.clone()}
                            label={label}
                            disabled={*busy}
                            on_click={onclick}
                            class="block min-h-8 w-full rounded-sm px-2 text-left text-sm hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50"
                            data={DataAttributes::default().with("data-debug-sql-export", format.extension())}
                        >
                            <>{format.label()}</>
                        </Button>
                    }
                })}
            </div>
        </details>
    }
}
