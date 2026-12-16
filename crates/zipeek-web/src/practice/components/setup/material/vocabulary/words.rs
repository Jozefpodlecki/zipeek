use std::{cell::Cell, rc::Rc};
use gloo::timers::callback::Timeout;
use wasm_bindgen_futures::spawn_local;
use yew::{Callback, Html, Properties, function_component, html};
use yew::functional::{use_effect_with, use_state_eq};
use yew_icons::IconData;
use zipeek_core::{Word, WordId};
use zipeek_exercises::practice_draft::{VocabularyCombination, VocabularyMaterial};
use crate::dictionary::{use_dictionary_search_scope, use_word_query_service};
use super::super::picker::{MaterialPicker, PickerRow};

#[derive(Properties, PartialEq)]
pub struct IndividualWordsProps {
    pub material: VocabularyMaterial,
    pub on_change: Callback<VocabularyMaterial>,
}

fn row(word: &Word, selected: bool, disabled: bool) -> PickerRow {
    let meaning = word.english.as_deref().unwrap_or_default().split('|').next().unwrap_or_default();
    PickerRow { id: word.id.to_string(), label: word.simplified.clone(), detail: meaning.to_owned(), group: word.pinyin.clone(), icon: IconData::LUCIDE_LANGUAGES, selected, disabled }
}

#[function_component(IndividualWords)]
pub fn individual_words(props: &IndividualWordsProps) -> Html {
    let service = use_word_query_service();
    let search_scope = use_dictionary_search_scope();
    let query = use_state_eq(String::new);
    let result = use_state_eq(|| None::<Result<Vec<Word>, String>>);
    let selected_words = use_state_eq(|| Vec::<Word>::new());
    let selection_error = use_state_eq(|| None::<String>);
    {
        let result = result.clone();
        use_effect_with((service.clone(), (*query).clone()), move |(service, query)| {
            let live = Rc::new(Cell::new(true));
            let pending = live.clone();
            let query = query.trim().to_owned();
            let operation = (!query.is_empty()).then(|| search_scope.begin(service));
            result.set(None);
            let timer = operation.as_ref().map(|operation| {
                let service = operation.queries();
                Timeout::new(200, move || {
                    spawn_local(async move {
                        let items = service.suggest_words(&query, 20).await.map_err(|error| error.to_string());
                        if pending.get() { result.set(Some(items)); }
                    });
                })
            });
            move || {
                live.set(false);
                drop(timer);
                drop(operation);
            }
        });
    }
    {
        let selected_words = selected_words.clone();
        let selection_error = selection_error.clone();
        use_effect_with((service, props.material.individual_words.clone()), move |(service, ids)| {
            let live = Rc::new(Cell::new(true));
            let pending = live.clone();
            let service = service.clone();
            let ids = ids.clone();
            selection_error.set(None);
            spawn_local(async move {
                let result = service.by_ids(ids.into_iter().map(|id| id.as_i32())).await;
                if pending.get() {
                    match result { Ok(words) => selected_words.set(words), Err(error) => selection_error.set(Some(error.to_string())) }
                }
            });
            move || live.set(false)
        });
    }
    let rows = if query.trim().is_empty() { Vec::new() } else { result.as_ref().and_then(|result| result.as_ref().ok()).into_iter().flatten().map(|word| row(word, props.material.individual_words.contains(&word.id), !props.material.individual_words.contains(&word.id) && props.material.individual_words.len() >= 1000)).collect::<Vec<_>>() };
    let selected = props.material.individual_words.iter().map(|id| {
        selected_words.iter().find(|word| word.id == *id).map(|word| row(word, true, false)).or_else(|| rows.iter().find(|row| row.id == id.to_string()).cloned()).unwrap_or_else(|| PickerRow { id: id.to_string(), label: format!("Word {id}"), detail: String::new(), group: String::new(), icon: IconData::LUCIDE_LANGUAGES, selected: true, disabled: false })
    }).collect::<Vec<_>>();
    let on_select = {
        let material = props.material.clone();
        let change = props.on_change.clone();
        Callback::from(move |value: String| {
            let Some(id) = value.parse::<i64>().ok().and_then(|id| WordId::try_from(id).ok()) else { return; };
            let mut next = material.clone();
            if !next.individual_words.remove(&id) && next.individual_words.len() < 1000 { next.individual_words.insert(id); }
            if !next.has_explicit_sources() { next.combination = VocabularyCombination::Union; }
            change.emit(next);
        })
    };
    let on_query = { let query = query.clone(); Callback::from(move |value| query.set(value)) };
    let error = result.as_ref().and_then(|result| result.as_ref().err()).cloned().or_else(|| (*selection_error).clone());
    html! {
        <MaterialPicker
            embedded_heading=true
            id="practice-individual-words"
            label="Individual words"
            placeholder="Search Hanzi, pinyin or English…"
            {rows}
            {selected}
            query={(*query).clone()}
            {on_query}
            {on_select}
            local_filter=false
            loading={!query.trim().is_empty() && result.is_none()}
            {error}
        />
    }
}
