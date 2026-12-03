use yew::prelude::*;

use crate::word_sets::provider::WordSetsContext;

#[hook]
pub(crate) fn use_word_sets() -> WordSetsContext {
    use_context::<WordSetsContext>().expect("WordSetsProvider must wrap Word Set consumers")
}

#[hook]
pub(crate) fn use_word_set_repository() -> crate::word_sets::repository::WordSetRepository {
    use_context::<crate::word_sets::repository::WordSetRepository>().expect("Application word sets provider is required")
}
