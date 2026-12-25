use std::iter::once;
use super::recording_controller::*;
use zipeek_application::speech::RecordingAsset;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::feedback::*;
use zipeek_ui::input::*;
use zipeek_ui::layout::FlowStyle;

#[derive(Properties, PartialEq)]
pub struct RecordingRowProps {
    pub asset: RecordingAsset,
    #[prop_or_default]
    pub gloss: Option<String>,
}

#[function_component(RecordingRow)]
pub fn recording_row(props: &RecordingRowProps) -> Html {
    let controller = use_recording_controller(&props.asset);
    let select_reading = {
        let controller = controller.clone();
        Callback::from(move |value: AttrValue| {
            controller.select_reading(value.to_string());
        })
    };
    let busy = controller.busy();
    let asset = &props.asset;
    html! {
        <article
            data-recording-result=""
            class="space-y-2 rounded-xl border border-line bg-surface p-3"
        >
            <div class={FlowStyle::ActionRow.class()}>
                {recording_heading(asset, props.gloss.as_deref())}
                {recording_actions(asset, &controller)}
            </div>
            if asset.readings().len() > 1 {
                <SelectField
                    label="Reading for application playback"
                    value={controller.reading().to_owned()}
                    on_change={select_reading}
                    disabled={busy}
                    class="text-sm"
                    options={once(SelectOption::new("", "Unspecified reading"))
                        .chain(asset.readings().iter().map(|value| SelectOption::new(value, RecordingAsset::display_reading(value)))).collect::<Vec<_>>()}
                />
            }
            if let Some(report) = controller.report() { <p role="alert" data-recording-playback-report="" class="break-words text-xs text-danger">{report}</p> }
            {recording_details(asset, &controller)}
        </article>
    }
}

fn recording_heading(asset: &RecordingAsset, gloss: Option<&str>) -> Html {
    html! {
                <div class="min-w-0 flex-1">
                    <div class="flex flex-wrap items-baseline gap-x-2 gap-y-1">
                        <span class="text-lg font-semibold break-words">
                            {if asset.is_syllable() { RecordingAsset::display_reading(asset.key()) } else { asset.key().to_owned() }}
                        </span>
                        if !asset.is_syllable() && !asset.readings().is_empty() {
                            <span
                                lang="zh-Latn-pinyin"
                                class="text-sm text-muted"
                            >
                                {asset.readings().iter().map(|reading| RecordingAsset::display_reading(reading)).collect::<Vec<_>>().join(" · ")}
                            </span>
                        }
                    </div>
                    if let Some(gloss) = gloss { <div class="text-sm text-muted break-words">{gloss}</div> }
                </div>
    }
}

fn recording_actions(asset: &RecordingAsset, controller: &RecordingController) -> Html {
    let raw = {
        let controller = (*controller).clone();
        Callback::from(move |_| controller.play_exact())
    };
    let normal = {
        let controller = (*controller).clone();
        Callback::from(move |_| controller.play_normal())
    };
    let stop = {
        let controller = (*controller).clone();
        Callback::from(move |_| controller.stop())
    };
    let download = {
        let controller = (*controller).clone();
        Callback::from(move |_| controller.export())
    };
    let toggle_details = {
        let controller = (*controller).clone();
        Callback::from(move |_| controller.toggle_details())
    };
    let busy = controller.busy();
    html! { <>
                if controller.playing() {
                    <IconButton
                        title="Stop playback"
                        label="Stop playback"
                        variant={ButtonVariant::CompactIconOutline}
                        on_click={stop}
                        icon={IconData::LUCIDE_X}
                        width="18px"
                        height="18px"
                    />
                } else {
                <IconButton
                    title="Play exact recording"
                    label="Play exact recording"
                    variant={ButtonVariant::CompactIconOutline}
                    disabled={busy}
                    on_click={raw}
                    data={DataAttributes::default().with("data-recording-raw", "")}
                    icon={IconData::LUCIDE_PLAY}
                    width="18px"
                    height="18px"
                />
                }
                if !asset.is_syllable() {
                    <IconButton
                        title="Play using pronunciation settings"
                        label="Play using pronunciation settings"
                        variant={ButtonVariant::CompactIconOutline}
                        disabled={busy}
                        on_click={normal}
                        data={DataAttributes::default().with("data-recording-normal", "")}
                        icon={IconData::LUCIDE_VOLUME_2}
                        width="18px"
                        height="18px"
                    />
                }
                <IconButton
                    title="Export original MP3"
                    label="Export original MP3"
                    variant={ButtonVariant::CompactIconOutline}
                    disabled={busy}
                    on_click={download}
                    data={DataAttributes::default().with("data-recording-export", "")}
                    icon={IconData::LUCIDE_DOWNLOAD}
                    width="18px"
                    height="18px"
                />
                <IconButton
                    title="Recording details"
                    label="Recording details"
                    expanded={controller.expanded().to_string()}
                    variant={ButtonVariant::CompactIconOutline}
                    on_click={toggle_details}
                    data={DataAttributes::default().with("data-recording-details", "")}
                    icon={if controller.expanded() { IconData::LUCIDE_CHEVRON_UP } else { IconData::LUCIDE_INFO }}
                    width="18px"
                    height="18px"
                />
                <div class="grid size-9 shrink-0 place-items-center">
                    if busy && !controller.decoding() { <LoadingState label="Recording operation pending" inline={true} size={SpinnerSize::Compact} /> }
                </div>
    </> }
}

