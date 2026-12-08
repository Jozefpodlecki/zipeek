use std::{cell::RefCell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::UseStateSetter;
use zipeek_services::window::{WindowAction, WindowService};

#[derive(Clone, Default, PartialEq, Eq)]
pub struct WindowState {
    pub custom_requested: bool,
    pub decorated: Option<bool>,
    pub maximized: Option<bool>,
    pub pending: bool,
    pub status_error: Option<String>,
    pub action_error: Option<String>,
}

#[derive(Default)]
struct Model {
    state: WindowState,
    running: bool,
    refresh: bool,
    action: Option<WindowAction>,
    disposed: bool,
}

pub struct WindowController {
    service: WindowService,
    publish: UseStateSetter<WindowState>,
    model: RefCell<Model>,
}

impl WindowController {
    pub fn new(service: WindowService, publish: UseStateSetter<WindowState>) -> Self {
        Self {
            service,
            publish,
            model: RefCell::new(Model::default()),
        }
    }

    pub fn request_custom(self: &Rc<Self>, custom: bool) {
        {
            let mut model = self.model.borrow_mut();
            if model.state.custom_requested == custom {
                return;
            }
            model.state.custom_requested = custom;
            model.state.status_error = None;
            model.refresh = true;
        }
        self.publish();
        self.drive();
    }

    pub fn refresh(self: &Rc<Self>) {
        self.model.borrow_mut().refresh = true;
        self.drive();
    }

    pub fn perform(self: &Rc<Self>, action: WindowAction) {
        {
            let mut model = self.model.borrow_mut();
            if model.disposed || model.state.pending {
                return;
            }
            model.state.pending = true;
            model.state.action_error = None;
            model.action = Some(action);
        }
        self.publish();
        self.drive();
    }

    pub fn dispose(&self) {
        self.model.borrow_mut().disposed = true;
    }

    fn publish(&self) {
        let model = self.model.borrow();
        if !model.disposed {
            self.publish.set(model.state.clone());
        }
    }

    fn drive(self: &Rc<Self>) {
        {
            let mut model = self.model.borrow_mut();
            if model.running || model.disposed {
                return;
            }
            model.running = true;
        }
        let controller = self.clone();
        spawn_local(async move {
            loop {
                let (custom, action) = {
                    let mut model = controller.model.borrow_mut();
                    if model.disposed || (!model.refresh && model.action.is_none()) {
                        model.running = false;
                        break;
                    }
                    model.refresh = false;
                    (model.state.custom_requested, model.action.take())
                };
                let mut error = None;
                let mut acknowledged_decoration = None;
                let mut decorated = controller.service.is_decorated().await;
                if matches!(&decorated, Ok(value) if *value == custom) {
                    match controller.service.set_decorations(!custom).await {
                        Ok(()) => {
                            acknowledged_decoration = Some(!custom);
                            decorated = controller.service.is_decorated().await;
                        }
                        Err(failure) => error = Some(failure.to_string()),
                    }
                }
                let action_error = if let Some(action) = action {
                    controller
                        .service
                        .perform(action)
                        .await
                        .err()
                        .map(|failure| failure.to_string())
                } else {
                    None
                };
                let maximized = controller.service.is_maximized().await;
                {
                    let mut model = controller.model.borrow_mut();
                    if model.disposed {
                        model.running = false;
                        break;
                    }
                    match decorated {
                        Ok(value) => {
                            model.state.decorated = Some(value);
                            if value == custom && error.is_none() {
                                error = Some(
                                    "Window decorations did not reach the requested state".into(),
                                );
                            }
                        }
                        Err(failure) => {
                            if let Some(value) = acknowledged_decoration {
                                model.state.decorated = Some(value);
                            }
                            error = Some(failure.to_string());
                        }
                    }
                    match maximized {
                        Ok(value) => model.state.maximized = Some(value),
                        Err(failure) => {
                            model.state.maximized = None;
                            if error.is_none() {
                                error = Some(failure.to_string());
                            }
                        }
                    }
                    if action.is_some() {
                        model.state.pending = false;
                        model.state.action_error = action_error;
                    }
                    model.state.status_error = error;
                }
                controller.publish();
            }
        });
    }
}
