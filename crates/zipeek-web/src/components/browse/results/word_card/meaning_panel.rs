use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;

use crate::components::home::word_spotlight::MeaningNavigator;
use crate::hooks::use_word_query_service;
use crate::services::database::DictionaryMeaning;
use yew::prelude::*;
use zipeek_core::{WordId, Word};
use yew_icons::{Icon, IconData};
use js_sys::encode_uri_component;

#[derive(Properties, PartialEq)]
pub(in crate::components::browse) struct BrowseMeaningPanelProps {
    pub word: Word,
}

#[function_component(BrowseMeaningPanel)]
pub(in crate::components::browse) fn browse_meaning_panel(props: &BrowseMeaningPanelProps) -> Html {
    let word_queries = use_word_query_service();
    let result = use_state(|| None::<(WordId, Result<Vec<DictionaryMeaning>, String>)>);
    let selected = use_state(|| 0_usize);
    {
        let word_queries = word_queries.clone();
        let result = result.clone();
        let selected = selected.clone();
        use_effect_with(props.word.id, move |word_id| {
            let word_id = *word_id;
            let alive = Rc::new(Cell::new(true));
            let pending = alive.clone();
            result.set(None);
            selected.set(0);
            spawn_local(async move {
                let response = word_queries
                    .meanings(word_id)
                    .await
                    .map_err(|error| error.to_string());
                if pending.get() {
                    result.set(Some((word_id, response)));
                }
            });
            move || alive.set(false)
        });
    }
    let current = result
        .as_ref()
        .filter(|(id, _)| *id == props.word.id)
        .map(|(_, value)| value);
    let on_select = {
        let selected = selected.clone();
        Callback::from(move |index| selected.set(index))
    };
    html! {
        <div
            data-browse-sense-panel=""
            class="mt-3 min-w-0"
        >
            {
                match current {
                    None => html! { <p role="status" class="text-xs text-muted">{"Loading meanings"}</p> },
                    Some(Err(error)) => html! { <p role="alert" class="text-xs text-red-500">{error}</p> },
                    Some(Ok(meanings)) if meanings.is_empty() => html! { <p class="text-xs text-muted">{"No individual meanings available"}</p> },
                    Some(Ok(meanings)) => html! {
                        <div class="flex flex-wrap items-center gap-2">
                            <MeaningNavigator meanings={meanings.clone()} selected={*selected} on_select={on_select} />
                            if let Some(meaning) = meanings.get(*selected) {
                                <a href={format!("#/sentences?mode=generate&word={}&pinyin={}&meaning={}", encode_uri_component(&props.word.simplified), encode_uri_component(&props.word.pinyin), encode_uri_component(&meaning.definition))} aria-label="Generate sentence for selected meaning" title="Generate sentence" class="inline-flex size-9 items-center justify-center rounded-lg border border-line text-accent hover:bg-raised"><Icon data={IconData::LUCIDE_WAND_2} width="18px" /></a>
                            }
                        </div>
                    },
                }
            }
        </div>
    }
}
