use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PluginDescriptor {
    pub code: &'static str,
    pub name: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginRegistrationError {
    InvalidCode(String),
    EmptyName(String),
    DuplicateCode(String),
}

#[derive(Debug, Default)]
pub struct PluginRegistry {
    registered: BTreeMap<&'static str, PluginDescriptor>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExercisePluginAvailability {
    Available,
    CatalogueDisabled,
    MissingOwner(String),
}

pub fn is_valid_code(code: &str) -> bool {
    !code.is_empty()
        && code.split('-').all(|part| {
            !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

impl PluginRegistry {
    pub fn register(&mut self, descriptor: PluginDescriptor) -> Result<(), PluginRegistrationError> {
        let code = descriptor.code;
        if !is_valid_code(code) || code == "core" {
            return Err(PluginRegistrationError::InvalidCode(code.to_owned()));
        }
        if descriptor.name.trim().is_empty() {
            return Err(PluginRegistrationError::EmptyName(code.to_owned()));
        }
        if self.contains(code) {
            return Err(PluginRegistrationError::DuplicateCode(code.to_owned()));
        }
        self.registered.insert(code, descriptor);
        Ok(())
    }

    pub fn descriptor(&self, code: &str) -> Option<PluginDescriptor> {
        self.registered.get(code).copied()
    }

    pub fn contains(&self, code: &str) -> bool {
        self.registered.contains_key(code)
    }

    pub fn exercise_availability(
        &self,
        enabled: bool,
        owner: Option<&str>,
    ) -> ExercisePluginAvailability {
        if !enabled {
            return ExercisePluginAvailability::CatalogueDisabled;
        }
        match owner {
            Some(code) if !self.contains(code) => {
                ExercisePluginAvailability::MissingOwner(code.to_owned())
            }
            _ => ExercisePluginAvailability::Available,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HANZI: PluginDescriptor = PluginDescriptor { code: "hanzi", name: "Hanzi" };
    const AUDIO: PluginDescriptor = PluginDescriptor { code: "audio", name: "Audio" };

    #[test]
    fn ownership_controls_availability_independently_of_other_plugins() {
        let mut registry = PluginRegistry::default();
        assert_eq!(registry.exercise_availability(true, None), ExercisePluginAvailability::Available);
        assert_eq!(registry.exercise_availability(true, Some("hanzi")), ExercisePluginAvailability::MissingOwner("hanzi".to_owned()));
        registry.register(AUDIO).unwrap();
        assert_eq!(registry.exercise_availability(true, Some("hanzi")), ExercisePluginAvailability::MissingOwner("hanzi".to_owned()));
        registry.register(HANZI).unwrap();
        assert_eq!(registry.descriptor("hanzi"), Some(HANZI));
        assert_eq!(registry.exercise_availability(true, Some("hanzi")), ExercisePluginAvailability::Available);
        assert_eq!(registry.exercise_availability(false, Some("hanzi")), ExercisePluginAvailability::CatalogueDisabled);
        assert_eq!(registry.exercise_availability(false, None), ExercisePluginAvailability::CatalogueDisabled);
        assert!(registry.register(HANZI).is_err());
        assert!(registry.register(PluginDescriptor { code: "bad code", name: "Bad" }).is_err());
        assert!(registry.register(PluginDescriptor { code: "core", name: "Core" }).is_err());
        assert!(registry.register(PluginDescriptor { code: "empty", name: " " }).is_err());
        assert_eq!(registry.descriptor("hanzi"), Some(HANZI));
    }
}
