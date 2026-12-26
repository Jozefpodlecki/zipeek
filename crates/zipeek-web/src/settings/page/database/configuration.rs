use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_db::resource_settings::SearchPlanMode;

use crate::platform::service_hooks::use_database_service;
use crate::shared::request_lifecycle::use_request_scope;

use super::state::*;

pub struct Configuration {
    view: UseReducerHandle<View>,
    reload: Callback<()>,
    save: Callback<MouseEvent>,
}

impl Configuration {
    pub fn view(&self) -> &View {
        &self.view
    }
    pub fn reload(&self) -> Callback<MouseEvent> {
        self.reload.reform(|_| ())
    }
    pub fn save(&self) -> Callback<MouseEvent> {
        self.save.clone()
    }
    pub fn budget(&self, kind: DatabaseKind) -> Callback<BudgetEdit> {
        let view = self.view.clone();
        Callback::from(move |budget| view.dispatch(Action::Budget(kind, budget)))
    }
    pub fn profile(&self) -> Callback<bool> {
        let view = self.view.clone();
        Callback::from(move |value| view.dispatch(Action::Profile(value)))
    }
    pub fn trace(&self) -> Callback<bool> {
        let view = self.view.clone();
        Callback::from(move |value| view.dispatch(Action::Trace(value)))
    }
    pub fn plan_mode(&self) -> Callback<SearchPlanMode> {
        let view = self.view.clone();
        Callback::from(move |value| view.dispatch(Action::PlanMode(value)))
    }
    pub fn restore(&self) -> Callback<MouseEvent> {
        let view = self.view.clone();
        Callback::from(move |_| view.dispatch(Action::Restore))
    }
}

#[hook]
pub fn use_configuration() -> Configuration {
    let service = use_database_service();
    let requests = use_request_scope();
    let view = use_reducer(|| View::Loading);
    let reload = {
        let view = view.clone();
        let service = service.clone();
        let requests = requests.clone();
        Callback::from(move |()| {
            let Some(ticket) = requests.try_begin() else {
                return;
            };
            view.dispatch(Action::Load);
            let view = view.clone();
            let service = service.clone();
            spawn_local(async move {
                let result = service
                    .resource_settings()
                    .await
                    .map_err(|error| error.to_string());
                if ticket.complete() {
                    view.dispatch(Action::Loaded(result));
                }
            });
        })
    };
    {
        let reload = reload.clone();
        use_effect_with((), move |_| reload.emit(()));
    }
    let save = {
        let view = view.clone();
        Callback::from(move |_: MouseEvent| {
            let View::Ready(draft) = &*view else {
                return;
            };
            if !draft.can_save() {
                return;
            }
            let Some(ticket) = requests.try_begin() else {
                return;
            };
            let settings = draft.settings();
            view.dispatch(Action::Saving);
            let service = service.clone();
            let view = view.clone();
            spawn_local(async move {
                let result = service
                    .save_resource_settings(settings)
                    .await
                    .map_err(|error| error.to_string());
                if ticket.complete() {
                    view.dispatch(Action::Saved(result));
                }
            });
        })
    };
    Configuration { view, reload, save }
}
