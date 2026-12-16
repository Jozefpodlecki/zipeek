use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::display::{
    Badge, DataTable, MetricCard, PitchContour, PitchScale, PlaybackWaveform, TableStyle,
};
use zipeek_ui::feedback::{EmptyState, LoadingState, SpinnerSize, StatusKind, StatusNotice};
use zipeek_ui::input::InlineTitle;
use zipeek_ui::layout::CollectionListRow;
use zipeek_ui::layout::CollectionWorkspace;
use zipeek_ui::layout::{ActivityFrame, ActivityVisual, VisualAsset, VisualMedia, VisualPlacement};
use zipeek_ui::layout::{DisclosurePanel, FlowStyle, Panel, PanelStyle};
use zipeek_ui::progress::{LinearProgress, OutcomeProgress, SegmentState};
use zipeek_ui::typography::Typography;

#[function_component(CollectionExamples)]
fn collection_examples() -> Html {
    let title = use_state(|| "Example vocabulary".to_owned());
    let on_save = {
        let title = title.clone();
        Callback::from(move |value: String| title.set(value))
    };
    let sidebar = html! {
        <div class="space-y-2">
            <p>{"Collections"}</p>
            <CollectionListRow
                title={(*title).clone()}
                detail="19"
                selected=true
                icon={IconData::LUCIDE_FOLDER}
                on_select={Callback::from(|_: MouseEvent| ())}
            />
        </div>
    };
    let content = html! {
        <Panel style={PanelStyle::Standard}>
            <InlineTitle title={(*title).clone()} {on_save} />
            <p>{"Editable title example"}</p>
        </Panel>
    };
    html! {
        <CollectionWorkspace {sidebar} {content} />
    }
}

