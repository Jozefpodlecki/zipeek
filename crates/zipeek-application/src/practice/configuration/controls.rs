use zipeek_db::practice::{ExerciseDefinitionRecord, ExerciseParameterBindingRecord, ExerciseParameterKind, ExerciseParameterValue};

use super::{CatalogueConfigurationError, ExerciseConfiguration};

#[derive(Clone, PartialEq)]
pub struct CatalogueControlOption {
    pub code: String,
    pub title: String,
    pub description: Option<String>,
    pub value: ExerciseParameterValue,
    pub selected: bool,
    pub candidate: Option<ExerciseConfiguration>,
}

#[derive(Clone, PartialEq)]
pub struct CatalogueControl {
    pub binding: ExerciseParameterBindingRecord,
    pub group_title: String,
    pub options: Vec<CatalogueControlOption>,
}

impl ExerciseConfiguration {
    pub fn catalogue_controls(
        &self,
        definition: &ExerciseDefinitionRecord,
    ) -> Result<Vec<CatalogueControl>, CatalogueConfigurationError> {
        let overrides = self.catalogue_overrides(definition)?;
        let resolved = definition.configuration.resolve(None, &overrides)?;
        let mut groups = definition.configuration.groups.iter().collect::<Vec<_>>();
        groups.sort_by_key(|group| group.ordinal);
        let mut controls = Vec::new();
        for group in groups {
            let mut bindings = definition.configuration.bindings.iter()
                .filter(|binding| binding.group_code == group.code)
                .collect::<Vec<_>>();
            bindings.sort_by_key(|binding| binding.ordinal);
            for binding in bindings {
                if !definition.configuration.is_visible(&binding.code, &resolved) {
                    continue;
                }
                let mut options = Vec::new();
                for option in definition.configuration.options_for(&binding.code) {
                    let value = option.value(binding.kind).ok_or_else(|| {
                        CatalogueConfigurationError::InvalidBinding(binding.code.clone())
                    })?;
                    let mut candidate = overrides.clone();
                    let selected = resolved[&binding.code].selected_options.contains(&option.option_code);
                    let mut selection = if binding.is_collection {
                        resolved[&binding.code].selected_options.clone()
                    } else {
                        Vec::new()
                    };
                    if binding.is_collection && selected {
                        selection.retain(|code| code != &option.option_code);
                    } else {
                        selection.push(option.option_code.clone());
                    }
                    candidate.insert(binding.code.clone(), selection);
                    options.push(CatalogueControlOption {
                        code: option.option_code.clone(),
                        title: option.title.clone(),
                        description: option.description.clone(),
                        value,
                        selected,
                        candidate: Self::from_catalogue(definition, None, &candidate).ok(),
                    });
                }
                if binding.kind == ExerciseParameterKind::Boolean && options.len() != 2 {
                    return Err(CatalogueConfigurationError::InvalidBinding(binding.code.clone()));
                }
                controls.push(CatalogueControl {
                    binding: binding.clone(),
                    group_title: group.title.clone(),
                    options,
                });
            }
        }
        Ok(controls)
    }
}
