use zipeek_ui::layout::FlowStyle;
use zipeek_ui::feedback::{LoadingState, SpinnerSize};
use zipeek_ui::input::SelectField;
use zipeek_ui::button::IconButton;
use zipeek_ui::attributes::DataAttributes;
use super::recording_controller::{MetadataState, use_recording_controller};
use crate::speech::RecordingAsset;
use web_sys::HtmlSelectElement;
use yew::prelude::*;
use yew_icons::IconData;

#[derive(Properties, PartialEq)]
pub struct RecordingRowProps {
    pub asset: RecordingAsset,
    #[prop_or_default]
    pub gloss: Option<String>,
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
            <div class={FlowStyle::ActionRow.class()}>
                <div class="min-w-0 flex-1">
                    <div class="flex flex-wrap items-baseline gap-x-2 gap-y-1">
                        <span class="text-lg font-semibold break-words">{if asset.is_syllable() { RecordingAsset::display_reading(asset.key()) } else { asset.key().to_owned() }}</span>
                        if !asset.is_syllable() && !asset.readings().is_empty() {
                            <span lang="zh-Latn-pinyin" class="text-sm text-muted">{asset.readings().iter().map(|reading| RecordingAsset::display_reading(reading)).collect::<Vec<_>>().join(" · ")}</span>
                        }
                    </div>
                    if let Some(gloss) = &props.gloss { <div class="text-sm text-muted break-words">{gloss}</div> }
                </div>
                if controller.playing() {
                    <IconButton title="Stop playback" label="Stop playback" class={style} on_click={stop} icon={IconData::LUCIDE_X} width="18px" height="18px" />
                } else {
                <IconButton title="Play exact recording" label="Play exact recording" class={style} disabled={busy} on_click={raw} data={DataAttributes::default().with("data-recording-raw", "")} icon={IconData::LUCIDE_PLAY} width="18px" height="18px" />
                }
                if !asset.is_syllable() {
                    <IconButton title="Play using pronunciation settings" label="Play using pronunciation settings" class={style} disabled={busy} on_click={normal} data={DataAttributes::default().with("data-recording-normal", "")} icon={IconData::LUCIDE_VOLUME_2} width="18px" height="18px" />
                }
                <IconButton title="Export original MP3" label="Export original MP3" class={style} disabled={busy} on_click={download} data={DataAttributes::default().with("data-recording-export", "")} icon={IconData::LUCIDE_DOWNLOAD} width="18px" height="18px" />
                <IconButton title="Recording details" label="Recording details" expanded={controller.expanded().to_string()} class={style} on_click={toggle_details} data={DataAttributes::default().with("data-recording-details", "")} icon={if controller.expanded() { IconData::LUCIDE_CHEVRON_UP } else { IconData::LUCIDE_INFO }} width="18px" height="18px" />
                <div class="grid size-9 shrink-0 place-items-center">
                    if busy && !controller.decoding() { <LoadingState label="Recording operation pending" inline={true} size={SpinnerSize::Compact} /> }
                </div>
            </div>
            if asset.readings().len() > 1 {
                <SelectField
                    label="Reading for application playback"
                    value={controller.reading().to_owned()}
                    on_change={select_reading}
                    disabled={busy}
                    class="rounded-lg border border-line bg-raised px-2 py-1 text-sm"
                >
                    <option value="">{"Unspecified reading"}</option>
                    {for asset.readings().iter().map(|value| html! { <option value={value.clone()}>{RecordingAsset::display_reading(value)}</option> })}
                </SelectField>
            }
            if let Some(report) = controller.report() { <p role="alert" data-recording-playback-report="" class="break-words text-xs text-danger">{report}</p> }
            if controller.expanded() {
                <dl class="grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-1 border-t border-line pt-2 text-xs">
                    <dt class="text-muted">{"Archive revision"}</dt><dd class="break-all font-mono">{asset.revision()}</dd>
                    <dt class="text-muted">{"Archive offset"}</dt><dd>{asset.offset()}</dd>
                    <dt class="text-muted">{"Bytes"}</dt><dd>{asset.byte_length()}</dd>
                    <dt class="text-muted">{"Format"}</dt><dd>{"MP3 · audio/mpeg"}</dd>
                    <dt class="text-muted">{"Export filename"}</dt><dd class="break-all">{asset.filename()}</dd>
                    if let Some(details) = controller.playback_details() {
                        <dt class="text-muted">{"Playback provider"}</dt><dd>{&details.provider}</dd>
                        if !details.ranges.is_empty() {
                            <dt class="text-muted">{"Playback ranges"}</dt><dd class="break-words">{&details.ranges}</dd>
                        }
                    }
                    if let MetadataState::Loaded(Ok(info)) = controller.metadata() {
                        <dt class="text-muted">{"Decoded duration"}</dt><dd>{format!("{:.3} s", info.duration_seconds)}</dd>
                        <dt class="text-muted">{"Decoder sample rate"}</dt><dd>{format!("{} Hz", info.sample_rate)}</dd>
                        <dt class="text-muted">{"Channels"}</dt><dd>{info.channels}</dd>
                    }
                </dl>
                if controller.decoding() { <LoadingState label="Decoding recording metadata" inline={true} size={SpinnerSize::Compact} /> }
                if let MetadataState::Loaded(Err(error)) = controller.metadata() {
                    <div class="flex items-center gap-2">
                        <p role="alert" class="flex-1 text-xs text-danger">{error}</p>
                        <IconButton title="Retry metadata decoding" label="Retry metadata decoding" class={style} disabled={busy} on_click={decode} icon={IconData::LUCIDE_ROTATE_CCW} />
                    </div>
                }
            }
        </article>
    }
}
