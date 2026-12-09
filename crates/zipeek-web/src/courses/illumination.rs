use std::collections::BTreeMap;

use wasm_bindgen::JsValue;
use web_sys::Element;
use zipeek_core::material::{WorldFeature, WorldFeatureId};
use zipeek_db::learning::material_progress::MaterialProgress;

use super::state::WorldInventory;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FeatureProgress {
    pub learned: u64,
    pub total: u64,
}

impl FeatureProgress {
    pub fn ratio(self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            self.learned as f64 / self.total as f64
        }
    }

    pub fn complete(self) -> bool {
        self.total > 0 && self.learned == self.total
    }
}

/// The authored inventory currently has exactly one set per feature. For a
/// feature with multiple sets, use membership-weighted totals (each linked set
/// contributes its own count); a shared set illuminates each of its locations.
pub fn feature_progress(
    inventory: &WorldInventory,
    progress: &[MaterialProgress],
) -> BTreeMap<WorldFeatureId, FeatureProgress> {
    let by_set = progress
        .iter()
        .map(|row| (&row.set_id, row))
        .collect::<BTreeMap<_, _>>();
    let mut features = BTreeMap::<WorldFeatureId, FeatureProgress>::new();
    for link in &inventory.links {
        if let Some(row) = by_set.get(&link.set_id) {
            let target = features.entry(link.feature_id.clone()).or_default();
            target.learned += u64::from(row.learned_items);
            target.total += u64::from(row.total_items);
        }
    }
    // A partially missing projection must not falsely mark a location complete.
    features.retain(|id, _| {
        inventory
            .links
            .iter()
            .filter(|link| &link.feature_id == id)
            .all(|link| by_set.contains_key(&link.set_id))
    });
    features
}

/// A single alpha/luminance mask covers the original artwork. Its white
/// baseline keeps unlearned scenery visible; white feature silhouettes add
/// opacity linearly. Geometry is copied from the bundled paths in the DOM,
/// never independently authored or persisted.
pub fn prepare_mask(host: &Element, features: &[WorldFeature]) -> Result<(), JsValue> {
    let mask = host
        .query_selector("#world-progress-mask")?
        .ok_or_else(|| JsValue::from_str("Missing world progress mask"))?;
    let document = host
        .owner_document()
        .ok_or_else(|| JsValue::from_str("Missing world document"))?;
    while let Some(last) = mask.last_element_child() {
        if last.id() == "world-progress-baseline" {
            break;
        }
        mask.remove_child(&last)?;
    }
    for feature in features {
        let path = host
            .query_selector(&format!("#{}", feature.id))?
            .ok_or_else(|| JsValue::from_str("Missing authored world feature"))?;
        let geometry = path
            .get_attribute("d")
            .ok_or_else(|| JsValue::from_str("Missing world feature geometry"))?;
        let light = document.create_element_ns(Some("http://www.w3.org/2000/svg"), "path")?;
        light.set_attribute("id", &format!("world-light-{}", feature.id))?;
        light.set_attribute("d", &geometry)?;
        light.set_attribute("fill", "white")?;
        light.set_attribute("fill-rule", "evenodd")?;
        light.set_attribute("opacity", "0")?;
        mask.append_child(&light)?;
    }
    Ok(())
}

pub fn paint_progress(
    host: &Element,
    features: &[WorldFeature],
    progress: &BTreeMap<WorldFeatureId, FeatureProgress>,
) -> Result<(), JsValue> {
    for feature in features {
        let value = progress.get(&feature.id).copied();
        let ratio = value.map_or(0.0, FeatureProgress::ratio);
        let light = host
            .query_selector(&format!("#world-light-{}", feature.id))?
            .ok_or_else(|| JsValue::from_str("Missing world illumination path"))?;
        let opacity = ratio.to_string();
        if light.get_attribute("opacity").as_deref() != Some(opacity.as_str()) {
            light.set_attribute("opacity", &opacity)?;
        }
        let target = host
            .query_selector(&format!("#{}", feature.id))?
            .ok_or_else(|| JsValue::from_str("Missing world feature"))?;
        let completed = if value.is_some_and(FeatureProgress::complete) {
            "true"
        } else {
            "false"
        };
        target.set_attribute("data-complete", completed)?;
        if let Some(value) = value {
            target.set_attribute("data-learned-items", &value.learned.to_string())?;
            target.set_attribute("data-total-items", &value.total.to_string())?;
            target.set_attribute(
                "aria-label",
                &format!(
                    "{}, {} of {} learned",
                    feature.title, value.learned, value.total
                ),
            )?;
        } else {
            target.remove_attribute("data-learned-items")?;
            target.remove_attribute("data-total-items")?;
            target.set_attribute("aria-label", &feature.title)?;
        }
    }
    Ok(())
}
