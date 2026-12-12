use crate::courses::camera::{Camera, Viewport};
use std::collections::BTreeMap;
use wasm_bindgen::JsCast;
use web_sys::{Element, PointerEvent};
use yew::NodeRef;
use zipeek_core::material::WorldFeatureId;

fn hit(event: &PointerEvent) -> Option<WorldFeatureId> {
    let element = event.target()?.dyn_into::<Element>().ok()?;
    element
        .closest("[data-world-feature][data-enabled='true']")
        .ok()??
        .get_attribute("data-world-feature")?
        .parse()
        .ok()
}

pub fn set_panning(host: &NodeRef, panning: bool) {
    if let Some(element) = host.cast::<Element>() {
        if let Err(error) =
            element.set_attribute("data-panning", if panning { "true" } else { "false" })
        {
            log::warn!("Could not update map pointer state: {error:?}");
        }
    }
}

#[derive(Default)]
pub struct Gesture {
    pointers: BTreeMap<i32, (f64, f64)>,
    pressed: Option<WorldFeatureId>,
    moved: bool,
    travel: f64,
}

impl Gesture {
    pub fn is_idle(&self) -> bool {
        self.pointers.is_empty()
    }

    pub fn begin(&mut self, event: &PointerEvent) {
        if self.pointers.is_empty() {
            self.pressed = hit(event);
            self.moved = false;
            self.travel = 0.0;
        } else {
            self.moved = true;
        }
        self.pointers.insert(
            event.pointer_id(),
            (f64::from(event.client_x()), f64::from(event.client_y())),
        );
    }

    pub fn motion(
        &mut self,
        event: &PointerEvent,
        viewport: Viewport,
        camera: &mut Camera,
    ) -> bool {
        let id = event.pointer_id();
        let Some(old) = self.pointers.get(&id).copied() else {
            return false;
        };
        let new = (f64::from(event.client_x()), f64::from(event.client_y()));
        let dx = new.0 - old.0;
        let dy = new.1 - old.1;
        self.travel += dx.hypot(dy);
        self.moved |= self.travel > 4.0;
        if let Some(other) = self
            .pointers
            .iter()
            .find(|(key, _)| **key != id)
            .map(|(_, point)| *point)
        {
            let before = (old.0 - other.0).hypot(old.1 - other.1);
            let after = (new.0 - other.0).hypot(new.1 - other.1);
            self.moved = true;
            camera.pan(viewport, dx / 2.0, dy / 2.0);
            if before > 1.0 && after > 1.0 {
                let anchor = viewport.anchor((new.0 + other.0) / 2.0, (new.1 + other.1) / 2.0);
                camera.zoom(viewport, after / before, anchor);
            }
        } else if self.moved {
            camera.pan(viewport, dx, dy);
        }
        self.pointers.insert(id, new);
        self.moved
    }

    pub fn finish(&mut self, id: i32) -> Option<Option<WorldFeatureId>> {
        self.pointers.remove(&id)?;
        if self.pointers.is_empty() {
            let target = self.pressed.take();
            if !self.moved {
                return Some(target);
            }
        }
        None
    }

    pub fn cancel(&mut self, id: i32) {
        if self.pointers.remove(&id).is_some() {
            self.pressed = None;
            self.moved = true;
        }
    }
}
