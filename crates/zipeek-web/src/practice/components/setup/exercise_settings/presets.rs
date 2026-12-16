use yew::prelude::*;
use zipeek_application::practice::ExerciseConfiguration;
use zipeek_db::practice::ExerciseParameterOverrides;
use zipeek_plugin_web::contexts::dictionary::use_dictionary;
use zipeek_ui::config::{ChoiceCard, ConfigLayout, ConfigOptionGroup, ConfigSection};
use zipeek_ui::attributes::DataAttributes;

use crate::practice::state::setup_flow::{PracticeSetupAction, PracticeSetupFlow};

#[derive(Properties, PartialEq)]
pub struct CataloguePresetsProps {
    pub flow: UseReducerHandle<PracticeSetupFlow>,
}

#[function_component(CataloguePresets)]
pub fn catalogue_presets(props: &CataloguePresetsProps) -> Html {
    let database = use_dictionary().database().expect("Ready dictionary required");
    let error = use_state_eq(|| None::<String>);
    let Some(definition) = database.exercise_definitions().iter().find(|definition| {
        definition.configuration_tab == props.flow.navigation.active_tab
            && props.flow.draft.has_exercise(&definition.exercise_code)
            && crate::app::exercise_is_registered(&database, &definition.exercise_code)
    }) else {
        return Html::default();
    };
    let mut presets = definition.configuration.presets.iter().collect::<Vec<_>>();
    presets.sort_by_key(|preset| preset.ordinal);
    let mut choices = vec![(None, "Restore exercise defaults")];
    choices.extend(presets.into_iter().map(|preset| (Some(preset.code.as_str()), preset.title.as_str())));
    html! {
        <section class="rounded-xl border border-line bg-surface p-4 text-sm">
            <ConfigSection label="Catalogue presets" description="Apply the catalogue defaults or a named preset. Shared exercise settings may also change; learning material is retained.">
                <ConfigOptionGroup layout={ConfigLayout::Cards}>
                    {for choices.into_iter().map(|(preset, title)| {
                        let definition = (*definition).clone();
                        let preset = preset.map(str::to_owned);
                        let code = preset.clone().unwrap_or_else(|| "defaults".to_owned());
                        let flow = props.flow.clone();
                        let error = error.clone();
                        let on_select = Callback::from(move |()| {
                            match ExerciseConfiguration::from_catalogue(&definition, preset.as_deref(), &ExerciseParameterOverrides::new()) {
                                Ok(configuration) => {
                                    flow.dispatch(PracticeSetupAction::ApplyCatalogueConfiguration(configuration));
                                    error.set(None);
                                }
                                Err(failure) => error.set(Some(failure.to_string())),
                            }
                        });
                        html! { <ChoiceCard key={code.clone()} label={title.to_owned()} selected={false} {on_select}
                            data={DataAttributes::default().with("data-exercise-preset", code.clone())} /> }
                    })}
                </ConfigOptionGroup>
                if let Some(message) = &*error {
                    <p role="alert" class="text-sm text-muted">{message}</p>
                }
            </ConfigSection>
        </section>
    }
}
