use yew::prelude::*;
use zipeek_application::practice::{CatalogueControl, ExerciseConfiguration};
use zipeek_db::practice::{ExerciseParameterKind, ExerciseParameterValue};
use zipeek_ui::{attributes::DataAttributes, config::Switch};

use super::widgets::{ButtonMarker, ConfigButton, ConfigLayout, ConfigOptionGroup};

#[derive(Properties, PartialEq)]
pub struct CatalogueControlsProps {
    pub controls: Vec<CatalogueControl>,
    pub on_change: Callback<ExerciseConfiguration>,
    #[prop_or_default]
    pub translation: bool,
}

#[function_component(CatalogueControls)]
pub fn catalogue_controls(props: &CatalogueControlsProps) -> Html {
    html! {
        <>
            {for props.controls.iter().enumerate().map(|(index, control)| {
                let binding = &control.binding;
                let label = binding.title.clone();
                let description = binding.description.clone().unwrap_or_default();
                let starts_group = index == 0 || props.controls[index - 1].binding.group_code != binding.group_code;
                let content = if binding.kind == ExerciseParameterKind::Boolean {
                    let checked = control.options.iter().any(|option| {
                        option.selected && option.value == ExerciseParameterValue::Boolean(true)
                    });
                    let next = control.options.iter().find(|option| {
                        option.value == ExerciseParameterValue::Boolean(!checked)
                    }).and_then(|option| option.candidate.clone());
                    let disabled = next.is_none();
                    let on_change = props.on_change.clone();
                    let on_change = Callback::from(move |_: bool| {
                        if let Some(configuration) = &next {
                            on_change.emit(configuration.clone());
                        }
                    });
                    let data = DataAttributes::default()
                        .with("data-exercise-parameter", binding.code.clone());
                    html! {
                        <Switch
                            {label}
                            {description}
                            {checked}
                            {disabled}
                            {on_change}
                            {data}
                        />
                    }
                } else {
                    let translation_direction = props.translation && binding.code == "direction";
                    let marker = if translation_direction {
                        ButtonMarker::TranslationDirection
                    } else {
                        ButtonMarker::None
                    };
                    html! {
                        <fieldset
                            data-translation-direction-setup={translation_direction.then_some("")}
                            data-exercise-parameter={binding.code.clone()}
                            class="space-y-2"
                        >
                            <legend class="mb-2 text-sm font-semibold text-ink">{label}</legend>
                            if !description.is_empty() {
                                <p class="text-sm text-muted">{description}</p>
                            }
                            <ConfigOptionGroup layout={ConfigLayout::Segments}>
                                {for control.options.iter().map(|option| {
                                    let candidate = option.candidate.clone();
                                    let disabled = candidate.is_none();
                                    let on_change = props.on_change.clone();
                                    let on_select = Callback::from(move |()| {
                                        if let Some(configuration) = &candidate {
                                            on_change.emit(configuration.clone());
                                        }
                                    });
                                    let id = option.code.clone();
                                    html! {
                                        <ConfigButton
                                            key={id.clone()}
                                            id={id.clone()}
                                            label={option.title.clone()}
                                            description={option.description.clone().unwrap_or_default()}
                                            selected={option.selected}
                                            {disabled}
                                            {marker}
                                            compact={true}
                                            show_check={binding.is_collection}
                                            {on_select}
                                        />
                                    }
                                })}
                            </ConfigOptionGroup>
                        </fieldset>
                    }
                };
                html! {
                    <div key={binding.code.clone()} class="space-y-2">
                        if starts_group {
                            <h3 class="font-semibold">{control.group_title.clone()}</h3>
                        }
                        {content}
                    </div>
                }
            })}
        </>
    }
}
