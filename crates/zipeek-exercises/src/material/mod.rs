mod configuration;
mod grammar;
pub use configuration::{BuilderSentenceSource, GrammarMaterialEdit, PracticeMaterial};
pub use grammar::{GrammarSelection, grammar_entries};
mod capability;
mod planning;

pub use capability::{MaterialCapability, PreparationKind};
pub use planning::{
    ExerciseMaterialPlan, MaterialConfig, MaterialPlan, MaterialPlanError, SentenceSource,
};
