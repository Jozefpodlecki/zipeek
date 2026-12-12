use super::gesture::{Gesture, set_panning};
use crate::courses::camera::{Camera, Viewport};
use std::{cell::RefCell, rc::Rc};
use web_sys::{PointerEvent, WheelEvent};
use yew::prelude::*;
use zipeek_browser::animation::FrameQueue;

#[derive(Clone)]
pub struct MapController {
    host: NodeRef,
    camera: Rc<RefCell<Camera>>,
    pending: FrameQueue,
}

#[hook]
pub fn use_map_controller(host: NodeRef) -> MapController {
    let camera = use_mut_ref(Camera::default);
    let pending = use_state(FrameQueue::default);
    let pending = (*pending).clone();
    MapController {
        host,
        camera,
        pending,
    }
}

impl MapController {
    pub fn viewport(&self) -> Option<Viewport> {
        Viewport::read(&self.host)
    }

    pub fn paint_now(&self) {
        self.camera.borrow_mut().paint(&self.host);
    }

    pub fn schedule_paint(&self) {
        let camera = self.camera.clone();
        let host = self.host.clone();
        self.pending.schedule(move |_, _| {
            camera.borrow_mut().paint(&host);
        });
    }

    pub fn cancel_pending(&self) {
        self.pending.cancel();
    }

    pub fn pan(&self, viewport: Viewport, dx: f64, dy: f64) {
        self.camera.borrow_mut().pan(viewport, dx, dy);
        self.schedule_paint();
    }

    fn zoom(&self, viewport: Viewport, factor: f64, anchor: (f64, f64)) {
        self.camera.borrow_mut().zoom(viewport, factor, anchor);
        self.schedule_paint();
    }

    pub fn zoom_at(&self, factor: f64, x: f64, y: f64) {
        if let Some(viewport) = self.viewport() {
            self.zoom(viewport, factor, viewport.anchor(x, y));
        }
    }

    pub fn zoom_center(&self, factor: f64) {
        if let Some(viewport) = self.viewport() {
            if factor == 0.0 {
                self.camera.borrow_mut().fit();
                self.schedule_paint();
            } else {
                self.zoom(viewport, factor, viewport.center());
            }
        }
    }

    pub fn wheel(&self, event: &WheelEvent) {
        let Some(viewport) = self.viewport() else {
            return;
        };
        event.prevent_default();
        let unit = match event.delta_mode() {
            1 => 16.0,
            2 => viewport.height,
            _ => 1.0,
        };
        let delta = (event.delta_y() * unit).clamp(-1000.0, 1000.0);
        let anchor = viewport.anchor(f64::from(event.client_x()), f64::from(event.client_y()));
        self.zoom(viewport, (-delta * 0.0015).exp(), anchor);
    }

    pub fn move_pointer(&self, gesture: &mut Gesture, event: &PointerEvent) {
        let Some(viewport) = self.viewport() else {
            return;
        };
        if gesture.motion(event, viewport, &mut self.camera.borrow_mut()) {
            set_panning(&self.host, true);
            self.schedule_paint();
        }
    }
}
