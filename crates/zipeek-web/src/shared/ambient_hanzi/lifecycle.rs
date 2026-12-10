use zipeek_browser::motion::motion_preference;
use zipeek_browser::events::ElementResizeObserver;
use std::{cell::RefCell, rc::Rc};

use gloo::events::EventListener;
use wasm_bindgen::JsCast;
use web_sys::{Element, Window};

use super::config::AmbientMode;
use super::controller::Controller;

pub struct FieldLifecycle {
    controller: Rc<RefCell<Controller>>,
    listeners: Vec<EventListener>,
    observer: Option<ElementResizeObserver>,
}

impl FieldLifecycle {
    pub fn mount(
        window: &Window,
        field: Element,
        panel: Element,
        pool: Vec<String>,
        mode: AmbientMode,
        seed: u64,
    ) -> Self {
        let controller = Rc::new(RefCell::new(Controller::new(
            field.clone(),
            panel.clone(),
            pool,
            mode,
            seed,
        )));
        let resize = {
            let controller = controller.clone();
            EventListener::new(window, "resize", move |_| {
                Controller::schedule_measure(&controller);
            })
        };
        let animation = {
            let controller = controller.clone();
            EventListener::new(&field, "animationend", move |event| {
                let Some(target) = event
                    .target()
                    .and_then(|target| target.dyn_into::<Element>().ok())
                else {
                    return;
                };
                let result = controller.borrow_mut().finish(&target);
                if let Err(error) = result {
                    log::warn!("Could not respawn ambient glyph: {error:?}");
                    controller.borrow_mut().invalidate();
                    Controller::schedule_measure(&controller);
                }
            })
        };
        let mut listeners = vec![resize, animation];
        match motion_preference(window) {
            Ok(Some(media)) => {
                let controller = controller.clone();
                listeners.push(EventListener::new(&media, "change", move |_| {
                    controller.borrow_mut().invalidate();
                    Controller::schedule_measure(&controller);
                }));
            }
            Ok(None) => {}
            Err(error) => log::warn!("Could not observe ambient motion preference: {error:?}"),
        }
        let observer = observe_layout(&controller, &field, &panel);
        controller.borrow_mut().measure();
        Self {
            controller,
            listeners,
            observer,
        }
    }
}

impl Drop for FieldLifecycle {
    fn drop(&mut self) {
        drop(self.observer.take());
        self.listeners.clear();
        self.controller.borrow_mut().shutdown();
    }
}

fn observe_layout(
    controller: &Rc<RefCell<Controller>>,
    field: &Element,
    panel: &Element,
) -> Option<ElementResizeObserver> {
    let controller = Rc::downgrade(controller);
    match ElementResizeObserver::new(move || {
        if let Some(controller) = controller.upgrade() {
            Controller::schedule_measure(&controller);
        }
    }) {
        Ok(observer) => {
            observer.observe(field);
            observer.observe(panel);
            Some(observer)
        }
        Err(error) => {
            log::warn!("Could not observe ambient layout: {error:?}");
            None
        }
    }
}
