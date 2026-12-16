use super::{
    artwork::{ArtworkState, FeatureIdentities, use_world_artwork},
    illumination::FeatureProgress,
    map_canvas::WorldMapCanvas,
};
use crate::shared::ui::{ErrorPresentation, ErrorRecovery, ErrorState};
use std::{collections::BTreeMap, rc::Rc};
use yew::prelude::*;
use zipeek_core::material::{WorldFeature, WorldFeatureId};
use zipeek_ui::feedback::LoadingState;

#[derive(Clone, Properties, PartialEq)]
pub struct WorldMapProps {
    pub features: Rc<[WorldFeature]>,
    pub feature_identities: FeatureIdentities,
    pub progress: BTreeMap<WorldFeatureId, FeatureProgress>,
    pub selected: Option<WorldFeatureId>,
    pub on_select: Callback<Option<WorldFeatureId>>,
}

#[function_component(WorldMap)]
pub fn world_map(props: &WorldMapProps) -> Html {
    let resource = use_world_artwork(&props.feature_identities);
    let retry = {
        let resource = resource.clone();
        Callback::from(move |_: MouseEvent| resource.retry())
    };
    let failure = {
        let resource = resource.clone();
        Callback::from(move |error| resource.attachment_failed(error))
    };
    let content = match resource.state() {
        ArtworkState::Loading => html! {
            <LoadingState
                class="absolute inset-0 grid place-items-center"
                label="Loading map"
                busy="true"
            />
        },
        ArtworkState::Failed(error) => html! {
            <div class="absolute inset-0 grid place-items-center overflow-auto">
                <ErrorState error={ErrorPresentation {
                    title: "Map unavailable".into(), message: "Try loading the map again.".into(),
                    code: "courses-artwork", details: Some(error.to_string()), recovery: ErrorRecovery::Retry,
                }} on_retry={retry} retry_icon_only={true} />
            </div>
        },
        ArtworkState::Ready(artwork) => html! {
            <WorldMapCanvas
                map={props.clone()}
                artwork={artwork.clone()}
                on_failure={failure}
            />
        },
    };
    html! {
        <div class="absolute inset-0" data-component="courses-map-resource" data-state={resource.state().label()}>
            {content}
        </div>
    }
}
