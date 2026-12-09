use super::{member_row::MemberRow, resource::{CollectionResource, use_collection_resource}, review::CollectionReview};
use crate::courses::{MATERIAL_ACTION_CLASSES, use_material_repository};
use crate::platform::database::queries::DbError;
use crate::shared::notifications::Revision;
use crate::shared::ui::{ErrorPresentation, ErrorRecovery, ErrorState, Spinner};
use std::rc::Rc;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_core::material::{AcquisitionKind, MaterialSet};

const PAGE_SIZE: u32 = 24;

#[derive(Clone, Default, PartialEq, Eq)]
struct MemberQuery {
    search: String,
    page: u32,
    revision: Revision,
}

enum QueryAction {
    Search(String),
    Page(u32),
    Retry,
}

impl Reducible for MemberQuery {
    type Action = QueryAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            QueryAction::Search(search) => {
                next.search = search;
                next.page = 0;
            }
            QueryAction::Page(page) => next.page = page,
            QueryAction::Retry => next.revision.0 = next.revision.0.wrapping_add(1),
        }
        if next == *self { self } else { Rc::new(next) }
    }
}

#[derive(Properties, PartialEq)]
pub struct MemberBrowserProps {
    pub set: MaterialSet,
}

#[function_component(MemberBrowser)]
pub fn member_browser(props: &MemberBrowserProps) -> Html {
    let repository = use_material_repository();
    let query = use_reducer_eq(MemberQuery::default);
    let search = use_state_eq(String::new);
    let reviewing = use_state_eq(|| false);
    let on_search = {
        let search = search.clone();
        Callback::from(move |event: InputEvent| search.set(event.target_unchecked_into::<HtmlInputElement>().value()))
    };
    let submit_search = {
        let query = query.clone();
        let search = search.clone();
        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();
            query.dispatch(QueryAction::Search(search.trim().to_owned()));
        })
    };
    let resource = use_collection_resource(
        (repository, props.set.clone(), (*query).clone()),
        |(repository, set, query)| async move {
            let offset = query.page.checked_mul(PAGE_SIZE)
                .ok_or_else(|| DbError::InvalidRequest("Material page out of bounds".into()))?;
            let mut rows = repository.search_material_previews(&set.id, &query.search, offset, PAGE_SIZE + 1).await?;
            if rows.iter().any(|row| row.membership.kind != set.kind) {
                return Err(DbError::Decode("Unexpected material kind in collection".into()));
            }
            let has_next = rows.len() > PAGE_SIZE as usize;
            rows.truncate(PAGE_SIZE as usize);
            Ok::<_, DbError>((rows, has_next))
        },
    );
    let retry = {
        let query = query.clone();
        Callback::from(move |_: MouseEvent| query.dispatch(QueryAction::Retry))
    };
    let previous = {
        let query = query.clone();
        Callback::from(move |_: MouseEvent| query.dispatch(QueryAction::Page(query.page.saturating_sub(1))))
    };
    let next = {
        let query = query.clone();
        Callback::from(move |_: MouseEvent| query.dispatch(QueryAction::Page(query.page.saturating_add(1))))
    };
    let toggle_review = {
        let reviewing = reviewing.clone();
        Callback::from(move |_: MouseEvent| reviewing.set(!*reviewing))
    };
    let can_review = matches!(props.set.kind, AcquisitionKind::Character | AcquisitionKind::Radical);
    let has_next = matches!(&resource, CollectionResource::Ready(rows) if rows.1);
    let pending = matches!(&resource, CollectionResource::Loading);
    html! {
        <section class="min-w-0 space-y-4 rounded-xl border border-line bg-surface p-4" data-component="profile-material-members" data-material-set={props.set.id.to_string()}>
            <div class="flex items-start justify-between gap-2">
                <div class="min-w-0 space-y-1">
                    <h2 class="font-semibold wrap-break-word">{&props.set.title}</h2>
                    if !props.set.description.is_empty() {
                        <p class="text-sm text-muted">{&props.set.description}</p>
                    }
                </div>
                if can_review {
                    <button type="button" title={if *reviewing { "Close review" } else { "Review flashcards" }}
                        aria-label={if *reviewing { "Close review" } else { "Review flashcards" }} aria-pressed={reviewing.to_string()}
                        onclick={toggle_review.clone()} class={MATERIAL_ACTION_CLASSES}>
                        <Icon data={if *reviewing { IconData::LUCIDE_X } else { IconData::LUCIDE_BOOK_OPEN }} width="18px" height="18px" />
                    </button>
                }
            </div>
            if *reviewing && can_review {
                <CollectionReview set={props.set.clone()} on_close={toggle_review} />
            } else {
                <form class="flex items-center gap-2 rounded-lg border border-line px-3" onsubmit={submit_search}>
                    <input type="search" maxlength="128" aria-label="Search collection members" placeholder="Search members"
                        class="min-h-11 min-w-0 flex-1 bg-transparent text-sm outline-none" value={(*search).clone()} oninput={on_search} />
                    <button type="submit" class={MATERIAL_ACTION_CLASSES} title="Search members" aria-label="Search members">
                        <Icon data={IconData::LUCIDE_SEARCH} width="18px" height="18px" />
                    </button>
                </form>
                {match resource {
                    CollectionResource::Loading => html! {
                        <div class="grid place-items-center p-6" role="status" aria-label="Loading collection members"><Spinner /></div>
                    },
                    CollectionResource::Failed(error) => html! {
                        <ErrorState error={ErrorPresentation {
                            title: "Collection unavailable".into(), message: "Try loading the members again.".into(),
                            code: "profile-material-members", details: Some(error.to_string()), recovery: ErrorRecovery::Retry,
                        }} on_retry={retry} retry_icon_only={true} />
                    },
                    CollectionResource::Ready(rows) if rows.0.is_empty() => html! {
                        <p class="py-4 text-sm text-muted">{"No matching members"}</p>
                    },
                    CollectionResource::Ready(rows) => html! {
                        <ul class="divide-y divide-line">
                            {for rows.0.iter().map(|row| html! {
                                <MemberRow key={row.membership.position} row={row.clone()} />
                            })}
                        </ul>
                    },
                }}
                if query.page > 0 || has_next {
                    <nav aria-label="Collection member pages" class="flex items-center justify-center gap-3 border-t border-line pt-3">
                        <button type="button" class={MATERIAL_ACTION_CLASSES} disabled={pending || query.page == 0}
                            title="Previous page" aria-label="Previous member page" onclick={previous}>
                            <Icon data={IconData::LUCIDE_CHEVRON_LEFT} width="18px" height="18px" />
                        </button>
                        <span aria-live="polite" class="text-sm tabular-nums text-muted">{format!("Page {}", query.page + 1)}</span>
                        <button type="button" class={MATERIAL_ACTION_CLASSES} disabled={pending || !has_next}
                            title="Next page" aria-label="Next member page" onclick={next}>
                            <Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="18px" height="18px" />
                        </button>
                    </nav>
                }
            }
        </section>
    }
}
