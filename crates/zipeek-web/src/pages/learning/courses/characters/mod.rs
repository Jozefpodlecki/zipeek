use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_router::prelude::*;

use super::{track_navigation::{CourseTrack, CourseTrackNavigation}, workspace::CourseWorkspace};
use crate::{
    contexts::database::DatabaseStatus,
    hooks::{use_database_status, use_word_query_service},
    route::{GameId, Route},
    services::{character_sets::{self, CharacterStudySet, StudyItem, StudyKind}, database::{CharacterRegionPage, CHARACTER_PAGE_SIZE}},
};

mod mosaic;
mod review;

use mosaic::CharactersMosaic;
use review::CharacterReview;

#[derive(Clone, PartialEq, Eq)]
enum RegionLoad {
    Loading,
    Failed(String),
    Ready(CharacterRegionPage),
}

fn character_set(region: usize, page: usize, data: &CharacterRegionPage) -> Option<CharacterStudySet> {
    if data.characters.is_empty() {
        return None;
    }
    Some(CharacterStudySet {
        id: format!("character-{region}-{page}"),
        title: format!("Characters {} / page {}", region + 1, page + 1),
        kind: StudyKind::Character,
        items: data.characters.iter().map(|item| StudyItem {
            identity: item.character.clone(),
            glyph: item.character.clone(),
            answer: format!("{} · Radical {} · {} strokes · U+{:X}",
                item.pinyin.as_deref().unwrap_or("Reading unavailable"),
                item.radical_number.map_or("unknown".to_owned(), |number| number.to_string()),
                item.stroke_count.map_or("unknown".to_owned(), |count| count.to_string()),
                item.unicode_scalar),
        }).collect(),
    })
}

fn radical_set(region: usize, data: &CharacterRegionPage) -> Option<CharacterStudySet> {
    if data.radicals.is_empty() {
        return None;
    }
    Some(CharacterStudySet {
        id: format!("radical-{region}"),
        title: format!("Radicals in collection {}", region + 1),
        kind: StudyKind::Radical,
        items: data.radicals.iter().map(|radical| StudyItem {
            identity: radical.radical_number.to_string(),
            glyph: radical.radical_glyph.clone(),
            answer: format!("Kangxi radical {}", radical.radical_number),
        }).collect(),
    })
}

