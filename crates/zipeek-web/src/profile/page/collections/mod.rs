use zipeek_ui::input::{FieldStyle, TextField, TextFieldKind};
use zipeek_ui::typography::Typography;
use zipeek_ui::feedback::LoadingState;
mod member_browser;
mod member_row;
mod resource;
mod review;
mod set_card;

use crate::app::Route;
use crate::courses::{MaterialPresentation, use_material_repository};
use crate::platform::service_hooks::use_database_service;
use crate::shared::notifications::{Revision, use_notification_bus};
use crate::shared::ui::{ErrorPresentation, ErrorRecovery, ErrorState};
use crate::statistics::use_material_progress;
use member_browser::MemberBrowser;
use resource::{CollectionResource, use_collection_resource};
use set_card::AcquiredSetCard;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::Link;
use zipeek_core::material::{AcquisitionKind, MaterialSetId};

#[derive(Properties, PartialEq)]
pub struct AcquiredCollectionsProps {
    pub kind: AcquisitionKind,
}

#[function_component(AcquiredCollections)]
pub fn acquired_collections(props: &AcquiredCollectionsProps) -> Html {
    let repository = use_material_repository();
    let personal = use_database_service();
    let progress = use_material_progress();
    let notifications = use_notification_bus();
    let revision = use_reducer(Revision::default);
    let selected = use_state_eq(|| None::<MaterialSetId>);
    let search = use_state_eq(String::new);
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
            selected.set((selected.as_ref() != Some(&id)).then_some(id));
        })
    };
    let on_search = {
        let search = search.clone();
        Callback::from(move |event: InputEvent| {
            search.set(event.target_unchecked_into::<HtmlInputElement>().value());
        })
    };
    let content = match collections {
        CollectionResource::Loading => html! {
            <LoadingState class="grid place-items-center p-6" label="Loading acquired collections" />
        },
        CollectionResource::Failed(error) => html! {
            <ErrorState error={ErrorPresentation {
                title: "Collections unavailable".into(), message: "Try loading your acquired collections again.".into(),
                code: "profile-material-sets", details: Some(error.to_string()), recovery: ErrorRecovery::Retry,
            }} on_retry={retry} retry_icon_only={true} />
        },
        CollectionResource::Ready(sets) => {
            let sets = sets.iter().filter(|set| set.kind == props.kind).collect::<Vec<_>>();
            let active = sets.iter().find(|set| selected.as_ref() == Some(&set.id)).copied();
            let needle = search.trim().to_lowercase();
            let filtered = sets.iter().copied().filter(|set| {
                needle.is_empty() || set.title.to_lowercase().contains(&needle)
                    || set.description.to_lowercase().contains(&needle)
            }).collect::<Vec<_>>();
            if sets.is_empty() {
                html! {
                    <div class="flex items-center gap-3 rounded-xl border border-line bg-surface p-4 text-sm text-muted" data-acquired-sets-empty="">
                        <Icon data={presentation.icon} width="24px" height="24px" />
                        <span>{format!("No acquired {}", presentation.collection)}</span>
                        <Link<Route> to={Route::Courses} classes="ml-auto text-accent hover:underline">{"Browse Courses"}</Link<Route>>
                    </div>
                }
            } else {
                html! {
                    <div class="space-y-3">
                        <div class="flex flex-wrap items-center gap-3">
                            <label class="flex min-w-0 flex-1 items-center gap-2 rounded-lg border border-line bg-surface px-3">
                                <Icon data={IconData::LUCIDE_SEARCH} width="17px" height="17px" />
                                <span class="sr-only">{"Search collections"}</span>
                                <TextField
                                    maxlength="128"
                                    style={FieldStyle::SearchInline}
                                    placeholder="Search collections"
                                    value={(*search).clone()}
                                    on_input={on_search}
                                    kind={TextFieldKind::Search}
                                />
                            </label>
                            <span class="text-xs text-muted tabular-nums">{format!("{} / {} sets", filtered.len(), sets.len())}</span>
                            <Link<Route> to={Route::Courses} classes="text-sm text-accent hover:underline">{"Browse Courses"}</Link<Route>>
                        </div>
                        <div class="grid items-start gap-4 lg:grid-cols-[minmax(16rem,22rem)_minmax(0,1fr)]">
                            <div class="max-h-[65vh] space-y-2 overflow-y-auto overscroll-contain" aria-label="Acquired sets">
                                if filtered.is_empty() {
                                    <p class="py-4 text-sm text-muted">{"No matching sets"}</p>
                                }
                                {for filtered.into_iter().map(|set| html! {
                                    <AcquiredSetCard key={set.id.to_string()} set={set.clone()}
                                        progress={progress.rows().and_then(|rows| rows.iter().find(|row| row.set_id == set.id)).cloned()}
                                        selected={selected.as_ref() == Some(&set.id)} on_select={on_select.clone()} />
                                })}
                            </div>
                            if let Some(set) = active {
                                <MemberBrowser key={set.id.to_string()} set={set.clone()} />
                            } else {
                                <div class="grid min-h-32 place-items-center rounded-xl border border-line bg-surface text-sm text-muted">{"Select a collection"}</div>
                            }
                        </div>
                    </div>
                }
            }
        }
    };
    html! {
        <section class="space-y-3" data-component="profile-acquired-collections" data-material-kind={presentation.collection}>
            if props.kind == AcquisitionKind::Vocabulary {
                <h2 class={Typography::SectionTitle.class()}>{"Acquired word sets"}</h2>
            }
            {content}
        </section>
    }
}
