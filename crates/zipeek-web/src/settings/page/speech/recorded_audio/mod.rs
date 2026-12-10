use zipeek_ui::typography::Typography;
use zipeek_ui::feedback::LoadingState;
use zipeek_ui::input::{SearchFrame, TextField};
use zipeek_ui::attributes::DataAttributes;
mod archive;
mod result_row;
mod recording_controller;

use zipeek_ui::navigation::PageStepper;
use zipeek_ui::button::IconButton;
use archive::RecordedAssets;
use result_row::RecordingRow;
use crate::shared::ui::SearchActions;
use crate::speech::{RecordingSearchPage, RECORDING_PAGE_SIZE, use_speech_service};
use gloo::timers::callback::Timeout;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::IconData;

#[derive(Clone, Default, PartialEq, Eq)]
struct Query { text: String, page: usize, revision: u64 }

enum QueryAction { Search(String), Page(usize), Retry }

impl Reducible for Query {
    type Action = QueryAction;
    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            QueryAction::Search(text) => { next.text = text; next.page = 0; }
            QueryAction::Page(page) => next.page = page,
            QueryAction::Retry => next.revision = next.revision.wrapping_add(1),
        }
        if *self == next { self } else { Rc::new(next) }
    }
}

#[derive(Clone, PartialEq, Eq)]
struct SearchResult { query: Query, result: Result<RecordingSearchPage, String> }

#[function_component(RecordedAudio)]
pub fn recorded_audio() -> Html {
    let speech = use_speech_service();
    let dictionary = crate::dictionary::use_word_query_service();
    let query = use_reducer_eq(Query::default);
    let response = use_state_eq(|| None::<SearchResult>);
    let input = use_node_ref();
    {
        let response = response.clone();
        use_effect_with((*query).clone(), move |query| {
            let active = Rc::new(Cell::new(true));
            let timeout = if query.text.trim().is_empty() { None } else {
                let query = query.clone();
                let active = active.clone();
                Some(Timeout::new(250, move || {
                    spawn_local(async move {
                        let result = speech.search_recordings(&dictionary, &query.text, query.page).await;
                        if active.get() { response.set(Some(SearchResult { query, result })); }
                    });
                }))
            };
            move || { active.set(false); drop(timeout); }
        });
    }
    let change = { let query = query.clone(); Callback::from(move |text: String| query.dispatch(QueryAction::Search(text))) };
    let oninput = change.reform(|event: InputEvent| event.target_unchecked_into::<HtmlInputElement>().value());
    let previous = { let query = query.clone(); Callback::from(move |_| query.dispatch(QueryAction::Page(query.page.saturating_sub(1)))) };
    let next = { let query = query.clone(); Callback::from(move |_| query.dispatch(QueryAction::Page(query.page.saturating_add(1)))) };
    let retry = { let query = query.clone(); Callback::from(move |_| query.dispatch(QueryAction::Retry)) };
    let current = response.as_ref().filter(|result| result.query == *query);
    let style = "grid size-9 place-items-center rounded-lg border border-line hover:bg-raised disabled:opacity-40";
    html! {
        <div class="space-y-4" data-recorded-audio-inspector="">
            <RecordedAssets />
            <SearchFrame class="flex items-center gap-2 rounded-lg border border-line bg-raised px-2">
                <TextField
                    node_ref={input.clone()}
                    label="Search recorded audio by Hanzi, Pinyin or English"
                    placeholder="Hanzi, Pinyin or English"
                    maxlength="128"
                    autocomplete="off"
                    value={query.text.clone()}
                    on_input={oninput}
                    class="min-w-0 flex-1 border-0 bg-transparent px-2 py-2 text-sm outline-none"
                    data={DataAttributes::default().with("data-recording-search", "")}
                />
                <SearchActions value={query.text.clone()} {input} on_change={change} />
            </SearchFrame>
            if !query.text.trim().is_empty() {
                {match current.map(|current| &current.result) {
                    None => html! {<LoadingState label="Searching recordings" class="flex justify-center" />},
                    Some(Err(error)) => html! {<div role="alert" class="flex items-center gap-2 text-sm"><span class="flex-1">{error}</span><IconButton class={style} title="Retry lookup" label="Retry lookup" on_click={retry} icon={IconData::LUCIDE_ROTATE_CCW} width="18px" height="18px" /></div>},
                    Some(Ok(result)) => {
                        let page = &result.page;
                        let glosses = &result.glosses;
                        let pages = page.total.div_ceil(RECORDING_PAGE_SIZE);
                        html! {
                            <div class="space-y-2">
                                if page.total == 0 { <p class={Typography::BodyMuted.class()}>{"No matching recordings"}</p> }
                                {for page.assets.iter().map(|asset| html! { <RecordingRow key={format!("{}-{}-{}", asset.revision(), asset.key(), asset.is_syllable())} asset={asset.clone()} gloss={glosses.get(asset.key()).cloned()} /> })}
                                if pages > 1 {
                                    <div class="flex items-center justify-center gap-3 text-sm" aria-label="Recording pages">
                                        <PageStepper button_class={style} previous_disabled={query.page == 0} next_disabled={query.page + 1 >= pages} previous_label="Previous page" next_label="Next page" on_previous={previous} on_next={next}>
                            <span>{format!("{} / {}", query.page + 1, pages)}</span>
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
