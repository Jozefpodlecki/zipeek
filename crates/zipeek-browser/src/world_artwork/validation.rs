use super::{ArtworkError, WorldArtwork};
use std::{collections::BTreeSet, str::FromStr};
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use web_sys::{Document, Element};

const SVG: &str = "http://www.w3.org/2000/svg";
const FEATURE_COUNT: usize = 392;
const ELEMENT_COUNT: usize = 401;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = DOMParser)]
    type SvgParser;
    #[wasm_bindgen(constructor, catch)]
    fn new() -> Result<SvgParser, JsValue>;
    #[wasm_bindgen(method, catch, js_name = parseFromString)]
    fn parse_svg(this: &SvgParser, text: &str, mime: &str) -> Result<Document, JsValue>;
}

pub fn parse<I: FromStr + Ord>(
    text: &str,
    expected: &BTreeSet<I>,
) -> Result<WorldArtwork, ArtworkError> {
    if expected.len() != FEATURE_COUNT {
        return Err(ArtworkError::FeatureIdentities);
    }
    let parser =
        SvgParser::new().map_err(|error| ArtworkError::browser("create SVG parser", error))?;
    let document = parser
        .parse_svg(text, "image/svg+xml")
        .map_err(|error| ArtworkError::browser("parse world SVG", error))?;
    let mut child = document.first_child();
    while let Some(node) = child {
        if node.node_type() == 10 {
            return Err(ArtworkError::Structure("Document types are not allowed"));
        }
        child = node.next_sibling();
    }
    let root = document
        .document_element()
        .ok_or(ArtworkError::Structure("Missing SVG root"))?;
    if root.local_name() != "svg"
        || root.get_attribute("viewBox").as_deref() != Some("0 0 1536 1024")
        || root.get_attribute("class").as_deref() != Some("world-atlas")
    {
        return Err(ArtworkError::Structure("Unexpected world SVG root"));
    }
    let mut stack = vec![root.clone()];
    let mut ids = BTreeSet::new();
    let mut features = BTreeSet::new();
    let mut count = 0;
    while let Some(element) = stack.pop() {
        count += 1;
        if count > ELEMENT_COUNT {
            return Err(ArtworkError::Structure("Too many SVG elements"));
        }
        validate_element(&element, &root)?;
        if let Some(id) = element.get_attribute("id") {
            if !ids.insert(id) {
                return Err(ArtworkError::Structure("Duplicate SVG identity"));
            }
        }
        let feature = element.get_attribute("data-world-feature");
        if element
            .parent_element()
            .is_some_and(|parent| parent.id() == "world-features")
            != feature.is_some()
        {
            return Err(ArtworkError::FeatureIdentities);
        }
        let feature_class = element.get_attribute("class").is_some_and(|value| {
            value
                .split_whitespace()
                .any(|class| class == "world-feature")
        });
        if feature_class != feature.is_some() {
            return Err(ArtworkError::FeatureIdentities);
        }
        if let Some(feature) = feature {
            let identity: I = feature
                .parse()
                .map_err(|_| ArtworkError::FeatureIdentities)?;
            if element.local_name() != "path"
                || element.id() != feature
                || !expected.contains(&identity)
                || !features.insert(identity)
                || element
                    .get_attribute("d")
                    .is_none_or(|value| value.is_empty())
                || element
                    .parent_element()
                    .is_none_or(|parent| parent.id() != "world-features")
            {
                return Err(ArtworkError::FeatureIdentities);
            }
        }
        let mut node = element.first_child();
        while let Some(child) = node {
            node = child.next_sibling();
            match child.node_type() {
                1 => stack.push(
                    child
                        .dyn_into::<Element>()
                        .map_err(|error| ArtworkError::browser("read SVG element", error.into()))?,
                ),
                3 if child
                    .node_value()
                    .is_some_and(|value| value.trim().is_empty()) => {}
                _ => return Err(ArtworkError::Structure("Unexpected SVG content")),
            }
        }
    }
    if count != ELEMENT_COUNT {
        return Err(ArtworkError::Structure(
            "Unexpected world SVG element inventory",
        ));
    }
    if &features != expected {
        return Err(ArtworkError::FeatureIdentities);
    }
    require(&root, "#world-features", "g")?;
    let art = require(&root, "#world-art", "g")?;
    if art.get_attribute("mask").as_deref() != Some("url(#world-progress-mask)")
        || art.get_attribute("class").as_deref() != Some("world-art")
        || art.get_attribute("aria-hidden").as_deref() != Some("true")
    {
        return Err(ArtworkError::Structure("Missing artwork illumination mask"));
    }
    let mask = require(&root, "defs > #world-progress-mask", "mask")?;
    if mask.get_attribute("maskUnits").as_deref() != Some("userSpaceOnUse")
        || mask.get_attribute("maskContentUnits").as_deref() != Some("userSpaceOnUse")
    {
        return Err(ArtworkError::Structure("Unexpected world mask units"));
    }
    let baseline = require(
        &root,
        "#world-progress-mask > #world-progress-baseline",
        "rect",
    )?;
    for (name, expected) in [
        ("width", "1536"),
        ("height", "1024"),
        ("fill", "white"),
        ("opacity", "0.35"),
    ] {
        if baseline.get_attribute(name).as_deref() != Some(expected) {
            return Err(ArtworkError::Structure(
                "Unexpected world illumination baseline",
            ));
        }
    }
    Ok(WorldArtwork(root))
}

