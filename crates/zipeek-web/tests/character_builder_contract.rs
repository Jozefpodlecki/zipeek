#[path = "../src/pages/practice/vocabulary_exercises/character/mod.rs"]
mod character;

mod vocabulary {
    use crate::character;

    mod character_builder {
        mod state {
            include!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/src/pages/practice/vocabulary_exercises/character_builder/state.rs"
            ));
        }

        mod validation {
            include!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/src/pages/practice/vocabulary_exercises/character_builder/validation.rs"
            ));
        }

        mod reducer {
            include!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/src/pages/practice/vocabulary_exercises/character_builder/reducer.rs"
            ));
        }
    }
}

mod notifications {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/services/notifications.rs"
    ));
}