fn recording_details(asset: &RecordingAsset, controller: &RecordingController) -> Html {
    let decode = {
        let controller = (*controller).clone();
        Callback::from(move |_| controller.decode())
    };
    let busy = controller.busy();
    html! { <>
            if controller.expanded() {
                <dl class="grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-1 border-t border-line pt-2 text-xs">
                    <dt class="text-muted">
                        {"Archive revision"}
                    </dt>
                    <dd class="break-all font-mono">
                        {asset.revision()}
                    </dd>
                    <dt class="text-muted">
                        {"Archive offset"}
                    </dt>
                    <dd>
                        {asset.offset()}
                    </dd>
                    <dt class="text-muted">
                        {"Bytes"}
                    </dt>
                    <dd>
                        {asset.byte_length()}
                    </dd>
                    <dt class="text-muted">
                        {"Format"}
                    </dt>
                    <dd>
                        {"MP3 · audio/mpeg"}
                    </dd>
                    <dt class="text-muted">
                        {"Export filename"}
                    </dt>
                    <dd class="break-all">
                        {asset.filename()}
                    </dd>
                    if let Some(details) = controller.playback_details() {
                        <dt class="text-muted">
                            {"Playback provider"}
                        </dt>
                        <dd>
                            {&details.provider}
                        </dd>
                        if !details.ranges.is_empty() {
                            <dt class="text-muted">
                                {"Playback ranges"}
                            </dt>
                            <dd class="break-words">
                                {&details.ranges}
                            </dd>
                        }
                    }
                    if let MetadataState::Loaded(Ok(info)) = controller.metadata() {
                        <dt class="text-muted">
                            {"Decoded duration"}
                        </dt>
                        <dd>
                            {format!("{:.3} s", info.duration_seconds)}
                        </dd>
                        <dt class="text-muted">
                            {"Decoder sample rate"}
                        </dt>
                        <dd>
                            {format!("{} Hz", info.sample_rate)}
                        </dd>
                        <dt class="text-muted">
                            {"Channels"}
                        </dt>
                        <dd>
                            {info.channels}
                        </dd>
                    }
                </dl>
                if controller.decoding() { <LoadingState label="Decoding recording metadata" inline={true} size={SpinnerSize::Compact} /> }
                if let MetadataState::Loaded(Err(error)) = controller.metadata() {
                    <div class="flex items-center gap-2">
                        <p
                            role="alert"
                            class="flex-1 text-xs text-danger"
                        >
                            {error}
                        </p>
                        <IconButton
                            title="Retry metadata decoding"
                            label="Retry metadata decoding"
                            variant={ButtonVariant::CompactIconOutline}
                            disabled={busy}
                            on_click={decode}
                            icon={IconData::LUCIDE_ROTATE_CCW}
                        />
                    </div>
                }
            }
    </> }
}
