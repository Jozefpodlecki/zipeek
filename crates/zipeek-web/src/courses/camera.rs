use web_sys::Element;
use yew::NodeRef;

const WIDTH: f64 = 1536.0;
const HEIGHT: f64 = 1024.0;
const MAX_ZOOM: f64 = 8.0;
const PAN_MARGIN: f64 = 0.06;

#[derive(Clone, Copy)]
pub struct Viewport {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl Viewport {
    pub fn read(host: &NodeRef) -> Option<Self> {
        let bounds = host.cast::<Element>()?.get_bounding_client_rect();
        let viewport = Self {
            left: bounds.left(),
            top: bounds.top(),
            width: bounds.width(),
            height: bounds.height(),
        };
        (viewport.width > 0.0 && viewport.height > 0.0).then_some(viewport)
    }

    fn cover_scale(self) -> f64 {
        (self.width / WIDTH).max(self.height / HEIGHT)
    }

    fn fit_scale(self) -> f64 {
        (self.width / WIDTH).min(self.height / HEIGHT)
    }

    pub fn anchor(self, client_x: f64, client_y: f64) -> (f64, f64) {
        (
            (client_x - self.left).clamp(0.0, self.width),
            (client_y - self.top).clamp(0.0, self.height),
        )
    }

    pub fn center(self) -> (f64, f64) {
        (self.width / 2.0, self.height / 2.0)
    }
}

#[derive(Clone, Copy)]
pub struct Camera {
    center_x: f64,
    center_y: f64,
    zoom: f64,
    fit: bool,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            center_x: WIDTH / 2.0,
            center_y: HEIGHT / 2.0,
            zoom: 1.0,
            fit: false,
        }
    }
}

impl Camera {
    fn scale(self, viewport: Viewport) -> f64 {
        let cover = viewport.cover_scale();
        let fit = viewport.fit_scale();
        if self.fit {
            fit
        } else {
            (cover * self.zoom).clamp(fit, cover * MAX_ZOOM)
        }
    }

    fn constrain(&mut self, viewport: Viewport) {
        let scale = self.scale(viewport);
        self.center_x = constrained_center(self.center_x, WIDTH, viewport.width / scale);
        self.center_y = constrained_center(self.center_y, HEIGHT, viewport.height / scale);
    }

    pub fn fit(&mut self) {
        *self = Self {
            fit: true,
            ..Self::default()
        };
    }

    pub fn pan(&mut self, viewport: Viewport, dx: f64, dy: f64) {
        let scale = self.scale(viewport);
        self.fit = false;
        self.zoom = scale / viewport.cover_scale();
        self.center_x -= dx / scale;
        self.center_y -= dy / scale;
        self.constrain(viewport);
    }

    pub fn zoom(&mut self, viewport: Viewport, factor: f64, anchor: (f64, f64)) {
        if !factor.is_finite() || factor <= 0.0 {
            return;
        }
        let before = self.scale(viewport);
        let cover = viewport.cover_scale();
        let after = (before * factor).clamp(viewport.fit_scale(), cover * MAX_ZOOM);
        if before == after {
            return;
        }
        let center = viewport.center();
        self.fit = false;
        self.zoom = after / cover;
        self.center_x += (anchor.0 - center.0) * (before.recip() - after.recip());
        self.center_y += (anchor.1 - center.1) * (before.recip() - after.recip());
        self.constrain(viewport);
    }

    pub fn paint(&mut self, host: &NodeRef) {
        let Some(viewport) = Viewport::read(host) else {
            return;
        };
        let Some(svg) = host
            .cast::<Element>()
            .and_then(|element| element.first_element_child())
        else {
            return;
        };
        self.constrain(viewport);
        let scale = self.scale(viewport);
        let width = viewport.width / scale;
        let height = viewport.height / scale;
        let view_box = format!(
            "{} {} {} {}",
            self.center_x - width / 2.0,
            self.center_y - height / 2.0,
            width,
            height
        );
        if svg.get_attribute("viewBox").as_deref() != Some(view_box.as_str()) {
            if let Err(error) = svg.set_attribute("viewBox", &view_box) {
                log::warn!("Could not update world camera: {error:?}");
            }
        }
    }
}

fn constrained_center(center: f64, extent: f64, visible: f64) -> f64 {
    let margin = visible.min(extent) * PAN_MARGIN;
    let half = visible.min(extent) / 2.0;
    center.clamp(half - margin, extent - half + margin)
}
