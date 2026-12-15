use web_sys::PointerEvent;

const LONG_PRESS_MS: f64 = 550.0;
const MAX_MOVEMENT_PX: f64 = 10.0;

struct TouchOrigin {
    pointer: i32,
    x: f64,
    y: f64,
    started: f64,
}

#[derive(Default)]
pub struct TouchGesture {
    origin: Option<TouchOrigin>,
    suppress_click: bool,
}

impl TouchGesture {
    pub fn begin(&mut self, event: &PointerEvent) {
        self.suppress_click = false;
        self.origin = (event.is_primary() && event.pointer_type() == "touch").then(|| TouchOrigin {
            pointer: event.pointer_id(),
            x: f64::from(event.client_x()),
            y: f64::from(event.client_y()),
            started: event.time_stamp(),
        });
    }

    pub fn moved(&mut self, event: &PointerEvent) {
        if self.origin.as_ref().is_some_and(|origin| {
            origin.pointer == event.pointer_id()
                && (f64::from(event.client_x()) - origin.x)
                    .hypot(f64::from(event.client_y()) - origin.y)
                    > MAX_MOVEMENT_PX
        }) {
            self.origin = None;
        }
    }

    pub fn finish(&mut self, event: &PointerEvent) -> bool {
        self.moved(event);
        let held = self.origin.take().is_some_and(|origin| {
            origin.pointer == event.pointer_id()
                && event.time_stamp() - origin.started >= LONG_PRESS_MS
        });
        self.suppress_click |= held;
        held
    }

    pub fn native_context_menu(&mut self) {
        self.suppress_click |= self.origin.take().is_some();
    }

    pub fn cancel(&mut self) {
        self.origin = None;
    }

    pub fn take_suppressed_click(&mut self) -> bool {
        std::mem::take(&mut self.suppress_click)
    }
}
