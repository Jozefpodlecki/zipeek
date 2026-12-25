use crate::shared::request_lifecycle::use_request_scope;

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_core::material::SentenceOrigin;

use crate::platform::{ai::use_ai_runtime, service_hooks::use_database_service};
use zipeek_plugin_web::contexts::notifications::use_notification_service;

use super::controller::*;
use super::state::*;

#[derive(Clone)]
pub enum Command {
    Load(Option<String>, u32),
    Create,
    Assess,
    Save,
}

#[hook]
pub fn use_bank_commands(
    state: UseReducerHandle<BankState>,
    origin: SentenceOrigin,
    on_saved: Callback<String>,
) -> Callback<Command> {
    let database = use_database_service();
    let ai = use_ai_runtime();
    let controller = BankController::new(database, ai);
    let notifications = use_notification_service();
    let requests = use_request_scope();
    let identity = controller.clone();
    let command = {
        let requests = requests.clone();
        let state = state.clone();
        Callback::from(move |command: Command| {
            let operation = match &command {
                Command::Load(..) => Operation::Loading,
                Command::Create => Operation::Creating,
                Command::Assess => Operation::Assessing,
                Command::Save if state.can_save() => Operation::Saving,
                Command::Save => return,
            };
            let save_content = state.save_content();
            let save_target = state
                .snapshot
                .as_ref()
                .and_then(|snapshot| snapshot.selected_set())
                .cloned();
            let set_name = state.set_name.clone();
            let draft = state.draft();
            let editing = state.editing.clone();
            let Some(ticket) = requests.try_begin() else {
                return;
            };
            state.dispatch(Action::Begin(operation));
            let state = state.clone();
            let controller = controller.clone();
            let notifications = notifications.clone();
            let on_saved = on_saved.clone();
            spawn_local(async move {
                let mut refreshing = operation == Operation::Loading;
                let result = match command {
                    Command::Load(selected, offset) => {
                        controller.load(selected, offset).await.map(Action::Loaded)
                    }
                    Command::Create => match controller.create_set(&set_name).await {
                        Ok(id) => {
                            refreshing = true;
                            notifications.success("Sentence Set created");
                            if !ticket.is_current() {
                                return;
                            }
                            state.dispatch(Action::Created);
                            controller.load(Some(id), 0).await.map(Action::Loaded)
                        }
                        Err(error) => Err(error),
                    },
                    Command::Assess => match draft {
                        Some(draft) => controller
                            .assess(draft.clone(), editing.as_deref())
                            .await
                            .map(|review| Action::Assessed {
                                draft,
                                editing,
                                review,
                            }),
                        None => Err(BankError::InvalidDraft(
                            "Choose valid registered written forms".into(),
                        )),
                    },
                    Command::Save => match (save_content, save_target) {
                        (Some(content), Some(target)) => {
                            let id = target.id.clone();
                            let saved_hanzi = content.text().to_owned();
                            match controller.save(content, target, origin).await {
                                Ok(()) => {
                                    refreshing = true;
                                    notifications.success("Sentence saved");
                                    if !ticket.is_current() {
                                        return;
                                    }
                                    state.dispatch(Action::Saved);
                                    on_saved.emit(saved_hanzi);
                                    controller.load(Some(id), 0).await.map(Action::Loaded)
                                }
                                Err(error) => Err(error),
                            }
                        }
                        _ => Err(BankError::UnexpectedResponse),
                    },
                };
                if !ticket.complete() {
                    return;
                }
                match result {
                    Ok(action) => state.dispatch(action),
                    Err(error) => {
                        notifications.error(error.to_string());
                        state.dispatch(Action::Failed { load: refreshing });
                    }
                }
            });
        })
    };
    {
        let command = command.clone();
        use_effect_with(identity, move |_| {
            requests.invalidate();
            command.emit(Command::Load(None, 0));
            move || requests.invalidate()
        });
    }
    command
}

pub fn click(command: &Callback<Command>, value: Command) -> Callback<MouseEvent> {
    let command = command.clone();
    Callback::from(move |_| command.emit(value.clone()))
}
