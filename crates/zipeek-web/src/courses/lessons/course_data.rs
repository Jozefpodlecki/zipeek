use super::catalog::PINYIN_LESSON_IDS;
use crate::courses::{CourseRepository, PinyinLesson};
use crate::platform::database::context::DatabaseStatus;
use crate::platform::database::hooks::use_database_status;
use crate::platform::database::hooks::use_dictionary;
use crate::shared::ui::{ErrorPresentation, ErrorRecovery, ErrorState};
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

#[hook]
pub fn use_pinyin_lessons() -> Option<Result<Rc<Vec<PinyinLesson>>, String>> {
    let dictionary = use_dictionary();
    let status = use_database_status();
    let state = use_state_eq(|| None::<Result<Rc<Vec<PinyinLesson>>, String>>);
    {
        let state = state.clone();
        use_effect_with((dictionary, status), move |(dictionary, status)| {
            let active = Rc::new(Cell::new(true));
            state.set(None);
            match status {
                DatabaseStatus::Ready(_) => {
                    let database = dictionary.database();
                    let pending = active.clone();
                    spawn_local(async move {
                        let result = match database {
                            Ok(database) => CourseRepository::new(&database).pinyin_lessons().await.map_err(|error| error.to_string()),
                            Err(error) => Err(error.to_string()),
                        }.and_then(|lessons| {
                            if lessons.iter().map(|lesson| lesson.slug.as_str()).eq(PINYIN_LESSON_IDS) {
                                Ok(Rc::new(lessons))
                            } else {
                                Err("Unexpected Pinyin lesson identities; regenerate the dictionary".into())
                            }
                        });
                        if pending.get() {
                            state.set(Some(result));
                        }
                    });
                }
                DatabaseStatus::Failed(message) => state.set(Some(Err(message.to_string()))),
                DatabaseStatus::Loading => {}
            }
            move || active.set(false)
        });
    }
    (*state).clone()
}

pub fn pinyin_loading() -> Html {
    html! { <section role="status" class="rounded-xl border border-line bg-surface p-4">{"Loading Pinyin course…"}</section> }
}

pub fn pinyin_load_error(message: &str) -> Html {
    let error = ErrorPresentation {
        title: "Pinyin course unavailable".into(),
        message: "The course could not be loaded. Open diagnostics to check the dictionary.".into(),
        code: "PINYIN_COURSE_LOAD",
        details: Some(message.to_owned()),
        recovery: ErrorRecovery::Diagnostics,
    };
    html! {
        <section class="rounded-xl border border-line bg-surface">
            <ErrorState {error} />
        </section>
    }
}
