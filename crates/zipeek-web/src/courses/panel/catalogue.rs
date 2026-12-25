use super::{pagination::SetPagination, set_card::SetPanel};
use crate::courses::controller::CoursesWorld;
use crate::courses::state::*;
use crate::shared::ui::*;
use crate::statistics::use_material_progress;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::button::Button;
use zipeek_ui::feedback::LoadingState;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct MaterialPanelProps {
    pub world: CoursesWorld,
    pub set_count: u32,
}

#[function_component(MaterialPanel)]
pub fn material_panel(props: &MaterialPanelProps) -> Html {
    let world = &props.world;
    let progress = use_material_progress();
    let close = {
        let world = world.clone();
        Callback::from(move |_: MouseEvent| world.select(None))
    };
    let escape = {
        let world = world.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.key() == "Escape" {
                event.stop_propagation();
                world.select(None);
            }
        })
    };
    let retry = {
        let world = world.clone();
        Callback::from(move |_: MouseEvent| world.retry_catalogue())
    };
    let retry_ownership = {
        let world = world.clone();
        Callback::from(move |_: MouseEvent| world.retry_ownership())
    };
    let on_acquire = {
        let world = world.clone();
        Callback::from(move |id| world.acquire(id))
    };
    let on_page = {
        let world = world.clone();
        Callback::from(move |page| world.navigate(page))
    };
    let pages = props.set_count.div_ceil(SET_PAGE_SIZE);
    let page = world
        .catalogue()
        .selection()
        .map_or(0, |request| request.page.index());
    let content = match world.catalogue() {
        CatalogueState::Closed => Html::default(),
        CatalogueState::Loading(_) => html! {
            <LoadingState
                class="grid place-items-center p-4"
                label="Loading material sets"
            />
        },
        CatalogueState::Failed(_, error) => html! {
            <ErrorState
                error={ErrorPresentation {
                title: "Material sets unavailable".into(), message: "Try loading this location again.".into(),
                code: "courses-catalogue", details: Some(error.to_string()), recovery: ErrorRecovery::Retry,
            }}
                on_retry={retry}
                retry_icon_only={true}
            />
        },
        CatalogueState::Ready(_, sets) if sets.is_empty() => {
            html! { <p class={Typography::BodyMuted.class()}>{"No material sets"}</p> }
        }
        CatalogueState::Ready(_, sets) => html! {
            <div
                class="space-y-2"
                data-component="world-material-sets"
            >
                {for sets.iter().map(|set| html! {
                    <SetPanel
                        key={set.id.to_string()}
                        set={set.clone()}
                        acquisition={world.acquisition(&set.id)}
                        progress={progress.rows().and_then(|rows| rows.iter().find(|row| row.set_id == set.id)).cloned()}
                        on_acquire={on_acquire.clone()}
                    />
                })}
            </div>
        },
    };
    html! {
        <aside
            onkeydown={escape}
            aria-label="Acquirable material sets"
            data-component="world-material-panel"
            data-set-page={page.to_string()}
            data-set-total={props.set_count.to_string()}
            class="absolute inset-x-2 bottom-2 z-10 flex max-h-[min(65%,calc(100%_-_1rem))] min-h-0 flex-col gap-2 rounded-xl border border-line bg-canvas p-3 shadow-lg sm:inset-x-auto sm:bottom-auto sm:right-3 sm:top-3 sm:max-h-[calc(100%_-_1.5rem)] sm:w-[min(360px,calc(100%_-_1.5rem))]"
        >
            <div class="flex shrink-0 items-center justify-between gap-2">
                <h2 class="sr-only">{"Material sets"}</h2>
                <Icon
                    data={IconData::LUCIDE_PACKAGE}
                    width="20px"
                    height="20px"
                    class="text-accent"
                />
                <Button
                    title="Close"
                    label="Close location"
                    on_click={close}
                    class="grid size-8 shrink-0 place-items-center rounded-md hover:bg-raised cursor-theme-pointer focus-visible:outline-2 focus-visible:outline-accent"
                >
                    <Icon
                        data={IconData::LUCIDE_X}
                        width="18px"
                    />
                </Button>
            </div>
            if let LoadState::Failed(error) = world.ownership() {
                <ErrorState
                    error={ErrorPresentation {
                    title: "Acquisitions unavailable".into(), message: "Try loading your collections again.".into(),
                    code: "courses-ownership", details: Some(error.to_string()), recovery: ErrorRecovery::Retry,
                }}
                    on_retry={retry_ownership}
                    retry_icon_only={true}
                />
            }
            <div class="min-h-0 overflow-y-auto overscroll-contain">{content}</div>
            <SetPagination
                {page}
                {pages}
                pending={world.catalogue().pending().is_some()}
                {on_page}
            />
        </aside>
    }
}
