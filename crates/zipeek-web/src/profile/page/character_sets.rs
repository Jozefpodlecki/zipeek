use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;

use crate::hanzi::character_review::CharacterReview;
use crate::app::routing::Route;
use crate::character_sets::repository as character_sets;
use crate::character_sets::repository::CharacterStudySet;
use crate::character_sets::repository::StudyKind;

#[function_component(ProfileCharacterSets)]
pub(super) fn profile_character_sets() -> Html {
    let saved = character_sets::use_character_study_sets();
    let reviewing = use_state(|| None::<String>);
    let on_review = {
        let reviewing = reviewing.clone();
        Callback::from(move |id: String| reviewing.set(Some(id)))
    };
    let on_close_review = {
        let reviewing = reviewing.clone();
        Callback::from(move |_: MouseEvent| reviewing.set(None))
    };

    html! {
        <section data-component="profile-character-sets" class="space-y-4">
            {match saved.as_ref() {
                None => html! {<p role="status">{"Loading study sets..."}</p>},
                Some(Err(message)) => html! {
                    <div role="alert" class="rounded-xl border border-line bg-surface p-4 text-sm text-ink">
                        {message}
                    </div>
                },
                Some(Ok(sets)) if sets.is_empty() => html! {
                    <div data-character-sets-empty="" class="flex flex-col items-start gap-3 rounded-2xl border border-line bg-surface p-6">
                        <Icon data={IconData::LUCIDE_BOOK_OPEN} width="24px" height="24px" />
                        <h2 class="text-lg font-semibold text-ink">{"No character sets acquired"}</h2>
                        <p class="text-sm text-muted">{"Acquire character or radical collections from Courses to review them here."}</p>
                        <Link<Route> to={Route::CharactersCourse} classes="rounded-lg border border-line px-3 py-2 text-sm font-semibold text-ink hover:bg-raised">
                            {"Browse Characters & Radicals"}
                        </Link<Route>>
                    </div>
                },
                Some(Ok(sets)) => {
                    let active = reviewing.as_ref().as_ref()
                        .and_then(|id| sets.iter().find(|set| set.id.as_str() == id.as_str()))
                        .cloned();
                    html! {
                        <>
                            <div class="flex flex-wrap items-center justify-between gap-3">
                                <div class="flex items-center gap-3">
                                    <Icon data={IconData::LUCIDE_BOOK_OPEN} width="20px" height="20px" />
                                    <h2 class="text-lg font-semibold text-ink">{"Your character sets"}</h2>
                                    <span data-character-set-count={sets.len().to_string()} class="rounded-full border border-line px-2 py-0.5 text-xs tabular-nums text-muted">{sets.len()}</span>
                                </div>
                                <Link<Route> to={Route::CharactersCourse} classes="text-sm font-semibold text-accent hover:underline">
                                    {"Browse collections"}
                                </Link<Route>>
                            </div>
                            <div class="grid gap-4 xl:grid-cols-2">
                                <SetGroup kind={StudyKind::Character} sets={sets.clone()} on_review={on_review.clone()} selected={(*reviewing).clone()} />
                                <SetGroup kind={StudyKind::Radical} sets={sets.clone()} on_review={on_review.clone()} selected={(*reviewing).clone()} />
                            </div>
                            if let Some(set) = active {
                                <div class="rounded-2xl border border-line bg-surface p-4" data-profile-character-review="">
                                    <CharacterReview key={set.id.clone()} set={set.clone()} on_close={on_close_review.clone()} />
                                </div>
                            }
                        </>
                    }
                }
            }}
        </section>
    }
}

#[derive(Properties, PartialEq)]
struct SetGroupProps {
    kind: StudyKind,
    sets: Vec<CharacterStudySet>,
    on_review: Callback<String>,
    selected: Option<String>,
}

#[function_component(SetGroup)]
fn set_group(props: &SetGroupProps) -> Html {
    let is_character = props.kind == StudyKind::Character;
    let title = if is_character { "Characters" } else { "Radicals" };
    let sets: Vec<&CharacterStudySet> = props.sets.iter()
        .filter(|set| set.kind == props.kind)
        .collect();
    html! {
        <section data-character-set-kind={if is_character {"character"} else {"radical"}} class="min-w-0 rounded-2xl border border-line bg-surface p-4">
            <div class="mb-3 flex items-center justify-between gap-2">
                <h3 class="font-semibold text-ink">{title}</h3>
                <span class="text-xs tabular-nums text-muted">{format!("{} sets", sets.len())}</span>
            </div>
            if sets.is_empty() {
                <p class="text-sm text-muted">{"No acquired sets in this category."}</p>
            } else {
                <div class="space-y-2">
                    {for sets.into_iter().map(|set| {
                        let id = set.id.clone();
                        let on_review = props.on_review.clone();
                        let onclick = Callback::from(move |_: MouseEvent| on_review.emit(id.clone()));
                        let is_selected = props.selected.as_deref() == Some(set.id.as_str());
                        html! {
                            <button
                                key={set.id.clone()}
                                type="button"
                                data-profile-study-set={set.id.clone()}
                                aria-pressed={is_selected.to_string()}
                                {onclick}
                                class="flex min-h-12 w-full items-center justify-between gap-3 rounded-xl border border-line px-3 py-2 text-left hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                            >
                                <span class="min-w-0 truncate text-sm font-medium text-ink">{&set.title}</span>
                                <span class="shrink-0 text-xs tabular-nums text-muted">{format!("{} items", set.items.len())}</span>
                            </button>
                        }
                    })}
                </div>
            }
        </section>
    }
}


