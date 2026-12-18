use std::rc::Rc;
use yew::Reducible;
use zipeek_db::refinement::{
    RefinementCapability, DEFAULT_REFINEMENT_DEADLINE_SECONDS,
    MIN_REFINEMENT_DEADLINE_SECONDS, MAX_REFINEMENT_DEADLINE_SECONDS,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct RunConfiguration {
    pub context_tokens: Option<u32>,
    pub deadline_seconds: Option<u32>,
    pub capabilities: Vec<RefinementCapability>,
}

impl Default for RunConfiguration {
    fn default() -> Self {
        Self {
            context_tokens: Some(20_000),
            deadline_seconds: Some(DEFAULT_REFINEMENT_DEADLINE_SECONDS),
            capabilities: RefinementCapability::ALL
                .into_iter()
                .filter(|capability| capability.implemented())
                .collect(),
        }
    }
}

pub(super) enum RunConfigurationAction {
    ContextTokens(Option<u32>),
    DeadlineSeconds(Option<u32>),
    Capability(RefinementCapability, bool),
}

impl Reducible for RunConfiguration {
    type Action = RunConfigurationAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            RunConfigurationAction::ContextTokens(value) => next.context_tokens = value,
            RunConfigurationAction::DeadlineSeconds(value) => next.deadline_seconds = value,
            RunConfigurationAction::Capability(capability, enabled) => {
                if !capability.implemented() {
                    return self;
                }
                next.capabilities = RefinementCapability::ALL
                    .into_iter()
                    .filter(|candidate| {
                        if *candidate == capability {
                            enabled
                        } else {
                            self.capabilities.contains(candidate)
                        }
                    })
                    .collect();
            }
        }
        Rc::new(next)
    }
}

impl RunConfiguration {
    pub fn validate(&self) -> Result<(u32, u32), &'static str> {
        if !RefinementCapability::valid_selection(&self.capabilities) {
            return Err("Select an implemented refinement capability in Configuration.");
        }
        let context_tokens = self.context_tokens
            .filter(|value| (4096..=131072).contains(value))
            .ok_or("Set a context window between 4096 and 131072 tokens in Configuration.")?;
        let deadline_seconds = self.deadline_seconds
            .filter(|value| {
                (MIN_REFINEMENT_DEADLINE_SECONDS..=MAX_REFINEMENT_DEADLINE_SECONDS)
                    .contains(value)
            })
            .ok_or("Set a valid AI execution deadline in Configuration.")?;
        Ok((context_tokens, deadline_seconds))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_enable_implemented_capabilities() {
        let state = RunConfiguration::default();
        assert!(state.capabilities.contains(&RefinementCapability::VisualRepresentation));
        assert!(!state.capabilities.contains(&RefinementCapability::Examples));
        assert!(state.validate().is_ok());
    }

    #[test]
    fn reducer_preserves_sequential_changes() {
        let state = Rc::new(RunConfiguration::default())
            .reduce(RunConfigurationAction::Capability(RefinementCapability::Lexical, false))
            .reduce(RunConfigurationAction::Capability(RefinementCapability::Difficulty, false));
        assert_eq!(state.capabilities, vec![RefinementCapability::VisualRepresentation]);
        assert!(state.validate().is_ok());
        let state = state.reduce(RunConfigurationAction::ContextTokens(None));
        assert!(state.validate().is_err());
    }
}
