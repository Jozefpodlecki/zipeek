use crate::courses::use_material_repository;
use crate::platform::service_hooks::use_database_service;
use zipeek_plugin_web::contexts::notifications::use_notification_bus;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_application::statistics::{MaterialProgressAction, MaterialProgressLifecycle, MaterialProgressStatus};
use zipeek_db::learning::material_progress::MaterialProgress;
use zipeek_services::dictionary::DbError;

#[derive(Clone)]
struct ProgressFailure(Rc<DbError>);

impl PartialEq for ProgressFailure {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

#[derive(Clone, Default, PartialEq)]
struct ProgressLifecycle(MaterialProgressLifecycle<ProgressFailure>);

impl Reducible for ProgressLifecycle {
    type Action = MaterialProgressAction<ProgressFailure>;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = self.as_ref().clone();
        if next.0.apply(action) {
            Rc::new(next)
        } else {
            self
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct MaterialProgressContext(UseReducerHandle<ProgressLifecycle>);

impl MaterialProgressContext {
    pub fn rows(&self) -> Option<&[MaterialProgress]> {
        (*self.0).0.rows()
    }

    pub fn failed(&self) -> bool {
        (*self.0).0.failure().is_some()
    }

    pub fn label(&self) -> &'static str {
        match (*self.0).0.status() {
            MaterialProgressStatus::Loading => "loading",
            MaterialProgressStatus::Ready => "ready",
            MaterialProgressStatus::Failed => "failed",
        }
    }

    pub fn refresh(&self) {
        self.0.dispatch(MaterialProgressAction::Refresh);
    }
}

#[derive(Properties, PartialEq)]
pub struct MaterialProgressProviderProps {
    pub children: Children,
}

#[function_component(MaterialProgressProvider)]
pub fn material_progress_provider(props: &MaterialProgressProviderProps) -> Html {
    let repository = use_material_repository();
    let personal = use_database_service();
    let notifications = use_notification_bus();
    let lifecycle = use_reducer_eq(ProgressLifecycle::default);
    {
        let lifecycle = lifecycle.clone();
        use_effect_with(
            (
                repository.clone(),
                personal.clone(),
                notifications.learning.clone(),
            ),
            move |(_, _, learning)| {
                lifecycle.dispatch(MaterialProgressAction::Initialize);
                let subscription =
                    learning.subscribe(move || lifecycle.dispatch(MaterialProgressAction::Refresh));
                move || drop(subscription)
            },
        );
    }
    {
        let request = (*lifecycle).0.request();
        let lifecycle = lifecycle.clone();
        use_effect_with(
            (repository, personal, request),
            move |(repository, personal, request)| {
                let active = Rc::new(Cell::new(true));
                if let Some(revision) = *request {
                    let task_active = active.clone();
                    let repository = repository.clone();
                    let personal = personal.clone();
                    spawn_local(async move {
                        let result = repository.refresh_progress(&personal).await;
                        if let Err(error) = &result {
                            log::warn!("Material progress refresh failed: {error}");
                        }
                        if task_active.get() {
                            lifecycle.dispatch(MaterialProgressAction::Completed(revision, result.map_err(|error| ProgressFailure(Rc::new(error)))));
                        }
                    });
                }
                move || active.set(false)
            },
        );
    }
    html! {
        <ContextProvider<MaterialProgressContext> context={MaterialProgressContext(lifecycle)}>
            {for props.children.iter()}
        </ContextProvider<MaterialProgressContext>>
    }
}

#[hook]
pub fn use_material_progress() -> MaterialProgressContext {
    use_context::<MaterialProgressContext>()
        .expect("MaterialProgressProvider must wrap the application")
}
