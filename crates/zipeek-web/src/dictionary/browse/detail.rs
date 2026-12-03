use crate::speech::components::listen_button::ListenButton;
use crate::platform::database::hooks::use_word_query_service;
use crate::app::routing::Route;
use super::results::{BrowseMeaningPanel, BrowseWordRelations};
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::Link;
use zipeek_core::{Word, WordId};

#[derive(Properties, PartialEq)]
pub(crate) struct BrowseDetailProps { pub id: i32 }

#[function_component(BrowseDetail)]
pub(crate) fn browse_detail(props: &BrowseDetailProps) -> Html {
    let service = use_word_query_service();
    let result = use_state(|| None::<Result<Option<Word>, String>>);
    {
        let result = result.clone();
        use_effect_with(props.id, move |id| {
            let active = Rc::new(Cell::new(true));
            let pending = active.clone();
            let id = WordId::try_from(i64::from(*id));
            result.set(None);
            spawn_local(async move {
                let response = match id {
                    Ok(id) => service.by_id(id).await.map_err(|error| error.to_string()),
                    Err(error) => Err(error.to_string()),
                };
                if pending.get() { result.set(Some(response)); }
            });
            move || active.set(false)
        });
    }
    html! {
        <section data-component="browse-detail" class="mx-auto flex w-full max-w-6xl flex-col gap-4 p-3">
            <Link<Route> to={Route::Browse} classes="grid size-10 place-items-center rounded-lg border border-line bg-surface" ><span class="sr-only">{"Back to Browse"}</span><Icon data={IconData::LUCIDE_ARROW_LEFT} width="20px" height="20px" /></Link<Route>>
            <div class="rounded-xl border border-line bg-surface p-5">
                {match &*result {
                    Some(Ok(Some(word))) => html! {
                        <div class="flex flex-col gap-4">
                            <div class="flex items-start justify-between gap-3">
                                <div class="flex flex-col gap-1"><h1 class="text-3xl font-semibold" lang="zh-Hans">{&word.simplified}</h1><p class="text-muted">{&word.pinyin}</p>{word.traditional.as_ref().filter(|value| *value != &word.simplified).map(|value| html!{<p lang="zh-Hant" class="text-muted">{value}</p>}).unwrap_or_default()}</div>
                                <ListenButton hanzi={word.simplified.clone()} pinyin={Some(AttrValue::from(word.pinyin_numeric.clone().unwrap_or_else(|| word.pinyin.clone())))} compact={true} />
                            </div>
                            <p class="text-sm">{word.english.as_deref().unwrap_or("").replace('|', "; ")}</p>
                            <BrowseMeaningPanel word={word.clone()} />
                            <BrowseWordRelations word_id={word.id} />
                        </div>
                    },
                    Some(Ok(None)) => html! { <p role="status">{"Entry not found"}</p> },
                    Some(Err(error)) => html! { <p role="alert">{error}</p> },
                    None => html! { <div class="min-h-40" aria-busy="true" /> },
                }}
            </div>
        </section>
    }
}
