use super::controller::use_courses_world;
use super::illumination::feature_progress;
use super::map::WorldMap;
use super::panel::MaterialPanel;
use super::state::LoadState;
use crate::shared::ui::*;
use crate::statistics::use_material_progress;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::feedback::LoadingState;

#[function_component(CoursesPage)]
pub fn courses_page() -> Html {
    let world = use_courses_world();
    let material_progress = use_material_progress();
    let selection = world
        .catalogue()
        .selection()
        .map(|request| request.feature.clone());
    let retry = {
        let world = world.clone();
        Callback::from(move |_: MouseEvent| world.retry_inventory())
    };
    let retry_progress = {
        let material_progress = material_progress.clone();
        Callback::from(move |_: MouseEvent| material_progress.refresh())
    };
    let select = {
        let world = world.clone();
        Callback::from(move |feature| world.select(feature))
    };
    let content = match world.inventory() {
        LoadState::Idle | LoadState::Loading(_) => html! {
            <LoadingState
                class="absolute inset-0 grid place-items-center"
                label="Loading Courses"
            />
        },
        LoadState::Failed(error) => html! {
            <ErrorState
                error={ErrorPresentation {
                title: "Courses could not be loaded".into(),
                message: "Try loading your material again.".into(),
                code: "courses-world-load", details: Some(error.to_string()), recovery: ErrorRecovery::Retry,
            }}
                on_retry={retry}
                retry_icon_only={true}
            />
        },
        LoadState::Ready(inventory) => {
            let progress =
                feature_progress(inventory, material_progress.rows().unwrap_or_default());
            html! {
                <WorldMap
                    features={inventory.features.clone()}
                    feature_identities={inventory.feature_identities.clone()}
                    {progress}
                    selected={selection.clone()}
                    on_select={select}
                />
            }
        }
    };
    let selected = match (world.inventory(), selection.as_ref()) {
        (LoadState::Ready(inventory), Some(id)) => inventory.feature(id),
        _ => None,
    };
    html! {
        <div
            data-component="courses-world"
            data-state={world.inventory().label()}
            data-progress-state={material_progress.label()}
            class="relative h-full min-h-0 w-full overflow-hidden bg-canvas"
            aria-label="Courses"
        >
            {content}
            if material_progress.failed() {
                <Button
                    label="Retry material progress"
                    title="Retry material progress"
                    class="absolute top-3 left-3 grid size-9 place-items-center rounded-lg border border-line bg-surface text-accent cursor-theme-pointer hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                    on_click={retry_progress}
                    data={DataAttributes::default().with("data-component", "world-progress-retry")}
                >
                    <Icon
                        data={IconData::LUCIDE_REFRESH_CW}
                        width="18px"
                    />
                </Button>
            }
            if let Some(feature) = selected {
                <MaterialPanel
                    key={feature.id.to_string()}
                    world={world.clone()}
                    set_count={feature.set_count}
                />
            }
        </div>
    }
}
