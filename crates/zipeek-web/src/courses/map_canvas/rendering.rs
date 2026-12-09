use web_sys::Element;
use zipeek_core::material::{WorldFeature, WorldFeatureId};

pub fn project_selection(
    element: &Element,
    features: &[WorldFeature],
    selected: Option<&WorldFeatureId>,
    index: usize,
) {
    let mut i = 0;
    for feature in features.iter() {
        let enabled = feature.set_count > 0;
        if let Ok(Some(path)) = element.query_selector(&format!("#{}", feature.id))
        {
            let _ = path.set_attribute(
                "data-enabled",
                if enabled { "true" } else { "false" },
            );
            let _ = path.set_attribute(
                "role",
                if enabled { "option" } else { "presentation" },
            );
            let _ = path.set_attribute(
                "aria-selected",
                if selected == Some(&feature.id) {
                    "true"
                } else {
                    "false"
                },
            );
            let _ = path.set_attribute(
                "data-keyboard-active",
                if enabled && i == index {
                    "true"
                } else {
                    "false"
                },
            );
        }
        if enabled {
            i += 1;
        }
    }
}
