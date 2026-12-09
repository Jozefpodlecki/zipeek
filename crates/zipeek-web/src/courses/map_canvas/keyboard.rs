use super::controller::MapController;
use web_sys::Element;
use yew::NodeRef;
use zipeek_core::material::WorldFeature;

fn feature_center(host: &Element, feature: &WorldFeature) -> Option<(f64, f64)> {
    let element = host.query_selector(&format!("#{}", feature.id)).ok()??;
    let bounds = element.get_bounding_client_rect();
    Some((
        bounds.left() + bounds.width() / 2.0,
        bounds.top() + bounds.height() / 2.0,
    ))
}

pub fn directional_neighbor(
    host: &NodeRef,
    features: &[WorldFeature],
    current: usize,
    direction: (f64, f64),
) -> Option<usize> {
    let host = host.cast::<Element>()?;
    let origin = feature_center(&host, features.get(current)?)?;
    features
        .iter()
        .enumerate()
        .filter_map(|(index, feature)| {
            if index == current {
                return None;
            }
            let center = feature_center(&host, feature)?;
            let dx = center.0 - origin.0;
            let dy = center.1 - origin.1;
            let forward = dx * direction.0 + dy * direction.1;
            if forward <= 0.0 {
                return None;
            }
            let sideways = (dx * direction.1 - dy * direction.0).abs();
            Some((index, forward + sideways * 2.0))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(index, _)| index)
}

pub fn reveal_keyboard_feature(
    host: &NodeRef,
    controller: &MapController,
    feature: &WorldFeature,
) {
    let Some(viewport) = controller.viewport() else {
        return;
    };
    let Some(element) = host.cast::<Element>() else {
        return;
    };
    let Some(center) = feature_center(&element, feature) else {
        return;
    };
    let anchor = (center.0 - viewport.left, center.1 - viewport.top);
    let target = (
        anchor.0.clamp(viewport.width * 0.1, viewport.width * 0.9),
        anchor.1.clamp(viewport.height * 0.1, viewport.height * 0.9),
    );
    if target != anchor {
        controller.pan(viewport, target.0 - anchor.0, target.1 - anchor.1);
    }
}

