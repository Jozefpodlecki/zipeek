use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::feedback::LoadingState;
use zipeek_ui::input::*;
use zipeek_ui::typography::Typography;
mod archive;
mod recording_controller;
mod result_row;
mod search_controller;

use zipeek_plugin_web::presentation::SearchActions;
use zipeek_application::speech::RECORDING_PAGE_SIZE;
use archive::RecordedAssets;
use result_row::RecordingRow;
use search_controller::{RecordingSearch, use_recording_search};
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::button::*;
use zipeek_ui::navigation::PageStepper;

#[function_component(RecordedAudio)]
pub fn recorded_audio() -> Html {
    let RecordingSearch {
        text,
        page: page_index,
        result,
        change,
        previous,
        next,
        retry,
    } = use_recording_search();
    let input = use_node_ref();
    let oninput = change
        .reform(|event: InputEvent| event.target_unchecked_into::<HtmlInputElement>().value());
    let style = ButtonVariant::CompactIconOutline.class();
    html! {
        <div
            class="space-y-4"
            data-recorded-audio-inspector=""
        >
            <RecordedAssets />
            <SearchFrame class="flex items-center gap-2 rounded-lg border border-line bg-raised px-2">
                <TextField
                    node_ref={input.clone()}
                    label="Search recorded audio by Hanzi, Pinyin or English"
                    placeholder="Hanzi, Pinyin or English"
                    maxlength="128"
                    autocomplete="off"
                    value={text.clone()}
                    on_input={oninput}
                    class="min-w-0 flex-1 border-0 bg-transparent px-2 py-2 text-sm outline-none"
                    data={DataAttributes::default().with("data-recording-search", "")}
                />
                <SearchActions
                    value={text.clone()}
                    {input}
                    on_change={change}
                />
            </SearchFrame>
            if !text.trim().is_empty() {
                {match result.as_ref() {
                    None => html! {
                        <LoadingState
                            label="Searching recordings"
                            class="flex justify-center"
                        />
                    },
                    Some(Err(error)) => html! {
                        <div
                            role="alert"
                            class="flex items-center gap-2 text-sm"
                        >
                            <span class="flex-1">
                                {error}
                            </span>
                            <IconButton
                                variant={ButtonVariant::CompactIconOutline}
                                title="Retry lookup"
                                label="Retry lookup"
                                on_click={retry}
                                icon={IconData::LUCIDE_ROTATE_CCW}
                                width="18px"
                                height="18px"
                            />
                        </div>
                    },
                    Some(Ok(result)) => {
                        let page = &result.page;
                        let glosses = &result.glosses;
                        let pages = page.total.div_ceil(RECORDING_PAGE_SIZE);
                        html! {
                            <div class="space-y-2">
                                if page.total == 0 { <p class={Typography::BodyMuted.class()}>{"No matching recordings"}</p> }
                                {for page.assets.iter().map(|asset| html! {
                                    <RecordingRow
                                        key={format!("{}-{}-{}", asset.revision(), asset.key(), asset.is_syllable())}
                                        asset={asset.clone()}
                                        gloss={glosses.get(asset.key()).cloned()}
                                    />
                                })}
                                if pages > 1 {
                                    <div
                                        class="flex items-center justify-center gap-3 text-sm"
                                        aria-label="Recording pages"
                                    >
                                        <PageStepper
                                            button_class={style}
                                            previous_disabled={page_index == 0}
                                            next_disabled={page_index + 1 >= pages}
                                            previous_label="Previous page"
                                            next_label="Next page"
                                            on_previous={previous}
                                            on_next={next}
                                        >
                            <span>{format!("{} / {}", page_index + 1, pages)}</span>
                        </PageStepper>
                                    </div>
                                }
                            </div>
                        }
                    }
                }}
            }
        </div>
    }
}
