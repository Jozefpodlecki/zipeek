use std::cell::Cell;

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_core::material::SentenceOrigin;

use crate::platform::{ai::use_ai_runtime, service_hooks::use_database_service};
use crate::shared::notifications::use_notification_service;

use super::controller::{BankController, BankError};
use super::state::{Action, BankState, Operation};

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
    let pending = use_mut_ref(|| false);
    let active = use_memo((), |_| Cell::new(true));
    let command = {
        let active = active.clone();
        let state = state.clone();
        Callback::from(move |command: Command| {
            if !active.get() || *pending.borrow() || state.busy() {
                return;
            }
            let operation = match &command {
                Command::Load(..) => Operation::Loading,
                Command::Create => Operation::Creating,
                Command::Assess => Operation::Assessing,
                Command::Save if state.can_save() => Operation::Saving,
                Command::Save => return,
            };
            *pending.borrow_mut() = true;
            state.dispatch(Action::Begin(operation));
            let state = state.clone();
            let controller = controller.clone();
            let notifications = notifications.clone();
            let active = active.clone();
            let pending = pending.clone();
            let on_saved = on_saved.clone();
            spawn_local(async move {
                let mut refreshing = operation == Operation::Loading;
                let result = match command {
                    Command::Load(selected, offset) => {
                        controller.load(selected, offset).await.map(Action::Loaded)
                    }
                    Command::Create => match controller.create_set(&state.set_name).await {
                        Ok(id) => {
                            refreshing = true;
                            notifications.success("Sentence Set created");
                            if active.get() {
                                state.dispatch(Action::Created);
                            }
                            controller.load(Some(id), 0).await.map(Action::Loaded)
                        }
                        Err(error) => Err(error),
                    },
                    Command::Assess => controller
                        .assess(&state.hanzi, &state.context)
                        .await
                        .map(Action::Assessed),
                    Command::Save => {
                        let accepted = state.save_content();
                        let target = state
                            .snapshot
                            .as_ref()
                            .and_then(|snapshot| snapshot.selected_set())
                            .cloned();
                        match (accepted, target) {
                            (Some(content), Some(target)) => {
                                let id = target.id.clone();
                                let saved_hanzi = content.hanzi().to_owned();
                                match controller.save(content, target, origin).await {
                                    Ok(()) => {
                                        refreshing = true;
                                        notifications.success("Sentence saved");
                                        if active.get() {
                                            state.dispatch(Action::Saved);
                                            on_saved.emit(saved_hanzi);
                                        }
                                        controller.load(Some(id), 0).await.map(Action::Loaded)
                                    }
                                    Err(error) => Err(error),
                                }
                            }
                            _ => Err(BankError::UnexpectedResponse),
                        }
                    }
                };
                *pending.borrow_mut() = false;
                if !active.get() {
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
        let active = active.clone();
        use_effect_with((), move |_| {
            command.emit(Command::Load(None, 0));
            move || active.set(false)
        });
    }
    command
}

pub fn click(command: &Callback<Command>, value: Command) -> Callback<MouseEvent> {
    let command = command.clone();
    Callback::from(move |_| command.emit(value.clone()))
}
