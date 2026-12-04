use yew::prelude::*;

use crate::practice::session_store::ExerciseReadiness;
use crate::practice::session_store::PracticeSession;
use crate::practice::session_store::PracticeSessionError;

use super::super::creature_progress::CreatureProgress;
use super::{
    ambient::PracticeAmbientVocabulary, frame::ExerciseFrame, transition::ExerciseTransition,
};

pub fn render_session_layout(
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
    let lifecycle_state = match snapshot {
        None => "restoring",
        Some(Err(_)) => "unavailable",
        Some(Ok(saved)) if saved.is_completed() => "completed",
        Some(Ok(saved))
            if saved.current_step().is_some_and(|step| {
                matches!(
                    &step.readiness,
                    ExerciseReadiness::NeedsGeneration
                        | ExerciseReadiness::Queued
                        | ExerciseReadiness::Generating
                )
            }) =>
        {
            "preparing"
        }
        Some(Ok(_)) => "active",
    };
    html! {
        <div class="relative isolate w-full">
            {if let Some(Ok(saved)) = snapshot {
                if !saved.is_completed() { html! { <PracticeAmbientVocabulary vocabulary={saved.vocabulary.clone().into_iter().collect::<std::collections::HashMap<_, _>>()} /> } } else { Html::default() }
            } else { Html::default() }}
        <main
            data-component="local-practice-session-page"
            data-state={lifecycle_state}
            class="relative mx-auto flex min-h-dvh w-full max-w-4xl flex-col justify-center px-3 py-4 sm:px-5 sm:py-6"
        >
            <div class="mb-1 flex min-h-24 w-full items-center justify-center" data-practice-session-toolbar="">
                {if let Some((completed, total, endless)) = progress {
                    html! { <CreatureProgress {completed} {total} {endless} /> }
                } else { Html::default() }}
            </div>
            <div class={layout_classes} data-practice-progress-layout="top">
                <div class={content_classes}>
                    <div class="practice-round mx-auto w-full max-w-4xl" data-practice-exercise-workspace="">
                        <ExerciseTransition step_id={transition_step}>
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
        </div>
    }
}
