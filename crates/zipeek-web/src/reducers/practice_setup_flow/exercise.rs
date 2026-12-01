pub(super) use zipeek_exercises::definition::configuration_tab;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exercise_aliases_use_their_configuration_tabs() {
        assert_eq!(configuration_tab("sentence-translation"), "translation");
        assert_eq!(configuration_tab("listening-choice"), "listening");
        assert_eq!(configuration_tab("image-vocabulary"), "image");
        assert_eq!(configuration_tab("speaking"), "speaking");
        assert_eq!(configuration_tab("matching"), "matching");
    }
}
