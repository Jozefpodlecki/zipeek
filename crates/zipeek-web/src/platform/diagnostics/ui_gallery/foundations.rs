use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::button::{Button, ButtonVariant};
use zipeek_ui::feedback::{ErrorStateView, InlineErrorView, TechnicalDetailsView};
use zipeek_ui::input::{ConfigRangeField, FieldStyle, NumberField, SearchActionControls};
use zipeek_ui::interaction::{toggle_disclosure, use_disclosure};
use zipeek_ui::layout::{ActionToolbar, GridStyle, Panel, PanelStyle, ResponsiveGrid};
use zipeek_ui::navigation::{Segment, TabButton};
use zipeek_ui::progress::{StrokeProgress, StrokeSegment, StrokeState};
use zipeek_ui::typography::Typography;
use web_sys::HtmlInputElement;

#[function_component(FoundationExamples)]
pub fn foundation_examples() -> Html {
    let expanded = use_disclosure(false);
    let value = use_state(|| 5usize);
    let selected = use_state(|| false);
    let tab = use_state(|| 0usize);
    let result = use_state(|| "No action yet");
    let on_range = {
        let value = value.clone();
        Callback::from(move |next: usize| value.set(next))
    };
    let on_number = {
        let value = value.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            if let Ok(next) = input.value().parse::<usize>() {
                value.set(next.clamp(1, 10));
            }
        })
    };
    let on_select = {
        let selected = selected.clone();
        Callback::from(move |_: MouseEvent| selected.set(!*selected))
    };
    let first_tab = {
        let tab = tab.clone();
        Callback::from(move |_: MouseEvent| tab.set(0))
    };
    let second_tab = {
        let tab = tab.clone();
        Callback::from(move |_: MouseEvent| tab.set(1))
    };
    let on_retry = {
        let result = result.clone();
        Callback::from(move |_: MouseEvent| result.set("Retry requested"))
    };
    let on_copy = {
        let result = result.clone();
        Callback::from(move |_: MouseEvent| result.set("Copy example requested"))
    };
    let on_clear = {
        let result = result.clone();
        Callback::from(move |_: MouseEvent| result.set("Clear requested"))
    };
    html! {
        <Panel style={PanelStyle::Standard}>
            <h4 class={Typography::SectionTitle.class()}> {"Design foundations"} </h4>
            <ResponsiveGrid style={GridStyle::TwoColumns}>
                <div class="space-y-2">
                    <p class={Typography::Heading.class()}> {"Heading"} </p>
                    <p class={Typography::BodyMuted.class()}> {"Muted body text"} </p>
                    <p class={Typography::Caption.class()}> {"Caption"} </p>
                    <p class={Typography::Metric.class()}> {"1,234"} </p>
                </div>
                <div class="space-y-2">
                    <ActionToolbar>
                        <Button variant={ButtonVariant::CompactOutline} expanded={(*expanded).to_string()} on_click={toggle_disclosure(&expanded)}> {"Toggle details"} </Button>
                        <Segment class="rounded-lg border border-line px-3 py-2" selected={*selected} on_select={on_select}> {"Segment"} </Segment>
                    </ActionToolbar>
                    <div role="tablist" aria-label="Gallery tab example">
                        <TabButton id="gallery-tab-first" controls="gallery-tab-panel" class="inline-flex items-center gap-2 rounded-lg border border-line px-3 py-2" selected={*tab == 0} on_select={first_tab}><yew_icons::Icon data={IconData::LUCIDE_LAYERS} width="16px" height="16px" />{"First"}</TabButton>
                        <TabButton id="gallery-tab-second" controls="gallery-tab-panel" class="inline-flex items-center gap-2 rounded-lg border border-line px-3 py-2" selected={*tab == 1} on_select={second_tab}><yew_icons::Icon data={IconData::LUCIDE_GRADUATION_CAP} width="16px" height="16px" />{"Second"}</TabButton>
                    </div>
                    <div id="gallery-tab-panel" role="tabpanel" aria-labelledby={if *tab == 0 { "gallery-tab-first" } else { "gallery-tab-second" }}>{if *tab == 0 { "First tab content" } else { "Second tab content" }}</div>
                    if *expanded { <p class={Typography::Caption.class()}> {"Local disclosure state"} </p> }
                </div>
            </ResponsiveGrid>
            <ConfigRangeField label="Example range" icon={IconData::LUCIDE_PLUS} min={1usize} max={10usize} step={1usize} value={*value} on_change={on_range} slider_id="gallery-range" />
            <NumberField style={FieldStyle::RaisedSmall} label="Example number" min="1" max="10" value={(*value).to_string()} on_input={on_number} />
            <ActionToolbar><SearchActionControls has_value=true on_paste={on_copy.clone()} {on_clear} /></ActionToolbar>
            <StrokeProgress segments={vec![StrokeSegment { state: StrokeState::Clean, mistakes: 0, assisted: false }, StrokeSegment { state: StrokeState::Active, mistakes: 0, assisted: false }]} completed={1usize} mistakes={0usize} />
            <InlineErrorView message="Example inline failure" description={Some(AttrValue::from("No external operation was performed."))} code="GALLERY" details={Html::default()} on_retry={Some(on_retry.clone())} />
            <ErrorStateView title="Example error" message="Local gallery demonstration" code="GALLERY" on_retry={Some(on_retry)} retry_icon_only=false diagnostics={None::<Html>} details={Some(html! { <TechnicalDetailsView code="GALLERY" details={"Example details".to_owned()} {on_copy} /> })} />
            <p role="status" class={Typography::BodyMuted.class()}>{*result}</p>
        </Panel>
    }
}
