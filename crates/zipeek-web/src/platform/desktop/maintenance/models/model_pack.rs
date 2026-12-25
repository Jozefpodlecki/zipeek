use yew::prelude::*;
use yew_icons::Icon;
use yew_icons::IconData;
use zipeek_services::maintenance::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::feedback::*;
use zipeek_ui::layout::DisclosurePanel;
use zipeek_ui::typography::Typography;

use super::super::{bytes, progress::TransferProgress};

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
        DownloadPhase::Downloading => "Downloading",
        DownloadPhase::Verifying => "Verifying",
        DownloadPhase::Installed if pack.selected => "Selected",
        DownloadPhase::Installed => "Downloaded",
        DownloadPhase::Cancelled => "Paused",
        DownloadPhase::Failed => "Failed",
    };
    let class = classes!(
        "space-y-2",
        "rounded-lg",
        "border",
        "p-3",
        if pack.selected {
            "border-accent bg-accent-soft"
        } else {
            "border-line bg-raised/50"
        }
    );
    html! {
        <article
            {class}
            data-model-pack={pack.id.clone()}
            data-model-selected={pack.selected.to_string()}
        >
            <div class="flex items-center gap-2">
                <div class="min-w-0 flex-1">
                    <p class="break-words text-sm font-medium">{&pack.name}</p>
                    <p
                        role="status"
                        aria-live="polite"
                        class={Typography::Caption.class()}
                    >
                        {format!("{} · {} · {}", bytes(status.total), pack.license, status_label)}
                    </p>
                </div>
                if status.phase.busy() {
                    <IconButton
                        variant={ButtonVariant::CompactIconOutline}
                        on_click={on_cancel}
                        disabled={props.pending}
                        title="Cancel download"
                        label="Cancel download"
                        icon={IconData::LUCIDE_SQUARE}
                        data={DataAttributes::default().with("data-model-cancel", pack.id.clone())}
                    />
                } else if status.phase == DownloadPhase::Installed {
                    if pack.selected {
                        <Icon
                            data={IconData::LUCIDE_CHECK_CIRCLE}
                            class="shrink-0 text-accent"
                            width="20px"
                            height="20px"
                        />
                    } else {
                        <IconButton
                            variant={ButtonVariant::CompactIconOutline}
                            on_click={on_select}
                            disabled={global_busy}
                            title="Select for next service start"
                            label="Select downloaded model"
                            icon={IconData::LUCIDE_CHECK}
                            data={DataAttributes::default().with("data-model-select", pack.id.clone())}
                        />
                    }
                } else {
                    <IconButton
                        variant={ButtonVariant::CompactIconOutline}
                        on_click={on_download}
                        disabled={global_busy}
                        title={download_label}
                        label={download_label}
                        icon={download_icon}
                        data={DataAttributes::default().with("data-model-download", pack.id.clone())}
                    />
                }
            </div>
            if status.phase.busy() {
                <TransferProgress
                    received={status.received}
                    total={Some(status.total)}
                    label={format!("{} download progress", pack.name)}
                    verifying={status.phase == DownloadPhase::Verifying}
                />
            }
            <DisclosurePanel
                class="text-xs"
                summary_class="cursor-theme-pointer text-muted hover:text-ink"
                summary={html! {{"Details"}}}
            >
                <div class="mt-2 space-y-1">
                    <p class={Typography::Caption.class()}>{&pack.hardware}</p>
                    <div class="flex flex-wrap gap-3">
                        <a
                            href={pack.source.clone()}
                            target="_blank"
                            rel="noopener noreferrer"
                            class="text-accent underline"
                        >{"Source"}</a>
                        <a
                            href={pack.license_url.clone()}
                            target="_blank"
                            rel="noopener noreferrer"
                            class="text-accent underline"
                        >{"Licence"}</a>
                    </div>
                </div>
            </DisclosurePanel>
            if let Some(error) = &status.error {
                <StatusNotice
                    kind={StatusKind::Error}
                    message={error.clone()}
                />
            }
        </article>
    }
}
