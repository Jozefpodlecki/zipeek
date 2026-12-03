use yew::prelude::*;

use super::{
    state::CharactersState,
    study_sets::{character_set, radical_set},
};
use crate::character_sets::repository::CharacterStudySet;
use crate::platform::database::queries::REGION_COUNT;

#[derive(Properties, PartialEq)]
pub(super) struct DetailsProps {
    pub state: CharactersState,
    pub on_acquire: Callback<CharacterStudySet>,
}

#[function_component(CharacterDetails)]
pub(super) fn character_details(props: &DetailsProps) -> Html {
    let data = props.state.current_page();
    let characters = data.and_then(|page| character_set(props.state.region, props.state.page, page));
    let radicals = data.and_then(|page| radical_set(props.state.region, page));
    let saved = props.state.sets.as_ref().ok();
    let title = data
        .map(|page| {
            page.radicals
                .iter()
                .map(|radical| radical.radical_glyph.as_str())
                .collect::<Vec<_>>()
                .join(" · ")
        })
        .filter(|title| !title.is_empty());

    html! {
        <aside data-character-details="" class="min-w-0 rounded-2xl border border-line bg-surface p-4 shadow-lg">
            <div class="space-y-3">
                <div class="space-y-1">
                    <p class="text-xs font-medium tabular-nums text-muted">{format!("Group {} / {}", props.state.region + 1, REGION_COUNT)}</p>
                    <h1 class="text-2xl font-bold text-ink" aria-label="Selected Kangxi radical group">
                        {title.unwrap_or_else(|| "Radicals".to_owned())}
                    </h1>
                </div>
                if let Some(page) = data {
                    <div class="grid grid-cols-2 gap-2">
                        <div class="rounded-xl bg-raised p-3">
                            <p class="text-xl font-bold tabular-nums text-ink">{page.count}</p>
                            <p class="text-xs text-muted">{"Characters"}</p>
                        </div>
                        <div class="rounded-xl bg-raised p-3">
                            <p class="text-xl font-bold tabular-nums text-ink">{page.radicals.len()}</p>
                            <p class="text-xs text-muted">{"Kangxi radicals"}</p>
                        </div>
                    </div>
                    <div class="flex flex-wrap gap-2" aria-label="Radicals in selected group">
                        {for page.radicals.iter().map(|radical| html! {
                            <span key={radical.radical_number} class="rounded-lg border border-line bg-raised px-3 py-2 text-lg text-ink" title={format!("Kangxi radical {}", radical.radical_number)}>
                                {format!("{} ({})", radical.radical_glyph, radical.radical_number)}
                            </span>
                        })}
                    </div>
                    {characters.map(|set| {
                        let acquired = saved.is_some_and(|sets| sets.iter().any(|stored| stored.id == set.id));
                        let onclick = {
                            let acquire = props.on_acquire.clone();
                            Callback::from(move |_: MouseEvent| acquire.emit(set.clone()))
                        };
                        html! {
                            <button type="button" data-acquire-character-set="" disabled={acquired || saved.is_none()} {onclick} class="w-full rounded-lg bg-brand-action px-3 py-2 text-sm font-semibold text-white disabled:opacity-40">
                                {if acquired { "Characters acquired" } else { "Acquire characters" }}
                            </button>
                        }
                    }).unwrap_or_default()}
                    {radicals.map(|set| {
                        let acquired = saved.is_some_and(|sets| sets.iter().any(|stored| stored.id == set.id));
                        let onclick = {
                            let acquire = props.on_acquire.clone();
                            Callback::from(move |_: MouseEvent| acquire.emit(set.clone()))
                        };
                        html! {
                            <button type="button" data-acquire-radical-set="" disabled={acquired || saved.is_none()} {onclick} class="w-full rounded-lg border border-line px-3 py-2 text-sm font-semibold text-ink disabled:opacity-40">
                                {if acquired { "Radicals acquired" } else { "Acquire radicals" }}
                            </button>
                        }
                    }).unwrap_or_default()}
                }
                if let Some(message) = props.state.feedback.as_ref() {
                    <p role="status" class="text-sm text-muted">{message}</p>
                }
                if let Some(message) = props.state.error() {
                    <p role="alert" class="text-sm text-red-500">{message}</p>
                }
                if let Err(message) = &props.state.sets {
                    <p role="alert" class="text-sm text-red-500">{message}</p>
                }
            </div>
        </aside>
    }
}
