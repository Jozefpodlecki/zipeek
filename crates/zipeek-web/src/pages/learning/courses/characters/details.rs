use yew::prelude::*;
use yew_router::prelude::*;

use super::{review::CharacterReview, state::CharactersState, study_sets::{character_set, radical_set}};
use crate::{route::{GameId, Route}, services::character_sets::CharacterStudySet};

#[derive(Properties, PartialEq)]
pub(super) struct DetailsProps {
    pub state: CharactersState,
    pub on_acquire: Callback<CharacterStudySet>,
    pub on_review: Callback<String>,
    pub on_close_review: Callback<MouseEvent>,
}

#[function_component(CharacterDetails)]
pub(super) fn character_details(props: &DetailsProps) -> Html {
    let data = props.state.current_page();
    let characters = data.and_then(|data| character_set(props.state.region, props.state.page, data));
    let radicals = data.and_then(|data| radical_set(props.state.region, data));
    let saved = props.state.sets.as_ref().ok();
    let review_set = props.state.reviewing.as_ref()
        .and_then(|id| saved.and_then(|sets| sets.iter().find(|set| &set.id == id)))
        .cloned();
    html! {
        <aside data-character-details="" class="min-w-0 overflow-y-auto rounded-2xl border border-line bg-surface p-4 shadow-lg lg:h-full">
            <div class="space-y-3">
                <p class="text-xs font-bold uppercase tracking-widest text-accent">{"Character and radical collections"}</p>
                <h1 class="text-xl font-bold text-ink">{format!("Collection {} of 100", props.state.region + 1)}</h1>
                <p class="text-sm text-muted">{"Browse all dictionary characters and the 214 Kangxi radicals. Each character belongs to a collection based on its indexed radical, or its Unicode scalar when no radical assignment exists."}</p>
                if let Some(data) = data {
                    <div class="grid grid-cols-2 gap-2">
                        <div class="rounded-xl bg-raised p-3"><p class="text-xl font-bold text-ink">{data.count}</p><p class="text-xs text-muted">{"Characters"}</p></div>
                        <div class="rounded-xl bg-raised p-3"><p class="text-xl font-bold text-ink">{data.radicals.len()}</p><p class="text-xs text-muted">{"Kangxi radicals"}</p></div>
                    </div>
                    <div class="flex flex-wrap gap-2" aria-label="Radicals in collection">
                        {for data.radicals.iter().map(|radical| html! {
                            <span key={radical.radical_number} class="rounded-lg border border-line bg-raised px-3 py-2 text-lg text-ink" title={format!("Kangxi radical {}",radical.radical_number)}>{format!("{} ({})", radical.radical_glyph,radical.radical_number)}</span>
                        })}
                    </div>
                    {characters.clone().map(|set| {
                        let acquired = saved.is_some_and(|sets| sets.iter().any(|saved| saved.id == set.id));
                        let onclick = {
                            let acquire = props.on_acquire.clone();
                            Callback::from(move |_: MouseEvent| acquire.emit(set.clone()))
                        };
                        html! { <button type="button" data-acquire-character-set="" disabled={acquired || saved.is_none()} {onclick} class="w-full rounded-lg bg-brand-action px-3 py-2 text-sm font-semibold text-white disabled:opacity-40">{if acquired {"Character page acquired"} else {"Acquire displayed characters"}}</button> }
                    }).unwrap_or_default()}
                    {radicals.clone().map(|set| {
                        let acquired = saved.is_some_and(|sets| sets.iter().any(|saved| saved.id == set.id));
                        let onclick = {
                            let acquire = props.on_acquire.clone();
                            Callback::from(move |_: MouseEvent| acquire.emit(set.clone()))
                        };
                        html! { <button type="button" data-acquire-radical-set="" disabled={acquired || saved.is_none()} {onclick} class="w-full rounded-lg border border-line px-3 py-2 text-sm font-semibold text-ink disabled:opacity-40">{if acquired {"Radicals acquired"} else {"Acquire these radicals"}}</button> }
                    }).unwrap_or_default()}
                }
                if let Some(message) = props.state.feedback.as_ref() {
                    <p role="status" class="text-sm text-muted">{message}</p>
                }
                if let Err(error) = &props.state.sets {
                    <p role="alert" class="text-sm text-red-500">{error}</p>
                }
                <div class="border-t border-line pt-3">
                    <h2 class="mb-2 text-sm font-bold text-ink">{"Your study sets"}</h2>
                    if let Some(sets) = saved {
                        <div class="max-h-32 space-y-1 overflow-y-auto">
                            {for sets.iter().map(|set| {
                                let id = set.id.clone();
                                let reviewing = props.on_review.clone();
                                let onclick = Callback::from(move |_: MouseEvent| reviewing.emit(id.clone()));
                                html! { <button key={set.id.clone()} type="button" onclick={onclick} class="block w-full rounded-lg border border-line px-3 py-2 text-left text-xs text-ink hover:bg-raised">{format!("Review {} ({} items)",set.title,set.items.len())}</button> }
                            })}
                        </div>
                    }
                </div>
                if let Some(set) = review_set {
                    <CharacterReview {set} on_close={props.on_close_review.clone()} />
                }
                <div class="flex flex-wrap gap-2 border-t border-line pt-3">
                    <Link<Route> to={GameId::RadicalForge.route()} classes="text-sm font-semibold text-accent">{"Radical Forge"}</Link<Route>>
                    <Link<Route> to={Route::WriteHanzi} classes="text-sm font-semibold text-accent">{"Write Hanzi"}</Link<Route>>
                </div>
            </div>
        </aside>
    }
}
