use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceBudget {
    pub memory_mib: u32,
    pub spill_mib: u32,
    pub threads: u32,
}

impl ResourceBudget {
    pub fn validate(self) -> Result<(), String> {
        if !(128..=1_048_576).contains(&self.memory_mib) {
            return Err("Memory must be between 128 and 1048576 MiB".into());
        }
        if self.spill_mib > 1_048_576 {
            return Err("Temporary storage must not exceed 1048576 MiB".into());
        }
        if !(1..=64).contains(&self.threads) {
            return Err("Threads must be between 1 and 64".into());
        }
        Ok(())
    }

    fn validate_maximum(self, maximum: Self) -> Result<(), String> {
        self.validate()?;
        if self.memory_mib > maximum.memory_mib || self.spill_mib > maximum.spill_mib || self.threads > maximum.threads {
            return Err("Resource budget exceeds the platform preference limits".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchPlanMode {
    #[default]
    Normal,
    ExplainThenExecute,
    ExplainOnly,
}

impl SearchPlanMode {
    pub const fn value(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::ExplainThenExecute => "explain_then_execute",
            Self::ExplainOnly => "explain_only",
        }
    }

    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "normal" => Ok(Self::Normal),
            "explain_then_execute" => Ok(Self::ExplainThenExecute),
            "explain_only" => Ok(Self::ExplainOnly),
            _ => Err("Expected normal, explain_then_execute or explain_only".into()),
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal execution",
            Self::ExplainThenExecute => "Explain, then execute",
            Self::ExplainOnly => "Explain only — skip search execution",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DatabaseResourceSettings {
    pub dictionary: ResourceBudget,
    pub personal: ResourceBudget,
    pub profile: bool,
    pub trace: bool,
    #[serde(default)]
    pub search_plan_mode: SearchPlanMode,
}

impl DatabaseResourceSettings {
    pub const fn defaults(android: bool) -> Self {
        let dictionary = if android {
            ResourceBudget {
                memory_mib: 1024,
                spill_mib: 1024,
                threads: 2,
            }
        } else {
            ResourceBudget {
                memory_mib: 4096,
                spill_mib: 4096,
                threads: 4,
            }
        };
        let personal = if android {
            ResourceBudget {
                memory_mib: 512,
                spill_mib: 512,
                threads: 2,
            }
        } else {
            ResourceBudget {
                memory_mib: 4096,
                spill_mib: 4096,
                threads: 2,
            }
        };
        Self { dictionary, personal, profile: false, trace: false, search_plan_mode: SearchPlanMode::Normal }
    }

    pub fn validate(self) -> Result<(), String> {
        self.dictionary.validate()?;
        self.personal.validate()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourcePreferenceLimits {
    pub dictionary: ResourceBudget,
    pub personal: ResourceBudget,
}

impl ResourcePreferenceLimits {
    pub const fn for_platform(android: bool) -> Self {
        if android {
            Self {
                dictionary: ResourceBudget {
                    memory_mib: 2048,
                    spill_mib: 4096,
                    threads: 8,
                },
                personal: ResourceBudget {
                    memory_mib: 1024,
                    spill_mib: 4096,
                    threads: 8,
                },
            }
        } else {
            let budget = ResourceBudget {
                memory_mib: 8192,
                spill_mib: 8192,
                threads: 16,
            };
            Self { dictionary: budget, personal: budget }
        }
    }

    pub fn validate(self, settings: DatabaseResourceSettings) -> Result<(), String> {
        settings.dictionary.validate_maximum(self.dictionary)?;
        settings.personal.validate_maximum(self.personal)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatabaseResourceStatus {
    pub saved: DatabaseResourceSettings,
    pub startup: DatabaseResourceSettings,
    pub defaults: DatabaseResourceSettings,
    pub limits: ResourcePreferenceLimits,
    pub environment_overrides: bool,
    pub recovery_required: bool,
}

#[cfg(test)]
mod tests {
    use super::{DatabaseResourceSettings, ResourcePreferenceLimits};

    #[test]
    fn platform_defaults_fit_their_preference_limits() {
        let desktop = DatabaseResourceSettings::defaults(false);
        assert_eq!(desktop.dictionary.memory_mib, 4096);
        assert_eq!(desktop.personal.memory_mib, 4096);
        assert_eq!(desktop.dictionary.threads, 4);
        assert_eq!(desktop.personal.threads, 2);
        ResourcePreferenceLimits::for_platform(false).validate(desktop).unwrap();
        let android = DatabaseResourceSettings::defaults(true);
        assert_eq!(android.dictionary.memory_mib, 1024);
        assert_eq!(android.personal.memory_mib, 512);
        ResourcePreferenceLimits::for_platform(true).validate(android).unwrap();
    }

    #[test]
    fn preference_validation_rejects_excessive_and_invalid_budgets() {
        let mut settings = DatabaseResourceSettings::defaults(true);
        let limits = ResourcePreferenceLimits::for_platform(true);
        settings.dictionary.memory_mib = 4096;
        assert!(limits.validate(settings).is_err());
        settings.dictionary.memory_mib = 1024;
        settings.personal.threads = 0;
        assert!(limits.validate(settings).is_err());
    }
}
