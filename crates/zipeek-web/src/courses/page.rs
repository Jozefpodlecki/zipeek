use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::controller::{CoursesWorld, SET_PAGE_SIZE};
use super::illumination::feature_progress;
use super::map::WorldMap;
use super::panel::{SetPagination, SetPanel};
use super::use_courses_world;
use crate::shared::ui::{ErrorPresentation, ErrorRecovery, ErrorState, Loader};

#[derive(Properties, PartialEq)]
struct MaterialPanelProps {
    world: CoursesWorld,
    set_count: u32,
}

#[function_component(MaterialPanel)]
fn material_panel(props: &MaterialPanelProps) -> Html {
    let world = &props.world;
    let close = world.select.reform(|_: MouseEvent| None);
    let escape = {
        let select = world.select.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.key() == "Escape" {
                event.stop_propagation();
                select.emit(None);
            }
        })
    };
    let retry = {
        let set_page = world.set_page.clone();
        let page = world.state.set_page;
        Callback::from(move |_: MouseEvent| set_page.emit(page))
    };
    let acquired = world
        .state
        .acquisitions
        .as_ref()
        .and_then(|result| result.as_ref().ok());
    let pages = props.set_count.div_ceil(SET_PAGE_SIZE);
    let content = match &world.state.details {
        None => html! { <Loader /> },
        Some(Err(error)) => html! {
            <div class="flex items-center gap-2 text-sm" role="alert">
                <span class="min-w-0 flex-1">{error}</span>
                <button type="button" title="Retry" aria-label="Retry material sets" onclick={retry}
                    class="grid size-9 shrink-0 place-items-center rounded-lg hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent">
                    <Icon data={IconData::LUCIDE_REFRESH_CW} width="18px" />
                </button>
            </div>
        },
        Some(Ok(sets)) if sets.is_empty() => {
            html! { <p class="text-sm text-muted">{"No material sets"}</p> }
        }
        Some(Ok(sets)) => html! {
            <div class="space-y-2" data-component="world-material-sets">
                {for sets.iter().map(|set| html! {
                    <SetPanel key={set.id.to_string()} set={set.clone()}
                        acquired={acquired.is_some_and(|ids| ids.contains(&set.id))}
                        available={acquired.is_some()}
                        progress={world.state.progress.as_ref().and_then(|rows| rows.iter().find(|row| row.set_id == set.id)).cloned()}
                        pending={world.state.acquiring.contains(&set.id)} on_acquire={world.acquire.clone()} />
                })}
            </div>
        },
    };
    html! {
        <aside onkeydown={escape} aria-label="Acquirable material sets" data-component="world-material-panel"
            data-set-page={world.state.set_page.to_string()} data-set-total={props.set_count.to_string()}
            class="absolute inset-x-2 bottom-2 z-10 flex max-h-[min(65%,calc(100%_-_1rem))] min-h-0 flex-col gap-2 rounded-xl border border-line bg-canvas p-3 shadow-lg sm:inset-x-auto sm:bottom-auto sm:right-3 sm:top-3 sm:max-h-[calc(100%_-_1.5rem)] sm:w-[min(360px,calc(100%_-_1.5rem))]">
            <div class="flex shrink-0 items-center justify-between gap-2">
                <h2 class="sr-only">{"Material sets"}</h2>
                <Icon data={IconData::LUCIDE_PACKAGE} width="20px" height="20px" class="text-accent" />
                <button type="button" title="Close" aria-label="Close location" onclick={close}
                    class="grid size-8 shrink-0 place-items-center rounded-md hover:bg-raised cursor-theme-pointer focus-visible:outline-2 focus-visible:outline-accent">
                    <Icon data={IconData::LUCIDE_X} width="18px" />
                </button>
            </div>
            {if let Some(error) = &world.state.acquisition_error {
                html! { <div role="alert" class="text-sm text-danger">{error}</div> }
            } else { Html::default() }}
            {if let Some(Err(error)) = &world.state.acquisitions {
                html! { <div role="alert" class="text-sm text-danger">{error}</div> }
            } else { Html::default() }}
            <div class="min-h-0 overflow-y-auto overscroll-contain">{content}</div>
            <SetPagination page={world.state.set_page} {pages} pending={world.state.details.is_none()}
                on_page={world.set_page.clone()} />
        </aside>
    }
}

#[function_component(CoursesPage)]
pub fn courses_page() -> Html {
    let world = use_courses_world();
    let content = match &world.state.inventory {
        None => html! { <Loader /> },
        Some(Err(details)) => html! {
            <ErrorState error={ErrorPresentation {
                title: "Courses could not be loaded".into(),
                message: "Try loading your material again.".into(),
                code: "courses-world-load", details: Some(details.clone()), recovery: ErrorRecovery::Retry,
            }} on_retry={world.retry.clone()} />
        },
        Some(Ok(inventory)) => {
            let progress = feature_progress(
                inventory,
                world.state.progress.as_deref().unwrap_or_default(),
            );
            html! {
                <WorldMap features={inventory.features.clone()} {progress}
                    selected={world.state.selection.clone()} on_select={world.select.clone()} />
            }
        }
    };
    let status = match &world.state.inventory {
        None => "loading",
        Some(Err(_)) => "failed",
        Some(Ok(_)) => "ready",
    };
    let progress_status = if world.state.progress_error.is_some() {
        "failed"
    } else if world.state.progress.is_some() {
        "ready"
    } else {
        "loading"
    };
    let selected = world
        .state
        .inventory
        .as_ref()
        .and_then(|result| result.as_ref().ok())
        .and_then(|inventory| {
            inventory
                .features
                .iter()
                .find(|feature| Some(&feature.id) == world.state.selection.as_ref())
        });
    html! {
        <div data-component="courses-world" data-state={status} data-progress-state={progress_status}
            class="relative h-full min-h-0 w-full overflow-hidden bg-canvas" aria-label="Courses">
            {content}
            {if let Some(error) = &world.state.progress_error {
                html! {
                    <button type="button" data-component="world-progress-retry"
                        aria-label="Retry material progress" title={format!("Material progress unavailable: {error}")}
                        class="absolute top-3 left-3 grid size-9 place-items-center rounded-lg border border-line bg-surface text-accent cursor-theme-pointer hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                        onclick={world.retry_progress.clone()}>
                        <Icon data={IconData::LUCIDE_REFRESH_CW} width="18px" />
                    </button>
                }
            } else { Html::default() }}
            {if let Some(feature) = selected {
                html! { <MaterialPanel key={feature.id.to_string()} world={world.clone()} set_count={feature.set_count} /> }
            } else { Html::default() }}
        </div>
    }
}
