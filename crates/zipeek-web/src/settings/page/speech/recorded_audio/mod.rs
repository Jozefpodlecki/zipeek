mod archive;
mod result_row;
mod recording_controller;

use archive::RecordedAssets;
use result_row::RecordingRow;
use crate::shared::ui::{SearchActions, Spinner};
use crate::speech::{RecordingPage, RECORDING_PAGE_SIZE, use_speech_service};
use gloo::timers::callback::Timeout;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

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
struct SearchResult { query: Query, result: Result<RecordingPage, String> }

#[function_component(RecordedAudio)]
pub fn recorded_audio() -> Html {
    let speech = use_speech_service();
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
                        let result = speech.search_recordings(&query.text, query.page).await;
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
            <div class="flex items-center gap-2 rounded-lg border border-line bg-raised px-2 focus-within:border-accent/60">
                <input ref={input.clone()} type="text" data-recording-search="" aria-label="Search recorded audio by Hanzi or Pinyin" placeholder="Hanzi or Pinyin" maxlength="128" autocomplete="off" value={query.text.clone()} {oninput} class="min-w-0 flex-1 border-0 bg-transparent px-2 py-2 text-sm outline-none" />
                <SearchActions value={query.text.clone()} {input} on_change={change} />
            </div>
            if !query.text.trim().is_empty() {
                {match current.map(|current| &current.result) {
                    None => html! {<div role="status" aria-label="Searching recordings" class="flex justify-center"><Spinner /></div>},
                    Some(Err(error)) => html! {<div role="alert" class="flex items-center gap-2 text-sm"><span class="flex-1">{error}</span><button type="button" class={style} title="Retry lookup" aria-label="Retry lookup" onclick={retry}><Icon data={IconData::LUCIDE_ROTATE_CCW} width="18px" height="18px" /></button></div>},
                    Some(Ok(page)) => {
                        let pages = page.total.div_ceil(RECORDING_PAGE_SIZE);
                        html! {
                            <div class="space-y-2">
                                if page.total == 0 { <p class="text-sm text-muted">{"No matching recordings"}</p> }
                                {for page.assets.iter().map(|asset| html! { <RecordingRow key={format!("{}-{}-{}", asset.revision(), asset.key(), asset.is_syllable())} asset={asset.clone()} /> })}
                                if pages > 1 {
                                    <div class="flex items-center justify-center gap-3 text-sm" aria-label="Recording pages">
                                        <button type="button" class={style} title="Previous page" aria-label="Previous page" disabled={query.page == 0} onclick={previous}><Icon data={IconData::LUCIDE_CHEVRON_LEFT} width="18px" height="18px" /></button>
                                        <span>{format!("{} / {}", query.page + 1, pages)}</span>
                                        <button type="button" class={style} title="Next page" aria-label="Next page" disabled={query.page + 1 >= pages} onclick={next}><Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="18px" height="18px" /></button>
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
