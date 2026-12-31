use wasm_bindgen::JsCast;
use web_sys::HtmlElement;
use yew::prelude::*;
use zipeek_browser::events::ElementResizeObserver;

#[hook]
pub fn use_matching_layout<T: PartialEq + 'static>(content: T) -> NodeRef {
    let host = use_node_ref();
    {
        let host = host.clone();
        use_effect_with(content, move |_| {
            let element = host.cast::<HtmlElement>();
            let observer = element.as_ref().and_then(|element| {
                let board = element.clone();
                match ElementResizeObserver::new(move || measure(&board)) {
                    Ok(observer) => {
                        observer.observe(element);
                        if let Ok(contents) = element.query_selector_all(".polygon-tile-content") {
                            for index in 0..contents.length() {
                                if let Some(content) = contents
                                    .item(index)
                                    .and_then(|node| node.dyn_into::<HtmlElement>().ok())
                                {
                                    observer.observe(&content);
                                }
                            }
                        }
                        measure(element);
                        Some(observer)
                    }
                    Err(error) => {
                        log::warn!("Could not observe matching layout: {error:?}");
                        measure(element);
                        None
                    }
                }
            });
            move || drop(observer)
        });
    }
    host
}

fn measure(board: &HtmlElement) {
    let Ok(tiles) = board.query_selector_all("[data-polygon-content-height]") else {
        return;
    };
    let mut height = 96.0_f64;
    for index in 0..tiles.length() {
        let Some(tile) = tiles
            .item(index)
            .and_then(|node| node.dyn_into::<HtmlElement>().ok())
        else {
            continue;
        };
        let Some(fraction) = tile
            .get_attribute("data-polygon-content-height")
            .and_then(|value| value.parse::<f64>().ok())
            .filter(|value| value.is_finite() && *value > 0.0)
        else {
            continue;
        };
        let Ok(Some(content)) = tile.query_selector(".polygon-tile-content") else {
            continue;
        };
        let Ok(content) = content.dyn_into::<HtmlElement>() else {
            continue;
        };
        height = height.max((f64::from(content.offset_height()) + 32.0) / fraction);
    }
    let value = format!("{}px", height.ceil());
    if board
        .style()
        .get_property_value("--polygon-row-height")
        .ok()
        .as_deref()
        != Some(&value)
    {
        if let Err(error) = board.style().set_property("--polygon-row-height", &value) {
            log::warn!("Could not size matching layout: {error:?}");
        }
    }
}