fn require(root: &Element, selector: &str, tag: &str) -> Result<Element, ArtworkError> {
    root.query_selector(selector)
        .map_err(|error| ArtworkError::browser("validate world structure", error))?
        .filter(|element| element.local_name() == tag)
        .ok_or(ArtworkError::Structure("Missing world SVG structure"))
}

fn validate_element(element: &Element, root: &Element) -> Result<(), ArtworkError> {
    if element.namespace_uri().as_deref() != Some(SVG)
        || !matches!(
            element.local_name().as_str(),
            "svg" | "defs" | "g" | "path" | "mask" | "rect"
        )
        || (element.local_name() == "svg" && element != root)
    {
        return Err(ArtworkError::Structure("Unsupported SVG element"));
    }
    let parent = element.parent_element();
    let parent_id = parent.as_ref().map(Element::id);
    let at_root = parent.as_ref() == Some(root);
    let valid_parent = match element.local_name().as_str() {
        "svg" => element == root,
        "defs" => at_root,
        "g" => at_root && matches!(element.id().as_str(), "world-art" | "world-features"),
        "mask" => {
            element.id() == "world-progress-mask"
                && parent.is_some_and(|element| element.local_name() == "defs")
        }
        "rect" => {
            element.id() == "world-progress-baseline"
                && parent_id.as_deref() == Some("world-progress-mask")
        }
        "path" => {
            matches!(parent_id.as_deref(), Some("world-art" | "world-features"))
                && element
                    .get_attribute("d")
                    .is_some_and(|value| !value.is_empty())
        }
        _ => false,
    };
    if !valid_parent {
        return Err(ArtworkError::Structure("Unexpected SVG element placement"));
    }
    for name in element.get_attribute_names().iter() {
        let name = name
            .as_string()
            .ok_or(ArtworkError::Structure("Invalid SVG attribute"))?;
        if !matches!(
            name.as_str(),
            "xmlns"
                | "viewBox"
                | "class"
                | "aria-label"
                | "aria-hidden"
                | "id"
                | "maskUnits"
                | "maskContentUnits"
                | "x"
                | "y"
                | "width"
                | "height"
                | "fill"
                | "opacity"
                | "mask"
                | "d"
                | "data-world-feature"
                | "fill-rule"
        ) {
            return Err(ArtworkError::Structure("Unsupported SVG attribute"));
        }
        let value = element.get_attribute(&name).unwrap_or_default();
        if (name == "xmlns" && value != SVG)
            || (name == "mask" && value != "url(#world-progress-mask)")
            || (name == "fill" && (value.contains('(') || value.contains(':')))
        {
            return Err(ArtworkError::Structure("External SVG reference"));
        }
    }
    Ok(())
}
