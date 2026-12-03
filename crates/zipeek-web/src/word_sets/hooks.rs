use yew::prelude::*;

use super::{provider::WordSetsContext, repository::WordSetRepository};

#[hook]
pub fn use_word_sets() -> WordSetsContext {
    use_context::<WordSetsContext>().expect("WordSetsProvider must wrap Word Set consumers")
}

#[hook]
pub fn use_word_set_repository() -> WordSetRepository {
    use_context::<WordSetRepository>().expect("Application word sets provider is required")
}
