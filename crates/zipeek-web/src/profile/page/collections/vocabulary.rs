use super::removal;
use super::{member_browser::MemberBrowser, resource::*};
use crate::app::*;
use crate::platform::browser::use_browser_window;
use crate::platform::performance_clock::use_performance_clock;
use gloo::events::EventListener;
use wasm_bindgen::JsCast;
use crate::courses::*;
use crate::platform::service_hooks::use_database_service;
use crate::shared::notifications::Revision;
use zipeek_plugin_web::contexts::notifications::use_notification_bus;
use crate::shared::ui::Drawer;
use crate::statistics::use_material_progress;
use crate::word_sets::*;
use web_sys::{HtmlElement, HtmlInputElement};
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;
use zipeek_core::material::*;
use zipeek_ui::{attributes::DataAttributes, button::*, feedback::LoadingState, input::TextField, layout::*};

#[derive(Clone, PartialEq, Eq)]
enum Selection {
    Custom,
    Acquired(MaterialSetId),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Filter {
    All,
    Custom,
    Acquired,
}

impl Filter {
    fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Custom => "Custom",
            Self::Acquired => "Acquired",
        }
    }
}

#[function_component(WordSetsPage)]
pub fn word_sets_page() -> Html {
    let sets = use_word_sets();
    let repository = use_material_repository();
    let personal = use_database_service();
    let bus = use_notification_bus();
    let progress = use_material_progress();
    let revision = use_reducer(Revision::default);
    let selection = use_state_eq(|| Selection::Custom);
    let detail_open = use_state_eq(|| false);
    let window = use_browser_window();
    let clock = use_performance_clock();
    let desktop = {
        let window = window.clone();
        use_state_eq(move || window.match_media("(min-width: 1024px)").ok().flatten().is_some_and(|query| query.matches()))
    };
    {
        let desktop = desktop.clone();
        let window = window.clone();
        use_effect_with((), move |_| {
            let media = window.match_media("(min-width: 1024px)").ok().flatten();
            let listener = media.as_ref().map(|media| {
                let current = media.clone();
                EventListener::new(media, "change", move |_| desktop.set(current.matches()))
            });
            move || drop(listener)
        });
    }
    let workspace = use_node_ref();
    let back_button = use_node_ref();
    let focus_requested = use_mut_ref(|| false);
    let filter = use_state_eq(|| Filter::All);
    let searching = use_state_eq(|| false);
    let search = use_state_eq(String::new);
    let creating = use_state_eq(|| false);
    let name = use_state_eq(String::new);
    let removal = removal::use_acquisition_removal();
    {
        let dispatcher = revision.dispatcher();
        use_effect_with(bus.materials.clone(), move |materials| {
            let subscription = materials.subscribe(move || dispatcher.dispatch(()));
            move || drop(subscription)
        });
    }
    let acquired = use_collection_resource(
        (repository.clone(), personal.clone(), *revision),
        |(repository, personal, _)| async move { repository.acquired_vocabulary_sets(&personal).await },
    );
    let custom = sets.available_sets().map(Vec::as_slice).unwrap_or_default();
    let owned: &[MaterialSet] = match &acquired {
        CollectionResource::Ready(rows) => rows.as_slice(),
        _ => &[],
    };

    let active = match &*selection {
        Selection::Acquired(id) if owned.iter().any(|set| &set.id == id) => {
            Some(Selection::Acquired(id.clone()))
        }
        Selection::Acquired(_) if matches!(&acquired, CollectionResource::Loading) => None,
        _ if sets.selected_set().is_some() => Some(Selection::Custom),
        _ => owned.first().map(|set| Selection::Acquired(set.id.clone())),
    };
    let show_detail = *detail_open && active.is_some();
    let mode = if *desktop {
        CollectionWorkspaceMode::Both
    } else if show_detail {
        CollectionWorkspaceMode::Content
    } else {
        CollectionWorkspaceMode::Sidebar
    };
    {
        let workspace = workspace.clone();
        let back_button = back_button.clone();
        let focus_requested = focus_requested.clone();
        let window = window.clone();
        use_effect_with(mode, move |mode| {
            let requested = focus_requested.replace(false);
            if requested {
                let target = match mode {
                    CollectionWorkspaceMode::Content => back_button.cast::<HtmlElement>(),
                    CollectionWorkspaceMode::Sidebar => workspace.cast::<HtmlElement>()
                        .and_then(|root| root.query_selector("[data-word-set-options] [aria-current='true']").ok().flatten().or_else(|| root.query_selector("[data-open-create-word-set]").ok().flatten()))
                        .and_then(|element| element.dyn_into::<HtmlElement>().ok()),
                    CollectionWorkspaceMode::Both => None,
                };
                if let Some(target) = target {
                    let _ = target.focus();
                }
            }
            let handle = (*mode != CollectionWorkspaceMode::Both).then(|| {
                StageAnimator::new(clock, workspace, window).play(StageAnimation::FadeEntrance, 0.18, None, None)
            });
            move || drop(handle)
        });
    }
    let open_detail = {
        let detail_open = detail_open.clone();
        let focus_requested = focus_requested.clone();
        let compact = !*desktop;
        Callback::from(move |()| {
            if compact {
                *focus_requested.borrow_mut() = true;
            }
            detail_open.set(true);
        })
    };
    let back = {
        let detail_open = detail_open.clone();
        let focus_requested = focus_requested.clone();
        Callback::from(move |_| {
            *focus_requested.borrow_mut() = true;
            detail_open.set(false);
        })
    };
    let action_class = classes!(MATERIAL_ACTION_CLASSES, "max-lg:size-12");
    let selected_acquired = match active.as_ref() {
        Some(Selection::Acquired(id)) => owned.iter().find(|set| &set.id == id),
        _ => None,
    };
    let needle = search.trim().to_lowercase();
    let toggle_search = {
        let searching = searching.clone();
        let search = search.clone();
        Callback::from(move |_| {
            if *searching {
                search.set(String::new());
            }
            searching.set(!*searching);
        })
    };
    let on_search = {
        let search = search.clone();
        Callback::from(move |e: InputEvent| {
            search.set(
                e.target_unchecked_into::<HtmlInputElement>()
                    .value()
                    .chars()
                    .take(128)
                    .collect(),
            )
        })
    };
    let start_create = {
        let creating = creating.clone();
        let name = name.clone();
        Callback::from(move |_| {
            name.set(String::new());
            creating.set(true);
        })
    };
    let cancel_create = {
        let creating = creating.clone();
        Callback::from(move |()| creating.set(false))
    };
    let on_name = {
        let name = name.clone();
        Callback::from(move |e: InputEvent| {
            name.set(e.target_unchecked_into::<HtmlInputElement>().value())
        })
    };
    let create = {
        let sets = sets.clone();
        let name = name.clone();
        let creating = creating.clone();
        let selection = selection.clone();
        let filter = filter.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            if !sets.busy() && !name.trim().is_empty() {
                sets.emit(WordSetsCommand::Create((*name).clone()));
                selection.set(Selection::Custom);
                filter.set(Filter::All);
                creating.set(false);
            }
        })
    };
    let retry_custom = {
        let sets = sets.clone();
        Callback::from(move |_| sets.reload())
    };
    let retry_acquired = {
        let dispatcher = revision.dispatcher();
        Callback::from(move |_| dispatcher.dispatch(()))
    };
    let sidebar = html! {
        <div
            class="space-y-3"
            data-component="word-set-panel"
        >
            <div class="flex items-center gap-1">
                <h2 class="min-w-0 flex-1 font-semibold">{"Word sets"}</h2>
                <IconButton
                    class={action_class.clone()}
                    icon={IconData::LUCIDE_SEARCH}
                    title="Find collections"
                    label="Find collections"
                    pressed={searching.to_string()}
                    on_click={toggle_search}
                />
                <Link<Route> to={Route::Courses} classes={action_class.clone()}><span class="sr-only">{"Browse Courses"}</span><Icon data={IconData::LUCIDE_BOOK_OPEN} width="18px" height="18px" /></Link<Route>>
                <IconButton
                    class={action_class.clone()}
                    icon={IconData::LUCIDE_PLUS}
                    label="Create Word Set"
                    title="New Word Set"
                    disabled={sets.busy() || sets.snapshot().is_err()}
                    on_click={start_create}
                    data={DataAttributes::default().with("data-open-create-word-set", "")}
                />
            </div>
            if *searching { <TextField class="w-full rounded-lg border border-line bg-surface px-3 py-2 text-sm" maxlength="128" label="Find collections" placeholder="Find collections" value={(*search).clone()} on_input={on_search} /> }
            <div
                class="flex flex-wrap gap-1"
                role="group"
                aria-label="Collection origin"
            >
                {for [Filter::All, Filter::Custom, Filter::Acquired].into_iter().map(|item| {
                    let selected = *filter == item;
                    let filter = filter.clone();
                    let on_select = Callback::from(move |_| filter.set(item));
                    let class = classes!("flex-1", "max-lg:min-h-12", "rounded-lg", "px-2", "py-2", "text-xs", if selected { "bg-raised" } else { "text-muted" });
                    html! {
                        <Button
                            class={class}
                            pressed={selected.to_string()}
                            on_click={on_select}
                        >
                            {html! { {item.label()} }}
                        </Button>
                    }
                })}
            </div>
            <nav
                class="space-y-1 lg:max-h-[65vh] lg:overflow-y-auto lg:overscroll-contain"
                data-word-set-options=""
                aria-label="Word sets"
            >
                if *filter != Filter::Acquired {
                    {for custom.iter().filter(|set| needle.is_empty() || set.name.to_lowercase().contains(&needle)).map(|set| {
                        let chosen = active == Some(Selection::Custom) && sets.target().as_ref() == Some(&set.id);
                        let sets = sets.clone(); let selection = selection.clone(); let id = set.id.clone();
                        let disabled = sets.busy();
                        let open_detail = open_detail.clone();
                        let on_click = Callback::from(move |_| {
                            sets.select(Some(id.clone()));
                            selection.set(Selection::Custom);
                            open_detail.emit(());
                        });
                        html! {
                            <CollectionListRow
                                key={format!("custom:{}",set.id)}
                                title={set.name.clone()}
                                detail={set.word_ids.len().to_string()}
                                icon={IconData::LUCIDE_FOLDER}
                                selected={chosen}
                                disabled={disabled}
                                on_select={on_click}
                                data={DataAttributes::default().with("data-word-set-option", set.id.to_string()).with("data-selected", chosen.to_string())}
                            />
                        }
                    })}
                    if sets.snapshot().is_err() { <div class="flex items-center gap-2 text-xs text-muted"><span class="flex-1">{"Custom sets unavailable"}</span><IconButton class={action_class.clone()} icon={IconData::LUCIDE_REFRESH_CW} label="Reload custom sets" title="Reload custom sets" on_click={retry_custom} /></div> }
                }
                if *filter != Filter::Custom {
                    {for owned.iter().filter(|set| needle.is_empty() || set.title.to_lowercase().contains(&needle)).map(|set| {
                        let chosen = active == Some(Selection::Acquired(set.id.clone()));
                        let selection = selection.clone(); let id = set.id.clone();
                        let open_detail = open_detail.clone();
                        let on_click = Callback::from(move |_| {
                            selection.set(Selection::Acquired(id.clone()));
                            open_detail.emit(());
                        });
                        let learned = progress.rows().and_then(|rows| rows.iter().find(|row| row.set_id == set.id)).map(|row| row.learned_items);
                        html! {
                            <CollectionListRow
                                key={format!("acquired:{}",set.id)}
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
                    {match &acquired {
                        CollectionResource::Loading => html! {
                            <LoadingState
                                label="Loading acquired sets"
                                class="py-2"
                            />
                        },
                        CollectionResource::Failed(error) => { log::warn!("Could not load acquired vocabulary: {error}"); html! {
                            <div class="flex items-center gap-2 text-xs text-muted">
                                <span class="flex-1">
                                    {"Acquired sets unavailable"}
                                </span>
                                <IconButton
                                    class={action_class.clone()}
                                    icon={IconData::LUCIDE_REFRESH_CW}
                                    label="Reload acquired sets"
                                    title="Reload acquired sets"
                                    on_click={retry_acquired}
                                />
                            </div>
                        } },
                        CollectionResource::Ready(_) => Html::default(),
                    }}
                }
                if !custom.iter().any(|set| *filter != Filter::Acquired && (needle.is_empty() || set.name.to_lowercase().contains(&needle))) && !owned.iter().any(|set| *filter != Filter::Custom && (needle.is_empty() || set.title.to_lowercase().contains(&needle))) && sets.snapshot().is_ok() && matches!(&acquired, CollectionResource::Ready(_)) {
                    <p class="px-3 py-2 text-sm text-muted">{"No matching sets"}</p>
                }
            </nav>
            if let Some(WordSetsFeedback::Error(message)) = sets.feedback() { <p role="alert" class="text-xs text-danger">{message}</p> }
        </div>
    };
    let content = match active {
        Some(Selection::Custom) => html! { <CustomSetContent key={sets.target().as_ref().map(ToString::to_string).unwrap_or_default()} /> },
        Some(Selection::Acquired(_)) => selected_acquired.map(|set| {
            let on_remove = removal.request.reform({ let set = set.clone(); move |_: MouseEvent| set.clone() });
            let actions = html! {
                <div class="flex shrink-0 items-center gap-1">
                    <Icon
                        data={IconData::LUCIDE_LOCK}
                        width="16px"
                        height="16px"
                    />
                    <MaterialPracticeAction set={set.clone()} />
                    <IconButton
                        class={action_class.clone()}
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
        }).unwrap_or_default(),
        None => html! {
            <div
                class="grid min-h-32 place-items-center rounded-xl border border-line bg-surface text-sm text-muted"
            >
                {"Select a collection"}
            </div>
        },
    };
    let content = html! {
        <div class="min-w-0 space-y-2">
            if mode == CollectionWorkspaceMode::Content {
                <Button
                    node_ref={back_button}
                    class="inline-flex min-h-12 items-center gap-2 rounded-lg px-3 text-sm font-medium text-accent hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                    label="Back to word sets"
                    on_click={back}
                    data={DataAttributes::default().with("data-word-set-back", "")}
                >
                    <Icon
                        data={IconData::LUCIDE_ARROW_LEFT}
                        width="18px"
                        height="18px"
                    />
                    {"Word sets"}
                </Button>
            }
            {content}
        </div>
    };
    html! {
        <section
            data-component="word-sets-page"
            class="min-w-0"
        >
            <div
                ref={workspace}
                data-stage-motion="fade"
                class="min-w-0"
            >
                <CollectionWorkspace
                    {sidebar}
                    {content}
                    {mode}
                />
            </div>
            if *creating {
                <Drawer
                    title="New Word Set"
                    on_close={cancel_create}
                >
                    <form
                        class="flex items-center gap-2"
                        onsubmit={create}
                    >
                        <TextField
                            class="min-h-10 min-w-0 flex-1 rounded-lg border border-line bg-surface px-3"
                            label="Word Set name"
                            maxlength="64"
                            value={(*name).clone()}
                            on_input={on_name}
                            placeholder="My vocabulary"
                            data={DataAttributes::default().with("data-new-word-set", "")}
                        />
                        <Button
                            kind={ButtonKind::Submit}
                            class={action_class.clone()}
                            label="Create Word Set"
                            title="Create Word Set"
                            disabled={sets.busy() || name.trim().is_empty()}
                            data={DataAttributes::default().with("data-create-word-set", "")}
                        ><Icon data={IconData::LUCIDE_CHECK} width="18px" height="18px" /></Button>
                    </form>
                </Drawer>
            }
            {removal.dialog}

        </section>
    }
}
