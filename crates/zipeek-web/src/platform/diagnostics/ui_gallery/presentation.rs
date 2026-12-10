use yew::prelude::*;
use zipeek_ui::display::{Badge, DataTable, MetricCard, TableStyle};
use zipeek_ui::feedback::{EmptyState, LoadingState, SpinnerSize, StatusKind, StatusNotice};
use zipeek_ui::layout::ActivityFrame;
use zipeek_ui::layout::{DisclosurePanel, FlowStyle, Panel, PanelStyle};
use zipeek_ui::progress::{LinearProgress, OutcomeProgress, SegmentState};
use zipeek_ui::typography::Typography;

#[function_component(PresentationExamples)]
pub fn presentation_examples() -> Html {
    html! {
        <Panel style={PanelStyle::Standard}>
            <h4 class={Typography::Heading.class()}>{"Feedback and data presentation"}</h4>
            <div class={FlowStyle::WrappingRow.class()}><Badge>{"HSK 3"}</Badge><Badge>{"Noun"}</Badge></div>
            <div class="grid grid-cols-2 gap-3"><MetricCard label="Completed" value="24" /><MetricCard label="Remaining" value="12" /></div>
            <StatusNotice kind={StatusKind::Success} title="Example completed" message="This is a local presentation example." />
            <StatusNotice kind={StatusKind::Error} message="Example error state" />
            <div class="flex items-center gap-4">
                <LoadingState label="Small spinner" inline=true size={SpinnerSize::Small} />
                <LoadingState label="Compact spinner" inline=true size={SpinnerSize::Compact} />
                <LoadingState label="Standard spinner" inline=true size={SpinnerSize::Standard} />
                <LoadingState label="Large spinner" inline=true size={SpinnerSize::Large} />
            </div>
            <LinearProgress label="Example progress" value="65" class="h-2 overflow-hidden rounded-full bg-raised"><div class="h-full w-[65%] bg-brand-action" /></LinearProgress>
            <OutcomeProgress label="Example outcomes" item_label="Round" segments={vec![SegmentState::Matched, SegmentState::Assisted, SegmentState::Failed, SegmentState::Pending]} />
            <DisclosurePanel class="rounded-lg border border-line p-3" summary_class="cursor-theme-pointer text-sm font-semibold" summary={html! { {"Example data table"} }}>
                <DataTable style={TableStyle::Standard}>
                    <caption class="sr-only">{"Example progress data"}</caption>
                    <thead><tr><th scope="col">{"Activity"}</th><th scope="col">{"Count"}</th></tr></thead>
                    <tbody><tr><th scope="row">{"Practice"}</th><td>{24}</td></tr><tr><th scope="row">{"Games"}</th><td>{12}</td></tr></tbody>
                </DataTable>
            </DisclosurePanel>
            <ActivityFrame embedded=true heading={html! { <h5 class="font-medium text-ink">{"Activity frame"}</h5> }}
                stimulus={html! { <p lang="zh-Hans" class="text-lg">{"你好"}</p> }}>
                <p>{"The host supplies instructions, stimuli, answers and feedback."}</p>
            </ActivityFrame>
            <EmptyState title="No matching items" message="An empty result is distinct from a failure." />
        </Panel>
    }
}
