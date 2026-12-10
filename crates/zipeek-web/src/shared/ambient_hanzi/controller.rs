use std::{cell::RefCell, rc::Rc};

use zipeek_browser::animation::FrameQueue;
use wasm_bindgen::JsValue;
use web_sys::Element;

use super::config::AmbientMode;
use super::layout::Layout;
use super::scene::{AnimationVariant, Glyph, Scene};

pub struct Controller {
    field: Element,
    panel: Element,
    mode: AmbientMode,
    scene: Scene,
    frame: FrameQueue,
}

impl Controller {
    pub fn new(
        field: Element,
        panel: Element,
        pool: Vec<String>,
        mode: AmbientMode,
        seed: u64,
    ) -> Self {
        Self {
            field,
            panel,
            mode,
            scene: Scene::new(pool, seed, mode.config()),
            frame: FrameQueue::default(),
        }
    }

    pub fn shutdown(&mut self) {
        self.frame.cancel();
        self.clear();
        self.scene.invalidate();
    }

    fn clear(&self) {
        self.field.set_text_content(None);
    }

    pub fn schedule_measure(controller: &Rc<RefCell<Self>>) {
        let queue = controller.borrow().frame.clone();
        let weak = Rc::downgrade(controller);
        queue.schedule(move |_, _| {
            if let Some(controller) = weak.upgrade() {
                controller.borrow_mut().measure();
            }
        });
    }

    pub fn invalidate(&mut self) {
        self.scene.invalidate();
    }

    pub fn measure(&mut self) {
        if !self.field.is_connected() || !self.panel.is_connected() {
            self.clear();
            self.scene.invalidate();
            return;
        }
        let layout = Layout::measure(&self.field, &self.panel, self.mode.config());
        if !self.scene.reflow(layout) {
            return;
        }
        self.clear();
        let mut unmounted = Vec::new();
        for glyph in self.scene.glyphs() {
            if let Err(error) = self.append(glyph) {
                unmounted.push(glyph.slot);
                log::warn!("Could not mount ambient glyph: {error:?}");
            }
        }
        self.scene.remove_unmounted(&unmounted);
    }

    fn append(&self, glyph: &Glyph) -> Result<(), JsValue> {
        let node = create_glyph(&self.field, self.mode, glyph)?;
        self.field.append_child(&node)?;
        Ok(())
    }

    pub fn finish(&mut self, target: &Element) -> Result<(), JsValue> {
        // Child reveal animations bubble, but only the outer cycle owns respawn.
        if target.parent_element().as_ref() != Some(&self.field) {
            return Ok(());
        }
        let Some(slot) = target
            .get_attribute("data-ambient-slot")
            .and_then(|value| value.parse().ok())
        else {
            return Ok(());
        };
        let Some(revision) = target
            .get_attribute("data-ambient-revision")
            .and_then(|value| value.parse().ok())
        else {
            return Ok(());
        };
        let Some(respawn) = self.scene.prepare_respawn(slot, revision) else {
            return Ok(());
        };
        let node = create_glyph(&self.field, self.mode, &respawn.glyph)?;
        self.field.replace_child(&node, target)?;
        self.scene.commit_respawn(respawn);
        Ok(())
    }
}

fn create_glyph(field: &Element, mode: AmbientMode, glyph: &Glyph) -> Result<Element, JsValue> {
    let document = field
        .owner_document()
        .ok_or_else(|| JsValue::from_str("Ambient field has no document"))?;
    let node = document.create_element("span")?;
    let class = match mode {
        AmbientMode::Welcome => {
            "absolute pointer-events-none font-welcome-hanzi whitespace-nowrap text-white select-none leading-none text-(length:--glyph-size) text-shadow-ambient opacity-0 motion-safe:animate-ambient-cycle motion-reduce:opacity-15 motion-reduce:-translate-x-1/2 motion-reduce:-translate-y-1/2"
        }
        AmbientMode::Practice => {
            "absolute pointer-events-none font-welcome-hanzi whitespace-nowrap text-ink select-none leading-none text-(length:--glyph-size) [writing-mode:vertical-rl] opacity-0 motion-safe:animate-ambient-cycle motion-reduce:hidden"
        }
    };
    node.set_class_name(class);
    node.set_attribute("data-ambient-glyph", "")?;
    node.set_attribute("data-ambient-slot", &glyph.slot.to_string())?;
    node.set_attribute("data-ambient-region", &glyph.region.to_string())?;
    node.set_attribute("data-ambient-revision", &glyph.revision.to_string())?;
    node.set_attribute(
        "style",
        &format!(
            "left:{:.3}px;top:{:.3}px;--glyph-size:{:.2}px;--glyph-duration:{:.3}s;--glyph-delay:{:.3}s;--glyph-opacity:{:.3};--glyph-drift:{:.2}px",
            glyph.point.x,
            glyph.point.y,
            glyph.size,
            glyph.duration,
            glyph.delay,
            glyph.opacity,
            glyph.drift,
        ),
    )?;
    match glyph.animation {
        AnimationVariant::Fade => {
            node.set_attribute("data-ambient-variant", "fade")?;
            node.set_text_content(Some(&glyph.character));
        }
        AnimationVariant::Sequential { interval } => {
            node.set_attribute("data-ambient-variant", "sequential")?;
            for (index, character) in glyph.character.chars().enumerate() {
                let child = document.create_element("span")?;
                child.set_class_name("ambient-character");
                child.set_attribute("data-ambient-character", "")?;
                child.set_attribute(
                    "style",
                    &format!("--character-delay:{:.3}s", index as f64 * interval),
                )?;
                child.set_text_content(Some(&character.to_string()));
                node.append_child(&child)?;
            }
        }
    }
    Ok(node)
}
