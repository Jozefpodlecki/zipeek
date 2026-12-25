use crate::app::use_query_params;
use crate::platform::ai::use_ai_runtime;
use crate::platform::service_hooks::use_native_image;
use zipeek_plugin_web::practice::repository::use_practice_repository;
use crate::settings::use_preferences_service;
use zipeek_ui::typography::Typography;
mod answer_choices;
mod generation;
mod generation_status;
mod image_review;
mod mode_selector;
mod page_actions;
mod question_panel;
mod scene;
mod source;
mod state;

use std::{cell::Cell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_exercises::image_questions::ImageQuestionMode;

use crate::shared::randomness::random_seed;
use generation_status::GenerationStatus;
use mode_selector::ModeSelector;
use page_actions::PageActions;
use scene::ImageScene;
use source::ImageSource;
use state::{Action, ImageVocabularyState};

#[function_component(ImageVocabularyPage)]
pub fn image_vocabulary_page() -> Html {
    let practice = use_practice_repository();
    let cap_ai = use_ai_runtime();
    let cap_native_image = use_native_image();
    let cap_preferences = use_preferences_service();
    let image_server = cap_preferences.image_server_url();
    let image = cap_native_image.clone();
    let ai_service = cap_ai.clone();
    let params = use_query_params();
    let source = ImageSource::from_query(&params);
    let retry_number = use_state(|| 0u32);
    let session = use_reducer(ImageVocabularyState::default);
    let active = use_mut_ref(|| 0u64);

    {
        let practice = practice.clone();
        let image_server = image_server.clone();
        let image = image.clone();
        let ai_service = ai_service.clone();
        let session = session.clone();
        let active = active.clone();
        use_effect_with(
            (source, session.mode, *retry_number),
            move |(source, mode, _)| {
                let alive = Rc::new(Cell::new(true));
                let pending = alive.clone();
                let ticket = {
                    let mut current = active.borrow_mut();
                    *current = current.wrapping_add(1);
                    *current
                };
                session.dispatch(Action::Start);
                let source = source.clone();
                let mode = *mode;
                let generation_active = active.clone();
                let generation_session = session.clone();
                spawn_local(async move {
                    let result = async {
                        let seed=random_seed()?;
                        let words = source.load(&practice,seed).await?;
                        if !pending.get() || *generation_active.borrow() != ticket {
                            return Err("Generation superseded".to_owned());
                        }
                        generation::generate(
                            &words,
                            seed,
                            mode,
                            &image_server,
                            &image,
                            &ai_service,
                            |name, received| {
                                if pending.get() && *generation_active.borrow() == ticket {
                                    generation_session.dispatch(Action::Progress(
                                        if received == 0 {
                                            name.to_owned()
                                        } else {
                                            format!("{name} · {received} characters received")
                                        },
                                    ));
                                }
                            },
                        )
                        .await
                    }
                    .await;
                    if !pending.get() || *generation_active.borrow() != ticket {
                        return;
                    }
                    match result {
                        Ok(generated) => session.dispatch(Action::Generated(generated)),
                        Err(message) => session.dispatch(Action::Failed(message)),
                    }
                });
                move || {
                    alive.set(false);
                    let mut current = active.borrow_mut();
                    if *current == ticket {
                        *current = current.wrapping_add(1);
                    }
                }
            },
        );
    }

    let change_mode = {
        let session = session.clone();
        let active = active.clone();
        Callback::from(move |next: ImageQuestionMode| {
            if session.mode != next {
                let mut ticket = active.borrow_mut();
                *ticket = ticket.wrapping_add(1);
                session.dispatch(Action::ChooseMode(next));
            }
        })
    };
    let regenerate = {
        let retry_number = retry_number.clone();
        let active = active.clone();
        Callback::from(move |_| {
            let mut current = active.borrow_mut();
            *current = current.wrapping_add(1);
            retry_number.set(retry_number.wrapping_add(1));
        })
    };
    let approve = {
        let session = session.clone();
        Callback::from(move |_| session.dispatch(Action::Approve))
    };
    let on_image_load = {
        let session = session.clone();
        Callback::from(move |_: Event| session.dispatch(Action::ImageLoaded))
    };
    let on_image_error = {
        let session = session.clone();
        Callback::from(move |_: Event| session.dispatch(Action::ImageFailed))
    };
    let toggle = {
        let session = session.clone();
        Callback::from(move |id: i32| session.dispatch(Action::Toggle(id)))
    };
    let check = {
        let session = session.clone();
        Callback::from(move |_| session.dispatch(Action::Check))
    };
    html! {
        <section
            data-image-vocabulary=""
            data-component="image-vocabulary-page"
            class="mx-auto flex w-full max-w-4xl flex-col gap-5 rounded-2xl border border-line bg-surface p-5"
        >
            <header class="space-y-2">
                <h1 class="text-2xl font-semibold">{"Picture vocabulary"}</h1>
                <p class={Typography::BodyMuted.class()}>
                    {"A scene is composed from your selected vocabulary, then illustrated. Review the image before answering."}
                </p>
            </header>
            <ModeSelector
                mode={session.mode}
                on_change={change_mode}
            />
            <GenerationStatus
                busy={session.busy}
                phase={session.phase.clone()}
                error={session.error.clone()}
            />
            <ImageScene
                session={(*session).clone()}
                on_approve={approve}
                on_image_load={on_image_load}
                on_image_error={on_image_error}
                on_toggle={toggle}
                on_check={check}
            />
            <PageActions
                busy={session.busy}
                on_regenerate={regenerate}
            />
        </section>
    }
}