#[function_component(CharactersCoursePage)]
pub fn characters_course_page() -> Html {
    let selected = use_state(|| 0_usize);
    let page = use_state(|| 0_usize);
    let load = use_state(|| RegionLoad::Loading);
    let sets = use_state(character_sets::read);
    let feedback = use_state(|| None::<String>);
    let reviewing = use_state(|| None::<String>);
    let queries = use_word_query_service();
    let database_status = use_database_status();

    {
        let load = load.clone();
        let queries = queries.clone();
        use_effect_with((*selected, *page, database_status), move |(region, page, status)| {
            let alive = Rc::new(Cell::new(true));
            if matches!(status, DatabaseStatus::Ready(_)) {
                let active = alive.clone();
                let queries = queries.clone();
                let load = load.clone();
                let region = *region;
                let page = *page;
                spawn_local(async move {
                    let next = match queries.character_region_page(region, page).await {
                        Ok(data) => RegionLoad::Ready(data),
                        Err(error) => RegionLoad::Failed(error.to_string()),
                    };
                    if active.get() {
                        load.set(next);
                    }
                });
            } else {
                let message = match status {
                    DatabaseStatus::Loading => "Waiting for dictionary".to_owned(),
                    DatabaseStatus::Failed(message) => message.clone(),
                    DatabaseStatus::Ready(_) => String::new(),
                };
                load.set(RegionLoad::Failed(message));
            }
            move || alive.set(false)
        });
    }

    let on_select = {
        let selected = selected.clone();
        let page = page.clone();
        let load = load.clone();
        let reviewing = reviewing.clone();
        Callback::from(move |region: usize| {
            selected.set(region);
            page.set(0);
            load.set(RegionLoad::Loading);
            reviewing.set(None);
        })
    };
    let previous = {
        let page = page.clone();
        let load = load.clone();
        Callback::from(move |_: MouseEvent| {
            page.set(page.saturating_sub(1));
            load.set(RegionLoad::Loading);
        })
    };
    let next = {
        let page = page.clone();
        let load = load.clone();
        Callback::from(move |_: MouseEvent| {
            page.set(*page + 1);
            load.set(RegionLoad::Loading);
        })
    };
    let acquire = {
        let sets = sets.clone();
        let feedback = feedback.clone();
        Callback::from(move |set: CharacterStudySet| {
            let result = sets.as_ref().as_ref().map_err(|error| (*error).clone())
                .and_then(|existing| character_sets::acquire(existing, set));
            match result {
                Ok(next) => {
                    sets.set(Ok(next));
                    feedback.set(Some("Study set acquired".to_owned()));
                }
                Err(error) => feedback.set(Some(error)),
            }
        })
    };
    let close_review = {
        let reviewing = reviewing.clone();
        Callback::from(move |_: MouseEvent| reviewing.set(None))
    };
    let data = match &*load {
        RegionLoad::Ready(data) => Some(data),
        _ => None,
    };
    let total_pages = data.map_or(1, |data| data.count.div_ceil(CHARACTER_PAGE_SIZE).max(1));
    let characters = data.and_then(|data| character_set(*selected, *page, data));
    let radicals = data.and_then(|data| radical_set(*selected, data));
    let saved = sets.as_ref().ok();
    let review_set = reviewing.as_ref().as_ref()
        .and_then(|id| saved.and_then(|sets| sets.iter().find(|set| &set.id == *id)))
        .cloned();

    let explorer = html! {
        <section data-character-explorer="" class="min-w-0 overflow-hidden rounded-2xl border border-line bg-surface p-3 shadow-lg lg:h-[166px]">
            <div class="flex items-center justify-between gap-2">
                <h2 class="text-sm font-bold text-ink">{"Character Explorer"}</h2>
                <div class="flex items-center gap-2">
                    <span class="text-xs tabular-nums text-muted">{format!("{}/{}", *page + 1, total_pages)}</span>
                    <button type="button" aria-label="Previous character page" disabled={*page == 0} onclick={previous} class="rounded-lg border border-line px-2 py-1 text-sm text-ink disabled:opacity-40">{"‹"}</button>
                    <button type="button" aria-label="Next character page" disabled={*page + 1 >= total_pages} onclick={next} class="rounded-lg border border-line px-2 py-1 text-sm text-ink disabled:opacity-40">{"›"}</button>
                </div>
            </div>
            {match &*load {
                RegionLoad::Loading => html! { <p class="mt-3 text-sm text-muted">{"Loading characters..."}</p> },
                RegionLoad::Failed(error) => html! { <p role="alert" class="mt-3 text-sm text-red-500">{error}</p> },
                RegionLoad::Ready(data) => html! {
                    <div class="mt-3 flex h-[105px] flex-wrap content-start gap-1 overflow-y-auto" aria-label="Characters in selected collection">
                        {for data.characters.iter().map(|item| html! {
                            <span key={item.character.clone()} title={format!("{} / U+{:X}", item.pinyin.as_deref().unwrap_or("Reading unavailable"),item.unicode_scalar)} class="rounded-md border border-line bg-raised px-2 py-1 text-lg text-ink">{&item.character}</span>
                        })}
                    </div>
                },
            }}
        </section>
    };
    let details = html! {
        <aside data-character-details="" class="min-w-0 overflow-y-auto rounded-2xl border border-line bg-surface p-4 shadow-lg lg:h-full">
            <div class="space-y-3">
                <p class="text-xs font-bold uppercase tracking-widest text-accent">{"Character and radical collections"}</p>
                <h1 class="text-xl font-bold text-ink">{format!("Collection {} of 100", *selected + 1)}</h1>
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
                            let acquire = acquire.clone();
                            Callback::from(move |_: MouseEvent| acquire.emit(set.clone()))
                        };
                        html! { <button type="button" data-acquire-character-set="" disabled={acquired || saved.is_none()} {onclick} class="w-full rounded-lg bg-brand-action px-3 py-2 text-sm font-semibold text-white disabled:opacity-40">{if acquired {"Character page acquired"} else {"Acquire displayed characters"}}</button> }
                    }).unwrap_or_default()}
                    {radicals.clone().map(|set| {
                        let acquired = saved.is_some_and(|sets| sets.iter().any(|saved| saved.id == set.id));
                        let onclick = {
                            let acquire = acquire.clone();
                            Callback::from(move |_: MouseEvent| acquire.emit(set.clone()))
                        };
                        html! { <button type="button" data-acquire-radical-set="" disabled={acquired || saved.is_none()} {onclick} class="w-full rounded-lg border border-line px-3 py-2 text-sm font-semibold text-ink disabled:opacity-40">{if acquired {"Radicals acquired"} else {"Acquire these radicals"}}</button> }
                    }).unwrap_or_default()}
                }
                if let Some(message) = feedback.as_ref() {
                    <p role="status" class="text-sm text-muted">{message}</p>
                }
                if let Err(error) = &*sets {
                    <p role="alert" class="text-sm text-red-500">{error}</p>
                }
                <div class="border-t border-line pt-3">
                    <h2 class="mb-2 text-sm font-bold text-ink">{"Your study sets"}</h2>
                    if let Some(sets) = saved {
                        <div class="max-h-32 space-y-1 overflow-y-auto">
                            {for sets.iter().map(|set| {
                                let id = set.id.clone();
                                let reviewing = reviewing.clone();
                                let onclick = Callback::from(move |_: MouseEvent| reviewing.set(Some(id.clone())));
                                html! { <button key={set.id.clone()} type="button" onclick={onclick} class="block w-full rounded-lg border border-line px-3 py-2 text-left text-xs text-ink hover:bg-raised">{format!("Review {} ({} items)",set.title,set.items.len())}</button> }
                            })}
                        </div>
                    }
                </div>
                if let Some(set) = review_set {
                    <CharacterReview {set} on_close={close_review} />
                }
                <div class="flex flex-wrap gap-2 border-t border-line pt-3">
                    <Link<Route> to={GameId::RadicalForge.route()} classes="text-sm font-semibold text-accent">{"Radical Forge"}</Link<Route>>
                    <Link<Route> to={Route::WriteHanzi} classes="text-sm font-semibold text-accent">{"Write Hanzi"}</Link<Route>>
                </div>
            </div>
        </aside>
    };
    html! {
        <section data-component="characters-course" class="mx-auto flex w-full max-w-[1500px] flex-col gap-3 py-1 lg:h-full lg:min-h-0 lg:overflow-hidden">
            <CourseTrackNavigation active={CourseTrack::Characters} />
            <CourseWorkspace mosaic={html!{<CharactersMosaic selected={*selected} on_select={on_select} />}} {explorer} {details} />
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acquisition_preserves_character_and_radical_identity() {
        let page = CharacterRegionPage {
            count: 1,
            characters: vec![crate::services::database::CourseCharacter {
                character: "水".into(), unicode_scalar: 27700, radical_number: Some(85),
                stroke_count: Some(4), pinyin: Some("shui3".into()),
            }],
            radicals: vec![crate::services::database::CourseRadical { radical_number: 85, radical_glyph: "水".into() }],
        };
        let characters = character_set(39, 0, &page).unwrap();
        let radicals = radical_set(39, &page).unwrap();
        assert_eq!(characters.items[0].identity, "水");
        assert_eq!(radicals.items[0].identity, "85");
        assert_ne!(characters.id, radicals.id);
    }
}
