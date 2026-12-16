use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::{Callback, Html, Properties, function_component, html};
use yew::functional::{use_effect_with, use_state_eq};
use yew_icons::IconData;
use zipeek_exercises::practice_draft::VocabularyMaterial;
use zipeek_services::practice::PracticeCategoryChoice;
use zipeek_plugin_web::practice::repository::use_practice_repository;
use super::super::picker::{MaterialPicker, PickerRow};

#[derive(Properties, PartialEq)]
pub struct CategoryMaterialProps {
    pub material: VocabularyMaterial,
    pub on_change: Callback<VocabularyMaterial>,
}

#[function_component(CategoryMaterial)]
pub fn category_material(props: &CategoryMaterialProps) -> Html {
    let repository = use_practice_repository();
    let catalogue = use_state_eq(|| None::<Result<Vec<PracticeCategoryChoice>, String>>);
    let query = use_state_eq(String::new);
    {
        let catalogue = catalogue.clone();
        use_effect_with(repository, move |repo| {
            let active = Rc::new(Cell::new(true));
            let pending = active.clone();
            let repo = repo.clone();
            catalogue.set(None);
            spawn_local(async move {
                let result = repo.practice_category_catalogue().await.map_err(|error| error.to_string());
                if pending.get() { catalogue.set(Some(result)); }
            });
            move || active.set(false)
        });
    }
    let Some(filters) = &props.material.dictionary else { return Html::default(); };
    let rows = catalogue.as_ref().and_then(|result| result.as_ref().ok()).into_iter().flatten().map(|category| PickerRow {
        id: category.slug.clone(), label: category.label.clone(), detail: String::new(), group: category.parent_label.clone().unwrap_or_default(), icon: IconData::LUCIDE_FOLDER, selected: filters.categories.contains(&category.slug), disabled: !filters.categories.contains(&category.slug) && filters.categories.len() >= 64,
    }).collect::<Vec<_>>();
    let selected = filters.categories.iter().map(|slug| rows.iter().find(|row| &row.id == slug).cloned().unwrap_or_else(|| PickerRow { id: slug.clone(), label: slug.replace('_', " "), detail: String::new(), group: String::new(), icon: IconData::LUCIDE_FOLDER, selected: true, disabled: false })).collect::<Vec<_>>();
    let on_select = {
        let material = props.material.clone();
        let change = props.on_change.clone();
        Callback::from(move |slug: String| {
            let mut next = material.clone();
            if let Some(filters) = &mut next.dictionary {
                if !filters.remove_category(&slug) && (filters.categories.len() >= 64 || filters.add_category(&slug).is_err()) { return; }
                change.emit(next);
            }
        })
    };
    let on_query = { let query = query.clone(); Callback::from(move |value| query.set(value)) };
    let error = catalogue.as_ref().and_then(|result| result.as_ref().err()).cloned();
    html! {
        <MaterialPicker
            id="practice-categories"
            label="Categories"
            placeholder="Search categories or parent topics…"
            {rows}
            {selected}
            query={(*query).clone()}
            {on_query}
            {on_select}
            loading={catalogue.is_none()}
            {error}
            hint="Selecting a category includes its descendants."
        />
    }
}
