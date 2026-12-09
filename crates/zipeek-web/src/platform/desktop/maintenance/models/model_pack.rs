use zipeek_ui::typography::Typography;
use zipeek_ui::button::IconButton;
use zipeek_ui::attributes::DataAttributes;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_services::maintenance::{DownloadPhase, MaintenanceAction, ModelView};
use zipeek_ui::feedback::{StatusKind, StatusNotice};

use super::super::{BUTTON, bytes, progress::TransferProgress};

#[derive(Properties, PartialEq)]
pub struct ModelPackProps {
    pub pack: ModelView,
    pub act: Callback<MaintenanceAction>,
    pub pending: bool,
    pub busy: bool,
}

#[function_component(ModelPack)]
pub fn model_pack(props: &ModelPackProps) -> Html {
    let pack = &props.pack;
    let status = &pack.status;
    let global_busy = props.busy;
    let on_download = {
        let act = props.act.clone();
        let id = pack.id.clone();
        Callback::from(move |_| act.emit(MaintenanceAction::DownloadModel(id.clone())))
    };
    let on_cancel = {
        let act = props.act.clone();
        let id = pack.id.clone();
        Callback::from(move |_| act.emit(MaintenanceAction::CancelModel(id.clone())))
    };
    let on_select = {
        let act = props.act.clone();
        let id = pack.id.clone();
        Callback::from(move |_| act.emit(MaintenanceAction::SelectModel(id.clone())))
    };
    let (download_label, download_icon) = match status.phase {
        DownloadPhase::Cancelled => ("Resume download", IconData::LUCIDE_PLAY),
        DownloadPhase::Failed => ("Retry download", IconData::LUCIDE_REFRESH_CW),
        _ => ("Download model", IconData::LUCIDE_DOWNLOAD),
    };
    let status_label = match status.phase {
        DownloadPhase::Missing => "Not downloaded",
        DownloadPhase::Downloading => "Downloading...",
        DownloadPhase::Verifying => "Verifying model files...",
        DownloadPhase::Installed if pack.selected => "Selected. Applied on the next service start.",
        DownloadPhase::Installed => "Downloaded. Select to verify and use this model.",
        DownloadPhase::Cancelled => "Download cancelled. Partial files are kept for resuming.",
        DownloadPhase::Failed => "Download needs attention.",
    };
    html! {
        <article
            class="space-y-2 rounded-xl border border-line bg-raised p-3"
            data-model-pack={pack.id.clone()}
            data-model-selected={pack.selected.to_string()}
        >
            <p class="font-medium">{&pack.name}</p>
            <p class={Typography::Caption.class()}>{format!("Download: {}", bytes(status.total))}</p>
            <p class={Typography::Caption.class()}>{&pack.hardware}</p>
            <p class="flex flex-wrap gap-3 text-sm">
                <a href={pack.source.clone()} target="_blank" rel="noopener noreferrer" class="text-accent underline">
                    {"Model source"}
                </a>
                <a href={pack.license_url.clone()} target="_blank" rel="noopener noreferrer" class="text-accent underline">
                    {format!("License: {}", pack.license)}
                </a>
            </p>
            <p role="status" aria-live="polite" class="text-sm">{status_label}</p>
            if status.phase.busy() {
                <TransferProgress
                    received={status.received}
                    total={Some(status.total)}
                    label={format!("{} download progress", pack.name)}
                    verifying={status.phase == DownloadPhase::Verifying}
                />
                <IconButton class={BUTTON} on_click={on_cancel} disabled={props.pending} title="Cancel download" label="Cancel download" data={DataAttributes::default().with("data-model-cancel", pack.id.clone())} icon={IconData::LUCIDE_SQUARE} width="16px" height="16px" />
            } else if status.phase == DownloadPhase::Installed {
                if !pack.selected {
                    <IconButton class={BUTTON} on_click={on_select} disabled={global_busy} title="Select downloaded model" label="Select downloaded model" data={DataAttributes::default().with("data-model-select", pack.id.clone())} icon={IconData::LUCIDE_CHECK} width="16px" height="16px" />
                }
            } else {
                <IconButton class={BUTTON} on_click={on_download} disabled={global_busy} title={download_label} label={download_label} data={DataAttributes::default().with("data-model-download", pack.id.clone())} icon={download_icon} width="16px" height="16px" />
            }
            if let Some(error) = &status.error {
                <StatusNotice kind={StatusKind::Error} message={error.clone()} />
            }
        </article>
    }
}
