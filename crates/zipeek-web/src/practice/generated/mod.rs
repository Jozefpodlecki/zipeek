mod generation;

pub use generation::{
    GenerationRequest, GenerationServices, prepare,
};
pub use zipeek_application::practice::{GeneratedImageChoice, GeneratedInstance, GeneratedInstanceError};
