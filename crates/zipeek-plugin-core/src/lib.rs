use std::collections::{BTreeMap, BTreeSet};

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
    InvalidExerciseCode(String),
    InvalidExerciseVersion(String),
    DuplicateExercise(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExerciseContribution {
    pub implementation_code: &'static str,
    pub contract_version: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegisteredExercise {
    pub owner: &'static str,
    pub contribution: ExerciseContribution,
}

#[derive(Debug, Default)]
pub struct PluginRegistry {
    registered: BTreeMap<&'static str, PluginDescriptor>,
    exercises: BTreeMap<&'static str, RegisteredExercise>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExercisePluginAvailability {
    Available,
    CatalogueDisabled,
    MissingOwner(String),
    MissingImplementation(String),
    OwnerMismatch(String),
    VersionMismatch { expected: u32, registered: u32 },
}

pub fn is_valid_code(code: &str) -> bool {
    !code.is_empty()
        && code.split('-').all(|part| {
            !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

impl PluginRegistry {
    pub fn register(
        &mut self,
        descriptor: PluginDescriptor,
        exercises: &[ExerciseContribution],
    ) -> Result<(), PluginRegistrationError> {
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
        let mut implementation_codes = BTreeSet::new();
        for exercise in exercises {
            let implementation = exercise.implementation_code;
            if !is_valid_code(implementation) {
                return Err(PluginRegistrationError::InvalidExerciseCode(implementation.to_owned()));
            }
            if exercise.contract_version == 0 {
                return Err(PluginRegistrationError::InvalidExerciseVersion(implementation.to_owned()));
            }
            if !implementation_codes.insert(implementation) || self.exercises.contains_key(implementation) {
                return Err(PluginRegistrationError::DuplicateExercise(implementation.to_owned()));
            }
        }
        self.registered.insert(code, descriptor);
        for contribution in exercises {
            self.exercises.insert(contribution.implementation_code, RegisteredExercise {
                owner: code,
                contribution: *contribution,
            });
        }
        Ok(())
    }

    pub fn descriptor(&self, code: &str) -> Option<PluginDescriptor> {
        self.registered.get(code).copied()
    }

    pub fn contains(&self, code: &str) -> bool {
        self.registered.contains_key(code)
    }

    pub fn exercise(&self, implementation: &str) -> Option<RegisteredExercise> {
        self.exercises.get(implementation).copied()
    }

    pub fn exercise_availability(
        &self,
        enabled: bool,
        owner: Option<&str>,
        implementation: &str,
        contract_version: u32,
    ) -> ExercisePluginAvailability {
        if !enabled {
            return ExercisePluginAvailability::CatalogueDisabled;
        }
        let registered = self.exercise(implementation);
        let Some(owner) = owner else {
            return if registered.is_some() {
                ExercisePluginAvailability::OwnerMismatch(implementation.to_owned())
            } else {
                ExercisePluginAvailability::Available
            };
        };
        if !self.contains(owner) {
            return ExercisePluginAvailability::MissingOwner(owner.to_owned());
        }
        let Some(registered) = registered else {
            return ExercisePluginAvailability::MissingImplementation(implementation.to_owned());
        };
        if registered.owner != owner {
            return ExercisePluginAvailability::OwnerMismatch(implementation.to_owned());
        }
        if registered.contribution.contract_version != contract_version {
            return ExercisePluginAvailability::VersionMismatch {
                expected: contract_version,
                registered: registered.contribution.contract_version,
            };
        }
        ExercisePluginAvailability::Available
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HANZI: PluginDescriptor = PluginDescriptor { code: "hanzi", name: "Hanzi" };
    const AUDIO: PluginDescriptor = PluginDescriptor { code: "audio", name: "Audio" };
    const WRITE: ExerciseContribution = ExerciseContribution {
        implementation_code: "write-hanzi",
        contract_version: 1,
    };

    #[test]
    fn ownership_and_version_control_availability() {
        let mut registry = PluginRegistry::default();
        assert_eq!(registry.exercise_availability(true, None, "matching", 1), ExercisePluginAvailability::Available);
        assert_eq!(registry.exercise_availability(true, Some("hanzi"), "write-hanzi", 1), ExercisePluginAvailability::MissingOwner("hanzi".to_owned()));
        registry.register(AUDIO, &[]).unwrap();
        assert_eq!(registry.exercise_availability(true, Some("hanzi"), "write-hanzi", 1), ExercisePluginAvailability::MissingOwner("hanzi".to_owned()));
        registry.register(HANZI, &[WRITE]).unwrap();
        assert_eq!(registry.descriptor("hanzi"), Some(HANZI));
        assert_eq!(registry.exercise_availability(true, Some("hanzi"), "write-hanzi", 1), ExercisePluginAvailability::Available);
        assert_eq!(registry.exercise_availability(true, Some("hanzi"), "build-hanzi", 1), ExercisePluginAvailability::MissingImplementation("build-hanzi".to_owned()));
        assert_eq!(registry.exercise_availability(true, Some("audio"), "write-hanzi", 1), ExercisePluginAvailability::OwnerMismatch("write-hanzi".to_owned()));
        assert_eq!(registry.exercise_availability(true, None, "write-hanzi", 1), ExercisePluginAvailability::OwnerMismatch("write-hanzi".to_owned()));
        assert_eq!(registry.exercise_availability(true, Some("hanzi"), "write-hanzi", 2), ExercisePluginAvailability::VersionMismatch { expected: 2, registered: 1 });
        assert_eq!(registry.exercise_availability(false, Some("hanzi"), "write-hanzi", 1), ExercisePluginAvailability::CatalogueDisabled);
    }

    #[test]
    fn registration_rejects_invalid_and_duplicate_contributions_atomically() {
        let mut registry = PluginRegistry::default();
        assert!(registry.register(HANZI, &[WRITE, WRITE]).is_err());
        assert!(!registry.contains("hanzi"));
        assert!(registry.exercise("write-hanzi").is_none());
        assert!(registry.register(HANZI, &[ExerciseContribution { contract_version: 0, ..WRITE }]).is_err());
        assert!(registry.register(HANZI, &[ExerciseContribution { implementation_code: "bad code", ..WRITE }]).is_err());
        registry.register(HANZI, &[WRITE]).unwrap();
        assert!(registry.register(AUDIO, &[WRITE]).is_err());
        assert!(!registry.contains("audio"));
        assert_eq!(registry.exercise("write-hanzi").unwrap().owner, "hanzi");
        assert!(registry.register(HANZI, &[]).is_err());
        assert!(registry.register(PluginDescriptor { code: "bad code", name: "Bad" }, &[]).is_err());
        assert!(registry.register(PluginDescriptor { code: "core", name: "Core" }, &[]).is_err());
        assert!(registry.register(PluginDescriptor { code: "empty", name: " " }, &[]).is_err());
        assert_eq!(registry.descriptor("hanzi"), Some(HANZI));
    }
}
