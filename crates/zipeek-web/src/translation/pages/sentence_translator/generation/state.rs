use super::model::{TargetVocabulary, TargetWord};
use crate::practice::GrammarSelection;
use std::rc::Rc;
use yew::prelude::*;
use zipeek_application::practice::SentenceComplexity;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GenerationTab {
    Vocabulary,
    Grammar,
    Generate,
}

impl GenerationTab {
    pub fn key(self) -> &'static str {
        match self {
            Self::Vocabulary => "vocabulary",
            Self::Grammar => "grammar",
            Self::Generate => "generate",
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct GenerationConfiguration {
    pub vocabulary: TargetVocabulary,
    pub grammar: GrammarSelection,
    pub complexity: SentenceComplexity,
}

impl GenerationConfiguration {
    pub fn new(target: TargetWord, grammar: GrammarSelection) -> Self {
        Self {
            vocabulary: TargetVocabulary::from_initial(target),
            grammar,
            complexity: SentenceComplexity::Natural,
        }
    }

    pub fn ready(&self) -> bool {
        !self.vocabulary.words().is_empty() || !self.grammar.all()
    }
}

pub enum GenerationAction {
    ToggleTarget(TargetWord),
    ToggleGrammar(u16),
    ClearGrammar,
    Complexity(SentenceComplexity),
}

impl Reducible for GenerationConfiguration {
    type Action = GenerationAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            GenerationAction::ToggleTarget(target) => next.vocabulary.toggle(target),
            GenerationAction::ToggleGrammar(id) => next.grammar = next.grammar.toggle(id),
            GenerationAction::ClearGrammar => next.grammar = GrammarSelection::default(),
            GenerationAction::Complexity(complexity) => next.complexity = complexity,
        }
        Rc::new(next)
    }
}
