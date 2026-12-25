use zipeek_ui::feedback::LoadingState;
use zipeek_ui::{attributes::DataAttributes, button::IconButton, input::TextField, layout::*};
mod character_review;
mod member_browser;
mod vocabulary;
pub use vocabulary::WordSetsPage;
mod member_row;
mod removal;
mod resource;
mod review;

use crate::app::Route;
use crate::courses::*;
use crate::platform::service_hooks::use_database_service;
use crate::shared::notifications::Revision;
use zipeek_plugin_web::contexts::notifications::use_notification_bus;
use crate::shared::ui::*;
use crate::statistics::use_material_progress;
use member_browser::MemberBrowser;
use resource::{CollectionResource, use_collection_resource};
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;
use zipeek_core::material::*;

#[derive(Properties, PartialEq)]
pub struct AcquiredCollectionsProps {
    pub kind: AcquisitionKind,
}

#[function_component(AcquiredCollections)]
pub fn acquired_collections(props: &AcquiredCollectionsProps) -> Html {
    let removal = removal::use_acquisition_removal();
    let repository = use_material_repository();
    let personal = use_database_service();
    let progress = use_material_progress();
    let notifications = use_notification_bus();
    let revision = use_reducer(Revision::default);
    let selected = use_state_eq(|| None::<MaterialSetId>);
    let search = use_state_eq(String::new);
    let searching = use_state_eq(|| false);
    let presentation = MaterialPresentation::for_kind(props.kind);
    {
        let dispatcher = revision.dispatcher();
        use_effect_with(notifications.materials, move |materials| {
            let subscription = materials.subscribe(move || dispatcher.dispatch(()));
            move || drop(subscription)
        });
    }
    let collections = use_collection_resource(
        (repository, personal, *revision),
        |(repository, personal, _)| async move { repository.acquired_sets(&personal).await },
    );
    let retry = {
        let dispatcher = revision.dispatcher();
        Callback::from(move |_: MouseEvent| dispatcher.dispatch(()))
    };
    let on_select = {
        let selected = selected.clone();
        Callback::from(move |id: MaterialSetId| {
            selected.set(Some(id));
        })
    };
    let on_search = {
        let search = search.clone();
        Callback::from(move |event: InputEvent| {
            search.set(event.target_unchecked_into::<HtmlInputElement>().value());
        })
    };
    let toggle_search = {
        let searching = searching.clone();
        let search = search.clone();
        Callback::from(move |_: MouseEvent| {
            if *searching {
                search.set(String::new());
            }
            searching.set(!*searching);
        })
    };
    let content = match collections {
        CollectionResource::Loading => html! {
            <LoadingState
                class="grid place-items-center p-6"
                label="Loading acquired collections"
            />
        },
        CollectionResource::Failed(error) => html! {
            <ErrorState
                error={ErrorPresentation {
                title: "Collections unavailable".into(), message: "Try loading your acquired collections again.".into(),
                code: "profile-material-sets", details: Some(error.to_string()), recovery: ErrorRecovery::Retry,
            }}
                on_retry={retry}
                retry_icon_only={true}
            />
        },
        CollectionResource::Ready(sets) => {
            let sets = sets
                .iter()
                .filter(|set| set.kind == props.kind)
                .collect::<Vec<_>>();
            let active = sets
                .iter()
                .find(|set| selected.as_ref() == Some(&set.id))
                .copied()
                .or_else(|| sets.first().copied());
            let needle = search.trim().to_lowercase();
            let filtered = sets
                .iter()
                .copied()
                .filter(|set| {
                    needle.is_empty()
                        || set.title.to_lowercase().contains(&needle)
                        || set.description.to_lowercase().contains(&needle)
                })
                .collect::<Vec<_>>();
            let sidebar = html! {
                <div class="space-y-3">
                    <div class="flex items-center gap-1">
                        <h2 class="min-w-0 flex-1 font-semibold">{presentation.collection}</h2>
                        <IconButton
                            class={MATERIAL_ACTION_CLASSES}
                            icon={IconData::LUCIDE_SEARCH}
                            title="Find collections"
                            label="Find collections"
                            pressed={searching.to_string()}
                            on_click={toggle_search.clone()}
                        />
                        <Link<Route> to={Route::Courses} classes={MATERIAL_ACTION_CLASSES}>
                            <span class="sr-only">{"Browse Courses"}</span><Icon data={IconData::LUCIDE_BOOK_OPEN} width="18px" height="18px" />
                        </Link<Route>>
                    </div>
                    if *searching {
                        <TextField
                            class="w-full rounded-lg border border-line bg-surface px-3 py-2 text-sm"
                            maxlength="128"
                            label="Find collections"
                            placeholder="Find collections"
                            value={(*search).clone()}
                            on_input={on_search.clone()}
                        />
                    }
                    <nav
                        class="max-h-[65vh] space-y-1 overflow-y-auto overscroll-contain"
                        aria-label="Acquired sets"
                    >
                        if sets.is_empty() {
                            <p
                                class="px-3 py-2 text-sm text-muted"
                                data-acquired-sets-empty=""
                            >{"No acquired collections"}</p>
                        } else if filtered.is_empty() {
                            <p class="px-3 py-2 text-sm text-muted">{"No matching sets"}</p>
                        }
                        {for filtered.into_iter().map(|set| {
                            let chosen = active.is_some_and(|active| active.id == set.id);
                            let id = set.id.clone();
                            let on_click = on_select.reform(move |_: MouseEvent| id.clone());
                            let learned = progress.rows().and_then(|rows| rows.iter().find(|row| row.set_id == set.id)).map(|row| row.learned_items);
                            html! {
                                <CollectionListRow
                                    key={set.id.to_string()}
                                    title={set.title.clone()}
                                    detail={learned.map(|count| format!("{count}/{}", set.member_count)).unwrap_or_else(|| set.member_count.to_string())}
                                    icon={IconData::LUCIDE_LOCK}
                                    selected={chosen}
                                    on_select={on_click}
                                    tooltip="Acquired, read-only collection"
                                    data={DataAttributes::default().with("data-component", "profile-material-set").with("data-material-set", set.id.to_string())}
                                />
                            }
                        })}
                    </nav>
                </div>
            };
            let content = if let Some(set) = active {
                let on_remove = removal.request.reform({
                    let set = set.clone();
                    move |_: MouseEvent| set.clone()
                });
                let actions = html! {
                    <div class="flex shrink-0 items-center gap-1">
                        <Icon
                            data={IconData::LUCIDE_LOCK}
                            width="16px"
                            height="16px"
                        />
                        <MaterialPracticeAction set={set.clone()} />
                        <IconButton
                            class={MATERIAL_ACTION_CLASSES}
                            icon={IconData::LUCIDE_TRASH_2}
                            label="Remove acquired collection"
                            title="Remove acquired collection"
                            disabled={removal.pending}
                            on_click={on_remove}
                        />
                    </div>
                };
                html! {
                    <MemberBrowser
                        key={set.id.to_string()}
                        set={set.clone()}
                        header_actions={actions}
                    />
                }
            } else {
                html! {
                    <div
                        class="grid min-h-32 place-items-center rounded-xl border border-line bg-surface text-sm text-muted"
                    >
                        {"Select a collection"}
                    </div>
                }
            };
            html! { <CollectionWorkspace {sidebar} {content} /> }
        }
    };
    html! {
        <section
            class="space-y-3"
            data-component="profile-acquired-collections"
            data-material-kind={presentation.collection}
        >
            {content}
            {removal.dialog}
        </section>
    }
}
