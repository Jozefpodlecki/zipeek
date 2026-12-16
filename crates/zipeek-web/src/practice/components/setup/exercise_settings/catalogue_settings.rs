use yew::prelude::*;
use zipeek_application::practice::ExerciseConfiguration;
use zipeek_plugin_web::contexts::dictionary::use_dictionary;

use super::{catalogue_controls::CatalogueControls, widgets::{ConfigPanel, PanelMarker}};
use crate::practice::state::setup_flow::{PracticeSetupAction, PracticeSetupFlow};

#[derive(Properties, PartialEq)]
pub struct CatalogueSettingsProps {
    pub code: AttrValue,
    pub marker: PanelMarker,
    pub flow: UseReducerHandle<PracticeSetupFlow>,
}

#[function_component(CatalogueSettings)]
pub fn catalogue_settings(props: &CatalogueSettingsProps) -> Html {
    let dictionary = use_dictionary();
    let database = match dictionary.database() {
        Ok(database) => database,
        Err(error) => return html! {
            <p role="alert">
                {error.to_string()}
            </p>
        },
    };
    let definition = match database.exercise_catalogue().require(props.code.as_str()) {
        Ok(definition) => definition,
        Err(error) => return html! {
            <p role="alert">
                {error.to_string()}
            </p>
        },
    };
    let configuration = ExerciseConfiguration::for_draft(
        &definition.implementation_code,
        &props.flow.draft,
        props.flow.exercise_options,
        0,
    );
    let controls = match configuration.catalogue_controls(definition) {
        Ok(controls) => controls,
        Err(error) => return html! {
            <p role="alert">
                {error.to_string()}
            </p>
        },
    };
    let flow = props.flow.clone();
    let on_change = Callback::from(move |configuration| {
        flow.dispatch(PracticeSetupAction::ApplyCatalogueConfiguration(configuration));
    });
    html! {
        <ConfigPanel marker={props.marker}>
            <CatalogueControls
                {controls}
                {on_change}
                translation={props.code.as_str() == "sentence-translation"}
            />
        </ConfigPanel>
    }
}
