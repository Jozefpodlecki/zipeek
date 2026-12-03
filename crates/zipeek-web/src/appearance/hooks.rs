use yew::prelude::*;

use crate::appearance::manager::Appearance;

#[hook]
pub fn use_appearance() -> Appearance {
    use_context::<Appearance>().expect("AppearanceProvider must wrap appearance consumers")
}
