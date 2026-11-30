use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::Link;

use crate::{
    route::Route,
    services::practice_session_store::{
        ExerciseReadiness, PracticeSession, PracticeSessionError,
    },
};

use super::super::creature_progress::CreatureProgress;
use super::{frame::ExerciseFrame, transition::ExerciseTransition};

pub(super) fn render_session_layout(
    snapshot: &Option<Result<PracticeSession, PracticeSessionError>>,
    progress: Option<(usize, usize, bool)>,
    content: Html,
    on_finish_endless: Callback<MouseEvent>,
) -> Html {
    let layout_classes = "flex w-full flex-col items-center gap-2 sm:gap-3";
    let content_classes = "w-full min-w-0";
    let transition_step = match snapshot {
        Some(Ok(saved)) if !saved.is_completed() => saved
            .current_step()
            .map(|step| step.id.clone())
            .unwrap_or_else(|| "completed".to_owned()),
        Some(Ok(_)) => "completed".to_owned(),
        Some(Err(_)) => "unavailable".to_owned(),
        None => "restoring".to_owned(),
    };
    let preparing_next_step = matches!(
        snapshot,
        Some(Ok(saved)) if saved.current_step().is_some_and(|step| {
            matches!(
                &step.readiness,
                ExerciseReadiness::NeedsGeneration
                    | ExerciseReadiness::Queued
                    | ExerciseReadiness::Generating
            )
        })
    );
    let lifecycle_state = match snapshot {
        None => "restoring",
        Some(Err(_)) => "unavailable",
        Some(Ok(saved)) if saved.is_completed() => "completed",
        Some(Ok(saved)) if saved.current_step().is_some_and(|step| {
            matches!(&step.readiness, ExerciseReadiness::Queued | ExerciseReadiness::Generating)
        }) => "preparing",
        Some(Ok(_)) => "active",
    };
    html! {
        <main
            data-component="local-practice-session-page"
            data-state={lifecycle_state}
            class="mx-auto flex min-h-dvh w-full max-w-4xl flex-col justify-start px-3 pb-4 pt-[clamp(4rem,12vh,8rem)] sm:px-5 sm:pb-6"
        >
            <div class="mb-1 flex min-h-11 w-full items-center justify-center" data-practice-session-toolbar="">
                {if let Some((completed, total, endless)) = progress {
                    html! { <CreatureProgress {completed} {total} {endless} /> }
                } else { Html::default() }}
            </div>
            <div class={layout_classes} data-practice-progress-layout="top">
                <div class={content_classes}>
                    <div class="practice-round mx-auto w-full max-w-4xl" data-practice-exercise-workspace="">
                        {if !matches!(snapshot, Some(Ok(saved)) if saved.is_completed()) {
                            html! {
                                <div class="mb-2 flex min-h-10 items-center justify-start" data-practice-leave="">
                                    <Link<Route>
                                        to={Route::PracticeSetup}
                                        classes="inline-flex size-10 items-center justify-center rounded-lg border border-line bg-surface text-ink transition-colors hover:border-brand-action hover:bg-accent-soft focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
                                    >
                                        <Icon data={IconData::LUCIDE_X} width="19" height="19" />
                                        <span class="sr-only">{"Leave session"}</span>
                                    </Link<Route>>
                                </div>
                            }
                        } else {
                            Html::default()
                        }}
                        <ExerciseTransition step_id={transition_step} hold={preparing_next_step}>
                            {if let Some(Ok(saved)) = snapshot {
                                if saved.is_completed() {
                                    content.clone()
                                } else {
                                    html! {
                                        <ExerciseFrame
                                            position={saved.current + 1}
                                            total={saved.steps.len()}
                                            endless={saved.session_mode.is_endless()}
                                            on_finish_endless={if saved.session_mode.is_endless() && saved.current > 0 { Some(on_finish_endless.clone()) } else { None }}
                                        >
                                            {content.clone()}
                                        </ExerciseFrame>
                                    }
                                }
                            } else {
                                content.clone()
                            }}
                        </ExerciseTransition>
                    </div>
                </div>
            </div>
        </main>
    }
}
