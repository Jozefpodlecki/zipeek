use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::{Callback, Html, Properties, function_component, html};
use yew::functional::{use_effect_with, use_state_eq};
use yew_icons::IconData;
use zipeek_core::material::MaterialSet;
use zipeek_db::word_sets::MAX_WORDS;
use zipeek_exercises::practice_draft::{VocabularyCollectionRef, VocabularyCombination, VocabularyMaterial};

use crate::courses::use_material_repository;
use crate::platform::service_hooks::use_database_service;
use crate::word_sets::UserWordSet;
use super::super::picker::{MaterialPicker, PickerRow};

#[derive(Properties, PartialEq)]
pub struct CollectionMaterialProps {
    pub material: VocabularyMaterial,
    pub personal_sets: Result<Vec<UserWordSet>, String>,
    pub supports_acquired: bool,
    pub on_change: Callback<VocabularyMaterial>,
}

fn key(reference: &VocabularyCollectionRef) -> String {
    match reference {
        VocabularyCollectionRef::Personal(id) => format!("personal:{id}"),
        VocabularyCollectionRef::Acquired(id) => format!("acquired:{id}"),
    }
}

#[function_component(CollectionMaterial)]
pub fn collection_material(props: &CollectionMaterialProps) -> Html {
    let repo = use_material_repository();
    let database = use_database_service();
    let acquired = use_state_eq(|| None::<Result<Vec<MaterialSet>, String>>);
    let query = use_state_eq(String::new);
    {
        let acquired = acquired.clone();
        use_effect_with((repo, database), move |(repo, database)| {
            let active = Rc::new(Cell::new(true));
            let pending = active.clone();
            let repo = repo.clone();
            let database = database.clone();
            acquired.set(None);
            spawn_local(async move {
                let result = repo.acquired_vocabulary_sets(&database).await.map_err(|error| error.to_string());
                if pending.get() { acquired.set(Some(result)); }
            });
            move || active.set(false)
        });
    }
    let mut rows = props.personal_sets.as_ref().ok().into_iter().flatten().map(|set| {
        let reference = VocabularyCollectionRef::Personal(set.id.to_string());
        let selected = props.material.collections.contains(&reference);
        PickerRow { id: key(&reference), label: set.name.clone(), detail: format!("{} words", set.word_ids.len()), group: "Personal Word Set".into(), icon: IconData::LUCIDE_BOOKMARK, selected, disabled: !selected && set.word_ids.is_empty() }
    }).collect::<Vec<_>>();
    if let Some(Ok(sets)) = &*acquired {
        rows.extend(sets.iter().map(|set| {
            let reference = VocabularyCollectionRef::Acquired(set.id.clone());
            let selected = props.material.collections.contains(&reference);
            let reason = if !props.supports_acquired { " · Matching / Multiple Choice only" } else { "" };
            PickerRow { id: key(&reference), label: set.title.clone(), detail: format!("{} words{reason}", set.member_count), group: "Acquired collection".into(), icon: IconData::LUCIDE_GRADUATION_CAP, selected, disabled: !selected && (!props.supports_acquired || set.member_count == 0 || set.member_count as usize > MAX_WORDS) }
        }));
    }
    rows.sort_by(|a, b| a.group.cmp(&b.group).then_with(|| a.label.to_lowercase().cmp(&b.label.to_lowercase())).then_with(|| a.id.cmp(&b.id)));
    let selected = props.material.collections.iter().map(|reference| {
        let id = key(reference);
        rows.iter().find(|row| row.id == id).cloned().unwrap_or_else(|| PickerRow { id: id.clone(), label: format!("Unavailable collection · {}", id.split_once(':').map_or(id.as_str(), |(_, id)| id)), detail: String::new(), group: String::new(), icon: IconData::LUCIDE_BOOKMARK, selected: true, disabled: false })
    }).collect::<Vec<_>>();
    let on_select = {
        let material = props.material.clone();
        let change = props.on_change.clone();
        Callback::from(move |value: String| {
            let reference = if let Some(id) = value.strip_prefix("personal:") { VocabularyCollectionRef::Personal(id.to_owned()) }
                else if let Some(id) = value.strip_prefix("acquired:") { let Ok(id) = id.parse() else { return; }; VocabularyCollectionRef::Acquired(id) }
                else { return; };
            let mut next = material.clone();
            if !next.collections.remove(&reference) { next.collections.insert(reference); }
            if !next.has_explicit_sources() { next.combination = VocabularyCombination::Union; }
            change.emit(next);
        })
    };
    let on_query = { let query = query.clone(); Callback::from(move |value| query.set(value)) };
    let error = props.personal_sets.as_ref().err().map(|error| format!("Personal Word Sets: {error}"))
        .or_else(|| acquired.as_ref().and_then(|result| result.as_ref().err()).map(|error| format!("Acquired collections: {error}")));
    html! {
        <MaterialPicker
            embedded_heading=true
            id="practice-collections"
            label="Vocabulary collections"
            placeholder="Find personal or acquired collections…"
            {rows}
            {selected}
            query={(*query).clone()}
            {on_query}
            {on_select}
            loading={acquired.is_none()}
            {error}
        />
    }
}
