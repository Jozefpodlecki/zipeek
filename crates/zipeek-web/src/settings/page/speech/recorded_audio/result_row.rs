use super::recording_controller::{MetadataState, use_recording_controller};
use crate::shared::ui::Spinner;
use crate::speech::RecordingAsset;
use web_sys::HtmlSelectElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct RecordingRowProps {
    pub asset: RecordingAsset,
}

#[function_component(RecordingRow)]
pub fn recording_row(props: &RecordingRowProps) -> Html {
    let controller = use_recording_controller(&props.asset);
    let raw = { let controller = controller.clone(); Callback::from(move |_| controller.play_exact()) };
    let normal = { let controller = controller.clone(); Callback::from(move |_| controller.play_normal()) };
    let stop = { let controller = controller.clone(); Callback::from(move |_| controller.stop()) };
    let download = { let controller = controller.clone(); Callback::from(move |_| controller.export()) };
    let toggle_details = { let controller = controller.clone(); Callback::from(move |_| controller.toggle_details()) };
    let decode = { let controller = controller.clone(); Callback::from(move |_| controller.decode()) };
    let select_reading = { let controller = controller.clone(); Callback::from(move |event: Event| controller.select_reading(event.target_unchecked_into::<HtmlSelectElement>().value())) };
    let busy = controller.busy();
    let style = "grid size-9 shrink-0 place-items-center rounded-lg border border-line hover:bg-raised disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent";
    let asset = &props.asset;
    html! {
        <article data-recording-result="" class="space-y-2 rounded-xl border border-line bg-surface p-3">
            <div class="flex flex-wrap items-center gap-2">
                <div class="min-w-0 flex-1">
                    <div class="text-lg font-semibold break-words">{asset.key()}</div>
                    <div class="text-xs text-muted">{if asset.is_syllable() { "Syllable recording".to_owned() } else if asset.readings().is_empty() { "Reading unavailable".to_owned() } else { asset.readings().join(" · ") }}</div>
                </div>
                <button type="button" data-recording-raw="" title="Play exact recording" aria-label="Play exact recording" class={style} disabled={busy} onclick={raw}><Icon data={IconData::LUCIDE_PLAY} width="18px" height="18px" /></button>
                if !asset.is_syllable() {
                    <button type="button" data-recording-normal="" title="Play using pronunciation settings" aria-label="Play using pronunciation settings" class={style} disabled={busy} onclick={normal}><Icon data={IconData::LUCIDE_VOLUME_2} width="18px" height="18px" /></button>
                }
                if controller.playing() {
                    <button type="button" title="Stop playback" aria-label="Stop playback" class={style} onclick={stop}><Icon data={IconData::LUCIDE_X} width="18px" height="18px" /></button>
                }
                <button type="button" data-recording-export="" title="Export original MP3" aria-label="Export original MP3" class={style} disabled={busy} onclick={download}><Icon data={IconData::LUCIDE_DOWNLOAD} width="18px" height="18px" /></button>
                <button type="button" data-recording-details="" title="Recording details" aria-label="Recording details" aria-expanded={controller.expanded().to_string()} class={style} onclick={toggle_details}><Icon data={if controller.expanded() { IconData::LUCIDE_CHEVRON_UP } else { IconData::LUCIDE_INFO }} width="18px" height="18px" /></button>
                if busy && !controller.decoding() { <span role="status" aria-label="Recording operation pending"><Spinner /></span> }
            </div>
            if asset.readings().len() > 1 {
                <select aria-label="Reading for application playback" value={controller.reading().to_owned()} onchange={select_reading} disabled={busy} class="rounded-lg border border-line bg-raised px-2 py-1 text-sm">
                    <option value="">{"Unspecified reading"}</option>
                    {for asset.readings().iter().map(|value| html! { <option value={value.clone()}>{value}</option> })}
                </select>
            }
            if let Some(report) = controller.report() { <p role="status" data-recording-playback-report="" class="break-words text-xs text-muted">{report}</p> }
            if controller.expanded() {
                <dl class="grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-1 border-t border-line pt-2 text-xs">
                    <dt class="text-muted">{"Archive revision"}</dt><dd class="break-all font-mono">{asset.revision()}</dd>
                    <dt class="text-muted">{"Archive offset"}</dt><dd>{asset.offset()}</dd>
                    <dt class="text-muted">{"Bytes"}</dt><dd>{asset.byte_length()}</dd>
                    <dt class="text-muted">{"Format"}</dt><dd>{"MP3 · audio/mpeg"}</dd>
                    <dt class="text-muted">{"Export filename"}</dt><dd class="break-all">{asset.filename()}</dd>
                    if let MetadataState::Loaded(Ok(info)) = controller.metadata() {
                        <dt class="text-muted">{"Decoded duration"}</dt><dd>{format!("{:.3} s", info.duration_seconds)}</dd>
                        <dt class="text-muted">{"Decoder sample rate"}</dt><dd>{format!("{} Hz", info.sample_rate)}</dd>
                        <dt class="text-muted">{"Channels"}</dt><dd>{info.channels}</dd>
                    }
                </dl>
                if let MetadataState::Loaded(Err(error)) = controller.metadata() { <p role="alert" class="text-xs text-danger">{error}</p> }
                <button type="button" title="Decode recording metadata" aria-label="Decode recording metadata" class={style} disabled={busy} onclick={decode}>
                    if controller.decoding() { <Spinner /> } else { <Icon data={IconData::LUCIDE_INFO} width="18px" height="18px" /> }
                </button>
            }
        </article>
    }
}
