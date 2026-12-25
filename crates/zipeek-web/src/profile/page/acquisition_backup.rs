use crate::courses::use_material_repository;
use crate::platform::service_hooks::use_database_service;
use zipeek_plugin_web::contexts::notifications::*;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlTextAreaElement;
use yew::prelude::*;
use zipeek_ui::button::*;
use zipeek_ui::feedback::Spinner;
use zipeek_ui::input::TextArea;
use zipeek_ui::layout::*;
use zipeek_ui::typography::Typography;

#[derive(Clone, PartialEq)]
enum Request {
    Export,
    Merge(String),
}

#[derive(Default, PartialEq)]
struct BackupState {
    text: String,
    pending: Option<Request>,
}

enum Action {
    Edit(String),
    Export,
    Merge,
    Complete(Option<String>),
}

impl Reducible for BackupState {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        match action {
            Action::Complete(text) if self.pending.is_some() => Rc::new(Self {
                text: text.unwrap_or_else(|| self.text.clone()),
                pending: None,
            }),
            Action::Edit(text) if self.pending.is_none() => Rc::new(Self {
                text,
                pending: None,
            }),
            Action::Export if self.pending.is_none() => Rc::new(Self {
                text: self.text.clone(),
                pending: Some(Request::Export),
            }),
            Action::Merge if self.pending.is_none() && !self.text.trim().is_empty() => {
                Rc::new(Self {
                    text: self.text.clone(),
                    pending: Some(Request::Merge(self.text.clone())),
                })
            }
            _ => self,
        }
    }
}

#[function_component(AcquisitionBackupPanel)]
pub fn acquisition_backup_panel() -> Html {
    let repository = use_material_repository();
    let personal = use_database_service();
    let notifications = use_notification_service();
    let bus = use_notification_bus();
    let state = use_reducer_eq(BackupState::default);
    {
        let dispatcher = state.dispatcher();
        use_effect_with(
            (repository, personal, state.pending.clone()),
            move |(repository, personal, request)| {
                let active = Rc::new(Cell::new(true));
                if let Some(request) = request.clone() {
                    let repository = repository.clone();
                    let personal = personal.clone();
                    let active = active.clone();
                    spawn_local(async move {
                        let result = match request {
                            Request::Export => {
                                repository.export_acquisitions(&personal).await.map(Some)
                            }
                            Request::Merge(text) => repository
                                .restore_acquisitions(&personal, &text)
                                .await
                                .map(|()| None),
                        };
                        let text = match result {
                            Ok(Some(text)) => {
                                notifications.success("Acquired collection backup prepared");
                                Some(text)
                            }
                            Ok(None) => {
                                bus.materials.publish();
                                notifications.success("Acquired collections restored");
                                None
                            }
                            Err(error) => {
                                log::error!("Acquisition backup operation failed: {error}");
                                notifications.error(format!("Collection backup: {error}"));
                                None
                            }
                        };
                        if active.get() {
                            dispatcher.dispatch(Action::Complete(text));
                        }
                    });
                }
                move || active.set(false)
            },
        );
    }
    let oninput = {
        let dispatcher = state.dispatcher();
        Callback::from(move |event: InputEvent| {
            dispatcher.dispatch(Action::Edit(
                event.target_unchecked_into::<HtmlTextAreaElement>().value(),
            ))
        })
    };
    let export = {
        let dispatcher = state.dispatcher();
        Callback::from(move |_: MouseEvent| dispatcher.dispatch(Action::Export))
    };
    let merge = {
        let dispatcher = state.dispatcher();
        Callback::from(move |_: MouseEvent| dispatcher.dispatch(Action::Merge))
    };
    let pending = state.pending.is_some();
    html! {
        <section
            class={PanelStyle::Surface.class()}
            data-component="acquisition-backup"
        >
            <h2 class={Typography::SectionTitle.class()}>{"Acquired collections"}</h2>
            <p class={Typography::BodyMuted.class()}>{"Copy the ownership backup or paste one to merge acquired sets. Learning history and existing collections are unchanged."}</p>
            <TextArea
                label="Acquired collection backup JSON"
                rows="6"
                maxlength="131072"
                class="w-full rounded-lg border border-line bg-surface px-3 py-2 font-mono text-sm text-ink"
                value={state.text.clone()}
                disabled={pending}
                on_input={oninput}
            />
            <ActionToolbar>
                <Button
                    variant={ButtonVariant::CompactSecondary}
                    on_click={export}
                    disabled={pending}
                >{"Generate backup"}</Button>
                <Button
                    variant={ButtonVariant::CompactPrimary}
                    on_click={merge}
                    disabled={pending || state.text.trim().is_empty()}
                >{"Merge acquired sets"}</Button>
                if pending { <Spinner /> }
            </ActionToolbar>
        </section>
    }
}
