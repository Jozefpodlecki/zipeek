use std::env::{VarError, var};
use std::num::NonZeroU32;

use super::{ModelConfigError, ModelPath, ModelResolver};

const GPU_LAYERS: &str = "ZIPEEK_AI_GPU_LAYERS";
const CONTEXT: &str = "ZIPEEK_AI_CONTEXT";
const DEFAULT_CONTEXT_TOKENS: u32 = 8192;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DevicePlacement {
    #[default]
    Automatic,
    Cpu,
    Manual(NonZeroU32),
}

impl DevicePlacement {
    fn parse(value: &str) -> Result<Self, ModelConfigError> {
        if value.eq_ignore_ascii_case("auto") {
            return Ok(Self::Automatic);
        }
        let layers = value
            .parse::<u32>()
            .map_err(|source| ModelConfigError::InvalidGpuLayers {
                value: value.to_owned(),
                source,
            })?;
        Ok(match NonZeroU32::new(layers) {
            None => Self::Cpu,
            Some(layers) => Self::Manual(layers),
        })
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Automatic => "auto",
            Self::Cpu => "cpu",
            Self::Manual(_) => "manual",
        }
    }

    pub const fn requested_gpu_layers(self) -> Option<u32> {
        match self {
            Self::Automatic => None,
            Self::Cpu => Some(0),
            Self::Manual(layers) => Some(layers.get()),
        }
    }
}

#[derive(Debug)]
pub struct LocalModelConfig {
    path: ModelPath,
    placement: DevicePlacement,
    context_tokens: u32,
}

impl LocalModelConfig {
    pub fn new(
        path: ModelPath,
        placement: DevicePlacement,
        context_tokens: u32,
    ) -> Result<Self, ModelConfigError> {
        Ok(Self {
            path,
            placement,
            context_tokens: validate_context_tokens(context_tokens)?,
        })
    }

    pub fn from_environment() -> Result<Self, ModelConfigError> {
        let path = ModelResolver::resolve(None)?.path;
        let placement = placement_from_env(var(GPU_LAYERS))?;
        let context_tokens = context_from_env(var(CONTEXT))?;
        Self::new(path, placement, context_tokens)
    }

    pub fn path(&self) -> &ModelPath {
        &self.path
    }

    pub const fn placement(&self) -> DevicePlacement {
        self.placement
    }

    pub const fn context_tokens(&self) -> u32 {
        self.context_tokens
    }
}

fn optional_env(
    name: &'static str,
    value: Result<String, VarError>,
) -> Result<Option<String>, ModelConfigError> {
    match value {
        Ok(value) => Ok(Some(value)),
        Err(VarError::NotPresent) => Ok(None),
        Err(source) => Err(ModelConfigError::Environment { name, source }),
    }
}

fn placement_from_env(value: Result<String, VarError>) -> Result<DevicePlacement, ModelConfigError> {
    match optional_env(GPU_LAYERS, value)? {
        Some(value) => DevicePlacement::parse(&value),
        None => Ok(DevicePlacement::default()),
    }
}

fn context_from_env(value: Result<String, VarError>) -> Result<u32, ModelConfigError> {
    match optional_env(CONTEXT, value)? {
        Some(value) => value
            .parse::<u32>()
            .map_err(|source| ModelConfigError::InvalidContext { value, source }),
        None => Ok(DEFAULT_CONTEXT_TOKENS),
    }
}

fn validate_context_tokens(value: u32) -> Result<u32, ModelConfigError> {
    if (512..=131_072).contains(&value) {
        Ok(value)
    } else {
        Err(ModelConfigError::ContextOutOfRange(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error as StdError;
    use std::ffi::OsString;

    #[test]
    fn gpu_layer_configuration_preserves_automatic_and_explicit_modes() {
        assert_eq!(
            placement_from_env(Err(VarError::NotPresent)).unwrap(),
            DevicePlacement::Automatic
        );
        for (input, expected, requested) in [
            ("auto", DevicePlacement::Automatic, None),
            ("AUTO", DevicePlacement::Automatic, None),
            ("0", DevicePlacement::Cpu, Some(0)),
            (
                "32",
                DevicePlacement::Manual(NonZeroU32::new(32).unwrap()),
                Some(32),
            ),
        ] {
            let placement = placement_from_env(Ok(input.into())).unwrap();
            assert_eq!(placement, expected);
            assert_eq!(placement.requested_gpu_layers(), requested);
        }
        for input in ["", "-1", "gpu", "1.5", "4294967296"] {
            let error = placement_from_env(Ok(input.into())).unwrap_err();
            assert!(matches!(&error, ModelConfigError::InvalidGpuLayers { .. }));
            assert!(error.source().is_some());
        }
    }

    #[test]
    fn context_capacity_defaults_only_when_absent_and_preserves_parse_errors() {
        assert_eq!(context_from_env(Err(VarError::NotPresent)).unwrap(), 8192);
        for value in [512, 8192, 131_072] {
            let parsed = context_from_env(Ok(value.to_string())).unwrap();
            assert_eq!(validate_context_tokens(parsed).unwrap(), value);
        }
        for value in [0, 511, 131_073] {
            assert!(matches!(
                validate_context_tokens(value),
                Err(ModelConfigError::ContextOutOfRange(actual)) if actual == value
            ));
        }
        for value in ["", "abc", "-1", "4294967296"] {
            let error = context_from_env(Ok(value.into())).unwrap_err();
            assert!(matches!(&error, ModelConfigError::InvalidContext { .. }));
            assert!(error.source().is_some());
        }
    }

    #[test]
    fn unreadable_environment_is_not_treated_as_an_absent_override() {
        for name in [GPU_LAYERS, CONTEXT] {
            let error = optional_env(name, Err(VarError::NotUnicode(OsString::from("invalid"))))
                .unwrap_err();
            assert!(matches!(
                &error,
                ModelConfigError::Environment { name: actual, .. } if *actual == name
            ));
            assert!(error.source().is_some());
        }
    }
}
