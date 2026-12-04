use crate::shared::ui::InlineError;
use std::{cell::Cell, rc::Rc};

use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_db::learning::queries::LearningQuery;
use zipeek_pedagogy::learning::LearningItem;

use crate::platform::service_hooks::use_database_service;
use crate::statistics::{LearningHistoryError, LearningHistoryRepository};

#[derive(Clone, PartialEq, Deserialize)]
struct CourseProgress {
    total: usize,
    encountered: usize,
    practised: usize,
    recognized: usize,
}

#[derive(Properties, PartialEq)]
pub struct CourseLearningProgressProps {
    pub members: Vec<LearningItem>,
}

#[function_component(CourseLearningProgress)]
pub fn course_learning_progress(props: &CourseLearningProgressProps) -> Html {
    let database = use_database_service();
    let progress = use_state(|| None::<Result<CourseProgress, String>>);
    let revision = use_state(|| 0_u64);

    {
        let progress = progress.clone();
        use_effect_with((props.members.clone(), *revision), move |(members, _)| {
            let alive = Rc::new(Cell::new(true));
            let active = alive.clone();
            let members = members.clone();
            progress.set(None);

            spawn_local(async move {
                let result = LearningHistoryRepository::new(database)
                    .query_rows::<CourseProgress>(LearningQuery::Membership { items: members })
                    .await
                    .and_then(|rows| {
                        rows.into_iter()
                            .next()
                            .ok_or(LearningHistoryError::EmptyPage)
                    })
                    .map_err(|error| error.to_string());

                if active.get() {
                    progress.set(Some(result));
                }
            });

            move || alive.set(false)
        });
    }

    let on_retry = {
        let revision = revision.clone();
        Callback::from(move |_: MouseEvent| revision.set((*revision).wrapping_add(1)))
    };
    let content = match &*progress {
        None => html! { <span role="status">{"Loading course evidence..."}</span> },
        Some(Err(error)) => html! {
            <InlineError
                message="Course progress is unavailable."
                code="COURSE_PROGRESS"
                details={error.clone()}
                on_retry={Some(on_retry)}
            />
        },
        Some(Ok(progress)) => html! { <ProgressSummary progress={progress.clone()} /> },
    };

    html! {
        <div class="rounded-lg border border-line bg-raised p-3 text-xs text-muted"
            data-course-learning-progress="">
            {content}
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct ProgressSummaryProps {
    progress: CourseProgress,
}

#[function_component(ProgressSummary)]
fn progress_summary(props: &ProgressSummaryProps) -> Html {
    let progress = &props.progress;
    let summary = format!(
        "{} members: {} encountered, {} practised, {} recognized",
        progress.total, progress.encountered, progress.practised, progress.recognized,
    );

    html! {
        <>
            <p>{summary}</p>
            <p class="mt-1">{"Acquisition and learning evidence are separate."}</p>
        </>
    }
}
