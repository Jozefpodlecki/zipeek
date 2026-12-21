use std::cell::OnceCell;
use thiserror::Error;
use zipeek_application::dictionary::LexicalEntryDescriptor;
use zipeek_application::preferences::*;
use zipeek_application::practice::session::PracticeSession;
use zipeek_exercises::definition::definition;
use zipeek_services::dictionary::Database;
use zipeek_plugin_web::ExerciseRenderer;
use zipeek_plugin_web::*;
use zipeek_ai_protocol::sentence_assessment::{AssessmentError, AssessmentRegistry};

const RESERVED_ROUTES: &[ReservedRoute] = &[
    ReservedRoute::Exact("/"),
    ReservedRoute::Exact("/sentences"),
    ReservedRoute::Exact("/record"),
    ReservedRoute::Exact("/discover"),
    ReservedRoute::Subtree("/practice"),
    ReservedRoute::Subtree("/games"),
    ReservedRoute::Exact("/translate-sentence"),
    ReservedRoute::Subtree("/browse"),
    ReservedRoute::Exact("/themes"),
    ReservedRoute::Exact("/courses"),
    ReservedRoute::Exact("/stats"),
    ReservedRoute::Exact("/settings"),
    ReservedRoute::Exact("/debug"),
    ReservedRoute::Subtree("/docs"),
    ReservedRoute::Exact("/profile"),
    ReservedRoute::Exact("/404"),
];

struct Product {
    composition: ProductComposition,
    registry: WebPluginRegistry,
}

#[derive(Debug, Error)]
pub enum ProductError {
    #[error("Invalid product contributions: {0:?}")]
    Registration(WebRegistrationError),
    #[error("Invalid sentence assessment registrations: {0:?}")]
    Assessment(AssessmentError),
    #[error("Product composition already initialized")]
    AlreadyInitialized,
}

thread_local! {
    static PRODUCT: OnceCell<Product> = const { OnceCell::new() };
}

pub fn initialize(composition: ProductComposition) -> Result<(), ProductError> {
    AssessmentRegistry::new(composition.sentence_assessments).validate()
        .map_err(ProductError::Assessment)?;
    let registry = composition
        .registry(RESERVED_ROUTES)
        .map_err(ProductError::Registration)?;
    PRODUCT.with(|slot| {
        slot.set(Product { composition, registry })
            .map_err(|_| ProductError::AlreadyInitialized)
    })
}

fn with_product<T>(read: impl FnOnce(&Product) -> T) -> T {
    PRODUCT.with(|slot| read(slot.get().expect("Product composition is not initialized")))
}

pub fn with_web_plugins<T>(read: impl FnOnce(&WebPluginRegistry) -> T) -> T {
    with_product(|product| read(&product.registry))
}

pub fn default_drawer_order() -> &'static [&'static str] {
    with_product(|product| product.composition.drawer_order)
}

pub fn sentence_assessments() -> AssessmentRegistry<'static> {
    with_product(|product| AssessmentRegistry::new(product.composition.sentence_assessments))
}

pub fn browse_presentation_defaults() -> &'static [LexicalFieldSetting] {
    with_product(|product| product.composition.browse_defaults)
}

pub fn browse_presentation_layout() -> PresentationLayout {
    with_product(|product| product.composition.browse_layout)
}

pub fn browse_presentation_example() -> LexicalEntryDescriptor {
    with_product(|product| (product.composition.browse_example)())
}

enum RegisteredExercise {
    Core,
    Plugin(ExerciseRenderer),
}

impl Product {
    fn resolve_exercise(&self, database: &Database, code: &str) -> Option<RegisteredExercise> {
        #[cfg(debug_assertions)]
        if code == "test-exercise" {
            let compiled = definition(code)?;
            return self.registry.admits_exercise(None, code, compiled.version)
                .then_some(RegisteredExercise::Core);
        }

        let record = database.exercise_catalogue().find(code)?;
        let compiled = definition(&record.implementation_code)?;
        if !record.enabled || !compiled.accepts_catalogue_contract(
            &record.exercise_code,
            &record.implementation_code,
            record.implementation_version,
            record.implementation_plugin.is_some(),
        ) {
            return None;
        }
        match record.implementation_plugin.as_deref() {
            Some(owner) => self.registry.exercise_renderer(
                owner,
                &record.implementation_code,
                record.implementation_version,
            ).map(RegisteredExercise::Plugin),
            None => self.registry.admits_exercise(
                None,
                &record.implementation_code,
                record.implementation_version,
            ).then_some(RegisteredExercise::Core),
        }
    }
}

pub fn exercise_is_registered(database: &Database, code: &str) -> bool {
    with_product(|product| product.resolve_exercise(database, code).is_some())
}

pub fn plugin_exercise_renderer(database: &Database, code: &str) -> Option<ExerciseRenderer> {
    with_product(|product| match product.resolve_exercise(database, code)? {
        RegisteredExercise::Core => None,
        RegisteredExercise::Plugin(renderer) => Some(renderer),
    })
}

pub fn exercise_is_quick(database: &Database, code: &str) -> bool {
    database.exercise_catalogue().find(code).is_some_and(|record| record.quick)
}

pub fn exercise_is_selectable(database: &Database, code: &str, advanced: bool) -> bool {
    exercise_is_registered(database, code)
        && (advanced || exercise_is_quick(database, code)
            || (cfg!(debug_assertions) && code == "test-exercise"))
}

pub fn unavailable_session_exercise<'a>(
    database: &Database,
    session: &'a PracticeSession,
) -> Option<&'a str> {
    session.exercise_configurations.keys().map(String::as_str)
        .chain(session.steps.iter().map(|step| step.exercise_id.as_str()))
        .find(|code| !exercise_is_registered(database, code))
}
