use super::PolygonTileGeometry;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct PolygonTileProps {
    pub geometry: PolygonTileGeometry,
    pub children: Children,
}

/// Clips a native control without replacing its semantics or event handlers.
#[function_component(PolygonTile)]
pub fn polygon_tile(props: &PolygonTileProps) -> Html {
    html! {
        <div
            class="polygon-tile min-w-0 grid"
            style={props.geometry.style()}
            data-polygon-content-height={props.geometry.content_height_fraction().to_string()}
        >
            {for props.children.iter()}
        </div>
    }
}