#[function_component(PresentationExamples)]
pub fn presentation_examples() -> Html {
    html! {
        <Panel style={PanelStyle::Standard}>
            <h4 class={Typography::Heading.class()}>
                {"Feedback and data presentation"}
            </h4>
            <div class={FlowStyle::WrappingRow.class()}>
                <Badge>
                    {"HSK 3"}
                </Badge>
                <Badge>
                    {"Noun"}
                </Badge>
            </div>
            <div class="grid grid-cols-2 gap-3">
                <MetricCard label="Completed" value="24" />
                <MetricCard label="Remaining" value="12" />
            </div>
            <StatusNotice
                kind={StatusKind::Success}
                title="Example completed"
                message="This is a local presentation example."
            />
            <StatusNotice kind={StatusKind::Error} message="Example error state" />
            <div class="flex items-center gap-4">
                <LoadingState label="Small spinner" inline=true size={SpinnerSize::Small} />
                <LoadingState label="Compact spinner" inline=true size={SpinnerSize::Compact} />
                <LoadingState label="Standard spinner" inline=true size={SpinnerSize::Standard} />
                <LoadingState label="Large spinner" inline=true size={SpinnerSize::Large} />
            </div>
            <LinearProgress
                label="Example progress"
                value="65"
                class="h-2 overflow-hidden rounded-full bg-raised"
            >
                <div class="h-full w-[65%] bg-brand-action" />
            </LinearProgress>
            <OutcomeProgress
                label="Example outcomes"
                item_label="Round"
                segments={vec![SegmentState::Matched, SegmentState::Assisted, SegmentState::Failed, SegmentState::Pending]}
            />
            <DisclosurePanel class="rounded-lg border border-line p-3" summary_class="cursor-theme-pointer text-sm font-semibold" summary={html! { {"Example data table"} }}>
                <DataTable style={TableStyle::Standard}>
                    <caption class="sr-only">{"Example progress data"}</caption>
                    <thead>
                        <tr>
                            <th scope="col">
                                {"Activity"}
                            </th>
                            <th scope="col">
                                {"Count"}
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr>
                            <th scope="row">
                                {"Practice"}
                            </th>
                            <td>
                                {24}
                            </td>
                        </tr>
                        <tr>
                            <th scope="row">
                                {"Games"}
                            </th>
                            <td>
                                {12}
                            </td>
                        </tr>
                    </tbody>
                </DataTable>
            </DisclosurePanel>
            <ActivityFrame embedded=true heading={html! {
                <h5 class="font-medium text-ink">
                    {"Activity frame"}
                </h5>
            }}
                stimulus={html! {
                    <p
                        lang="zh-Hans"
                        class="text-lg"
                    >
                        {"你好"}
                    </p>
                }}>
                <p>{"The host supplies instructions, stimuli, answers and feedback."}</p>
            </ActivityFrame>
            {for VisualPlacement::ALL.into_iter().map(|placement| html! {
                <ActivityFrame embedded=true visual={Some(ActivityVisual { placement, asset: Some(VisualAsset { url: "landing/panorama.webp".into(), alt: "Landscape".into() }) })}
                    heading={html! {
                        <h5 class="font-medium text-ink">
                            {placement.name()}
                        </h5>
                    }}
                    stimulus={html! {
                        <p
                            lang="zh-Hans"
                            class="text-lg"
                        >
                            {"他们一起去旅行。"}
                        </p>
                    }}>
                    <p>{"Full-width answer content"}</p>
                </ActivityFrame>
            })}
            <ActivityFrame embedded=true visual={Some(ActivityVisual { placement: VisualPlacement::Left, asset: None })}
                heading={html! {
                    <h5>
                        {"Reserved visual region"}
                    </h5>
                }} stimulus={html! {
                    <p>
                        {"Pending visual"}
                    </p>
                }} />
            <ActivityFrame embedded=true visual={Some(ActivityVisual { placement: VisualPlacement::Backdrop, asset: None })}
                heading={html! {
                    <h5>
                        {"Text-only fallback"}
                    </h5>
                }} stimulus={html! {
                    <p>
                        {"No image available"}
                    </p>
                }} />
            <h5 class={Typography::Heading.class()}>{"Discovery visual media"}</h5>
            <div class="relative h-36 w-full overflow-hidden rounded-xl sm:h-56">
                <VisualMedia
                    asset={VisualAsset { url: "landing/panorama.webp".into(), alt: "Landscape".into() }}
                    contain=true
                    show_loading=true
                />
            </div>
            <div class="relative h-36 w-full overflow-hidden rounded-xl sm:h-56">
                <LoadingState
                    label="Preparing media"
                    size={SpinnerSize::Compact}
                    class="absolute inset-0 grid place-items-center"
                />
            </div>
            <h5 class={Typography::Heading.class()}>
                {"Playback waveform (sample peaks)"}
            </h5>
            <PlaybackWaveform
                peaks={vec![0.1, 0.5, 0.9, 0.4, 0.2, 0.8, 0.6, 0.1]}
                progress={0.0}
                duration_seconds={1.2}
            />
            <PlaybackWaveform
                peaks={vec![0.1, 0.5, 0.9, 0.4, 0.2, 0.8, 0.6, 0.1]}
                progress={0.55}
                duration_seconds={1.2}
            />
            <h5 class={Typography::Heading.class()}>
                {"Pitch contour (illustrative samples)"}
            </h5>
            <PitchContour
                label="Reference"
                points={vec![(20, Some(160.0)), (60, Some(190.0)), (100, None), (140, Some(220.0)), (180, Some(200.0))]}
                duration_ms={200}
                time_extent_ms={280}
            />
            <PitchContour
                label="Recording"
                points={vec![(20, Some(110.0)), (60, Some(125.0)), (100, Some(155.0)), (140, None), (180, Some(170.0)), (220, Some(140.0)), (260, Some(110.0))]}
                duration_ms={280}
                time_extent_ms={280}
            />
            <PitchContour
                label="No estimate"
                points={vec![(20, None), (60, None)]}
                duration_ms={80}
                time_extent_ms={80}
            />
            <h5 class={Typography::Heading.class()}>
                {"Speaker-relative pitch (illustrative samples)"}
            </h5>
            <PitchContour
                label="Reference"
                scale={PitchScale::RelativeSemitones { half_range: 6 }}
                points={vec![(20, Some(-2.0)), (60, Some(0.0)), (100, None), (140, Some(3.0)), (180, Some(1.0))]}
                duration_ms={200}
                time_extent_ms={280}
            />
            <PitchContour
                label="Recording"
                scale={PitchScale::RelativeSemitones { half_range: 6 }}
                points={vec![(20, Some(-3.0)), (60, Some(-1.0)), (100, Some(0.0)), (140, None), (180, Some(4.0)), (220, Some(2.0)), (260, Some(-2.0))]}
                duration_ms={280}
                time_extent_ms={280}
            />
            <CollectionExamples />
            <EmptyState title="No matching items" message="An empty result is distinct from a failure." />
        </Panel>
    }
}
