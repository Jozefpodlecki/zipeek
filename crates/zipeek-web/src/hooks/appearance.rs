use yew::prelude::*;

use crate::appearance::Appearance;

#[hook]
pub(crate) fn use_appearance() -> Appearance {
    use_context::<Appearance>().expect("AppearanceProvider must wrap appearance consumers")
}
